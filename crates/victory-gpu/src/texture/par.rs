//! Parallel per-slot preparation for the bindless texture pass (`VICTORY_TEXPAR`).
//!
//! Ported from larpxiaohu/victory-xiaohu v2.2 (b4a59d300), GPL-3.0.
//!
//! `State::heap_textures` normally checks, hashes, inspects memory mappings, and
//! stages textures one slot after another on a single thread. When `VICTORY_TEXPAR`
//! is enabled (off by default), independent per-slot work runs in bounded waves
//! (`CHUNK = 64`) across `land::each_texpar` worker threads while every queue
//! mutation, VRAM admission check, descriptor publish, and command-list recording
//! stays single-threaded and strictly ordered.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use crate::descriptor::View;
use crate::object::This;

/// Slots prepared per parallel wave.
pub(crate) const CHUNK: usize = 64;

/// Minimum due slots in a pass before fanning out across workers.
pub(crate) const MIN_SLOTS: usize = 8;

/// Maximum upload stagings batched in parallel per sub-batch within a wave.
pub(crate) const UPLOAD_BATCH: usize = 16;

/// Parses `VICTORY_TEXPAR` given the host's hardware thread count.
/// - Unset, empty, `"0"`, or invalid -> `0` (OFF: exact serial path).
/// - `"1"` -> auto `(available / 4).clamp(2, 4)` (`2` on 6-thread CPUs; `4` on 16T).
/// - `"2"..="8"` -> explicit thread count (clamped to `2..=8`).
pub(crate) fn parse_threads(raw: Option<&str>, available: usize) -> usize {
    let Some(val) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return 0;
    };
    let Ok(n) = val.parse::<usize>() else {
        return 0;
    };
    match n {
        0 => 0,
        1 => {
            if available < 2 {
                0
            } else {
                (available / 4).clamp(2, 4)
            }
        }
        other => {
            if available < 2 {
                0
            } else {
                other.clamp(2, 8)
            }
        }
    }
}

/// Configured thread count (caller + helpers); `0` means `VICTORY_TEXPAR` is off.
pub(crate) fn threads() -> usize {
    static THREADS: OnceLock<usize> = OnceLock::new();
    *THREADS.get_or_init(|| {
        let avail = std::thread::available_parallelism().map_or(1, usize::from);
        let raw = std::env::var("VICTORY_TEXPAR").ok();
        let n = parse_threads(raw.as_deref(), avail);
        if n >= 2 {
            tracing::info!(threads = n, "parallel texture-pass preparation enabled (VICTORY_TEXPAR)");
        }
        n
    })
}

/// Whether parallel texture-pass preparation is enabled (`VICTORY_TEXPAR`).
pub(crate) fn on() -> bool {
    threads() >= 2
}

/// Whether a pass with `due_len` slots should use the parallel wave path.
pub(crate) fn enabled_for(due_len: usize) -> bool {
    on() && due_len >= MIN_SLOTS
}

/// Precomputed read-only metadata for a placed texture slot.
pub(crate) struct PrePlaced {
    pub(crate) mapped: u64,
    pub(crate) partly: Option<u64>,
    pub(crate) not_committed: bool,
    pub(crate) address: u64,
}

/// Read-only Phase 1 preparation output for one slot.
pub(crate) struct PreReady {
    pub(crate) recheck_changed: Option<(u64, u64, u8, u64)>,
    pub(crate) view: Option<View>,
    pub(crate) placed: Option<PrePlaced>,
    /// `(copy_serial, is_unchanged)` when `unchanged_precheck` ran safely.
    pub(crate) pre_same: Option<(u64, bool)>,
    /// Precomputed `(at, len, fingerprint)` verified against `title_span` / `staged_memory`.
    pub(crate) pre_print: Option<(u64, u64, u64)>,
}

/// Phase 1 outcome for a single slot in a wave.
pub(crate) enum PreOutcome {
    /// Recheck fingerprint matched: slot is unchanged.
    Unchanged {
        at: u64,
        len: u64,
        print: u64,
        looks: u8,
        uploaded: u64,
    },
    /// Placed texture has zero mapped bytes.
    Away {
        recheck_changed: Option<(u64, u64, u8, u64)>,
    },
    /// Placed texture is partially mapped with no new pages since last check.
    PartlySkip {
        recheck_changed: Option<(u64, u64, u8, u64)>,
    },
    /// `View::Shader` whose object is a render target / depth / UAV (not title-filled).
    NonTitleShader {
        recheck_changed: Option<(u64, u64, u8, u64)>,
    },
    /// Ready for ordered Phase 2/3 admission, staging, and publish.
    Ready(Box<PreReady>),
}

