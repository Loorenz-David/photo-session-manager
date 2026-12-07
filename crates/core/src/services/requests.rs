//! IA3 (`master_plan_corrections.md` §5 IA; RQ2 moved from the phone server, CR21): one memory of
//! request outcomes for the Mac and the phone. An action that carries a request id is done once
//! while the id is remembered: a repeat gets the first outcome back (a refusal too). Entries are
//! kept per origin (`Phone(pairing)` and `Mac` never share one): the last `REQUEST_MEMORY_COUNT`
//! ids, each forgotten `REQUEST_MEMORY_MS` after it was stored. In memory only; a relaunch forgets
//! every entry.
use std::{
    collections::{HashMap, VecDeque},
    sync::{Mutex, MutexGuard},
};

use crate::{Error, Result};

/// RQ2: how many ids an origin's memory keeps (the oldest goes when a 65th newer one is stored).
pub const REQUEST_MEMORY_COUNT: usize = 64;
/// RQ2: how long an id is remembered after its outcome was stored (the App's clock).
pub const REQUEST_MEMORY_MS: i64 = 600_000;

/// Who sent a request: a paired phone (its pairing id) or the Mac's own window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestOrigin {
    Phone(i64),
    Mac,
}

/// What an action answered, kept per id: the result fields of a success (the phone: `ok`,
/// `capture_id`, `revision`, never the session; the Mac: its command's result), or the status
/// and `{error}` body of a refusal (the Mac's status is 0: it has none).
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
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

/// The remembered outcomes, by origin.
#[derive(Default)]
pub struct RequestMemory {
    memory: Mutex<HashMap<RequestOrigin, VecDeque<Entry>>>,
    /// The Mac's turn: recall → action → store of a Mac request with an id happen under it, so one
    /// id is acted on at most once (the phone has its own turns, RQ3).
    mac: Mutex<()>,
}

/// IA3 / RQ1: a request id is 1–64 characters of `[A-Za-z0-9_-]`; anything else is
/// `invalid_value`.
pub fn check_request_id(value: &str) -> Result<()> {
    let ok = (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidValue(
            "request_id must be 1–64 characters of A–Z, a–z, 0–9, _ or -".into(),
        ))
    }
}

impl RequestMemory {
    /// The Mac's turn (held while a Mac request with an id is recalled, done and stored).
    pub fn mac_turn(&self) -> MutexGuard<'_, ()> {
        self.mac.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The outcome stored for `id` of `origin`, unless it was forgotten at `now` (RQ2).
    pub fn recall(&self, origin: RequestOrigin, id: &str, now: i64) -> Option<Outcome> {
        let mut memory = self.memory.lock().unwrap_or_else(|e| e.into_inner());
        let entries = memory.get_mut(&origin)?;
        entries.retain(|e| now - e.stored_at < REQUEST_MEMORY_MS);
        entries
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.outcome.clone())
    }

    /// Stores the outcome of `id` at `now`; the 65th newer one forgets the oldest (RQ2).
    pub fn store(&self, origin: RequestOrigin, id: &str, outcome: Outcome, now: i64) {
        let mut memory = self.memory.lock().unwrap_or_else(|e| e.into_inner());
        let entries = memory.entry(origin).or_default();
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
