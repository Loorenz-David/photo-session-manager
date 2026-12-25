//! Thin illustrator commands over the engine the app builds (ID2; master plan illustrator §4.6).
//! Every command answers `research_unavailable` when the engine could not be built (HA4/HD5).

use std::{collections::BTreeMap, sync::Arc};

use psm_research::illustrator::api::{
    DrawingFrameView, IllustrationCard, IllustrationsView, IllustratorApi, KeepResult, PlaceLine,
    PlaceView, StyleExample,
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
    /// `waiting`, `queued`, `drawing`, `to_check`, `needs_check`, `needs_points`, `out_of_date`,
    /// `failed`, `removed`.
    pub state: String,
    /// QS.2: with `queued`, how many runs start before it (the running run counts as one);
    /// absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub queue_before: Option<u32>,
    pub approved: bool,
    pub approved_by_publish: bool,
    pub reason: Option<String>,
    /// The drawing's WebP file (shown through the asset protocol).
    pub webp_path: Option<String>,
    pub other_attempt: bool,
    pub unplaced: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub offer_not_on_piece: Option<CardLineDto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[specta(optional)]
    pub left_out: Vec<CardLineDto>,
    pub corrections_today: u32,
    pub max_corrections: u32,
    /// ID3: the photo the view is (or will be) drawn from.
    #[specta(type = Option<specta_typescript::Number>)]
    pub source_photo_id: Option<i64>,
    /// ID3: "Drawn without style — …" for a code drawing, else `None`.
    pub style_note: Option<String>,
    /// IC4 (TP3): the photographer's valid tap on the source photo (0..1 of the whole photo);
    /// absent when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub piece_tap: Option<PointDto>,
    /// LC7 (e): `Extensions: 50 cm, 50 cm` per repeated-parts line with entries, in order;
    /// absent when there is none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[specta(optional)]
    pub captions: Vec<String>,
    /// UCm SC.5: the photo the owner chose for this view while the choice is in force; absent
    /// when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(optional, type = Option<specta_typescript::Number>)]
    pub chosen_photo_id: Option<i64>,
}

#[derive(Serialize, Type)]
pub struct CardLineDto {
    #[specta(type = specta_typescript::Number)]
    pub line_id: i64,
    pub name: String,
}

impl From<psm_research::illustrator::api::CardLine> for CardLineDto {
    fn from(line: psm_research::illustrator::api::CardLine) -> Self {
        Self {
            line_id: line.line_id,
            name: line.name,
        }
    }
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
            queue_before: c.queue_before,
            approved: c.approved,
            approved_by_publish: c.approved_by_publish,
            reason: c.reason,
            webp_path: c.webp_path.map(|p| p.to_string_lossy().into_owned()),
            other_attempt: c.other_attempt,
            unplaced: c.unplaced,
            offer_not_on_piece: c.offer_not_on_piece.map(Into::into),
            left_out: c.left_out.into_iter().map(Into::into).collect(),
            corrections_today: c.corrections_today,
            max_corrections: c.max_corrections,
            source_photo_id: c.source_photo_id,
            style_note: c.style_note,
            piece_tap: c.piece_tap.map(|(x, y)| PointDto { x, y }),
            captions: c.captions,
            chosen_photo_id: c.chosen_photo_id,
        }
    }
}

/// The strip of one session (IS1): no card, no strip.
#[derive(Serialize, Type)]
pub struct IllustrationsViewDto {
    pub needs_approval: bool,
    /// ID3: the session's item type (empty without an item).
    pub item_type: String,
    pub cards: Vec<IllustrationCardDto>,
}