/// Per-slot result of parallel Phase 1.
pub(crate) struct PreSlot {
    pub(crate) outcome: PreOutcome,
}

impl PreSlot {
    /// Heuristic: could this slot require an upload in Phase 2/3?
    pub(crate) fn likely_upload(&self) -> bool {
        let PreOutcome::Ready(ready) = &self.outcome else {
            return false;
        };
        if matches!(ready.pre_same, Some((_, true))) {
            return false;
        }
        ready.view.is_some()
    }
}

/// Wrapper allowing disjoint per-index writes from `land::each_texpar` workers.
struct SyncSlots<T>(Box<[UnsafeCell<Option<T>>]>);

// SAFETY: Each index `i` is claimed at most once via `AtomicUsize::fetch_add`,
// so no two threads ever access the same `UnsafeCell` slot concurrently.
unsafe impl<T: Send> Sync for SyncSlots<T> {}

impl<T: Send> SyncSlots<T> {
    fn new(len: usize) -> Self {
        let mut vec = Vec::with_capacity(len);
        vec.resize_with(len, || UnsafeCell::new(None));
        Self(vec.into_boxed_slice())
    }

    /// # Safety
    /// Caller must hold exclusive ownership of index `i`.
    unsafe fn write(&self, i: usize, value: T) {
        // SAFETY: exclusive ownership guaranteed by caller.
        unsafe { *self.0[i].get() = Some(value) };
    }

    fn into_vec(self) -> Vec<T> {
        self.0
            .into_vec()
            .into_iter()
            .map(|cell| cell.into_inner().expect("every wave slot initialized"))
            .collect()
    }
}

/// Runs read-only Phase 1 preparation across `threads` workers for a wave of
/// `due.len()` slots (typically `<= CHUNK`).
pub(crate) fn prepare_wave(
    due: &[(u32, u64)],
    handles: &[Option<u64>],
    host: &crate::descriptor::host::HostHeap,
    recheck_on: bool,
    threads: usize,
) -> Vec<PreSlot> {
    let count = due.len();
    debug_assert_eq!(count, handles.len());
    if count == 0 {
        return Vec::new();
    }
    let slots = SyncSlots::<PreSlot>::new(count);
    let next = AtomicUsize::new(0);
    let workers = threads.min(count).max(1);
    crate::land::each_texpar(threads, workers, &|_| loop {
        let i = next.fetch_add(1, Ordering::Relaxed);
        if i >= count {
            break;
        }
        let (index, _) = due[i];
        let pre = prepare_one(index, handles[i], host, recheck_on);
        // SAFETY: `i` was uniquely claimed by `next.fetch_add(1)`.
        unsafe { slots.write(i, pre) };
    });
    slots.into_vec()
}

fn prepare_one(
    index: u32,
    handle: Option<u64>,
    host: &crate::descriptor::host::HostHeap,
    recheck_on: bool,
) -> PreSlot {
    let mut recheck_changed = None;
    if let Some((at, len, print, looks, uploaded)) = host.texture_slot_checked(index) {
        if crate::texture::fingerprint(at, len) == print {
            return PreSlot {
                outcome: PreOutcome::Unchanged { at, len, print, looks, uploaded },
            };
        }
        recheck_changed = Some((at, len, looks, uploaded));
    }

    let view = handle.and_then(crate::descriptor::view);
    let mut placed_info = None;
    let mut pre_same = None;
    let mut pre_print = None;

    if let Some(View::Placed(false, resource, desc)) = &view {
        let address = u64::from(desc[10]) | u64::from(desc[11]) << 32;
        let first = crate::resource::first_mip(desc);
        let len = crate::resource::placed_bytes_from(resource, first).unwrap_or(1);
        let mapped = crate::texture::mapped_bytes(address as *const u8, len as usize);
        if mapped == 0 {
            return PreSlot {
                outcome: PreOutcome::Away { recheck_changed },
            };
        }
        let partly = if mapped < len {
            if mapped <= host.texture_slot_mapped(index) {
                return PreSlot {
                    outcome: PreOutcome::PartlySkip { recheck_changed },
                };
            }
            Some(mapped)
        } else {
            None
        };
        let not_committed = partly.is_some() && !crate::texture::committed(address as *const u8, 1);
        placed_info = Some(PrePlaced {
            mapped,
            partly,
            not_committed,
            address,
        });

        // Precompute `unchanged` + `fingerprint` if this placed texture already
        // exists and is not writable-flagged (bit 2 of word 12).
        const BUFFER: u32 = 1;
        if resource[0] != BUFFER
            && resource[12] & 4 == 0
            && let Some(res) = crate::resource::existing_texture_at(address, resource)
        {
            if !crate::texture::is_staged(res) {
                pre_same = crate::texture::unchanged_precheck(res, first);
                if partly.is_none() && recheck_on {
                    pre_print = crate::texture::title_span(res, first)
                        .map(|(at, l)| (at, l, crate::texture::fingerprint(at, l)));
                }
            }
        } else if partly.is_none() && recheck_on && resource[0] != BUFFER {
            pre_print = Some((address, len, crate::texture::fingerprint(address, len)));
        }
    } else if let Some(View::Shader(object, _)) = &view {
        let obj = *object as This;
        if crate::resource::buffer_bytes(obj).is_none() && !crate::resource::title_fills(obj) {
            return PreSlot {
                outcome: PreOutcome::NonTitleShader { recheck_changed },
            };
        }
        if crate::resource::buffer_bytes(obj).is_none() && !crate::texture::is_staged(obj) {
            pre_same = crate::texture::unchanged_precheck(obj, 0);
            if recheck_on {
                pre_print = crate::texture::title_span(obj, 0)
                    .map(|(at, l)| (at, l, crate::texture::fingerprint(at, l)));
            }
        }
    }

    PreSlot {
        outcome: PreOutcome::Ready(Box::new(PreReady {
            recheck_changed,
            view,
            placed: placed_info,
            pre_same,
            pre_print,
        })),
    }
}

