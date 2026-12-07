use crate::events::AppEvent;

pub trait EventSink: Send + Sync {
    fn emit(&self, event: AppEvent);
    /// IA8 (CR21): the session revision `rev` that an announced change of `session_id` took (the
    /// event hub calls its target with it right after the event). Nothing by default.
    fn revision(&self, _session_id: i64, _rev: u64) {}
}
