use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use anyhow::{Context, Result};

use crate::Converter;

/// Identifies one conversion result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheKey(blake3::Hash);

impl CacheKey {
    pub fn new(converter: &dyn Converter, input: &[u8]) -> Self {
        let mut h = blake3::Hasher::new();
        h.update(converter.id().as_bytes());
        h.update(&[0]);
        h.update(&converter.version().to_le_bytes());
        h.update(input);
        CacheKey(h.finalize())
    }

    pub fn to_hex(&self) -> String {
        self.0.to_hex().to_string()
    }
}

/// Parses `@<name>=0|1` from `VICTORY_SKIP_FILE` once at startup.
fn skip_file_flag(name: &str) -> Option<bool> {
    let path = std::env::var_os("VICTORY_SKIP_FILE").filter(|v| !v.is_empty())?;
    let text = std::fs::read_to_string(path).ok()?;
    let mut live: Option<bool> = None;
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix('@') else { continue };
        let Some((k, v)) = rest.split_once('=') else { continue };
        if k.trim().eq_ignore_ascii_case(name) {
            match v.trim() {
                "1" | "on" | "true" => live = Some(true),
                "0" | "off" | "false" => live = Some(false),
                _ => {}
            }
        }
    }
    live
}

/// Whether the v0.2.8 fps-wave HOST defaults group is enabled at startup.
/// Precedence: `@fps_wave_host` > `VICTORY_FPS_WAVE_HOST` > `@fps_wave` >
/// `VICTORY_FPS_WAVE` > default ON.
fn fps_wave_host_default_on() -> bool {
    if let Some(live) = skip_file_flag("fps_wave_host") {
        return live;
    }
    if let Some(v) = std::env::var_os("VICTORY_FPS_WAVE_HOST") {
        return v != "0";
    }
    if let Some(live) = skip_file_flag("fps_wave") {
        return live;
    }
    std::env::var_os("VICTORY_FPS_WAVE").is_none_or(|v| v != "0")
}

/// Whether concurrent cache misses on the same key share one in-flight conversion
/// (default ON in v0.2.8 unless `VICTORY_FLIGHT_DEDUP=0`,
/// `VICTORY_FPS_WAVE_HOST=0`, or `VICTORY_FPS_WAVE=0`).
fn flight_dedup_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| match std::env::var_os("VICTORY_FLIGHT_DEDUP") {
        Some(v) => v != "0",
        None => fps_wave_host_default_on(),
    })
}

// Only in-flight keys occupy the registry. A hit never takes this lock.
type Gate = Mutex<()>;
type Gates = HashMap<PathBuf, Weak<Gate>>;

fn gates() -> &'static Mutex<Gates> {
    static GATES: OnceLock<Mutex<Gates>> = OnceLock::new();
    GATES.get_or_init(Mutex::default)
}

/// A lease keeps the per-output gate alive while the caller is working or
/// waiting. The registry lock is never held during conversion or file I/O.
struct Flight {
    path: PathBuf,
    gate: Option<Arc<Gate>>,
}

impl Flight {
    fn acquire(path: &Path) -> Self {
        let mut entries = gates().lock().unwrap_or_else(|e| e.into_inner());
        let gate = entries.get(path).and_then(Weak::upgrade).unwrap_or_else(|| {
            let gate = Arc::new(Mutex::new(()));
            entries.insert(path.to_owned(), Arc::downgrade(&gate));
            gate
        });
        Self {
            path: path.to_owned(),
            gate: Some(gate),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.gate
            .as_ref()
            .expect("live lease")
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }
}

impl Drop for Flight {
    fn drop(&mut self) {
        let mut entries = gates().lock().unwrap_or_else(|e| e.into_inner());
        drop(self.gate.take());
        if entries
            .get(&self.path)
            .is_some_and(|gate| gate.strong_count() == 0)
        {
            entries.remove(&self.path);
        }
    }
}

/// Content-addressed store under the user's cache directory.
#[derive(Debug, Clone)]
pub struct Cache {
    root: PathBuf,
}

impl Cache {
    /// Opens (creating) a cache at `root`. Refuses locations inside the repo.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        victory_core::ensure_outside_repo(&root)?;
        std::fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
        Ok(Cache { root })
    }

    pub fn path_for(&self, key: &CacheKey) -> PathBuf {
        let hex = key.to_hex();
        self.root.join(&hex[..2]).join(&hex[2..])
    }

    /// Returns the cached output for `input`, converting it first if needed.
    pub fn get_or_convert(&self, converter: &dyn Converter, input: &[u8]) -> Result<PathBuf> {
        self.get_or_convert_with_dedup(converter, input, flight_dedup_on())
    }

    fn get_or_convert_with_dedup(
        &self,
        converter: &dyn Converter,
        input: &[u8],
        dedup: bool,
    ) -> Result<PathBuf> {
        let key = CacheKey::new(converter, input);
        let path = self.path_for(&key);
        if path.is_file() {
            tracing::trace!(converter = converter.id(), key = %key.to_hex(), "cache hit");
            return Ok(path);
        }
        if dedup {
            // Hash-identical misses in the same cache share one conversion.
            let gate_path = std::fs::canonicalize(&self.root)?
                .join(path.strip_prefix(&self.root).expect("cache key is under root"));
            let flight = Flight::acquire(&gate_path);
            let _guard = flight.lock();
            if path.is_file() {
                return Ok(path);
            }
            Self::publish(&path, converter, input)?;
            return Ok(path);
        }
        Self::publish(&path, converter, input)?;
        Ok(path)
    }

