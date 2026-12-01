//! RQ2–RQ3 (`master_plan_corrections.md` §5 RQ): a phone's action requests are handled one at a
//! time in the order they reach the server, and an action that carries an `X-PSM-Request` id is
//! done once while the id is remembered: a repeat (a resend after a Wi-Fi hiccup) gets the first
//! outcome back. In memory only; a relaunch forgets every entry (RQ4's `boot` tells the phone).
//! SF1 (CR15): a capture takes no turn; its repeats are kept by its own per-pairing lock.
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
};

/// RQ2: how many ids a pairing's memory keeps (the oldest goes when a 65th newer one is stored).
pub const REQUEST_MEMORY_COUNT: usize = 64;
/// RQ2: how long an id is remembered after its outcome was stored (the App's clock).
pub const REQUEST_MEMORY_MS: i64 = 600_000;

/// What an action answered, kept per id: the result fields of a success (`ok`, `capture_id`,
/// `revision`; never the session, which a repeat reads again, RQ3), or the status and `{error}`
/// body of a refusal.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Outcome {
    Done(serde_json::Value),
    Refused {
        status: u16,
        body: serde_json::Value,
    },
}

struct Entry {
    id: String,
    stored_at: i64,
    outcome: Outcome,
}

/// Per pairing: the turn (RQ3's lock) and the remembered outcomes (RQ2).
#[derive(Default)]
pub(crate) struct RecentRequests {
    /// The turn of each phone, by the token its requests carry (one token per pairing; the token
    /// is known before the request reaches the store, so the turn is taken in arrival order).
    turns: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    /// The last outcomes by pairing, oldest first.
    memory: Mutex<HashMap<i64, VecDeque<Entry>>>,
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

    /// The outcome stored for `id` of `pairing`, unless it was forgotten at `now` (RQ2).
    pub fn recall(&self, pairing: i64, id: &str, now: i64) -> Option<Outcome> {
        let mut memory = self.memory.lock().unwrap_or_else(|e| e.into_inner());
        let entries = memory.get_mut(&pairing)?;
        entries.retain(|e| now - e.stored_at < REQUEST_MEMORY_MS);
        entries
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.outcome.clone())
    }

    /// Stores the outcome of `id` at `now`; the 65th newer one forgets the oldest (RQ2).
    pub fn store(&self, pairing: i64, id: &str, outcome: Outcome, now: i64) {
        let mut memory = self.memory.lock().unwrap_or_else(|e| e.into_inner());
        let entries = memory.entry(pairing).or_default();
        entries.retain(|e| e.id != id && now - e.stored_at < REQUEST_MEMORY_MS);
        entries.push_back(Entry {
            id: id.to_owned(),
            stored_at: now,
            outcome,
        });
        while entries.len() > REQUEST_MEMORY_COUNT {
            entries.pop_front();
        }
    }
}
