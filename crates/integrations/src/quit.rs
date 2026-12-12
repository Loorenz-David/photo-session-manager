//! QT (CR18, book 11 "Updating to a new version" decision 1): quitting always finishes.
//!
//! The app's quit starts a hard deadline first, then runs its stops side by side and waits for
//! them at most `QUIT_CLEAN_MS`; the process ends no later than `QUIT_HARD_MS` after the quit
//! began, whatever is still running (QT1–QT2). A terminate signal goes through the same quit (QT4).

use crate::{AppHandles, phone::server::PhoneServer};
use std::{
    panic::AssertUnwindSafe,
    sync::{Arc, OnceLock, mpsc},
    thread,
    time::{Duration, Instant},
};

/// QT1: the clean stop's bound, from the moment the quit begins.
pub const QUIT_CLEAN_MS: u64 = 4000;
/// QT1: the process ends no later than this, from the moment the quit begins.
pub const QUIT_HARD_MS: u64 = 6000;

pub struct QuitBounds {
    pub clean: Duration,
    pub hard: Duration,
}

impl Default for QuitBounds {
    fn default() -> Self {
        Self {
            clean: Duration::from_millis(QUIT_CLEAN_MS),
            hard: Duration::from_millis(QUIT_HARD_MS),
        }
    }
}

