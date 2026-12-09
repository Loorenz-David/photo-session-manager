//! CR32·U3 (DB4, DB5; book 11 "The app's database stays fast as it grows" rules 2, 4 and 5): the
//! thread `db-housekeeping`. Its first pass runs once the kept views are ready (or
//! `HOUSEKEEPING_READY_WAIT_MS` after its start), then one a day while the app runs. A pass writes
//! `db.size`, clears finished jobs and old hook-log rows in small batches
//! (`SqliteStore::clear_finished`), runs `PRAGMA optimize` and writes `db.cleared`; a failing
//! step writes `db.housekeeping_failed` and ends the pass.
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use psm_core::{Result, ports::clock::Clock};
use psm_infra::sqlite::{
    store::{Cleared, SqliteStore},
    timing,
};

/// A pass a day while the app runs.
pub const HOUSEKEEPING_EVERY_MS: i64 = 86_400_000;
/// The first pass waits for the kept views at most this long after the thread's start.
pub const HOUSEKEEPING_READY_WAIT_MS: i64 = 120_000;
/// How often the thread looks at its stop flag, `ready` and the clock.
pub const HOUSEKEEPING_POLL: Duration = Duration::from_millis(200);

/// Starts `db-housekeeping`; it ends when `stop` is set (the App's shutdown joins it).
pub fn start(
    store: Arc<SqliteStore>,
    clock: Arc<dyn Clock>,
    stop: Arc<AtomicBool>,
    ready: Box<dyn Fn() -> bool + Send>,
) -> std::io::Result<thread::JoinHandle<()>> {
    thread::Builder::new()
        .name("db-housekeeping".into())
        .spawn(move || {
            timing::scope("housekeeping", || {
                let started = clock.now_ms();
                let mut last: Option<i64> = None;
                while !stop.load(Ordering::SeqCst) {
                    let now = clock.now_ms();
                    let due = match last {
                        None => ready() || now >= started + HOUSEKEEPING_READY_WAIT_MS,
                        Some(at) => now >= at + HOUSEKEEPING_EVERY_MS,
                    };
                    if due {
                        last = Some(now);
                        // The failure is in the log; the next pass is a day later.
                        let _ = pass(&store, now, || !stop.load(Ordering::SeqCst));
                        continue;
                    }
                    thread::sleep(HOUSEKEEPING_POLL);
                }
            })
        })
}

/// One pass: `db.size`, the clearing, `PRAGMA optimize`, `db.cleared` (`ms` = the clearing's
/// time).
pub fn pass(store: &SqliteStore, now_ms: i64, keep_going: impl Fn() -> bool) -> Result<Cleared> {
    let result = (|| {
        let size = store.db_size()?;
        tracing::info!(target: "psm::store", "db.size jobs={} photos={}", size.jobs, size.photos);
        let clearing = Instant::now();
        let cleared = store.clear_finished(now_ms, keep_going)?;
        let ms = clearing.elapsed().as_millis();
        store.optimize()?;
        tracing::info!(
            target: "psm::store",
            "db.cleared jobs={} capture_events={} ms={ms}",
            cleared.jobs,
            cleared.capture_events
        );
        Ok(cleared)
    })();
    if let Err(error) = &result {
        tracing::warn!(target: "psm::store", "db.housekeeping_failed error={error}");
    }
    result
}
