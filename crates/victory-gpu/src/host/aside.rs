//! Work for a list that a thread of ours does while the title records on:
//! the pass over the heap's buffer views (`crate::draw`), which took 12 to 17
//! ms of one recording thread at the frame's first list that needs it, with
//! the submission of that list, and of those behind it, waiting.
//! `VICTORY_HEAP_PASS_ASIDE=0`: done where it is needed, as before.
//!
//! What it finds are refreshes of host copies, which are steps of the list
//! for its submission, and what it makes are descriptors, which the card
//! reads when the list runs: both are there when the list is closed
//! (`HostList::close` waits), and the refreshes stand at the place in the
//! list's steps where the pass was begun.

use super::*;

/// A host copy, and the title memory of it (from, to).
pub(crate) type Refresh = (std::sync::Arc<crate::shadow::Shadow>, u64, u64);

/// What is being found, until it is (and when it was begun).
pub(crate) struct Coming(Mutex<Option<Vec<Refresh>>>, std::sync::Condvar, std::time::Instant);

/// 12-07 (`VICTORY_PREP_PARTS=1` line): microseconds since the last line of
/// the aside work itself (queued -> started, started -> done), the head start
/// lists gave it (begun -> the close's wait), and how many were waited for.
pub(crate) static TIMES: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

pub(crate) fn line(frames: f64) {
    if frames <= 0.0 {
        return;
    }
    let [queued, work, head, n] = TIMES.each_ref().map(|a| a.swap(0, Ordering::Relaxed) as f64);
    if n == 0.0 {
        return;
    }
    tracing::info!(
        "aside heap pass per frame (VICTORY_PREP_PARTS=1): {:.1} waits; queued before start {:.1} ms, work {:.1} ms, head start the list gave it {:.1} ms (per wait: queued {:.2}, work {:.2}, head {:.2})",
        n / frames,
        queued / 1e3 / frames,
        work / 1e3 / frames,
        head / 1e3 / frames,
        queued / 1e3 / n,
        work / 1e3 / n,
        head / 1e3 / n
    );
}

/// Since the last frame line: microseconds lists waited at their close.
pub(crate) static WAITED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The same, where lists were submitted (`@coming_at_submit=1`).
pub(crate) static WAITED_SUBMIT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

impl Coming {
    /// What was found (`at_submit`: waited for where the list is submitted,
    /// not at its close).
    pub(crate) fn wait(&self, at_submit: bool) -> Vec<Refresh> {
        let began = std::time::Instant::now();
        TIMES[2].fetch_add(began.duration_since(self.2).as_micros() as u64, Ordering::Relaxed);
        TIMES[3].fetch_add(1, Ordering::Relaxed);
        let _waiting = crate::timeline::span("a list's close waits for the heap's views");
        let mut found = self.0.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(found) = found.take() {
                let waited = if at_submit { &WAITED_SUBMIT } else { &WAITED };
                waited.fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
                return found;
            }
            found = self.1.wait(found).unwrap_or_else(|e| e.into_inner());
        }
    }

    fn found(&self, what: Vec<Refresh>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(what);
        self.1.notify_all();
    }
}

/// How many background `victory-aside` worker threads to spawn
/// (`VICTORY_ASIDE_THREADS`, 0..=4, default 1; `0` runs inline without a
/// background thread).
fn thread_count() -> usize {
    static N: OnceLock<usize> = OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("VICTORY_ASIDE_THREADS")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .unwrap_or(1)
            .min(4)
    })
}

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("VICTORY_HEAP_PASS_ASIDE").is_none_or(|v| v != "0") && thread_count() > 0
    })
}

type Job = Box<dyn FnOnce() + Send>;

/// `work` begins on the background `victory-aside` thread(s), or inline if
/// `VICTORY_ASIDE_THREADS=0` / no thread could be started.
pub(crate) fn begin(work: impl FnOnce() -> Vec<Refresh> + Send + 'static) -> std::sync::Arc<Coming> {
    static THREAD: OnceLock<Option<Mutex<std::sync::mpsc::Sender<Job>>>> = OnceLock::new();
    let queued = std::time::Instant::now();
    let coming = std::sync::Arc::new(Coming(Mutex::new(None), std::sync::Condvar::new(), queued));
    let told = coming.clone();
    let job: Job = Box::new(move || {
        // (However it ends, the list that waits goes on.)
        let _aside = crate::timeline::span("beside: the heap's views");
        let started = std::time::Instant::now();
        TIMES[0].fetch_add(started.duration_since(queued).as_micros() as u64, Ordering::Relaxed);
        let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_default();
        TIMES[1].fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
        told.found(found);
    });
    let thread = THREAD.get_or_init(|| {
        let count = thread_count();
        if count == 0 {
            return None;
        }
        let (send, jobs) = std::sync::mpsc::channel::<Job>();
        let jobs = std::sync::Arc::new(Mutex::new(jobs));
        let mut started = 0usize;
        for i in 0..count {
            let jobs = jobs.clone();
            let name = if i == 0 {
                "victory-aside".to_owned()
            } else {
                format!("victory-aside-{i}")
            };
            if std::thread::Builder::new()
                .name(name)
                .spawn(move || {
                    crate::cores::keep_on_fast_cores("victory-aside");
                    let mut priority = crate::cores::Priority::new();
                    loop {
                        let next = jobs.lock().unwrap_or_else(|e| e.into_inner()).recv();
                        let Ok(job) = next else { break };
                        priority.keep();
                        job();
                    }
                })
                .is_ok()
            {
                started += 1;
            }
        }
        (started > 0).then(|| Mutex::new(send))
    });
    match thread {
        Some(send) => {
            if let Err(job) = send.lock().unwrap_or_else(|e| e.into_inner()).send(job) {
                (job.0)();
            }
        }
        None => job(),
    }
    coming
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_found_is_waited_for_and_a_panic_lets_the_list_go_on() {
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let coming = begin(move || {
            let _ = wait.recv();
            Vec::new()
        });
        assert!(coming.0.lock().unwrap().is_none());
        go.send(()).unwrap();
        assert!(coming.wait(false).is_empty());
        assert!(begin(|| panic!("a panic of the work")).wait(true).is_empty());
        assert!(begin(Vec::new).wait(false).is_empty());
    }
}
