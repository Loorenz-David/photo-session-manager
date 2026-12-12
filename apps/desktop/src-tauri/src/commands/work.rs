//! MG1 (book 09D §4; master plan §4.6): the Settings → Manager commands; MG6 the item supplier's
//! search, pick and images and the correction (09D §5, §8). Thin (H8): each calls
//! `WorkService` inside `spawn_blocking`. The key goes in and never comes back out: the window
//! only learns whether one is stored.
use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::{
    domain::work::{PauseReasonChoice, Photographer, TrackNote, TrackerState, WakePhase, WorkKind},
    services::work::{
        Cause, Connection, CorrectionState, ImageKind, SupplierHitView, SupplierSearch, TestResult,
        WorkConnection, WorkSettingsPatch, WorkSettingsView, WorkTest, WorkView,
    },
};
use psm_integrations::AppHandles;
use serde::{Deserialize, Deserializer, Serialize};
use specta::Type;
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct PhotographerDto {
    pub worker_id: String,
    pub username: String,
}

impl From<Photographer> for PhotographerDto {
    fn from(v: Photographer) -> Self {
        Self {
            worker_id: v.worker_id,
            username: v.username,
        }
    }
}

impl From<PhotographerDto> for Photographer {
    fn from(v: PhotographerDto) -> Self {
        Self {
            worker_id: v.worker_id,
            username: v.username,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct PauseReasonDto {
    pub id: String,
    pub name: String,
}

impl From<PauseReasonChoice> for PauseReasonDto {
    fn from(v: PauseReasonChoice) -> Self {
        Self {
            id: v.id,
            name: v.name,
        }
    }
}

impl From<PauseReasonDto> for PauseReasonChoice {
    fn from(v: PauseReasonDto) -> Self {
        Self {
            id: v.id,
            name: v.name,
        }
    }
}

/// The connection pill's state.
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum WorkConnectionStateDto {
    NotConnected,
    Configured,
    Connected,
    KeyRefused,
    NotReady,
    Waking,
    Network,
}

impl From<Connection> for WorkConnectionStateDto {
    fn from(v: Connection) -> Self {
        match v {
            Connection::NotConnected => Self::NotConnected,
            Connection::Configured => Self::Configured,
            Connection::Connected => Self::Connected,
            Connection::KeyRefused => Self::KeyRefused,
            Connection::NotReady => Self::NotReady,
            Connection::Waking => Self::Waking,
            Connection::Network => Self::Network,
        }
    }
}

#[derive(Debug, Serialize, Type)]
pub struct WorkConnectionDto {
    pub connection: WorkConnectionStateDto,
    pub detail: Option<String>,
    /// Why tracking is off (MG3): `disabled`, `not_configured`, `key_refused`, `worker_refused`,
    /// `reason_refused`, `invalid_request`.
    pub off: Option<String>,
    pub wake_refused: bool,
}

impl From<WorkConnection> for WorkConnectionDto {
    fn from(v: WorkConnection) -> Self {
        Self {
            connection: v.connection.into(),
            detail: v.detail,
            off: v.off.and_then(|off| {
                serde_json::to_value(off)
                    .ok()
                    .and_then(|o| o.as_str().map(snake))
            }),
            wake_refused: v.wake_refused,
        }
    }
}

/// `KeyRefused` → `key_refused`.
fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// A completion held for the owner (MG7).
#[derive(Debug, Serialize, Type)]
pub struct HeldRowDto {
    pub sku: String,
    pub reason: String,
}

#[derive(Debug, Serialize, Type)]
pub struct WorkSettingsDto {
    pub enabled: bool,
    pub server: String,
    pub wake_server: String,
    pub photographers: Vec<PhotographerDto>,
    pub current: Option<String>,
    pub pause_reason: Option<PauseReasonDto>,
    pub idle_minutes: u32,
    pub key_stored: bool,
    pub status: WorkConnectionDto,
    pub held: Vec<HeldRowDto>,
}

impl From<WorkSettingsView> for WorkSettingsDto {
    fn from(v: WorkSettingsView) -> Self {
        Self {
            enabled: v.enabled,
            server: v.server,
            wake_server: v.wake_server,
            photographers: v.photographers.into_iter().map(Into::into).collect(),
            current: v.current,
            pause_reason: v.pause_reason.map(Into::into),
            idle_minutes: v.idle_minutes,
            key_stored: v.key_stored,
            status: v.status.into(),
            held: v
                .held
                .into_iter()
                .map(|r| HeldRowDto {
                    sku: r.sku,
                    reason: r.reason,
                })
                .collect(),
        }
    }
}

/// `Some(None)` for an explicit `null`, `None` when the key is absent.
fn explicit<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

/// A save of Settings → Manager: only the fields present change; `current` and `pause_reason`
/// are cleared by `null`.
#[derive(Debug, Default, Deserialize, Type)]
pub struct WorkSettingsPatchDto {
    pub enabled: Option<bool>,
    pub server: Option<String>,
    pub wake_server: Option<String>,
    pub photographers: Option<Vec<PhotographerDto>>,
    #[serde(default, deserialize_with = "explicit")]
    #[specta(type = Option<String>)]
    pub current: Option<Option<String>>,
    #[serde(default, deserialize_with = "explicit")]
    #[specta(type = Option<PauseReasonDto>)]
    pub pause_reason: Option<Option<PauseReasonDto>>,
    pub idle_minutes: Option<u32>,
}

impl From<WorkSettingsPatchDto> for WorkSettingsPatch {
    fn from(v: WorkSettingsPatchDto) -> Self {
        Self {
            enabled: v.enabled,
            server: v.server,
            wake_server: v.wake_server,
            photographers: v
                .photographers
                .map(|list| list.into_iter().map(Into::into).collect()),
            current: v.current,
            pause_reason: v.pause_reason.map(|reason| reason.map(Into::into)),
            idle_minutes: v.idle_minutes,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum WorkTestResultDto {
    Connected,
    KeyRefused,
    NotReady,
    Waking,
    Network,
}

#[derive(Debug, Serialize, Type)]
pub struct WorkTestDto {
    pub result: WorkTestResultDto,
    pub detail: Option<String>,
}

impl From<WorkTest> for WorkTestDto {
    fn from(v: WorkTest) -> Self {
        Self {
            result: match v.result {
                TestResult::Connected => WorkTestResultDto::Connected,
                TestResult::KeyRefused => WorkTestResultDto::KeyRefused,
                TestResult::NotReady => WorkTestResultDto::NotReady,
                TestResult::Waking => WorkTestResultDto::Waking,
                TestResult::Network => WorkTestResultDto::Network,
            },
            detail: v.detail,
        }
    }
}

async fn blocking<T: Send + 'static>(
    state: State<'_, AppState>,
    work: impl FnOnce(&AppHandles) -> psm_core::Result<T> + Send + 'static,
) -> Result<T, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || work(&app).map_err(CommandError::from))
        .await
        .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn work_settings_get(
    state: State<'_, AppState>,
) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, |app| app.work.settings().map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn work_settings_save(
    state: State<'_, AppState>,
    patch: WorkSettingsPatchDto,
) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, move |app| {
        app.work.save(patch.into()).map(Into::into)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn work_key_set(
    state: State<'_, AppState>,
    key: String,
) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, move |app| app.work.key_set(&key).map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn work_key_clear(state: State<'_, AppState>) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, |app| app.work.key_clear().map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn work_test(state: State<'_, AppState>) -> Result<WorkTestDto, CommandError> {
    blocking(state, |app| app.work.test().map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn work_workers(
    state: State<'_, AppState>,
) -> Result<Vec<PhotographerDto>, CommandError> {
    blocking(state, |app| {
        app.work
            .workers()
            .map(|list| list.into_iter().map(Into::into).collect())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn work_pause_reasons(
    state: State<'_, AppState>,
    worker_id: String,
) -> Result<Vec<PauseReasonDto>, CommandError> {
    blocking(state, move |app| {
        app.work
            .pause_reasons(&worker_id)
            .map(|list| list.into_iter().map(Into::into).collect())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn work_photographer_set(
    state: State<'_, AppState>,
    worker_id: Option<String>,
) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, move |app| {
        app.work.photographer(worker_id).map(Into::into)
    })
    .await
}

/// What the time indicator shows (master plan §4.1, §4.6; MG5 draws it).
#[derive(Debug, Clone, Serialize, Type)]
pub struct WorkStateDto {
    /// `off`, `idle`, `tracking`, `resumed`, `stopped_in_manager`, `superseded`, `offline`,
    /// `not_ready`, `waking`, `wake_failed`, `wake_too_long`, `wake_refused`, `unavailable`.
    pub state: String,
    pub sku: Option<String>,
    /// `task` or `published` (tracking only).
    pub kind: Option<String>,
    /// Tracking: `no_task` or `cannot_tell`; off: why (`disabled`, `not_configured`,
    /// `key_refused`, `worker_refused`, `reason_refused`, `invalid_request`).
    pub note: Option<String>,
    /// Waking (MG4): `database`, `server`, `application`, `health_check`.
    pub phase: Option<String>,
    pub needs_operator: bool,
    pub photographer: Option<PhotographerDto>,
}

/// A unit enum's serde name in snake case (`KeyRefused` → `key_refused`).
fn snake_of(value: impl Serialize) -> Option<String> {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(snake))
}

impl From<WorkView> for WorkStateDto {
    fn from(v: WorkView) -> Self {
        let mut dto = Self {
            state: String::new(),
            sku: None,
            kind: None,
            note: None,
            phase: None,
            needs_operator: false,
            photographer: v.photographer.map(Into::into),
        };
        let phase = |p: Option<WakePhase>| p.and_then(snake_of);
        dto.state = match v.state {
            TrackerState::Off(reason) => {
                dto.note = snake_of(reason);
                "off"
            }
            TrackerState::Idle => "idle",
            TrackerState::Tracking { sku, kind, note } => {
                dto.sku = Some(sku);
                dto.kind = Some(
                    match kind {
                        WorkKind::Task => "task",
                        WorkKind::Published => "published",
                    }
                    .into(),
                );
                dto.note = note.map(|n| {
                    match n {
                        TrackNote::NoTask => "no_task",
                        TrackNote::CannotTell => "cannot_tell",
                    }
                    .into()
                });
                "tracking"
            }
            TrackerState::Resumed => "resumed",
            TrackerState::StoppedInManager => "stopped_in_manager",
            TrackerState::Superseded => "superseded",
            TrackerState::Offline => "offline",
            TrackerState::NotReady => "not_ready",
            TrackerState::Waking { phase: p } => {
                dto.phase = phase(p);
                "waking"
            }
            TrackerState::WakeFailed { needs_operator } => {
                dto.needs_operator = needs_operator;
                "wake_failed"
            }
            TrackerState::WakeTooLong => "wake_too_long",
            TrackerState::WakeRefused => "wake_refused",
            TrackerState::Unavailable => "unavailable",
        }
        .into();
        dto
    }
}

/// `work_state`: what the time indicator shows.
#[tauri::command]
#[specta::specta]
pub async fn work_state(state: State<'_, AppState>) -> Result<WorkStateDto, CommandError> {
    blocking(state, |app| app.work.view().map(Into::into)).await
}

/// `work_target_report` (WR.1): the window's own capture target (`null`: none, or Unassigned).
/// It only records the input; the activity lane sends (TK.3).
#[tauri::command]
#[specta::specta]
pub async fn work_target_report(
    state: State<'_, AppState>,
    session_id: Option<CommandId>,
) -> Result<(), CommandError> {
    blocking(state, move |app| {
        app.work.target(session_id.map(|id| id.0), Cause::Window)
    })
    .await
}

/// `work_input` (WR.2): a key-down, pointer-down or wheel event in the window.
#[tauri::command]
#[specta::specta]
pub async fn work_input(state: State<'_, AppState>) -> Result<(), CommandError> {
    // MT1A: through the one activity signal.
    blocking(state, |app| {
        app.work
            .activity(psm_core::ports::activity::ActivitySource::WindowInput)
    })
    .await
}

/// `work_continue`: Continue (stopped in Manager) or Track here (superseded); D3.
#[tauri::command]
#[specta::specta]
pub async fn work_continue(state: State<'_, AppState>) -> Result<(), CommandError> {
    blocking(state, |app| app.work.continue_here()).await
}

/// `work_wake_retry`: Try again after Manager couldn't start (MC-MG15 §4). It only records the
/// request; the activity lane sends the wake (TK.3). Without a failed wake it does nothing.
#[tauri::command]
#[specta::specta]
pub async fn work_wake_retry(state: State<'_, AppState>) -> Result<(), CommandError> {
    blocking(state, |app| app.work.wake_retry()).await
}

/// `work_test_stop`: Settings → Manager closed; Test connection stops waiting for a wake
/// (MC-MG15 §2).
#[tauri::command]
#[specta::specta]
pub async fn work_test_stop(state: State<'_, AppState>) -> Result<(), CommandError> {
    blocking(state, |app| app.work.test_stop()).await
}

// ---- MG6 (book 09D §5, MC-MG14; master plan §4.6): the item supplier's search ----

/// A hit's upholstery as shown (name and code only: never its swatch's address).
#[derive(Debug, Clone, Serialize, Type)]
pub struct SupplierUpholsteryDto {
    pub name: String,
    pub code: Option<String>,
}

/// One supplier hit. Never an address: `has_preview` / `has_swatch` say whether
/// `items_supplier_image` has an image for it (MC-MG14 §4).
#[derive(Debug, Clone, Serialize, Type)]
pub struct SupplierHitDto {
    pub supplier_id: String,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub category: Option<String>,
    pub upholstery: Option<SupplierUpholsteryDto>,
    pub has_preview: bool,
    pub has_swatch: bool,
    pub proposed_type: Option<String>,
}

impl From<SupplierHitView> for SupplierHitDto {
    fn from(v: SupplierHitView) -> Self {
        Self {
            supplier_id: v.supplier_id,
            sku: v.sku,
            barcode: v.barcode,
            category: v.category,
            upholstery: v.upholstery.map(|u| SupplierUpholsteryDto {
                name: u.name,
                code: u.code,
            }),
            has_preview: v.has_preview,
            has_swatch: v.has_swatch,
            proposed_type: v.proposed_type,
        }
    }
}

/// `items_search_supplier`'s answer: `state` is `hits`, `waking` (with `phase`), `unavailable`
/// or `off`.
#[derive(Debug, Clone, Serialize, Type)]
pub struct SupplierSearchDto {
    pub state: String,
    pub hits: Vec<SupplierHitDto>,
    pub truncated: bool,
    /// Waking: `database`, `server`, `application`, `health_check` (none while unknown).
    pub phase: Option<String>,
}

impl From<SupplierSearch> for SupplierSearchDto {
    fn from(v: SupplierSearch) -> Self {
        let empty = |state: &str| Self {
            state: state.into(),
            hits: vec![],
            truncated: false,
            phase: None,
        };
        match v {
            SupplierSearch::Hits { hits, truncated } => Self {
                state: "hits".into(),
                hits: hits.into_iter().map(Into::into).collect(),
                truncated,
                phase: None,
            },
            SupplierSearch::Waking { phase } => Self {
                phase: phase.and_then(snake_of),
                ..empty("waking")
            },
            SupplierSearch::Unavailable => empty("unavailable"),
            SupplierSearch::Off => empty("off"),
        }
    }
}

/// `items_search_supplier` (09D §5): the item supplier's hits for the box's text (3…128
/// characters; `user`). Asleep, it answers `waking` at once and `work_search_ready` follows.
#[tauri::command]
#[specta::specta]
pub async fn items_search_supplier(
    state: State<'_, AppState>,
    query: String,
) -> Result<SupplierSearchDto, CommandError> {
    blocking(state, move |app| {
        psm_integrations::session_actions::search_supplier(app, &query).map(Into::into)
    })
    .await
}

/// `items_search_supplier_stop`: the New session dialog closed; the kept answer and its images
/// are dropped and a wait for Manager ends (MC-MG15 §2).
#[tauri::command]
#[specta::specta]
pub async fn items_search_supplier_stop(state: State<'_, AppState>) -> Result<(), CommandError> {
    blocking(state, |app| app.work.search_stop()).await
}

/// A hit as the fold needs it (MC-MG14 §2).
#[derive(Debug, Clone, Deserialize, Type)]
pub struct FoldHitDto {
    pub supplier_id: String,
    pub sku: Option<String>,
    pub barcode: Option<String>,
}

/// A Mac or shop row of the box, under the window's own key.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct FoldRowDto {
    pub key: String,
    pub sku: Option<String>,
    pub barcode: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Type)]
pub struct FoldInputDto {
    pub hits: Vec<FoldHitDto>,
    pub mac: Vec<FoldRowDto>,
    pub shop: Vec<FoldRowDto>,
}

#[derive(Debug, Clone, Serialize, Type)]
pub struct FoldedRowDto {
    pub row_key: String,
    pub supplier_id: String,
}

/// The fold's answer: each folded hit with its row's key; the hits left, in Manager's order.
#[derive(Debug, Clone, Serialize, Type)]
pub struct FoldDto {
    pub folded: Vec<FoldedRowDto>,
    pub left: Vec<String>,
}

/// The fold of MC-MG14 §2 over the lists the window holds (pure; no I/O).
pub fn fold_dto(input: FoldInputDto) -> FoldDto {
    use psm_core::{
        domain::work::SupplierHit,
        mechanisms::work::{FoldRow, FoldTarget, fold},
    };
    let hits: Vec<SupplierHit> = input
        .hits
        .iter()
        .map(|h| SupplierHit {
            supplier_id: h.supplier_id.clone(),
            sku: h.sku.clone(),
            barcode: h.barcode.clone(),
            category: None,
            upholstery: None,
            preview: None,
        })
        .collect();
    let rows = |list: &[FoldRowDto]| -> Vec<FoldRow> {
        list.iter()
            .map(|r| FoldRow {
                sku: r.sku.clone(),
                barcode: r.barcode.clone(),
            })
            .collect()
    };
    let result = fold(&hits, &rows(&input.mac), &rows(&input.shop));
    FoldDto {
        folded: result
            .folded
            .into_iter()
            .map(|(target, hit)| FoldedRowDto {
                row_key: match target {
                    FoldTarget::Mac(i) => input.mac[i].key.clone(),
                    FoldTarget::Shop(i) => input.shop[i].key.clone(),
                },
                supplier_id: hits[hit].supplier_id.clone(),
            })
            .collect(),
        left: result
            .left
            .into_iter()
            .map(|hit| hits[hit].supplier_id.clone())
            .collect(),
    }
}

/// `items_supplier_fold` (MC-MG14 §2): which supplier hits fold into the box's Mac and shop rows.
/// The rule lives once, here in Rust; the window calls it with the three lists it holds.
#[tauri::command]
#[specta::specta]
pub async fn items_supplier_fold(input: FoldInputDto) -> Result<FoldDto, CommandError> {
    Ok(fold_dto(input))
}

/// Which image of a hit.
#[derive(Debug, Clone, Copy, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SupplierImageDto {
    Preview,
    Swatch,
}

/// `items_supplier_image` (MC-MG14 §4): the hit's preview or swatch as a `data:` URL from memory
/// (`null`: not the kept answer's query, no such image, or it could not be fetched).
#[tauri::command]
#[specta::specta]
pub async fn items_supplier_image(
    state: State<'_, AppState>,
    query: String,
    supplier_id: String,
    which: SupplierImageDto,
) -> Result<Option<String>, CommandError> {
    let which = match which {
        SupplierImageDto::Preview => ImageKind::Preview,
        SupplierImageDto::Swatch => ImageKind::Swatch,
    };
    blocking(state, move |app| {
        app.work.image(&query, &supplier_id, which)
    })
    .await
}

/// The row a picked hit folded into (`null`: none).
#[derive(Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SupplierFoldedDto {
    Item { item_id: CommandId },
    Shop { external_id: String },
}

/// A supplier hit picked in New session, with the fields the photographer confirmed (card 5).
#[derive(Deserialize, Type)]
pub struct SupplierPickInputDto {
    pub supplier_id: String,
    pub folded: Option<SupplierFoldedDto>,
    pub sku: String,
    pub title: String,
    pub item_type: String,
    pub barcode: Option<String>,
}

/// `item_pick_supplier` (MC-MG14 §3): reuse, adopt or create the item, then its supplier link
/// and barcode in one transaction. 05B's refusals as `item_create`'s.
#[tauri::command]
#[specta::specta]
pub async fn item_pick_supplier(
    state: State<'_, AppState>,
    input: SupplierPickInputDto,
) -> Result<crate::commands::items::ItemDto, CommandError> {
    let pick = psm_integrations::session_actions::SupplierPick {
        supplier_id: input.supplier_id,
        folded: input.folded.map(|f| match f {
            SupplierFoldedDto::Item { item_id } => {
                psm_integrations::session_actions::Folded::Item { item_id: item_id.0 }
            }
            SupplierFoldedDto::Shop { external_id } => {
                psm_integrations::session_actions::Folded::Shop { external_id }
            }
        }),
        sku: input.sku,
        title: input.title,
        item_type: input.item_type,
        barcode: input.barcode,
    };
    blocking(state, move |app| {
        psm_integrations::session_actions::pick_supplier(app, &pick).map(Into::into)
    })
    .await
}

// ---- MG6 (book 09D §8, MC-MG13 §4, D10): "Time on this item was wrong…" ----

/// `work_item`'s answer: whether the session's ⋯ menu offers the correction.
#[derive(Debug, Clone, Serialize, Type)]
pub struct WorkItemDto {
    pub correctable: bool,
}

/// A correction's state: `done`, `no_time`, `waking` (with `phase`), `failed`, or `idle` (none
/// asked, or not answered yet: a 5xx being retried while the dialog waits).
#[derive(Debug, Clone, Serialize, Type)]
pub struct CorrectionDto {
    pub state: String,
    pub phase: Option<String>,
}

impl From<CorrectionState> for CorrectionDto {
    fn from(v: CorrectionState) -> Self {
        let (state, phase) = match v {
            CorrectionState::Done => ("done", None),
            CorrectionState::NoTime => ("no_time", None),
            CorrectionState::Waking { phase } => ("waking", phase.and_then(snake_of)),
            CorrectionState::Failed => ("failed", None),
            CorrectionState::Idle => ("idle", None),
        };
        Self {
            state: state.into(),
            phase,
        }
    }
}

/// `work_item` (09D §8): the correction is offered when tracking is configured and Manager gave
/// a reference for the session's item.
#[tauri::command]
#[specta::specta]
pub async fn work_item(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<WorkItemDto, CommandError> {
    blocking(state, move |app| {
        app.work.work_item(session_id.0).map(|v| WorkItemDto {
            correctable: v.correctable,
        })
    })
    .await
}

/// `work_correct` (09D §8): "Mark time as wrong" pressed (`user`; may wake Manager).
#[tauri::command]
#[specta::specta]
pub async fn work_correct(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<CorrectionDto, CommandError> {
    blocking(state, move |app| {
        app.work.correct(session_id.0).map(Into::into)
    })
    .await
}

/// `work_correction_get`: the correction's state after `work_changed`.
#[tauri::command]
#[specta::specta]
pub async fn work_correction_get(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<CorrectionDto, CommandError> {
    blocking(state, move |app| {
        app.work.correction_get(session_id.0).map(Into::into)
    })
    .await
}

/// `work_correction_stop`: the dialog closed; nothing more is sent for it (MC-MG15 §2).
#[tauri::command]
#[specta::specta]
pub async fn work_correction_stop(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<(), CommandError> {
    blocking(state, move |app| app.work.correction_stop(session_id.0)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MG6·C6 (MC-MG14 §2) through the command's mapping: the row keys and supplier ids come back.
    #[test]
    fn mg6_c6a_fold_command_maps_keys() {
        let dto = fold_dto(FoldInputDto {
            hits: vec![
                FoldHitDto {
                    supplier_id: "itm_1".into(),
                    sku: Some("PSMT-01".into()),
                    barcode: Some("PSMA-01".into()),
                },
                FoldHitDto {
                    supplier_id: "itm_2".into(),
                    sku: None,
                    barcode: Some("PSMA-02".into()),
                },
                FoldHitDto {
                    supplier_id: "itm_3".into(),
                    sku: Some("PSMT-03".into()),
                    barcode: None,
                },
            ],
            mac: vec![FoldRowDto {
                key: "item-7".into(),
                sku: Some("PSMT-01".into()),
                barcode: None,
            }],
            shop: vec![FoldRowDto {
                key: "shop-p2".into(),
                sku: Some("X".into()),
                barcode: Some("PSMA-02".into()),
            }],
        });
        assert_eq!(
            serde_json::to_value(dto).unwrap(),
            serde_json::json!({
                "folded": [
                    {"row_key": "item-7", "supplier_id": "itm_1"},
                    {"row_key": "shop-p2", "supplier_id": "itm_2"},
                ],
                "left": ["itm_3"],
            })
        );
    }

    /// The patch's `null` clears a choice; an absent key leaves it (MG1·C15(a)'s "nobody").
    #[test]
    fn mg1_c15a_a_null_photographer_clears_the_choice() {
        let cleared: WorkSettingsPatch =
            serde_json::from_str::<WorkSettingsPatchDto>(r#"{"current": null}"#)
                .unwrap()
                .into();
        assert_eq!(cleared.current, Some(None));
        let untouched: WorkSettingsPatch = serde_json::from_str::<WorkSettingsPatchDto>("{}")
            .unwrap()
            .into();
        assert_eq!(untouched.current, None);
    }

    /// MG3·U4 (`plans/MG3_activity_tracker.md` C24(b), C25(a)): the tracker's commands through
    /// the IPC, over `TestApp::with_manager()` behind a transport that can be made slow.
    mod mg3 {
        use crate::{commands, state::AppState};
        use psm_core::{
            domain::work::{PauseReasonChoice, Photographer},
            services::work::WorkSettingsPatch,
        };
        use psm_integrations::work::manager::transport::{
            HttpCall, HttpReply, ManagerHttp, NetError,
        };
        use psm_testkit::fake_manager::{
            FakeManager, MANAGER_KEY, REASON, REASON_NAME, SERVER, WAKE, WORKER_A, WORKER_A_NAME,
        };
        use serde_json::{Value, json};
        use std::{
            sync::{
                Arc,
                atomic::{AtomicBool, Ordering},
            },
            time::{Duration, Instant},
        };
        use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
        use tauri::{
            ipc::{CallbackFn, InvokeBody, InvokeResponseBody},
            webview::InvokeRequest,
        };

        type W = tauri::WebviewWindow<tauri::test::MockRuntime>;

        /// The fake Manager, each call taking 2 s once `slow` is set.
        struct Slow {
            fake: Arc<FakeManager>,
            slow: AtomicBool,
        }

        impl ManagerHttp for Slow {
            fn send(&self, req: HttpCall) -> Result<HttpReply, NetError> {
                if self.slow.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_secs(2));
                }
                self.fake.send(req)
            }
        }

        fn call(w: &W, cmd: &str, args: Value) -> Result<Value, Value> {
            get_ipc_response(
                w,
                InvokeRequest {
                    cmd: cmd.into(),
                    callback: CallbackFn(0),
                    error: CallbackFn(1),
                    url: "tauri://localhost".parse().unwrap(),
                    body: InvokeBody::Json(args),
                    headers: Default::default(),
                    invoke_key: INVOKE_KEY.to_string(),
                },
            )
            .map(|body| match body {
                InvokeResponseBody::Json(s) => serde_json::from_str(&s).unwrap(),
                InvokeResponseBody::Raw(_) => panic!("raw"),
            })
        }

        struct Setup {
            _dir: tempfile::TempDir,
            _app: tauri::App<tauri::test::MockRuntime>,
            w: W,
            work: Arc<psm_core::services::work::WorkService>,
            clock: Arc<psm_testkit::clock::ManualClock>,
            events: Arc<psm_testkit::test_app::CollectingEventSink>,
            transport: Arc<Slow>,
            session: i64,
        }

        /// Configured (key, `wrk-a`, the reason, on), launched (09D §6.5), one local item
        /// `PSMT-01` with its session.
        fn setup() -> Setup {
            let mut a = psm_testkit::TestApp::with_manager().unwrap();
            let transport = Arc::new(Slow {
                fake: a.manager.clone().unwrap(),
                slow: AtomicBool::new(false),
            });
            psm_integrations::work::with_test_manager(&a.app.paths, transport.clone());
            a.kill_and_restart().unwrap();
            a.app.work.key_set(MANAGER_KEY).unwrap();
            a.app
                .work
                .save(WorkSettingsPatch {
                    server: Some(SERVER.into()),
                    wake_server: Some(WAKE.into()),
                    photographers: Some(vec![Photographer {
                        worker_id: WORKER_A.into(),
                        username: WORKER_A_NAME.into(),
                    }]),
                    current: Some(Some(WORKER_A.into())),
                    pause_reason: Some(Some(PauseReasonChoice {
                        id: REASON.into(),
                        name: REASON_NAME.into(),
                    })),
                    enabled: Some(true),
                    ..Default::default()
                })
                .unwrap();
            a.tick(5_000).unwrap();
            let (_, dto) = a
                .items()
                .create_local("PSMT-01", "PSMT-01 title", "Chair", None)
                .unwrap();
            let psm_testkit::TestApp {
                dir,
                app,
                clock,
                events,
                ..
            } = a;
            let work = app.work.clone();
            let tauri_app = mock_builder()
                .manage(AppState::new(app))
                .invoke_handler(tauri::generate_handler![
                    commands::work::work_state,
                    commands::work::work_target_report,
                    commands::work::work_input,
                    commands::work::work_continue,
                ])
                .build(mock_context(noop_assets()))
                .unwrap();
            let w = tauri::WebviewWindowBuilder::new(&tauri_app, "main", Default::default())
                .build()
                .unwrap();
            Setup {
                _dir: dir,
                _app: tauri_app,
                w,
                work,
                clock,
                events,
                transport,
                session: dto.session.id,
            }
        }

        #[test]
        fn mg3_c24b_nothing_waits_on_manager() {
            let s = setup();
            call(&s.w, "work_input", json!({})).unwrap();
            call(&s.w, "work_target_report", json!({"sessionId": s.session})).unwrap();
            s.transport.slow.store(true, Ordering::SeqCst);
            // The lane is inside a 2 s call while the window reports.
            let work = s.work.clone();
            let lane = std::thread::spawn(move || work.tick());
            std::thread::sleep(Duration::from_millis(100));
            for (cmd, args) in [
                ("work_target_report", json!({"sessionId": null})),
                ("work_input", json!({})),
                ("work_continue", json!({})),
            ] {
                let started = Instant::now();
                call(&s.w, cmd, args).unwrap();
                let took = started.elapsed();
                assert!(took < Duration::from_millis(50), "{cmd} took {took:?}");
            }
            assert!(!lane.is_finished(), "the lane was still in its call");
            lane.join().unwrap().unwrap();
        }

        #[test]
        fn mg3_c25a_state_and_event() {
            let s = setup();
            let changed = || {
                s.events
                    .0
                    .lock()
                    .unwrap()
                    .iter()
                    .filter(|e| matches!(e, psm_core::events::AppEvent::WorkChanged))
                    .count()
            };
            call(&s.w, "work_input", json!({})).unwrap();
            call(&s.w, "work_target_report", json!({"sessionId": s.session})).unwrap();
            let before = changed();
            s.clock.advance(1_000);
            s.work.tick().unwrap();
            assert_eq!(changed(), before + 1, "one event after `started`");
            assert_eq!(
                call(&s.w, "work_state", json!({})).unwrap(),
                json!({
                    "state": "tracking",
                    "sku": "PSMT-01",
                    "kind": "task",
                    "note": null,
                    "phase": null,
                    "needs_operator": false,
                    "photographer": {"worker_id": WORKER_A, "username": WORKER_A_NAME},
                })
            );
            s.clock.advance(60_000);
            s.work.tick().unwrap();
            let last = s.transport.fake.calls().last().cloned().unwrap();
            assert_eq!(
                last.body.unwrap()["intent"],
                "heartbeat",
                "the heartbeat went out"
            );
            assert_eq!(changed(), before + 1, "none after an unchanged heartbeat");
            assert_eq!(
                call(&s.w, "work_state", json!({})).unwrap()["state"],
                "tracking"
            );
        }
    }
}
