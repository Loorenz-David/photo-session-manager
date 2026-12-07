//! Thin illustrator commands over the engine the app builds (ID2; master plan illustrator §4.6).
//! Every command answers `research_unavailable` when the engine could not be built (HA4/HD5).

use std::{collections::BTreeMap, sync::Arc};

use psm_research::illustrator::api::{
    IllustrationCard, IllustrationsView, IllustratorApi, KeepResult,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};

pub(crate) fn unavailable() -> CommandError {
    CommandError {
        code: "research_unavailable".into(),
        message: "Research is not available".into(),
        data: BTreeMap::new(),
    }
}

pub(crate) fn engine(state: &State<'_, AppState>) -> Result<Arc<dyn IllustratorApi>, CommandError> {
    state
        .handles()
        .map_err(CommandError::from)?
        .illustrator
        .ok_or_else(unavailable)
}

/// Runs `op` on the engine off the async runtime (image work, the database).
async fn blocking<T: Send + 'static>(
    state: &State<'_, AppState>,
    op: impl FnOnce(&dyn IllustratorApi) -> psm_core::Result<T> + Send + 'static,
) -> Result<T, CommandError> {
    let api = engine(state)?;
    tauri::async_runtime::spawn_blocking(move || op(api.as_ref()).map_err(CommandError::from))
        .await
        .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// One card of the strip (IS1).
#[derive(Serialize, Type)]
pub struct IllustrationCardDto {
    /// `None`: the view has no illustration yet (`waiting`).
    #[specta(type = Option<specta_typescript::Number>)]
    pub illustration_id: Option<i64>,
    #[specta(type = specta_typescript::Number)]
    pub view_id: i64,
    pub name: String,
    /// The container's shooting number.
    #[specta(type = Option<specta_typescript::Number>)]
    pub shot: Option<i64>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub detail_of: Option<i64>,
    /// `waiting`, `drawing`, `to_check`, `needs_check`, `needs_points`, `out_of_date`, `failed`,
    /// `removed`.
    pub state: String,
    pub approved: bool,
    pub reason: Option<String>,
    /// The drawing's WebP file (shown through the asset protocol).
    pub webp_path: Option<String>,
    pub other_attempt: bool,
    pub unplaced: Vec<String>,
    pub corrections_today: u32,
    pub max_corrections: u32,
}

impl From<IllustrationCard> for IllustrationCardDto {
    fn from(c: IllustrationCard) -> Self {
        Self {
            illustration_id: c.illustration_id,
            view_id: c.view_id,
            name: c.name,
            shot: c.shot,
            detail_of: c.detail_of,
            state: c.state,
            approved: c.approved,
            reason: c.reason,
            webp_path: c.webp_path.map(|p| p.to_string_lossy().into_owned()),
            other_attempt: c.other_attempt,
            unplaced: c.unplaced,
            corrections_today: c.corrections_today,
            max_corrections: c.max_corrections,
        }
    }
}

/// The strip of one session (IS1): no card, no strip.
#[derive(Serialize, Type)]
pub struct IllustrationsViewDto {
    pub needs_approval: bool,
    pub cards: Vec<IllustrationCardDto>,
}

impl From<IllustrationsView> for IllustrationsViewDto {
    fn from(v: IllustrationsView) -> Self {
        Self {
            needs_approval: v.needs_approval,
            cards: v.cards.into_iter().map(Into::into).collect(),
        }
    }
}

/// What "Keep as guide" did (KG.1): `kept`, or `needs_confirm` when the view already has a
/// reference (kept at `kept_at`) and `replace` was false.
#[derive(Serialize, Type)]
pub struct KeepResultDto {
    pub kind: String,
    #[specta(type = specta_typescript::Number)]
    pub kept_at: i64,
}

impl From<KeepResult> for KeepResultDto {
    fn from(k: KeepResult) -> Self {
        match k {
            KeepResult::Kept { kept_at } => Self {
                kind: "kept".into(),
                kept_at,
            },
            KeepResult::NeedsConfirm { kept_at } => Self {
                kind: "needs_confirm".into(),
                kept_at,
            },
        }
    }
}

/// A point of a line, in the drawing's frame (0..1 each way).
#[derive(Deserialize, Type)]
pub struct PointDto {
    pub x: f64,
    pub y: f64,
}

#[tauri::command]
#[specta::specta]
pub async fn illustrations_list(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<IllustrationsViewDto, CommandError> {
    blocking(&state, move |api| api.list(session_id.0).map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_approve(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.approve(id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_unapprove(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.unapprove(id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_remove(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.remove(id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_draw(
    state: State<'_, AppState>,
    session_id: CommandId,
    view_id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.draw(session_id.0, view_id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_redraw(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.redraw(id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_cancel(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.cancel(id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_use_other(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.use_other(id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_points_set(
    state: State<'_, AppState>,
    id: CommandId,
    line_id: CommandId,
    a: PointDto,
    b: PointDto,
) -> Result<(), CommandError> {
    blocking(&state, move |api| {
        api.points_set(id.0, line_id.0, (a.x, a.y), (b.x, b.y))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_points_reset(
    state: State<'_, AppState>,
    id: CommandId,
    line_id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.points_reset(id.0, line_id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_send_back(
    state: State<'_, AppState>,
    id: CommandId,
    note: String,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.send_back(id.0, &note)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_keep_as_guide(
    state: State<'_, AppState>,
    id: CommandId,
    replace: bool,
) -> Result<KeepResultDto, CommandError> {
    blocking(&state, move |api| {
        api.keep_as_guide(id.0, replace).map(Into::into)
    })
    .await
}

/// The drawing with its lines (the `highlight` line in the highlight colour, numbers only with
/// `numbers`), as a WebP file; returns its path.
#[tauri::command]
#[specta::specta]
pub async fn illustration_render(
    state: State<'_, AppState>,
    id: CommandId,
    highlight: Option<CommandId>,
    numbers: bool,
) -> Result<String, CommandError> {
    blocking(&state, move |api| {
        api.render(id.0, highlight.map(|h| h.0), numbers)
            .map(|path| path.to_string_lossy().into_owned())
    })
    .await
}

/// The `illustrator` slot as the engine reads it (JSON text, every field filled).
#[tauri::command]
#[specta::specta]
pub async fn illustrator_settings_get(state: State<'_, AppState>) -> Result<String, CommandError> {
    let settings = engine(&state)?.settings();
    serde_json::to_string(&settings)
        .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))
}

/// Saves a patch of the `illustrator` slot (JSON text; validated first, read live, no rebuild);
/// returns the slot as the engine now reads it.
#[tauri::command]
#[specta::specta]
pub async fn illustrator_settings_save(
    state: State<'_, AppState>,
    value: String,
) -> Result<String, CommandError> {
    let api = engine(&state)?;
    let patch: serde_json::Value = serde_json::from_str(&value)
        .map_err(|e| CommandError::from(psm_core::Error::InvalidValue(e.to_string())))?;
    state.settings_set(&serde_json::json!({ "illustrator": patch }))?;
    serde_json::to_string(&api.settings())
        .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))
}
