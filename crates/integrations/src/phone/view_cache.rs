//! SA2–SA3 (CR15; `master_plan_corrections.md` §5 SA): one session view per revision. The phone
//! server keeps the last view it built — of which session, at which revision — and every answer or
//! session read at that revision while that session is active reuses it until it may be stale:
//! a shutter it shows on its way reaches the end of its window, or `VIEW_CACHE_MS` passed (a change
//! that announces no `session` message, e.g. a template or settings edit). Every announced change
//! raises the revision, so the entry no longer matches.
use std::sync::Mutex;

/// SA3 (c): the longest a view is reused (the App's clock).
pub const VIEW_CACHE_MS: i64 = 2_000;

struct Entry {
    session_id: i64,
    rev: u64,
    /// The serialized `PhoneSession`.
    session: serde_json::Value,
    valid_until: i64,
}

/// SA2: one entry; a build in flight is not shared (two reads may both build).
#[derive(Default)]
pub(crate) struct ViewCache {
    entry: Mutex<Option<Entry>>,
}

impl ViewCache {
    /// The view of `session_id` at `rev`, if one was built and is still valid at `now`.
    pub fn get(&self, session_id: i64, rev: u64, now: i64) -> Option<serde_json::Value> {
        let entry = self.entry.lock().unwrap_or_else(|e| e.into_inner());
        entry
            .as_ref()
            .filter(|e| e.session_id == session_id && e.rev == rev && now < e.valid_until)
            .map(|e| e.session.clone())
    }

    /// Keeps the view of `session_id` read at `rev` and built at `built_at`; valid until the
    /// earliest of `holds_until` (SA3 (b)) and `built_at + VIEW_CACHE_MS` (SA3 (c)). An entry of a
    /// newer revision is not replaced by an older one.
    pub fn put(
        &self,
        session_id: i64,
        rev: u64,
        session: serde_json::Value,
        built_at: i64,
        holds_until: Option<i64>,
    ) {
        let mut entry = self.entry.lock().unwrap_or_else(|e| e.into_inner());
        if entry
            .as_ref()
            .is_some_and(|e| e.session_id == session_id && e.rev > rev)
        {
            return;
        }
        let age_bound = built_at + VIEW_CACHE_MS;
        *entry = Some(Entry {
            session_id,
            rev,
            session,
            valid_until: holds_until.map_or(age_bound, |until| until.min(age_bound)),
        });
    }
}