    fn publish(path: &Path, converter: &dyn Converter, input: &[u8]) -> Result<()> {
        let output = converter
            .convert(input)
            .with_context(|| format!("converter {} v{}", converter.id(), converter.version()))?;
        let dir = path.parent().expect("hashed path has a parent");
        std::fs::create_dir_all(dir)?;
        // Write-then-rename so readers never see partial output.
        let (tmp, mut file) = tempfile_in(dir)?;
        let written = file.write_all(&output);
        drop(file);
        if let Err(error) = written {
            let _ = std::fs::remove_file(&tmp);
            return Err(error.into());
        }
        publish_staging(&tmp, path, |staging, destination| {
            std::fs::rename(staging, destination)
        })?;
        Ok(())
    }
}

fn publish_staging(
    staging: &Path,
    destination: &Path,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    if let Err(error) = rename(staging, destination) {
        let _ = std::fs::remove_file(staging);
        if destination.is_file() {
            return Ok(());
        }
        return Err(error);
    }
    Ok(())
}

fn tempfile_in(dir: &Path) -> io::Result<(PathBuf, File)> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    create_tempfile_in(dir, &COUNTER)
}

fn create_tempfile_in(dir: &Path, counter: &AtomicU64) -> io::Result<(PathBuf, File)> {
    // An interrupted writer can leave a file behind, and process IDs are
    // reused. Keep it intact and try a new name rather than failing a miss.
    for _ in 0..128 {
        let n = counter.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".tmp-{}-{n}", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not create a unique cache staging file after 128 attempts",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Upper {
        version: u32,
        runs: AtomicUsize,
    }

    impl Converter for Upper {
        fn id(&self) -> &'static str {
            "test.upper"
        }
        fn version(&self) -> u32 {
            self.version
        }
        fn convert(&self, input: &[u8]) -> Result<Vec<u8>> {
            self.runs.fetch_add(1, Ordering::Relaxed);
            Ok(input.to_ascii_uppercase())
        }
    }

    #[test]
    fn converts_once_then_hits() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = Cache::open(tmp.path().join("cache")).unwrap();
        let conv = Upper {
            version: 1,
            runs: AtomicUsize::new(0),
        };
        let a = cache.get_or_convert(&conv, b"abc").unwrap();
        let b = cache.get_or_convert(&conv, b"abc").unwrap();
        assert_eq!(a, b);
        assert_eq!(std::fs::read(&a).unwrap(), b"ABC");
        assert_eq!(conv.runs.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn failed_publication_removes_the_staging_file() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = Cache::open(tmp.path().join("cache")).unwrap();
        let conv = Upper {
            version: 1,
            runs: AtomicUsize::new(0),
        };
        let path = cache.path_for(&CacheKey::new(&conv, b"abc"));
        std::fs::create_dir_all(&path).unwrap();

        assert!(cache.get_or_convert(&conv, b"abc").is_err());
        assert!(path.is_dir());
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap()).unwrap().count(),
            1
        );
    }

    #[test]
    fn staging_retries_collisions_without_changing_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        let counter = AtomicU64::new(0);
        for n in 0..2 {
            std::fs::write(
                dir.path().join(format!(".tmp-{}-{n}", std::process::id())),
                b"stale",
            )
            .unwrap();
        }

        let (path, mut file) = create_tempfile_in(dir.path(), &counter).unwrap();
        file.write_all(b"fresh").unwrap();
        drop(file);
        assert_eq!(
            path.file_name().unwrap(),
            format!(".tmp-{}-2", std::process::id()).as_str()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"fresh");
        for n in 0..2 {
            assert_eq!(
                std::fs::read(dir.path().join(format!(".tmp-{}-{n}", std::process::id()))).unwrap(),
                b"stale"
            );
        }
        assert_eq!(counter.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn staging_collision_retries_are_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let counter = AtomicU64::new(0);
        for n in 0..128 {
            std::fs::write(
                dir.path().join(format!(".tmp-{}-{n}", std::process::id())),
                b"stale",
            )
            .unwrap();
        }

        let error = create_tempfile_in(dir.path(), &counter).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(counter.load(Ordering::Relaxed), 128);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 128);
    }

    #[test]
    fn staging_does_not_retry_other_io_errors() {
        let dir = tempfile::tempdir().unwrap();
        let counter = AtomicU64::new(0);
        let missing = dir.path().join("missing");

        let error = create_tempfile_in(&missing, &counter).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert_eq!(counter.load(Ordering::Relaxed), 1);
        assert!(!missing.exists());
    }

    #[test]
    fn version_bump_invalidates() {
        let v1 = Upper {
            version: 1,
            runs: AtomicUsize::new(0),
        };
        let v2 = Upper {
            version: 2,
            runs: AtomicUsize::new(0),
        };
        assert_ne!(CacheKey::new(&v1, b"x"), CacheKey::new(&v2, b"x"));
    }

    #[test]
    fn refuses_cache_inside_repo() {
        let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("cache");
        assert!(Cache::open(inside).is_err());
    }

    #[test]
    fn flight_dedup_shares_one_conversion_across_threads() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Arc::new(Cache::open(dir.path().join("c")).unwrap());
        let conv = Arc::new(Upper {
            version: 1,
            runs: AtomicUsize::new(0),
        });
        let barrier = Arc::new(std::sync::Barrier::new(4));
        let mut handles = Vec::new();
        for _ in 0..4 {
            let (cache, conv, barrier) = (cache.clone(), conv.clone(), barrier.clone());
            handles.push(std::thread::spawn(move || {
                barrier.wait();
                cache
                    .get_or_convert_with_dedup(conv.as_ref(), b"hello", true)
                    .unwrap()
            }));
        }
        let paths: Vec<PathBuf> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert!(paths.iter().all(|p| p == &paths[0]));
        assert_eq!(conv.runs.load(Ordering::Relaxed), 1);
    }
}
