//! `vodka.env`: the `LARP_*` switches from a file beside the executable, for a
//! launcher that starts the program without the user's environment variables.
//!
//! One `NAME=value` per line. Blank lines and lines starting with `#` or `;`
//! are skipped, a leading `set ` is accepted (as in a batch file), and a value
//! may sit in matching `"` or `'` quotes. Only names starting with `LARP_` are
//! taken. A variable the process already has wins over the file, so a launcher
//! that does pass one can still override it.

use std::path::{Path, PathBuf};

/// The file's name, looked for in the directory of the executable.
pub const FILE_NAME: &str = "vodka.env";

/// What reading the file did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub path: PathBuf,
    /// `NAME=value` set from the file.
    pub applied: Vec<String>,
    /// Names the environment already had (the file's line is ignored).
    pub kept: Vec<String>,
    /// Lines that were not taken, with their number and why.
    pub rejected: Vec<String>,
}

impl Report {
    /// Says what was read, in the log.
    pub fn log(&self) {
        tracing::info!(
            file = %self.path.display(),
            applied = ?self.applied,
            "vodka.env: settings read"
        );
        if !self.kept.is_empty() {
            tracing::info!(names = ?self.kept, "vodka.env: names the environment already sets, kept as they are");
        }
        for line in &self.rejected {
            tracing::warn!(line = %line, "vodka.env: line not taken");
        }
    }
}

/// The accepted `(name, value)` pairs of `text`, in order, and the lines that
/// were not taken.
pub fn parse(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut pairs = Vec::new();
    let mut rejected = Vec::new();
    for (index, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let number = index + 1;
        let mut line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.len() > 4 && line[..4].eq_ignore_ascii_case("set ") {
            line = line[4..].trim_start();
        }
        let Some((name, value)) = line.split_once('=') else {
            rejected.push(format!("{number}: no `=`"));
            continue;
        };
        let name = name.trim();
        if !name.starts_with("LARP_")
            || name.len() == "LARP_".len()
            || !name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        {
            rejected.push(format!(
                "{number}: only names of capitals, digits and `_` that start with LARP_ are taken"
            ));
            continue;
        }
        let mut value = value.trim();
        for quote in ['"', '\''] {
            if value.len() >= 2 && value.starts_with(quote) && value.ends_with(quote) {
                value = &value[1..value.len() - 1];
                break;
            }
        }
        if value.contains('\0') {
            rejected.push(format!("{number}: the value has a NUL"));
            continue;
        }
        pairs.push((name.to_owned(), value.to_owned()));
    }
    (pairs, rejected)
}

/// Gives each pair to `set` unless `exists` says the environment has it; the
/// first of a name that repeats wins. Returns what was set and what was kept.
fn apply_with(
    pairs: &[(String, String)],
    exists: impl Fn(&str) -> bool,
    mut set: impl FnMut(&str, &str),
) -> (Vec<String>, Vec<String>) {
    let mut applied: Vec<String> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    for (name, value) in pairs {
        let seen =
            |list: &[String], what: &str| list.iter().any(|s| s.split('=').next() == Some(what));
        if seen(&applied, name) || kept.iter().any(|k| k == name) {
            continue;
        }
        if exists(name) {
            kept.push(name.clone());
        } else {
            set(name, value);
            applied.push(format!("{name}={value}"));
        }
    }
    (applied, kept)
}

/// Reads `path` and puts its settings into the process's environment.
/// `None` if there is no such file; an unreadable one is reported as rejected.
///
/// # Safety
/// Changes the process's environment: call it before any other thread of the
/// program exists (the first thing `main` does).
pub unsafe fn load(path: &Path) -> Option<Report> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => {
            return Some(Report {
                path: path.to_owned(),
                rejected: vec![format!("the file cannot be read: {e}")],
                ..Report::default()
            });
        }
    };
    let (pairs, rejected) = parse(&String::from_utf8_lossy(&bytes));
    let (applied, kept) = apply_with(
        &pairs,
        |name| std::env::var_os(name).is_some(),
        // SAFETY: the caller's promise: no other thread reads or writes the environment.
        |name, value| unsafe { std::env::set_var(name, value) },
    );
    Some(Report {
        path: path.to_owned(),
        applied,
        kept,
        rejected,
    })
}

