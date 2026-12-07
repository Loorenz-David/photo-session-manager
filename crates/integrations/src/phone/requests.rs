//! RQ3 (`master_plan_corrections.md` §5 RQ): a phone's action requests are handled one at a time
//! in the order they reach the server. The memory of outcomes (RQ2) moved to core in CR21 (IA3,
//! `psm_core::services::requests::RequestMemory`, keyed `Phone(pairing)`); the turns and the
//! capture locks stay here. SF1 (CR15): a capture takes no turn; its repeats are kept by its own
//! per-pairing lock.
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub use psm_core::services::requests::{REQUEST_MEMORY_COUNT, REQUEST_MEMORY_MS};

/// Per pairing: the turn (RQ3's lock) and the capture lock (SF1).
#[derive(Default)]
pub(crate) struct RecentRequests {
    /// The turn of each phone, by the token its requests carry (one token per pairing; the token
    /// is known before the request reaches the store, so the turn is taken in arrival order).
    turns: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    /// SF1 (CR15): each pairing's capture lock (not the turn): recall → command → store of a
    /// capture with an id, so one id fires the camera at most once while remembered.
    captures: Mutex<HashMap<i64, Arc<Mutex<()>>>>,
}
impl RecentRequests {
    /// RQ3: waits for the phone's turn; the guard is released when the outcome is stored and the
    /// answer built. `tokio::sync::Mutex` is fair: waiters get the turn in the order they asked.
    pub async fn turn(&self, token: &str) -> tokio::sync::OwnedMutexGuard<()> {
        let lock = {
            let mut turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
            // Turns nobody holds or waits for are dropped (a removed phone, a wrong token).
            turns.retain(|_, lock| Arc::strong_count(lock) > 1);
            turns.entry(token.to_owned()).or_default().clone()
        };
        lock.lock_owned().await
    }

    /// SF1: holds a pairing's action turn from a thread outside the async runtime (tests and
    /// diagnostics: `PhoneServer::hold_turn`).
    pub fn hold_turn(&self, token: &str) -> tokio::sync::OwnedMutexGuard<()> {
        let lock = {
            let mut turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
            turns.retain(|_, lock| Arc::strong_count(lock) > 1);
            turns.entry(token.to_owned()).or_default().clone()
        };
        lock.blocking_lock_owned()
    }

    /// SF1: the capture lock of `pairing` (kept while anyone holds it).
    pub fn capture_lock(&self, pairing: i64) -> Arc<Mutex<()>> {
        let mut captures = self.captures.lock().unwrap_or_else(|e| e.into_inner());
        captures.retain(|_, lock| Arc::strong_count(lock) > 1);
        captures.entry(pairing).or_default().clone()
    }
}