/// Input to Phase 2 parallel staging construction for one upload slot.
pub(crate) struct StageJob {
    pub(crate) resource: usize,
    pub(crate) copy: Arc<crate::resource::HostTexture>,
    pub(crate) first: u32,
    pub(crate) picking: Option<u64>,
    pub(crate) baking: bool,
}

/// Output of Phase 2 parallel staging construction.
pub(crate) struct StageOut {
    pub(crate) staging: Option<Arc<super::Staging>>,
    pub(crate) deferred: bool,
}

/// Builds detached `Staging` buffers in parallel across `threads` workers.
pub(crate) fn prepare_staging_batch(jobs: &[StageJob], threads: usize) -> Vec<StageOut> {
    let count = jobs.len();
    if count == 0 {
        return Vec::new();
    }
    if count == 1 || threads < 2 {
        let j = &jobs[0];
        let (staging, deferred) =
            super::build_staging_detached(j.resource as This, &j.copy, j.first, j.picking, j.baking);
        return vec![StageOut { staging, deferred }];
    }
    let out = SyncSlots::<StageOut>::new(count);
    let next = AtomicUsize::new(0);
    let workers = threads.min(count).max(1);
    crate::land::each_texpar(threads, workers, &|_| loop {
        let i = next.fetch_add(1, Ordering::Relaxed);
        if i >= count {
            break;
        }
        let j = &jobs[i];
        let (staging, deferred) =
            super::build_staging_detached(j.resource as This, &j.copy, j.first, j.picking, j.baking);
        // SAFETY: `i` was uniquely claimed by `next.fetch_add(1)`.
        unsafe { out.write(i, StageOut { staging, deferred }) };
    });
    out.into_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_threads_respects_unset_zero_auto_and_explicit() {
        assert_eq!(parse_threads(None, 16), 0);
        assert_eq!(parse_threads(Some(""), 16), 0);
        assert_eq!(parse_threads(Some("0"), 16), 0);
        assert_eq!(parse_threads(Some("abc"), 16), 0);
        assert_eq!(parse_threads(Some("1"), 1), 0);
        assert_eq!(parse_threads(Some("1"), 6), 2);
        assert_eq!(parse_threads(Some("1"), 16), 4);
        assert_eq!(parse_threads(Some("3"), 6), 3);
        assert_eq!(parse_threads(Some("32"), 16), 8);
    }

    #[test]
    fn sync_slots_collects_every_worker_slot_in_order() {
        let count = 64;
        let slots = SyncSlots::<usize>::new(count);
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= count {
                        break;
                    }
                    // SAFETY: `i` uniquely claimed.
                    unsafe { slots.write(i, i * 13 + 7) };
                });
            }
        });
        let collected = slots.into_vec();
        assert_eq!(collected.len(), count);
        for (i, &val) in collected.iter().enumerate() {
            assert_eq!(val, i * 13 + 7);
        }
    }
}
