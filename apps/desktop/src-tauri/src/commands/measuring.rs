//! The measuring commands (master_plan_tape §4.5): thin calls into the process's one
//! `MeasuringRuntime`. Answers are typed mirrors of the core snapshot and tape state (same JSON
//! as the `measuring_changed` / `tape_changed` events), so the bindings carry their shapes.
use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::{
    domain::{measuring::View, tape::TapeSettings},
    services::requests::RequestOrigin,
};
use psm_integrations::measuring::MeasuringRuntime;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use specta::Type;
use std::sync::Arc;
use tauri::State;

pub struct MeasuringState {
    pub runtime: Arc<MeasuringRuntime>,
    #[cfg(debug_assertions)]
    pub dev: Option<Arc<psm_integrations::measuring::dev_tape::DevTape>>,
}

/// MC-MT11's snapshot (`psm_core::domain::measuring::MeasuringSnapshot`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringSnapshotDto {
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
    pub run: Option<MeasuringRunDto>,
    pub closed: Option<MeasuringClosedDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringRunDto {
    #[specta(type = specta_typescript::Number)]
    pub run_id: u64,
    #[specta(type = specta_typescript::Number)]
    pub session_id: i64,
    #[specta(type = specta_typescript::Number)]
    pub item_id: i64,
    pub header: MeasuringHeaderDto,
    /// DS12 (10I MC-MT15): what the run was started for (Open session or Done).
    pub origin: MeasuringOriginDto,
    pub page: MeasuringPageDto,
    pub phase: Option<MeasuringPhaseDto>,
    pub position: Option<MeasuringPositionDto>,
    pub steps: Vec<MeasuringStepDto>,
    pub empty_count: u32,
    /// DS12 (10I MC-MT19): the labels of what Open session still needs.
    pub blocking: Vec<String>,
    pub last_write: Option<MeasuringLastWriteDto>,
    pub notice: Option<MeasuringNoticeDto>,
    pub views: MeasuringViewsDto,
    #[serde(default)]
    #[specta(type = Option<specta_typescript::Number>)]
    pub rule_id: Option<i64>,
    /// 10I §13: moves when the run's drawings change (an illustration, an example, a view's lines).
    #[serde(default)]
    #[specta(type = specta_typescript::Number)]
    pub drawings_rev: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringHeaderDto {
    pub item_type: String,
    pub id_line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MeasuringPageDto {
    Properties,
    Dimensions,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MeasuringOriginDto {
    NewSession,
    Tool,
}

/// DS12 (10I MC-MT15): what starts the sequence.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SequenceFromDto {
    NewSession,
    DimensionsToTake,
}

/// DS12 (10I MC-MT15): where the sequence goes; `session` = nothing to ask, no run.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SequencePageDto {
    Properties,
    Dimensions,
    Session,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct SequenceDto {
    pub page: SequencePageDto,
    pub measuring: MeasuringSnapshotDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MeasuringPhaseDto {
    Ready,
    Reviewing,
    AskingCount,
    AtDone,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringPositionDto {
    pub key: String,
    pub entry: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringStepDto {
    pub index: u32,
    #[specta(type = specta_typescript::Number)]
    pub dimension_id: i64,
    pub key: String,
    pub label: String,
    pub hint: Option<String>,
    pub required: bool,
    /// DS12 (10I MC-MT19): required, not filled, and could be filled here.
    pub blocks: bool,
    pub kind: MeasuringStepKindDto,
    pub available: bool,
    pub reason: Option<String>,
    pub value: Option<String>,
    pub entries: Option<Vec<MeasuringEntryDto>>,
    pub count: Option<u32>,
    pub count_key: Option<String>,
    pub drawing: Option<MeasuringDrawingDto>,
    pub measured: bool,
    /// DS11 (10I MC-MT18): a value here may change the list; a screen waits for the answer.
    pub chooses_set: bool,
    /// It joined after the run had passed its place; visited at the end.
    pub late: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MeasuringStepKindDto {
    Decimal,
    DecimalList,
    Dimension,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringEntryDto {
    pub index: u32,
    pub value: Option<String>,
    pub beyond_count: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringDrawingDto {
    #[specta(type = specta_typescript::Number)]
    pub view_id: i64,
    pub view_name: String,
    #[specta(type = specta_typescript::Number)]
    pub line_id: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringDrawingsDto {
    pub views: Vec<MeasuringViewDrawingDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringViewDrawingDto {
    #[specta(type = specta_typescript::Number)]
    pub view_id: i64,
    pub view_name: String,
    pub drawing: Option<MeasuringDrawingFileDto>,
    pub lines: Vec<MeasuringPlacedLineDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringDrawingFileDto {
    pub path: String,
    pub sha: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringPlacedLineDto {
    #[specta(type = specta_typescript::Number)]
    pub line_id: i64,
    #[specta(type = specta_typescript::Number)]
    pub dimension_id: i64,
    pub a: Option<MeasuringPointDto>,
    pub b: Option<MeasuringPointDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringPointDto {
    pub x: f64,
    pub y: f64,
    pub words: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringLastWriteDto {
    pub key: String,
    pub entry: Option<u32>,
    pub value: String,
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringNoticeDto {
    #[specta(type = specta_typescript::Number)]
    pub id: u64,
    pub code: MeasuringNoticeCodeDto,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MeasuringNoticeCodeDto {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringViewsDto {
    pub mac: bool,
    #[specta(type = Vec<specta_typescript::Number>)]
    pub phones: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringClosedDto {
    #[specta(type = specta_typescript::Number)]
    pub run_id: u64,
    pub why: MeasuringCloseReasonDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum MeasuringCloseReasonDto {
    Done,
    ViewsLeft,
    SessionSwitched,
    Rearmed,
    ItemChanged,
}

/// MC-MT5's whole tape state (`psm_core::domain::tape::TapeState`, its status flattened).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct TapeStateDto {
    pub status: TapeStatusDto,
    #[serde(default)]
    #[specta(optional)]
    pub reason: Option<TapeReasonDto>,
    pub battery: Option<u8>,
    pub name: Option<String>,
    pub device_id: Option<String>,
    pub note: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TapeStatusDto {
    Disconnected,
    Connecting,
    Syncing,
    Connected,
    Reconnecting,
    NeedsAction,
    Searching,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum TapeReasonDto {
    NotChosen,
    Away,
    BluetoothOff,
    BluetoothDenied,
    KeyboardMode,
    UpdateNeeded,
    Protocol,
    NotFound,
    ConnectFailed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct TapeCandidateDto {
    pub device_id: Option<String>,
    pub name: String,
    pub model: Option<String>,
    pub battery: Option<u8>,
    pub keyboard_mode: bool,
}

/// MC-MT12's Properties page (`psm_integrations::measuring::properties::PropertiesView`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringPropertiesDto {
    pub item_type: String,
    pub fields: Vec<MeasuringFieldDto>,
    pub item_types: Vec<String>,
}

/// One Properties field, drawn by its kind (`session_actions::FieldView`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct MeasuringFieldDto {
    pub key: String,
    pub label: String,
    pub kind: String,
    pub choices: Vec<String>,
    pub unit: Option<String>,
    #[specta(type = Option<specta_typescript::Any>)]
    pub value: Option<serde_json::Value>,
}

/// A field value as the form sends it (any JSON; `null` clears).
#[derive(Deserialize, Type)]
pub struct JsonInput(#[specta(type = specta_typescript::Any)] pub Option<serde_json::Value>);

/// The core value as its typed mirror (one JSON shape for both).
fn dto<D: DeserializeOwned>(value: impl Serialize) -> Result<D, CommandError> {
    serde_json::to_value(value)
        .and_then(serde_json::from_value)
        .map_err(|e| psm_core::Error::InvalidData(e.to_string()).into())
}

fn snapshot(
    answer: psm_core::Result<psm_core::domain::measuring::MeasuringSnapshot>,
) -> Result<MeasuringSnapshotDto, CommandError> {
    dto(answer.map_err(CommandError::from)?)
}

fn properties(
    answer: psm_core::Result<psm_integrations::measuring::properties::PropertiesView>,
) -> Result<MeasuringPropertiesDto, CommandError> {
    dto(answer.map_err(CommandError::from)?)
}

fn tape_state(
    answer: psm_core::Result<psm_core::domain::tape::TapeState>,
) -> Result<TapeStateDto, CommandError> {
    dto(answer.map_err(CommandError::from)?)
}

/// Every command runs the runtime's work off the main thread (the run lock and store calls block).
async fn run<T: Send + 'static>(
    state: &State<'_, MeasuringState>,
    op: impl FnOnce(&MeasuringRuntime) -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    let runtime = state.runtime.clone();
    tauri::async_runtime::spawn_blocking(move || op(&runtime))
        .await
        .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_get(
    state: State<'_, MeasuringState>,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, |r| snapshot(Ok(r.snapshot()))).await
}

/// One read of every view's example drawing and placed lines for the armed run.
#[tauri::command]
#[specta::specta]
pub async fn measuring_drawings_get(
    app: State<'_, AppState>,
    state: State<'_, MeasuringState>,
    run_id: CommandId,
) -> Result<MeasuringDrawingsDto, CommandError> {
    let runtime = state.runtime.clone();
    let handles = app.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let run = runtime
            .snapshot()
            .run
            .ok_or(CommandError::from(psm_core::Error::RunChanged))?;
        if run.run_id != run_id.0 as u64 {
            return Err(CommandError::from(psm_core::Error::RunChanged));
        }
        let session = run.session_id;
        dto(handles
            .measuring_drawings(session)
            .map_err(CommandError::from)?)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// Attaches the Mac view (arms or joins); a session that is not the active one → `session_changed`.
#[tauri::command]
#[specta::specta]
pub async fn measuring_open(
    state: State<'_, MeasuringState>,
    session_id: CommandId,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| snapshot(r.open(View::Mac, session_id.0))).await
}

/// DS12 (10I MC-MT15, MC-MT20): New session's sequence, or "Dimensions to take": the session is
/// made active, the shop is read, and the answer names the page whose run the Mac views.
#[tauri::command]
#[specta::specta]
pub async fn session_sequence_begin(
    app: State<'_, AppState>,
    state: State<'_, MeasuringState>,
    session_id: CommandId,
    from: SequenceFromDto,
) -> Result<SequenceDto, CommandError> {
    let handles = app.handles().map_err(CommandError::from)?;
    run(&state, move |runtime| {
        dto(psm_integrations::session_actions::sequence_begin(
            &handles,
            RequestOrigin::Mac,
            None,
            Some(runtime),
            session_id.0,
            dto(from)?,
        )
        .map_err(CommandError::from)?)
    })
    .await
}

/// The popup's ×: the Mac view detaches.
#[tauri::command]
#[specta::specta]
pub async fn measuring_close(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| {
        snapshot(r.leave(View::Mac, run_id.0 as u64))
    })
    .await
}

/// MC-MT6: a (re)loaded window drops a Mac view left by an earlier load.
#[tauri::command]
#[specta::specta]
pub async fn measuring_window_loaded(state: State<'_, MeasuringState>) -> Result<(), CommandError> {
    run(&state, |r| {
        r.window_loaded().map(|_| ()).map_err(Into::into)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_continue(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| {
        snapshot(r.continue_to_dimensions(run_id.0 as u64))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_back(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| {
        snapshot(r.back_to_properties(run_id.0 as u64))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_choose(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
    key: String,
    entry: Option<u32>,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| {
        snapshot(r.choose(run_id.0 as u64, &key, entry))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_type(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
    key: String,
    entry: Option<u32>,
    text: String,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| {
        snapshot(r.type_value(run_id.0 as u64, &key, entry, &text))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_count(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
    key: String,
    count: CommandId,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| {
        snapshot(r.answer_count(run_id.0 as u64, &key, count.0))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_done(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| snapshot(r.done(run_id.0 as u64))).await
}

/// MTC2 (10I §Corrections 8): Start over — every dimension cleared as one history step, the run on its first step.
#[tauri::command]
#[specta::specta]
pub async fn measuring_start_over(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
) -> Result<MeasuringSnapshotDto, CommandError> {
    run(&state, move |r| snapshot(r.start_over(run_id.0 as u64))).await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_properties(
    state: State<'_, MeasuringState>,
    session_id: CommandId,
) -> Result<MeasuringPropertiesDto, CommandError> {
    run(&state, move |r| properties(r.properties(session_id.0))).await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_field_set(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
    key: String,
    value: JsonInput,
) -> Result<MeasuringPropertiesDto, CommandError> {
    run(&state, move |r| {
        properties(r.field_set(run_id.0 as u64, &key, value.0))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn measuring_item_type_set(
    state: State<'_, MeasuringState>,
    run_id: CommandId,
    item_type: String,
) -> Result<MeasuringPropertiesDto, CommandError> {
    run(&state, move |r| {
        properties(r.item_type_set(run_id.0 as u64, &item_type))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn tape_get(state: State<'_, MeasuringState>) -> Result<TapeStateDto, CommandError> {
    run(&state, |r| tape_state(Ok(r.tape_state()))).await
}

#[tauri::command]
#[specta::specta]
pub async fn tape_candidates(
    state: State<'_, MeasuringState>,
) -> Result<Vec<TapeCandidateDto>, CommandError> {
    run(&state, |r| dto(r.candidates())).await
}

/// Settings › Tape is shown (`true`) or left (`false`).
#[tauri::command]
#[specta::specta]
pub async fn tape_scan(state: State<'_, MeasuringState>, on: bool) -> Result<(), CommandError> {
    run(&state, move |r| {
        r.scan(on);
        Ok(())
    })
    .await
}

/// The menu's Reconnect tape.
#[tauri::command]
#[specta::specta]
pub async fn tape_reconnect(state: State<'_, MeasuringState>) -> Result<(), CommandError> {
    run(&state, |r| {
        r.reconnect();
        Ok(())
    })
    .await
}

/// Use this tape: saves `tape: {device_id, name}` (a simple key, no rebuild), then tells the port.
#[tauri::command]
#[specta::specta]
pub async fn tape_choose(
    state: State<'_, MeasuringState>,
    app: State<'_, AppState>,
    device_id: String,
    name: String,
) -> Result<TapeStateDto, CommandError> {
    let settings = TapeSettings {
        device_id: Some(device_id),
        name: Some(name),
    };
    app.settings_set(&serde_json::json!({ "tape": settings }))
        .map_err(CommandError::from)?;
    run(&state, move |r| tape_state(r.use_device(settings))).await
}

/// Forget: saves `{null, null}`, then tells the port (no tape chosen).
#[tauri::command]
#[specta::specta]
pub async fn tape_forget(
    state: State<'_, MeasuringState>,
    app: State<'_, AppState>,
) -> Result<TapeStateDto, CommandError> {
    let settings = TapeSettings::default();
    app.settings_set(&serde_json::json!({ "tape": settings }))
        .map_err(CommandError::from)?;
    run(&state, move |r| tape_state(r.use_device(settings))).await
}

/// MC-MT14: the development tape emits one item (`stored` sends a sync request first). Debug
/// builds only; registered only in debug builds.
#[cfg(debug_assertions)]
#[tauri::command]
#[specta::specta]
pub async fn tape_dev_press(
    state: State<'_, MeasuringState>,
    length_um: CommandId,
    stored: bool,
) -> Result<(), CommandError> {
    let dev = state
        .dev
        .clone()
        .ok_or_else(|| psm_core::Error::InvalidValue("development tape unavailable".into()))?;
    run(&state, move |r| {
        dev.press(length_um.0, stored);
        r.pump().map_err(CommandError::from)
    })
    .await
}