/// One stop of the quit; every step runs on its own thread (QT2 (2)).
pub struct QuitStep {
    pub name: &'static str,
    pub run: Box<dyn FnOnce() + Send>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuitReport {
    /// Every step returned within the clean bound.
    pub clean: bool,
    pub elapsed_ms: u64,
    /// The steps that had not returned at the clean bound, in step order.
    pub left: Vec<&'static str>,
}

fn ms(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// QT2. In this order: (1) the hard deadline, a detached thread that sleeps `bounds.hard` from
/// the call, then logs `app.quit forced after_ms=<n>` and calls `end_process` (never cancelled);
/// (2) every step at once, each on its own thread; (3) wait until every step returned or
/// `bounds.clean` passed since the call; (4) log `app.quit clean=<bool> ms=<n> left=<names>` and
/// return the report. A step that panics counts as returned.
pub fn run(
    steps: Vec<QuitStep>,
    bounds: QuitBounds,
    end_process: impl FnOnce() + Send + 'static,
) -> QuitReport {
    let start = Instant::now();
    // (1) The hard deadline comes first: nothing below can delay it.
    let hard = bounds.hard;
    let _ = thread::Builder::new()
        .name("psm-quit-deadline".into())
        .spawn(move || {
            thread::sleep(hard.saturating_sub(start.elapsed()));
            tracing::warn!(target: "psm::app", "app.quit forced after_ms={}", ms(start));
            end_process();
        });
    // (2) Every step at once.
    let names: Vec<&'static str> = steps.iter().map(|step| step.name).collect();
    let mut done = vec![false; names.len()];
    let (tx, rx) = mpsc::channel::<usize>();
    for (index, step) in steps.into_iter().enumerate() {
        let tx = tx.clone();
        let name = step.name;
        let run = step.run;
        let spawned = thread::Builder::new()
            .name(format!("psm-quit-{name}"))
            .spawn(move || {
                if std::panic::catch_unwind(AssertUnwindSafe(run)).is_err() {
                    tracing::warn!(target: "psm::app", "app.quit step={name} panicked");
                }
                let _ = tx.send(index);
            });
        if spawned.is_err() {
            tracing::warn!(target: "psm::app", "app.quit step={name} could not start");
        }
    }
    drop(tx);
    // (3) Wait for every step, at most until the clean bound.
    let clean_at = start + bounds.clean;
    while done.iter().any(|d| !d) {
        let Some(left) = clean_at.checked_duration_since(Instant::now()) else {
            break;
        };
        match rx.recv_timeout(left) {
            Ok(index) => done[index] = true,
            Err(_) => break,
        }
    }
    // (4) The report and its line.
    let left: Vec<&'static str> = names
        .iter()
        .zip(&done)
        .filter(|(_, d)| !**d)
        .map(|(name, _)| *name)
        .collect();
    let report = QuitReport {
        clean: left.is_empty(),
        elapsed_ms: ms(start),
        left,
    };
    tracing::info!(
        target: "psm::app",
        "app.quit clean={} ms={} left={}",
        report.clean,
        report.elapsed_ms,
        if report.left.is_empty() {
            "-".to_owned()
        } else {
            report.left.join(",")
        }
    );
    report
}

/// MC-MG11 §10: the work tracker's quit `set` waits at most this long.
pub const WORK_QUIT_MS: u64 = 2000;

/// QT3: the app's steps, `"phone"` (the phone server stops listening), `"work"` (MG3: the work
/// tracker's quit, at most one `set` nothing within [`WORK_QUIT_MS`], MC-MG11 §10) and `"camera"`
/// (the camera runtime shuts down: the helper gets `quit`, and is killed after its grace). The
/// App's handles are resolved inside the first step that needs them, once.
pub fn app_steps(
    handles: impl FnOnce() -> Option<AppHandles> + Send + 'static,
    phone: Option<Arc<PhoneServer>>,
) -> Vec<QuitStep> {
    let resolve = Arc::new(Resolved::new(handles));
    let mut steps = Vec::with_capacity(3);
    if let Some(server) = phone {
        steps.push(QuitStep {
            name: "phone",
            run: Box::new(move || server.stop()),
        });
    }
    let work = resolve.clone();
    steps.push(QuitStep {
        name: "work",
        run: Box::new(move || {
            if let Some(handles) = work.get() {
                handles.work.quit(WORK_QUIT_MS);
            }
        }),
    });
    steps.push(QuitStep {
        name: "camera",
        run: Box::new(move || {
            if let Some(handles) = resolve.get() {
                handles.camera_runtime.shutdown();
            }
        }),
    });
    steps
}

type Resolve = Box<dyn FnOnce() -> Option<AppHandles> + Send>;

/// The App's handles, resolved by the first step that asks (the others wait for that one).
struct Resolved {
    state: std::sync::Mutex<(Option<Resolve>, Option<AppHandles>)>,
}

impl Resolved {
    fn new(handles: impl FnOnce() -> Option<AppHandles> + Send + 'static) -> Self {
        Self {
            state: std::sync::Mutex::new((Some(Box::new(handles)), None)),
        }
    }

    fn get(&self) -> Option<AppHandles> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(resolve) = state.0.take() {
            state.1 = resolve();
        }
        state.1.clone()
    }
}

/// QT3: the forced end. Flushes the log, then ends the process at once (`_exit`: exit handlers of
/// linked libraries may block while other threads hold their locks).
pub fn end_process() -> ! {
    psm_infra::logging::flush();
    // SAFETY: `_exit` takes no pointer and never returns.
    unsafe { libc::_exit(0) }
}

/// The write end of the terminate pipe, written by the signal handler (one byte, async-signal-safe).
static TERM_PIPE: OnceLock<libc::c_int> = OnceLock::new();

extern "C" fn on_sigterm(_signal: libc::c_int) {
    if let Some(fd) = TERM_PIPE.get() {
        let byte = 1u8;
        // SAFETY: `write` is async-signal-safe; the buffer is a valid one-byte local.
        unsafe {
            libc::write(*fd, (&raw const byte).cast(), 1);
        }
    }
}

/// QT4: installs a SIGTERM handler once per process (later calls change nothing). The handler only
/// wakes a thread, which calls `f`; no work happens inside the handler.
pub fn on_terminate(f: impl Fn() + Send + Sync + 'static) {
    if TERM_PIPE.get().is_some() {
        return;
    }
    let mut fds = [0 as libc::c_int; 2];
    // SAFETY: `fds` is a valid two-element array for `pipe`.
    if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
        tracing::warn!(target: "psm::app", "app.quit terminate handler not installed");
        return;
    }
    let (read_fd, write_fd) = (fds[0], fds[1]);
    if TERM_PIPE.set(write_fd).is_err() {
        // SAFETY: both descriptors were just opened here and are not used elsewhere.
        unsafe {
            libc::close(read_fd);
            libc::close(write_fd);
        }
        return;
    }
    let spawned = thread::Builder::new()
        .name("psm-quit-terminate".into())
        .spawn(move || {
            let mut byte = 0u8;
            loop {
                // SAFETY: `byte` is a valid one-byte buffer; `read_fd` is ours.
                let n = unsafe { libc::read(read_fd, (&raw mut byte).cast(), 1) };
                if n == 1 {
                    tracing::info!(target: "psm::app", "app.quit terminate signal");
                    f();
                } else if n == 0
                    || std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted
                {
                    return;
                }
            }
        });
    if spawned.is_err() {
        tracing::warn!(target: "psm::app", "app.quit terminate handler not installed");
        return;
    }
    // SAFETY: `on_sigterm` is an `extern "C"` handler that only calls async-signal-safe `write`.
    unsafe {
        libc::signal(libc::SIGTERM, on_sigterm as *const () as libc::sighandler_t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn step(name: &'static str, wait: Duration, flag: Arc<AtomicBool>) -> QuitStep {
        QuitStep {
            name,
            run: Box::new(move || {
                thread::sleep(wait);
                flag.store(true, Ordering::SeqCst);
            }),
        }
    }

    #[test]
    fn mg3_c20c_the_quit_has_a_work_step() {
        let names: Vec<&str> = app_steps(|| None, None).iter().map(|s| s.name).collect();
        assert_eq!(names, vec!["work", "camera"]);
    }

    #[test]
    fn run_reports_steps_left_at_the_clean_bound_in_step_order() {
        let a = Arc::new(AtomicBool::new(false));
        let b = Arc::new(AtomicBool::new(false));
        let c = Arc::new(AtomicBool::new(false));
        let report = run(
            vec![
                step("slow1", Duration::from_secs(5), a),
                step("fast", Duration::from_millis(10), b.clone()),
                step("slow2", Duration::from_secs(5), c),
            ],
            QuitBounds {
                clean: Duration::from_millis(200),
                hard: Duration::from_secs(60),
            },
            || {},
        );
        assert!(!report.clean);
        assert_eq!(report.left, vec!["slow1", "slow2"]);
        assert!(b.load(Ordering::SeqCst));
    }

    #[test]
    fn run_counts_a_panicking_step_as_returned() {
        let report = run(
            vec![QuitStep {
                name: "boom",
                run: Box::new(|| panic!("step failed")),
            }],
            QuitBounds {
                clean: Duration::from_secs(2),
                hard: Duration::from_secs(60),
            },
            || {},
        );
        assert!(report.clean);
        assert!(report.left.is_empty());
        assert!(report.elapsed_ms < 2000);
    }

    #[test]
    fn run_calls_end_process_at_the_hard_bound_even_after_a_clean_stop() {
        let (tx, rx) = mpsc::channel();
        let report = run(
            vec![],
            QuitBounds {
                clean: Duration::from_millis(50),
                hard: Duration::from_millis(150),
            },
            move || {
                let _ = tx.send(Instant::now());
            },
        );
        assert!(report.clean);
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok());
    }
}
