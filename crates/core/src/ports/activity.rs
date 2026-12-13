//! MT1A (book 09D MC-MG9 §1 (d), 10I §Time in Manager; changelog D41): the one activity signal.
//!
//! Every photographer input reaches Manager's idle rule through this one entry: the window's
//! key/pointer/wheel report, a phone action, a photo committed, an edit (every history step the
//! photographer makes, its undo and redo, and the few edits that record no step) and a live tape
//! press. The work tracker (`services::work::WorkService`) is its implementation; it only records
//! the signal (the activity lane sends), so a caller never waits on Manager.

/// Where an activity signal comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivitySource {
    /// A key-down, pointer-down or wheel event in the window (MC-MG9 §1 (a)).
    WindowInput,
    /// A paired phone's action (MC-MG9 §1 (b)).
    PhoneAction,
    /// A photo row committed to `session_id` (MC-MG9 §1 (c)): a signal only for the tracked
    /// session's item.
    PhotoCommitted { session_id: i64 },
    /// A photographer edit of `session_id` (its item, photos or framing), its undo or its redo
    /// (MC-MG9 §1 (d)). Writes the photographer did not make never send it.
    Edit { session_id: i64 },
    /// A live reading of the measuring tape, whether the run uses it or not (MC-MG9 §1 (d)).
    TapePress,
}

/// The one activity signal. Never fails and never blocks on Manager.
pub trait ActivitySignal: Send + Sync {
    fn signal(&self, source: ActivitySource);
}
