use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppEvent {
    WorkChanged,
    /// MG6 (D11): a supplier search that waited for a sleeping Manager has its answer; the asking
    /// dialog asks again (the answer is kept for its query).
    WorkSearchReady {
        query: String,
    },
    ResearchChanged {
        session_id: i64,
    },
    /// ID2 (IS8): a session's illustrations changed (a run's result, an action, a value redraw).
    IllustrationsChanged {
        session_id: i64,
    },
    /// DS9 (book 08D MC-DI11): Redo published drawings started, finished a session or ended.
    IllustratorRedoChanged,
    GuideExampleChanged {
        view_id: i64,
        container_id: i64,
    },
    GuideDraftsChanged {
        view_id: i64,
    },
    HistoryChanged {
        session_id: i64,
        undo: Option<String>,
        redo: Option<String>,
    },
    PhotoAdded {
        photo_id: i64,
        session_id: i64,
    },
    PhotoChanged {
        photo_id: i64,
        session_id: i64,
    },
    SessionChanged {
        session_id: i64,
    },
    /// DS11 (book 10I MC-MT18), internal, sent to no screen: an item's attribute values, type or
    /// identity were written. Such a write sends no `SessionChanged` (every screen would reload,
    /// CR28 B1-1); the open measuring run hears this one and chooses its set again.
    ItemValuesChanged {
        item_id: i64,
    },
    ActiveSessionChanged {
        session_id: Option<i64>,
    },
    HealthChanged,
    CameraStatusChanged {
        status: crate::domain::camera::CameraStatus,
    },
    FingerprintPending {
        fingerprint: String,
        replace: bool,
    },
    ExportProgress {
        session_id: i64,
        done: usize,
        total: usize,
        state: ExportState,
        /// The recorded failure reason of a `Failed` run (e.g. `capture_one_needed`).
        reason: Option<String>,
    },
    PublishProgress {
        session_id: i64,
        item_id: i64,
        step: crate::domain::session::PublishStep,
        uploaded: i64,
        total: i64,
    },
    /// H2 (MC-H1.3, MC-H2.5): a picture was downloaded and kept on this Mac at `path`.
    PictureReady {
        target: crate::domain::remote::PictureTarget,
        path: String,
    },
    /// H3 (MC-H4.3, .5): a bring back's progress: `done` of `total` pictures downloaded while
    /// `Running`; `Done` after the import; `Failed` with the reason when nothing was imported.
    BringBack {
        session_id: i64,
        done: usize,
        total: usize,
        state: crate::domain::remote::BringBackState,
        error: Option<String>,
    },
    /// C1 (`master_plan_conversations.md` §4 Event): the copy, a read mark or the connection
    /// changed; `notices` = the conversations a completed check found news in.
    ConversationsChanged {
        notices: Vec<crate::domain::conversation::ConversationNotice>,
        chime: bool,
        banner: bool,
    },
    /// L1 (`master_plan_labels.md` §4 Event): `product_ids` = the products whose display copy
    /// changed (first-appearance order); `access` = the labels access changed (re-read it).
    LabelsChanged {
        product_ids: Vec<String>,
        access: bool,
    },
    /// CR19 NR5, AX1: the camera did not take the picture of this capture (the helper's
    /// `capture.not_exposed`); the Mac shows a toast. Nothing was recorded or moved.
    CaptureNotTaken {
        capture_id: String,
    },
    /// SX7, MF1 (CR23): a phone opened (`Some`) or left (`None`) the active session; emitted only
    /// for a phone-origin action, after its switch returned; the Mac window follows.
    PhoneOpenedSession {
        session_id: Option<i64>,
    },
    MeasuringChanged {
        /// Boxed: far larger than any other event.
        snapshot: Box<crate::domain::measuring::MeasuringSnapshot>,
    },
    TapeChanged {
        state: crate::domain::tape::TapeState,
    },
    TapeCandidatesChanged {
        candidates: Vec<crate::domain::tape::TapeCandidate>,
    },
    GuideSaved {
        item_type: String,
    },
    /// NE4 (master plan §4.8): the photo's develop row changed (a native preview committed).
    DevelopChanged {
        photo_id: i64,
    },
    ReadinessChanged,
    /// NE8 (book `10K` NS7, `10M` MC-ND10 §2): an interactive image of `photo_id` is ready at
    /// `url` (`psm-img://photo/<photo_id>/<render12>`); written to the editor's picture, never a
    /// query.
    DevelopRendered {
        photo_id: i64,
        render12: String,
        url: String,
    },
    /// NE8: a look was created or changed (Save as look; NE10's looks reads take it).
    LooksChanged,
    /// SC1 (master plan §4.8): the studio changed (a set, its wide plate, an arm); invalidates
    /// `studio_get`.
    StudioChanged,
}

/// `export_progress.state` (master plan §6.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportState {
    Running,
    /// Changelog 45 (P65): a render waits for Capture One (`Waiting for Capture One…`).
    Waiting,
    Done,
    Failed,
}
