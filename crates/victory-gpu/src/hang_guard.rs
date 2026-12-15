//! Hang guard: a draw that hangs the card is left out from the next run on.
//!
//! A hung card is found late: Windows resets it after a few seconds, the
//! title's own watchdog ends the process after 30 s without a finished
//! frame, and the submitting thread may not notice it at all. Whoever finds
//! it first ([`device_removed`]: a device removal, or the title's crash)
//! asks the card's auto breadcrumbs (on by default here, no other
//! device-removed data) which of our lists it stopped in, and takes the
//! shaders of the pipelines those lists bind that the title bound for the
//! first time in the last seconds before the hang: a hang right after
//! something new is drawn is that new thing, and in a hung list of a
//! hundred pipelines only a few are new.
//!
//! Those are written to `hang_guard.txt` (beside `skip.txt`), one line a
//! hang: `hang <unix seconds> <stage>:<hash> ...`. At start the file is read
//! ([`banned`]): a vertex, mesh or compute shader named once is left out
//! like a `skip.txt` one, a pixel shader (shared by many pipelines) only
//! when two hangs name it. Deleting the file (the launcher's "clear crash
//! blocklist") brings them all back.
//!
//! `VICTORY_HANG_GUARD=0` turns all of it off (no breadcrumbs either);
//! `VICTORY_HANG_GUARD_FILE=<path>` puts the file elsewhere.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::{ID3D12Device, ID3D12DeviceRemovedExtendedData};
use windows::core::Interface;

/// How long before the last first bind a first bind still counts as new.
const NEW_FOR: Duration = Duration::from_secs(5);
/// First binds kept (a few seconds of a busy area are a few hundred).
const KEPT: usize = 4096;

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_HANG_GUARD").is_none_or(|v| v != "0"))
}

fn file() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("VICTORY_HANG_GUARD_FILE").filter(|v| !v.is_empty()) {
        return Some(path.into());
    }
    if let Some(skip) = std::env::var_os("VICTORY_SKIP_FILE").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(skip).with_file_name("hang_guard.txt"));
    }
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("victory-rx580").join("hang_guard.txt"))
}

/// The title's first binds, newest last: when, the stage, the shader hash.
static RECENT: Mutex<VecDeque<(Instant, &'static str, String)>> = Mutex::new(VecDeque::new());

/// A title pipeline's shader is bound for the first time.
pub(crate) fn first_bound(stage: &'static str, hash: &impl std::fmt::Display) {
    if !on() {
        return;
    }
    let mut recent = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    if recent.len() >= KEPT {
        recent.pop_front();
    }
    recent.push_back((Instant::now(), stage, hash.to_string()));
}

type Bound = Weak<Mutex<BTreeSet<String>>>;

/// Our lists by their address, with the names of the pipelines they bind.
static LISTS: Mutex<Option<HashMap<usize, Bound>>> = Mutex::new(None);

/// A host list is made (its address stays while it lives).
pub(crate) fn list_made(list: usize, pipelines: &Arc<Mutex<BTreeSet<String>>>) {
    if !on() {
        return;
    }
    static MADE: AtomicU32 = AtomicU32::new(0);
    let mut lists = LISTS.lock().unwrap_or_else(|e| e.into_inner());
    let lists = lists.get_or_insert_with(HashMap::new);
    if MADE.fetch_add(1, Ordering::Relaxed) % 256 == 255 {
        lists.retain(|_, l| l.strong_count() > 0);
    }
    lists.insert(list, Arc::downgrade(pipelines));
}

/// The 16-digit hex words of `text`.
fn hashes(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| w.len() == 16 && w.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
}

/// The host device is gone, or the title crashed (perhaps its watchdog,
/// after a hang): once, if the device was removed, names what the card
/// stopped in and keeps it in the file. Only `try_lock`s: the caller may
/// be a crashing thread while another holds a lock for ever.
pub(crate) fn device_removed(device: &ID3D12Device) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if !on() {
        return;
    }
    // SAFETY: a plain query.
    if unsafe { device.GetDeviceRemovedReason() }.is_ok() || DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    let Ok(dred) = device.cast::<ID3D12DeviceRemovedExtendedData>() else {
        tracing::warn!("hang guard: no device-removed data on this system");
        return;
    };
    // The lists the card was inside of: some of their commands done, not all.
    let mut stuck = Vec::new();
    // SAFETY: the runtime's output, valid while the device lives; nodes are
    // walked as linked.
    unsafe {
        let crumbs = match dred.GetAutoBreadcrumbsOutput() {
            Ok(crumbs) => crumbs,
            Err(e) => {
                tracing::warn!(error = %e, "hang guard: no breadcrumbs");
                return;
            }
        };
        let mut node = crumbs.pHeadAutoBreadcrumbNode;
        while let Some(n) = node.as_ref() {
            let done = n.pLastBreadcrumbValue.as_ref().copied().unwrap_or(0);
            if done > 0 && done < n.BreadcrumbCount {
                if let Some(list) = n.pCommandList.as_ref() {
                    stuck.push(list.as_raw() as usize);
                }
            }
            node = n.pNext;
        }
    }
    let mut in_stuck = BTreeSet::new();
    let mut unknown = 0;
    if let Ok(lists) = LISTS.try_lock() {
        for list in &stuck {
            match lists.as_ref().and_then(|l| l.get(list)).and_then(Weak::upgrade) {
                Some(bound) => match bound.try_lock() {
                    Ok(names) => in_stuck.extend(names.iter().flat_map(|n| hashes(n).collect::<Vec<_>>())),
                    Err(_) => unknown += 1,
                },
                None => unknown += 1,
            }
        }
    }
    let mut suspects: Vec<(&'static str, String)> = Vec::new();
    if let Ok(recent) = RECENT.try_lock()
        && let Some(&(last, ..)) = recent.back()
    {
        for (at, stage, hash) in recent.iter().rev() {
            if last.duration_since(*at) > NEW_FOR {
                break;
            }
            if in_stuck.contains(hash) && !suspects.iter().any(|(_, h)| h == hash) {
                suspects.push((stage, hash.clone()));
            }
        }
    }
    tracing::error!(
        stuck_lists = stuck.len(),
        unknown_lists = unknown,
        their_shaders = in_stuck.len(),
        suspects = ?suspects,
        "hang guard: the card stopped in these lists; the shaders of theirs first bound in the last {} s",
        NEW_FOR.as_secs()
    );
    if suspects.is_empty() {
        return;
    }
    let Some(path) = file() else { return };
    let when = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let words: Vec<String> = suspects.iter().map(|(s, h)| format!("{s}:{h}")).collect();
    let line = format!("hang {when} {}\n", words.join(" "));
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| std::io::Write::write_all(&mut f, line.as_bytes()));
    tracing::error!(file = %path.display(), ok = written.is_ok(), "hang guard: written; they are left out from the next start");
}

