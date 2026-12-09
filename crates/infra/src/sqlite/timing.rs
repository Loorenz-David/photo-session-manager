//! Timing for the single SQLite connection. A guard records its own wait and hold time.
use std::{
    cell::{Cell, RefCell},
    ops::{Deref, DerefMut},
    panic::Location,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

use rusqlite::Connection;

pub const STORE_SLOW_MS: u64 = 50;
/// DB5 (b): a job claim that works this long or more is logged.
pub const JOB_CLAIM_SLOW_MS: u64 = 5;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Tally {
    pub locks: u32,
    pub wait_us: u64,
    pub work_us: u64,
}

thread_local! {
    static SCOPE: Cell<&'static str> = const { Cell::new("-") };
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static TALLIES: RefCell<Vec<Tally>> = const { RefCell::new(Vec::new()) };
    /// The work threshold of the innermost `scope_slow` (`None`: `STORE_SLOW_MS`).
    static WORK_MS: Cell<Option<u64>> = const { Cell::new(None) };
}

static HELD_ACROSS: AtomicU64 = AtomicU64::new(0);

pub fn scope<T>(label: &'static str, f: impl FnOnce() -> T) -> T {
    struct Restore(&'static str);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCOPE.set(self.0);
        }
    }
    let old = SCOPE.replace(label);
    let restore = Restore(old);
    let result = f();
    drop(restore);
    result
}

/// DB5 (b): `scope(label, f)` with a lower work threshold: a guard dropped inside it writes
/// `store.slow` when its work is `work_ms` or more (its wait keeps `STORE_SLOW_MS`). The
/// innermost `scope_slow` wins.
pub fn scope_slow<T>(label: &'static str, work_ms: u64, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<u64>);
    impl Drop for Restore {
        fn drop(&mut self) {
            WORK_MS.set(self.0);
        }
    }
    let old = WORK_MS.replace(Some(work_ms));
    let restore = Restore(old);
    let result = scope(label, f);
    drop(restore);
    result
}

pub fn measured<T>(f: impl FnOnce() -> T) -> (T, Tally) {
    struct Pop;
    impl Drop for Pop {
        fn drop(&mut self) {
            TALLIES.with_borrow_mut(|stack| {
                stack.pop();
            });
        }
    }
    TALLIES.with_borrow_mut(|stack| stack.push(Tally::default()));
    let pop = Pop;
    let value = f();
    let tally = TALLIES.with_borrow(|stack| *stack.last().expect("measured tally"));
    drop(pop);
    (value, tally)
}

pub fn held_here() -> bool {
    DEPTH.get() != 0
}

pub fn slow_step(kind: &'static str) {
    if held_here() {
        HELD_ACROSS.fetch_add(1, Ordering::Relaxed);
        let scope = SCOPE.get();
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("-");
        tracing::warn!(target: "psm::store", "store.held_across step={kind} scope={scope} thread={name}");
    }
}

pub fn held_across_count() -> u64 {
    HELD_ACROSS.load(Ordering::Relaxed)
}

pub struct StoreGuard<'a> {
    guard: MutexGuard<'a, Connection>,
    acquired: Instant,
    wait_us: u64,
    at: &'static Location<'static>,
}

impl<'a> StoreGuard<'a> {
    pub(crate) fn acquire(
        mutex: &'a Mutex<Connection>,
        at: &'static Location<'static>,
    ) -> Result<Self, String> {
        let started = Instant::now();
        let guard = mutex.lock().map_err(|e| e.to_string())?;
        let acquired = Instant::now();
        DEPTH.set(DEPTH.get() + 1);
        Ok(Self {
            guard,
            acquired,
            wait_us: acquired.duration_since(started).as_micros() as u64,
            at,
        })
    }
}

impl Deref for StoreGuard<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        &self.guard
    }
}
impl DerefMut for StoreGuard<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        &mut self.guard
    }
}
impl Drop for StoreGuard<'_> {
    fn drop(&mut self) {
        let work_us = self.acquired.elapsed().as_micros() as u64;
        DEPTH.set(DEPTH.get().saturating_sub(1));
        TALLIES.with_borrow_mut(|stack| {
            for tally in stack {
                tally.locks += 1;
                tally.wait_us += self.wait_us;
                tally.work_us += work_us;
            }
        });
        let work_slow_ms = WORK_MS.get().unwrap_or(STORE_SLOW_MS);
        if self.wait_us >= STORE_SLOW_MS * 1000 || work_us >= work_slow_ms * 1000 {
            let scope = SCOPE.get();
            let thread = std::thread::current();
            let name = thread.name().unwrap_or("-");
            tracing::info!(target: "psm::store", "store.slow at={}:{} scope={scope} thread={name} wait_ms={} work_ms={}",
                self.at.file(), self.at.line(), self.wait_us / 1000, work_us / 1000);
        }
    }
}
