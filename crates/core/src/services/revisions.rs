//! IA4 (`master_plan_corrections.md` §5 IA, CR21): the session revision, one counter for the Mac
//! and the phone (moved from the phone server's `Feed.rev`, SY1). It starts at a seed
//! (`max(1, now_ms) × 1000` when the App is first built, so a relaunched Mac counts above its
//! previous run) and grows by one at every announced change of a session: the event hub bumps it
//! before it calls its observers, for `SessionChanged`, `PhotoAdded`, `PhotoChanged` (their
//! session) and `ActiveSessionChanged` (the new active session). `of(session)` is the value of that
//! session's last change (the seed when it has none), so a view read after reading `of(session)`
//! holds every change announced up to it (SY1's reading rule).
use std::{collections::HashMap, sync::Mutex};

#[derive(Default)]
struct State {
    /// The last value handed out (the seed before any).
    last: u64,
    /// Each session's last change.
    sessions: HashMap<i64, u64>,
}

/// The one revision counter of the process (carried across App rebuilds by the event hub).
pub struct Revisions {
    seed: u64,
    state: Mutex<State>,
}

impl Revisions {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            state: Mutex::new(State {
                last: seed,
                sessions: HashMap::new(),
            }),
        }
    }

    /// SY1's seed for an App built at `now_ms`: `max(1, now_ms) × 1000`.
    pub fn seed_at(now_ms: i64) -> u64 {
        u64::try_from(now_ms.max(1))
            .unwrap_or(1)
            .saturating_mul(1000)
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A change of `session_id`: the next value, which becomes that session's revision.
    pub fn bump(&self, session_id: i64) -> u64 {
        let mut state = self.state();
        state.last += 1;
        let rev = state.last;
        state.sessions.insert(session_id, rev);
        rev
    }

    /// A change of no session (the active session cleared): the next value, kept by no session.
    pub fn advance(&self) -> u64 {
        let mut state = self.state();
        state.last += 1;
        state.last
    }

    /// The revision of `session_id`: the value of its last change, or the seed.
    pub fn of(&self, session_id: i64) -> u64 {
        self.state()
            .sessions
            .get(&session_id)
            .copied()
            .unwrap_or(self.seed)
    }

    /// The last value handed out to any session (the seed before any).
    pub fn latest(&self) -> u64 {
        self.state().last
    }
}
