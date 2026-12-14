//! Platform-neutral supplier and work-tracking boundaries.
use crate::{Result, domain::work::*};

pub trait WorkTracker: Send + Sync {
    fn put_activity(
        &self,
        req: &ActivityRequest,
        kind: CallKind,
    ) -> std::result::Result<ActivityAnswer, WorkError>;
    fn read_activity(
        &self,
        worker_id: &str,
        kind: CallKind,
    ) -> std::result::Result<ActivityState, WorkError>;
    fn complete(&self, req: &CompletionRequest)
    -> std::result::Result<CompletionAnswer, WorkError>;
    fn mark_inaccurate(
        &self,
        req: &MarkRequest,
        kind: CallKind,
    ) -> std::result::Result<MarkAnswer, WorkError>;
    fn item_status(
        &self,
        item: &ItemRef,
        kind: CallKind,
    ) -> std::result::Result<ItemStatus, WorkError>;
    fn workers(&self, kind: CallKind) -> std::result::Result<Vec<Photographer>, WorkError>;
    fn pause_reasons(
        &self,
        worker_id: &str,
        kind: CallKind,
    ) -> std::result::Result<Vec<PauseReasonChoice>, WorkError>;
    fn wake(&self) -> std::result::Result<WakeStatus, WakeError>;
    fn wake_status(&self) -> std::result::Result<WakeStatus, WakeError>;
    fn awake_hours(&self, now_ms: i64) -> AwakeHours;
}
pub trait ItemSupplier: Send + Sync {
    fn search(&self, text: &str) -> std::result::Result<SupplierPage, WorkError>;
    fn find_sku(&self, sku: &str) -> std::result::Result<bool, WorkError>;
    fn preview(&self, preview: &PreviewRef) -> std::result::Result<Vec<u8>, WorkError>;
}
pub trait WorkSettingsSlot: Send + Sync {
    fn read(&self) -> Option<serde_json::Value>;
    fn write(&self, settings: &WorkSettings) -> Result<()>;
}
pub trait PublishWork: Send + Sync {
    fn frozen_worker(&self) -> Option<String>;
    fn completion_wanted(&self) -> bool;
    fn completion_ref(&self, item_id: i64) -> Result<CompletionRow>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionRow {
    pub item: ItemRef,
    pub work_ref: Option<String>,
    pub untracked: bool,
}
