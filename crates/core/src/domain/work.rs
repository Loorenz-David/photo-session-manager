//! Platform-neutral vocabulary for an item supplier and a photographer's work tracker.
use serde::{Deserialize, Serialize};

pub const KEY_ACCOUNT: &str = "work-tracker-api-key";
pub const IDLE_MINUTES_DEFAULT: u32 = 10;
pub const IDLE_MINUTES_MIN: u32 = 1;
pub const IDLE_MINUTES_MAX: u32 = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkSettings {
    pub enabled: bool,
    pub server: String,
    pub wake_server: String,
    pub photographers: Vec<Photographer>,
    pub current: Option<String>,
    pub pause_reason: Option<PauseReasonChoice>,
    pub idle_minutes: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Photographer {
    pub worker_id: String,
    pub username: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PauseReasonChoice {
    pub id: String,
    pub name: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemRef {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barcode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkKind {
    Task,
    Published,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    pub kind: WorkKind,
    pub item: Option<ItemRef>,
    pub description: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Desired {
    Off(OffReason),
    Nothing,
    Task {
        session_id: i64,
        item: ItemRef,
    },
    Published {
        session_id: i64,
        item: ItemRef,
    },
    PublishedUnlinked {
        session_id: i64,
        description: String,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OffReason {
    Disabled,
    NotConfigured,
    KeyRefused,
    WorkerRefused,
    ReasonRefused,
    InvalidRequest,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Intent {
    Set,
    Heartbeat,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityRequest {
    pub instance_id: String,
    pub sequence: u64,
    pub intent: Intent,
    pub take_over: bool,
    pub session_ref: Option<String>,
    pub observed_at_ms: i64,
    pub activity: Option<Activity>,
    pub worker_id: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Applied {
    Started,
    Resumed,
    Switched,
    Paused,
    Unchanged,
    StaleIgnored,
    Ended,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EndedReason {
    ConnectionLost,
    ChangedInManager,
    Completed,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentActivity {
    pub kind: WorkKind,
    pub supplier_id: Option<String>,
    pub work_ref: Option<String>,
    pub session_ref: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityState {
    pub owner_instance_id: Option<String>,
    pub current: Option<CurrentActivity>,
    pub ended: Option<EndedReason>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityAnswer {
    pub applied: Applied,
    pub state: ActivityState,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallKind {
    User,
    Background,
}
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WorkError {
    #[error("key refused")]
    Refused,
    #[error("not deployed")]
    NotDeployed,
    #[error("asleep")]
    Asleep,
    #[error("server {0}")]
    Server(u16),
    #[error("rejected {status}: {refusal:?}")]
    Rejected { status: u16, refusal: Refusal },
    #[error("bad reply: {0}")]
    BadReply(String),
    #[error("not configured")]
    NotConfigured,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    WorkerUnknown,
    WorkerNotAllowed,
    ReasonInvalid,
    ItemUnknown,
    ItemUnclear,
    NoTask,
    Superseded,
    RefMismatch,
    StepNotOpen,
    NoRecordedTime,
    InvalidRequest,
    Other(String),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepStatus {
    Open,
    Addable,
    Unavailable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepState {
    Pending,
    Working,
    Paused,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStatus {
    pub status: StepStatus,
    pub step_state: Option<StepState>,
    pub work_ref: Option<String>,
    pub completed_before: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionRequest {
    pub worker_id: String,
    pub item: ItemRef,
    pub work_ref: Option<String>,
    pub mark_inaccurate: bool,
    pub instance_id: String,
    pub session_ref: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionAnswer {
    pub already: bool,
    pub work_ref: Option<String>,
    pub marked: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkRequest {
    pub worker_id: String,
    pub item: ItemRef,
    pub work_ref: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkAnswer {
    pub already: bool,
    pub work_ref: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierHit {
    pub supplier_id: String,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub category: Option<String>,
    pub upholstery: Option<Upholstery>,
    pub preview: Option<PreviewRef>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Upholstery {
    pub name: String,
    pub code: Option<String>,
    pub swatch_url: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewRef {
    pub url: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierPage {
    pub hits: Vec<SupplierHit>,
    pub truncated: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WakeStatus {
    Ready,
    Starting {
        phase: Option<WakePhase>,
        retry_after_s: u32,
    },
    Sleeping,
    Failed {
        needs_operator: bool,
    },
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WakePhase {
    Database,
    Server,
    Application,
    HealthCheck,
}
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WakeError {
    #[error("rate limited")]
    RateLimited,
    #[error("unavailable")]
    Unavailable,
    #[error("refused {0}")]
    Refused(u16),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackerState {
    Off(OffReason),
    Idle,
    Tracking {
        sku: String,
        kind: WorkKind,
        note: Option<TrackNote>,
    },
    Resumed,
    StoppedInManager,
    Superseded,
    Offline,
    NotReady,
    Waking {
        phase: Option<WakePhase>,
    },
    WakeFailed {
        needs_operator: bool,
    },
    WakeTooLong,
    WakeRefused,
    Unavailable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackNote {
    NoTask,
    CannotTell,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AwakeHours {
    pub inside: bool,
    pub next_start_ms: i64,
}