/// The shaders earlier hangs named, to be left out (the `skip.txt` form:
/// hash -> 0, every frame).
pub(crate) fn banned() -> HashMap<String, u32> {
    let mut out = HashMap::new();
    if !on() {
        return out;
    }
    // Known before any hang of the player's own (`VICTORY_HANG_GUARD_KNOWN=0`:
    // not): mesh ea3c4866d511f59b (MS_VS_TransformD, emulated mesh) hangs the
    // card on the highway and the big bridge (12-04 run 183737 by the card's
    // breadcrumbs, again 12-08 victory_simo_101512 at the bridge once the file
    // had been moved aside; also nilly's run 25). Left out: the highway passed
    // (run 184433) and the user saw nothing missing. Every player hit it once
    // before the file named it.
    if std::env::var_os("VICTORY_HANG_GUARD_KNOWN").is_none_or(|v| v != "0") {
        out.insert(String::from("ea3c4866d511f59b"), 0);
    }
    let Some(path) = file() else { return out };
    let Ok(text) = std::fs::read_to_string(&path) else { return out };
    let mut named: HashMap<String, (String, u32)> = HashMap::new();
    for line in text.lines().map(str::trim) {
        let Some(rest) = line.strip_prefix("hang ") else { continue };
        for word in rest.split_whitespace().skip(1) {
            let Some((stage, hash)) = word.split_once(':') else { continue };
            let e = named.entry(hash.to_ascii_lowercase()).or_insert_with(|| (stage.to_owned(), 0));
            e.1 += 1;
        }
    }
    for (hash, (stage, times)) in named {
        let needed = if stage == "pixel" { 2 } else { 1 };
        if times >= needed && hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            tracing::warn!(%hash, stage, hangs = times, file = %path.display(), "hang guard: left out, an earlier hang named it (delete the file to bring it back)");
            out.insert(hash, 0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pixel_shader_needs_two_hangs() {
        let dir = std::env::temp_dir().join(format!("hang_guard_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hang_guard.txt");
        std::fs::write(
            &path,
            "hang 1 mesh:ea3c4866d511f59b pixel:9dcda1bc6480b5bc\nhang 2 pixel:9dcda1bc6480b5bc compute:1c268875ec1ae9b3\nhang 3 pixel:0000000000000001\n",
        )
        .unwrap();
        // SAFETY: tests of this module only.
        unsafe { std::env::set_var("VICTORY_HANG_GUARD_FILE", &path) };
        let out = banned();
        assert!(out.contains_key("ea3c4866d511f59b"));
        assert!(out.contains_key("9dcda1bc6480b5bc"));
        assert!(out.contains_key("1c268875ec1ae9b3"));
        assert!(!out.contains_key("0000000000000001"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
