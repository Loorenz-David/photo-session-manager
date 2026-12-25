use crate::domain::dimension_guide::SetupEnd;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// One stable drawing read for the guide used by an armed measuring run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeasuringDrawings {
    pub views: Vec<MeasuringViewDrawing>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeasuringViewDrawing {
    pub view_id: i64,
    pub view_name: String,
    pub drawing: Option<MeasuringDrawingFile>,
    pub lines: Vec<MeasuringPlacedLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeasuringDrawingFile {
    pub path: PathBuf,
    pub sha: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeasuringPlacedLine {
    pub line_id: i64,
    pub dimension_id: i64,
    pub a: Option<SetupEnd>,
    pub b: Option<SetupEnd>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeasuringSnapshot {
    pub rev: u64,
    pub run: Option<RunView>,
    pub closed: Option<Closed>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunView {
    pub run_id: u64,
    pub session_id: i64,
    pub item_id: i64,
    pub header: RunHeader,
    /// MC-MT15: what the run was started for; it only rises to `new_session`.
    #[serde(default)]
    pub origin: RunOrigin,
    pub page: Page,
    pub phase: Option<PhaseName>,
    pub position: Option<Position>,
    pub steps: Vec<StepView>,
    pub empty_count: u32,
    /// MC-MT19: the labels of the steps that block Open session (`StepView.blocks`), in the
    /// list's order; whatever the run's origin (only a `new_session` run is held by them).
    #[serde(default)]
    pub blocking: Vec<String>,
    pub last_write: Option<LastWrite>,
    pub notice: Option<Notice>,
    pub views: Views,
    /// The template rule the item's properties select now (`None`: the type's own guide). The screens key the run's
    /// drawings by it, so a property that switches the rule shows that rule's drawings (owner 2026-12-13).
    #[serde(default)]
    pub rule_id: Option<i64>,
    #[serde(default)]
    pub drawings_rev: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunHeader {
    pub item_type: String,
    pub id_line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Properties,
    Dimensions,
}

/// MC-MT15: New session's sequence (or "Dimensions to take"), or the tape button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunOrigin {
    NewSession,
    #[default]
    Tool,
}

/// MC-MT15: what New session's sequence opens. `Session`: nothing to ask, no run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequencePage {
    Properties,
    Dimensions,
    Session,
}

impl From<Page> for SequencePage {
    fn from(page: Page) -> Self {
        match page {
            Page::Properties => Self::Properties,
            Page::Dimensions => Self::Dimensions,
        }
    }
}

/// What starts the sequence: New session, or the session's "Dimensions to take" (MC-MT20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceFrom {
    NewSession,
    DimensionsToTake,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhaseName {
    Ready,
    Reviewing,
    AskingCount,
    AtDone,
}

/// Where the run stands: the step's attribute key (MC-MT17: never its index, the list can change
/// under a screen) and, for a list step, its entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub key: String,
    pub entry: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepView {
    /// The step's place in the list, for display only.
    pub index: u32,
    pub dimension_id: i64,
    pub key: String,
    pub label: String,
    pub hint: Option<String>,
    /// MC-MT19: a required key of the set in use, or marked required by the guide.
    pub required: bool,
    /// MC-MT19: a required key that is not filled and could be filled here.
    #[serde(default)]
    pub blocks: bool,
    pub kind: StepKind,
    pub available: bool,
    pub reason: Option<String>,
    pub value: Option<String>,
    pub entries: Option<Vec<EntryView>>,
    pub count: Option<u32>,
    pub count_key: Option<String>,
    pub drawing: Option<StepDrawing>,
    pub measured: bool,
    /// Its field, or its count field, is in a condition of the type's sets: a value here may
    /// change the list, so a screen waits for the answer instead of guessing it.
    #[serde(default)]
    pub chooses_set: bool,
    /// MC-MT18: it joined the list after the run had passed its place; visited at the end. On the
    /// current step: the run returned to it at the end (also to one that blocks Open session).
    #[serde(default)]
    pub late: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    Decimal,
    DecimalList,
    Dimension,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryView {
    pub index: u32,
    pub value: Option<String>,
    pub beyond_count: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepDrawing {
    pub view_id: i64,
    pub view_name: String,
    pub line_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastWrite {
    pub key: String,
    pub entry: Option<u32>,
    pub value: String,
    pub rev: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub id: u64,
    pub code: NoticeCode,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeCode {
    Syncing,
    Properties,
    CountNeeded,
    AtDone,
    NothingLeft,
    WriteFailed,
    Negative,
    OutOfLimits,
    StepsChanged,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Views {
    pub mac: bool,
    pub phones: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Mac,
    Phone(i64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closed {
    pub run_id: u64,
    pub why: CloseReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloseReason {
    Done,
    ViewsLeft,
    SessionSwitched,
    Rearmed,
    ItemChanged,
}