/// [`load`] for [`FILE_NAME`] in the directory of the running executable, or for
/// `vodka.env.txt` there when there is no `vodka.env`: Notepad saves a new file with `.txt`
/// added, and Explorer hides the extension.
///
/// # Safety
/// As [`load`].
pub unsafe fn load_beside_exe() -> Option<Report> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    // SAFETY: as the caller promises.
    unsafe { load(&dir.join(FILE_NAME)).or_else(|| load(&dir.join(format!("{FILE_NAME}.txt")))) }
}

/// Says in the log where `vodka.env` was looked for, when there was none.
pub fn log_missing() {
    if let Some(dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_owned)) {
        tracing::info!(file = %dir.join(FILE_NAME).display(), "vodka.env: none beside the program");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(text: &str) -> Vec<(String, String)> {
        parse(text).0
    }

    #[test]
    fn reads_names_and_values() {
        let text = "\u{feff}# a comment\n\nLARP_D3D12_DEBUG=1\r\n  set LARP_ASYNC_COMPUTE = 0  \n; also a comment\nLARP_SKIP_PIPELINES=\"aaaaaaaaaaaaaaaa,bbbbbbbbbbbbbbbb\"\nLARP_EMPTY=\n";
        let (got, rejected) = parse(text);
        assert!(rejected.is_empty(), "{rejected:?}");
        assert_eq!(
            got,
            vec![
                ("LARP_D3D12_DEBUG".to_owned(), "1".to_owned()),
                ("LARP_ASYNC_COMPUTE".to_owned(), "0".to_owned()),
                (
                    "LARP_SKIP_PIPELINES".to_owned(),
                    "aaaaaaaaaaaaaaaa,bbbbbbbbbbbbbbbb".to_owned()
                ),
                ("LARP_EMPTY".to_owned(), String::new()),
            ]
        );
    }

    #[test]
    fn only_larp_names_are_taken() {
        let (got, rejected) =
            parse("PATH=C:\\x\nlarp_lower=1\nLARP_=1\nLARP_A B=1\nnothing\nLARP_OK=1\n");
        assert_eq!(got, vec![("LARP_OK".to_owned(), "1".to_owned())]);
        assert_eq!(rejected.len(), 5, "{rejected:?}");
        assert!(rejected[0].starts_with("1:"));
        assert!(rejected[4].starts_with("5:"));
    }

    #[test]
    fn a_value_keeps_its_equals_signs_and_inner_quotes() {
        assert_eq!(
            pairs("LARP_X=a=b\nLARP_Y='it\"s'\nLARP_Z=\"\"\n"),
            vec![
                ("LARP_X".to_owned(), "a=b".to_owned()),
                ("LARP_Y".to_owned(), "it\"s".to_owned()),
                ("LARP_Z".to_owned(), String::new()),
            ]
        );
    }

    #[test]
    fn the_environment_wins_and_the_first_repeat_wins() {
        let given = pairs("LARP_A=1\nLARP_B=2\nLARP_A=3\nLARP_B=4\nLARP_C=5\n");
        let mut set = Vec::new();
        let (applied, kept) = apply_with(
            &given,
            |name| name == "LARP_B",
            |n, v| set.push((n.to_owned(), v.to_owned())),
        );
        assert_eq!(applied, vec!["LARP_A=1".to_owned(), "LARP_C=5".to_owned()]);
        assert_eq!(kept, vec!["LARP_B".to_owned()]);
        assert_eq!(
            set,
            vec![
                ("LARP_A".to_owned(), "1".to_owned()),
                ("LARP_C".to_owned(), "5".to_owned())
            ]
        );
    }

    #[test]
    fn a_missing_file_is_nothing_and_a_present_one_is_read() {
        let dir = crate::Scratch::new("envfile");
        let path = dir.0.join(FILE_NAME);
        // SAFETY: the test names are its own, set and read by this test alone.
        assert!(unsafe { load(&path) }.is_none());
        std::fs::write(&path, "LARP_ENVFILE_TEST_ONE=yes\nbad line\n").unwrap();
        // SAFETY: as above.
        let report = unsafe { load(&path) }.unwrap();
        assert_eq!(report.applied, vec!["LARP_ENVFILE_TEST_ONE=yes".to_owned()]);
        assert_eq!(report.rejected.len(), 1);
        assert_eq!(std::env::var("LARP_ENVFILE_TEST_ONE").as_deref(), Ok("yes"));
        // SAFETY: as above.
        let again = unsafe { load(&path) }.unwrap();
        assert_eq!(again.kept, vec!["LARP_ENVFILE_TEST_ONE".to_owned()]);
        // SAFETY: as above.
        unsafe { std::env::remove_var("LARP_ENVFILE_TEST_ONE") };
    }
}