impl From<IllustrationsView> for IllustrationsViewDto {
    fn from(v: IllustrationsView) -> Self {
        Self {
            needs_approval: v.needs_approval,
            item_type: v.item_type,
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
#[derive(Serialize, Deserialize, Type, Clone, Copy)]
pub struct PointDto {
    pub x: f64,
    pub y: f64,
}

/// ID3 (08D §7.2): one line of a view for Place points; `a`/`b` are `null` while unplaced.
#[derive(Serialize, Type)]
pub struct PlaceLineDto {
    #[specta(type = specta_typescript::Number)]
    pub line_id: i64,
    /// The dimension's name (never a value).
    pub name: String,
    /// `top`, `bottom`, `left`, `right`.
    pub side: String,
    /// `straight` or `aligned`.
    pub direction: String,
    pub a: Option<PointDto>,
    pub b: Option<PointDto>,
    /// `rule`, `model`, `human`; `null` while unplaced.
    pub origin: Option<String>,
    /// LC7 (b): the part (1-based) of a repeated-parts line; `null` for any other line.
    pub part: Option<u32>,
}

impl From<PlaceLine> for PlaceLineDto {
    fn from(l: PlaceLine) -> Self {
        let point = |(x, y): (f64, f64)| PointDto { x, y };
        Self {
            line_id: l.line_id,
            name: l.name,
            side: l.side,
            direction: l.direction,
            a: l.a.map(point),
            b: l.b.map(point),
            origin: l.origin,
            part: l.part,
        }
    }
}

/// ID3 (08D §7.2): the drawing layer alone (the frame points are normalised to) and the lines.
#[derive(Serialize, Type)]
pub struct PlaceViewDto {
    pub drawing_path: String,
    pub width: u32,
    pub height: u32,
    pub lines: Vec<PlaceLineDto>,
}

impl From<PlaceView> for PlaceViewDto {
    fn from(v: PlaceView) -> Self {
        Self {
            drawing_path: v.drawing_path.to_string_lossy().into_owned(),
            width: v.width,
            height: v.height,
            lines: v.lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// FR (UCe, master plan §4.4): a drawing's framing (`CompositionValues` JSON, `null` without
/// one) and the unframed drawing layer the framing tool shows, with its size.
#[derive(Serialize, Type)]
pub struct DrawingFrameDto {
    pub framing: Option<String>,
    pub width: u32,
    pub height: u32,
    pub drawing_path: String,
}

impl From<DrawingFrameView> for DrawingFrameDto {
    fn from(v: DrawingFrameView) -> Self {
        Self {
            framing: v.framing,
            width: v.width,
            height: v.height,
            drawing_path: v.drawing_path.to_string_lossy().into_owned(),
        }
    }
}

/// ID3 (§4.5): a house-style example: its name and the file the screen shows.
#[derive(Serialize, Type)]
pub struct StyleExampleDto {
    pub sha: String,
    pub path: String,
}

impl From<StyleExample> for StyleExampleDto {
    fn from(e: StyleExample) -> Self {
        Self {
            sha: e.sha,
            path: e.path.to_string_lossy().into_owned(),
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn illustrations_list(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<IllustrationsViewDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    if app.illustrator.is_none() {
        return Err(unavailable());
    }
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::views::drawings(&app, session_id.0)
            .map(Into::into)
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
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

/// UCm SC.1: the owner's shot for one view, drawn at once by Draw's rule.
#[tauri::command]
#[specta::specta]
pub async fn illustration_shot_choose(
    state: State<'_, AppState>,
    session_id: CommandId,
    view_id: CommandId,
    photo_id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| {
        api.shot_choose(session_id.0, view_id.0, photo_id.0)
    })
    .await
}

/// UCm SC.3: Back to shot N — drops the view's chosen shot; the view follows its container.
#[tauri::command]
#[specta::specta]
pub async fn illustration_shot_follow(
    state: State<'_, AppState>,
    session_id: CommandId,
    view_id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.shot_follow(session_id.0, view_id.0)).await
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

/// ID3: cancel the first drawing of a view (no illustration yet): the open runs of the
/// session's source photo.
#[tauri::command]
#[specta::specta]
pub async fn illustration_cancel_source(
    state: State<'_, AppState>,
    session_id: CommandId,
    photo_id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| {
        api.cancel_source(session_id.0, photo_id.0)
    })
    .await
}

/// ID3 (08D §7.2): what Place points shows for an illustration.
#[tauri::command]
#[specta::specta]
pub async fn illustration_points_get(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<PlaceViewDto, CommandError> {
    blocking(&state, move |api| api.points_get(id.0).map(Into::into)).await
}

/// ID3 (KG.2): a view's kept reference drawing with its kept lines, no numbers; returns the
/// WebP's path.
#[tauri::command]
#[specta::specta]
pub async fn illustration_reference_render(
    state: State<'_, AppState>,
    view_id: CommandId,
    highlight: Option<CommandId>,
) -> Result<String, CommandError> {
    blocking(&state, move |api| {
        api.reference_render(view_id.0, highlight.map(|h| h.0))
            .map(|path| path.to_string_lossy().into_owned())
    })
    .await
}

/// ID3 (§4.5): stores an image file (PNG or JPEG) as a house-style example; returns its name.
/// The caller saves the name into `style.examples`.
#[tauri::command]
#[specta::specta]
pub async fn illustrator_example_add(
    state: State<'_, AppState>,
    path: String,
) -> Result<String, CommandError> {
    blocking(&state, move |api| {
        api.example_add(std::path::Path::new(&path))
    })
    .await
}

/// ID3 (§4.5): the saved house-style examples with the file the screen shows.
#[tauri::command]
#[specta::specta]
pub async fn illustrator_examples(
    state: State<'_, AppState>,
) -> Result<Vec<StyleExampleDto>, CommandError> {
    blocking(&state, move |api| {
        api.examples()
            .map(|list| list.into_iter().map(Into::into).collect())
    })
    .await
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
    part: Option<u32>,
    a: PointDto,
    b: PointDto,
) -> Result<(), CommandError> {
    blocking(&state, move |api| {
        api.points_set(id.0, line_id.0, part, (a.x, a.y), (b.x, b.y))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_points_reset(
    state: State<'_, AppState>,
    id: CommandId,
    line_id: CommandId,
    part: Option<u32>,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.points_reset(id.0, line_id.0, part)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_not_on_piece(
    state: State<'_, AppState>,
    id: CommandId,
    line_id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.not_on_piece(id.0, line_id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn illustration_show_again(
    state: State<'_, AppState>,
    id: CommandId,
    line_id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.show_again(id.0, line_id.0)).await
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

/// IC4 (TP2): redraw from the object at `(x, y)` on the source photo (0..1 of the whole photo),
/// as a correction; the note is optional.
#[tauri::command]
#[specta::specta]
pub async fn illustration_tap_piece(
    state: State<'_, AppState>,
    id: CommandId,
    x: f64,
    y: f64,
    note: Option<String>,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.tap_piece(id.0, x, y, note)).await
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

/// FR (UCe, 08D §28.5): the drawing's framing and its unframed layer (the framing tool).
#[tauri::command]
#[specta::specta]
pub async fn illustration_frame_get(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<DrawingFrameDto, CommandError> {
    blocking(&state, move |api| api.frame_get(id.0).map(Into::into)).await
}

/// FR.1–FR.2: stores a framing (JSON of `CompositionValues`, kind `normal`) on the drawing and
/// recomposes it once, no call; `invalid_value` when it does not fit the drawing.
#[tauri::command]
#[specta::specta]
pub async fn illustration_frame_set(
    state: State<'_, AppState>,
    id: CommandId,
    framing: String,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.frame_set(id.0, &framing)).await
}

/// FR.3: clears the drawing's framing and recomposes it once, no call.
#[tauri::command]
#[specta::specta]
pub async fn illustration_frame_clear(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<(), CommandError> {
    blocking(&state, move |api| api.frame_clear(id.0)).await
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

/// DS9 (MC-DI11): a published session Redo left as it was, with what it needs.
#[derive(Serialize, Type)]
pub struct RedoAttentionDto {
    #[specta(type = specta_typescript::Number)]
    pub session_id: i64,
    /// The item's title, its type when it has none.
    pub title: String,
    /// One text per view, `<view>: <what it needs>`; or one for the session as a whole.
    pub needs: Vec<String>,
}

/// DS9 (MC-DI11): Redo published drawings, running or its last pass of this start of the app;
/// `redone` plus the attention list is how many of `total` are done.
#[derive(Serialize, Type)]
pub struct RedoStatusDto {
    pub running: bool,
    pub total: u32,
    pub redone: u32,
    pub attention: Vec<RedoAttentionDto>,
}

/// DS9 (MC-DI11): starts Redo published drawings; nothing while it runs.
#[tauri::command]
#[specta::specta]
pub async fn illustrator_redo_published(state: State<'_, AppState>) -> Result<(), CommandError> {
    blocking(&state, |api| api.redo_published()).await
}

/// DS9 (MC-DI11): the pass's progress and the sessions that need attention.
#[tauri::command]
#[specta::specta]
pub async fn illustrator_redo_status(
    state: State<'_, AppState>,
) -> Result<RedoStatusDto, CommandError> {
    let status = blocking(&state, |api| api.redo_status()).await?;
    Ok(RedoStatusDto {
        running: status.running,
        total: status.total as u32,
        redone: status.redone as u32,
        attention: status
            .attention
            .into_iter()
            .map(|entry| RedoAttentionDto {
                session_id: entry.session_id,
                title: entry.title,
                needs: entry.needs,
            })
            .collect(),
    })
}

/// ID4 (PB.2): what Settings → Shopify shows beside the dimension drawings key.
#[derive(Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum DrawingsFieldStatusDto {
    /// No key set: no pill.
    Unset,
    /// "Found".
    Found,
    /// "Not found in the shop".
    Missing,
    /// "Not a file list".
    NotFileList,
}

/// ID4 (PB.2): the dimension drawings field's status from the shop's stored definitions (no
/// request to the shop; `unset` without an integration or a key).
#[tauri::command]
#[specta::specta]
pub async fn dimension_drawings_field_status(
    state: State<'_, AppState>,
) -> Result<DrawingsFieldStatusDto, CommandError> {
    use psm_core::services::health::{DrawingsFieldStatus, dimension_drawings_field_status};
    let handles = state.handles().map_err(CommandError::from)?;
    let status =
        dimension_drawings_field_status(handles.store.as_ref(), handles.commerce.as_deref())
            .map_err(CommandError::from)?;
    Ok(match status {
        DrawingsFieldStatus::Unset => DrawingsFieldStatusDto::Unset,
        DrawingsFieldStatus::Found => DrawingsFieldStatusDto::Found,
        DrawingsFieldStatus::Missing => DrawingsFieldStatusDto::Missing,
        DrawingsFieldStatus::NotFileList => DrawingsFieldStatusDto::NotFileList,
    })
}

#[cfg(test)]
mod cr37_tests {
    use super::*;
    use psm_research::illustrator::api::CardLine;

    fn card(offer_not_on_piece: Option<CardLine>, left_out: Vec<CardLine>) -> IllustrationCard {
        IllustrationCard {
            illustration_id: Some(21),
            view_id: 3,
            name: "Front".into(),
            shot: Some(1),
            detail_of: None,
            state: "needs_points".into(),
            queue_before: None,
            approved: false,
            approved_by_publish: false,
            reason: None,
            webp_path: None,
            other_attempt: false,
            unplaced: vec![],
            offer_not_on_piece,
            left_out,
            corrections_today: 0,
            max_corrections: 2,
            source_photo_id: Some(1),
            style_note: None,
            piece_tap: None,
            captions: vec![],
            chosen_photo_id: None,
        }
    }

    #[test]
    fn cr37_c9a_bindings_invoke_the_two_commands() {
        let bindings = include_str!("../../../src/services/bindings.ts");
        assert!(bindings.contains(
            "illustrationNotOnPiece: (id: CommandId, lineId: CommandId) => typedError<null, CommandError>(__TAURI_INVOKE(\"illustration_not_on_piece\", { id, lineId }))"
        ));
        assert!(bindings.contains(
            "illustrationShowAgain: (id: CommandId, lineId: CommandId) => typedError<null, CommandError>(__TAURI_INVOKE(\"illustration_show_again\", { id, lineId }))"
        ));
    }

    #[test]
    fn cr37_c9b_card_line_wire_shape_and_absence() {
        let with_lines = serde_json::to_value(IllustrationCardDto::from(card(
            Some(CardLine {
                line_id: 5,
                name: "Leg gap".into(),
            }),
            vec![CardLine {
                line_id: 6,
                name: "Shelf height".into(),
            }],
        )))
        .unwrap();
        assert_eq!(
            with_lines["offer_not_on_piece"],
            serde_json::json!({"line_id":5,"name":"Leg gap"})
        );
        assert_eq!(
            with_lines["left_out"],
            serde_json::json!([{"line_id":6,"name":"Shelf height"}])
        );
        let without_lines =
            serde_json::to_value(IllustrationCardDto::from(card(None, vec![]))).unwrap();
        assert!(without_lines.get("offer_not_on_piece").is_none());
        assert!(without_lines.get("left_out").is_none());
    }
}
