//! Views setup commands. Reads and edits use the same guide and illustrator as the older editor.
use crate::{
    commands::{
        dimension_guide::{DimensionGuideDto, GuideSetViewDto},
        illustrations::unavailable,
        items::{CommandError, CommandId},
    },
    state::AppState,
};
use psm_core::{
    domain::dimension_guide::{
        Confirmed, DraftKind, DraftPatch, DraftState, LineDraft, LinePlacement, LineSide, NewDraft,
        SetupEnd, ViewExample,
    },
    events::AppEvent,
    ports::events::EventSink,
    services::dimension_guide::DimensionGuideService,
};
use psm_research::illustrator::{
    api::IllustratorApi,
    setup::{
        Crossing, ExampleLine, ExampleOutline, ExampleSourceOption, RuleDraft, TryCandidate,
        TryResult,
    },
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

fn invalid(e: impl std::fmt::Display) -> CommandError {
    CommandError::from(psm_core::Error::InvalidValue(e.to_string()))
}
fn engine(state: &State<'_, AppState>) -> Result<std::sync::Arc<dyn IllustratorApi>, CommandError> {
    state
        .handles()
        .map_err(CommandError::from)?
        .illustrator
        .ok_or_else(unavailable)
}
fn word<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, CommandError> {
    serde_json::from_value(serde_json::Value::String(s.into())).map_err(invalid)
}
fn string<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

#[derive(Clone, Serialize, Deserialize, Type)]
pub struct EndDto {
    pub x: f64,
    pub y: f64,
    pub words: Option<String>,
}
impl From<SetupEnd> for EndDto {
    fn from(v: SetupEnd) -> Self {
        Self {
            x: v.x,
            y: v.y,
            words: v.words,
        }
    }
}
impl From<EndDto> for SetupEnd {
    fn from(v: EndDto) -> Self {
        Self {
            x: v.x,
            y: v.y,
            words: v.words,
        }
    }
}
#[derive(Serialize, Type)]
pub struct EndsDto {
    pub a: EndDto,
    pub b: EndDto,
}
#[derive(Serialize, Type)]
pub struct ViewExampleDto {
    #[specta(type=specta_typescript::Number)]
    pub view_id: i64,
    #[specta(type=specta_typescript::Number)]
    pub container_id: i64,
    pub state: String,
    pub drawing_sha: Option<String>,
    pub source: Option<String>,
    pub reason: Option<String>,
    #[specta(type=Option<specta_typescript::Number>)]
    pub run_id: Option<i64>,
    #[specta(type=specta_typescript::Number)]
    pub updated_at: i64,
    /// The ready drawing's file, for the Views page's canvas (VA3b); `None` unless `ready`.
    pub drawing_path: Option<String>,
}
impl ViewExampleDto {
    /// The row with its ready drawing's file.
    fn with_path(row: ViewExample, api: &dyn IllustratorApi) -> Result<Self, psm_core::Error> {
        let path = api.example_path(row.view_id, row.container_id)?;
        let mut dto = Self::from(row);
        dto.drawing_path = path.map(|p| p.to_string_lossy().into_owned());
        Ok(dto)
    }
}
impl From<ViewExample> for ViewExampleDto {
    fn from(v: ViewExample) -> Self {
        Self {
            view_id: v.view_id,
            container_id: v.container_id,
            state: string(&v.state),
            drawing_sha: v.drawing_sha,
            source: v.source.map(|v| string(&v)),
            reason: v.reason,
            run_id: v.run_id,
            updated_at: v.updated_at,
            drawing_path: None,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Type)]
pub struct ExampleSourceDto {
    pub kind: String,
    #[specta(type=Option<specta_typescript::Number>)]
    pub illustration_id: Option<i64>,
    pub sku: Option<String>,
    pub label: String,
}
impl From<ExampleSourceOption> for ExampleSourceDto {
    fn from(v: ExampleSourceOption) -> Self {
        Self {
            kind: string(&v.kind),
            illustration_id: v.illustration_id,
            sku: v.sku,
            label: v.label,
        }
    }
}
impl TryFrom<ExampleSourceDto> for ExampleSourceOption {
    type Error = CommandError;
    fn try_from(v: ExampleSourceDto) -> Result<Self, Self::Error> {
        Ok(Self {
            kind: word(&v.kind)?,
            illustration_id: v.illustration_id,
            sku: v.sku,
            label: v.label,
        })
    }
}
#[derive(Serialize, Type)]
pub struct OutlineDto {
    pub width: u32,
    pub height: u32,
    pub rows: Vec<Vec<[u32; 2]>>,
}
impl From<ExampleOutline> for OutlineDto {
    fn from(v: ExampleOutline) -> Self {
        Self {
            width: v.width,
            height: v.height,
            rows: v.rows,
        }
    }
}
#[derive(Serialize, Type)]
pub struct ExampleLineDto {
    #[specta(type=specta_typescript::Number)]
    pub line_id: i64,
    #[specta(type=specta_typescript::Number)]
    pub dimension_id: i64,
    pub name: String,
    pub rule: String,
    pub kind: String,
    pub ends: Option<EndsDto>,
    pub origin: String,
}
impl From<ExampleLine> for ExampleLineDto {
    fn from(v: ExampleLine) -> Self {
        Self {
            line_id: v.line_id,
            dimension_id: v.dimension_id,
            name: v.name,
            rule: serde_json::to_value(&v.rule)
                .ok()
                .and_then(|v| v["rule"].as_str().map(str::to_owned))
                .unwrap_or_default(),
            kind: v.kind,
            ends: v.ends.map(|e| EndsDto {
                a: e.a.into(),
                b: e.b.into(),
            }),
            origin: v.origin,
        }
    }
}
#[derive(Serialize, Type)]
pub struct TryCandidateDto {
    #[specta(type=specta_typescript::Number)]
    pub illustration_id: i64,
    #[specta(type=specta_typescript::Number)]
    pub session_id: i64,
    pub sku: String,
    pub name: String,
    pub drawing: String,
}
impl From<TryCandidate> for TryCandidateDto {
    fn from(v: TryCandidate) -> Self {
        Self {
            illustration_id: v.illustration_id,
            session_id: v.session_id,
            sku: v.sku,
            name: v.name,
            drawing: v.drawing.to_string_lossy().into_owned(),
        }
    }
}
#[derive(Serialize, Type)]
pub struct TryLineDto {
    #[specta(type=specta_typescript::Number)]
    pub line_id: i64,
    pub name: String,
    pub a: Option<EndDto>,
    pub b: Option<EndDto>,
    pub found: bool,
}
/// XG8 (CR40): two lines that cross on a drawing; `side` is `"top"`, `"bottom"`, `"left"` or
/// `"right"` when another side would shorten `first`'s guide lines.
#[derive(Serialize, Type)]
pub struct CrossingDto {
    #[specta(type=specta_typescript::Number)]
    pub first: i64,
    #[specta(type=specta_typescript::Number)]
    pub second: i64,
    pub first_name: String,
    pub second_name: String,
    pub side: Option<String>,
}
impl From<Crossing> for CrossingDto {
    fn from(v: Crossing) -> Self {
        Self {
            first: v.first,
            second: v.second,
            first_name: v.first_name,
            second_name: v.second_name,
            side: v.side.and_then(|side| {
                serde_json::to_value(side)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
            }),
        }
    }
}
#[derive(Serialize, Type)]
pub struct TryResultDto {
    #[specta(type=specta_typescript::Number)]
    pub illustration_id: i64,
    pub path: String,
    pub lines: Vec<TryLineDto>,
    pub crossings: Vec<CrossingDto>,
}
impl From<TryResult> for TryResultDto {
    fn from(v: TryResult) -> Self {
        Self {
            illustration_id: v.illustration_id,
            path: v.path.to_string_lossy().into_owned(),
            lines: v
                .lines
                .into_iter()
                .map(|l| TryLineDto {
                    line_id: l.line_id,
                    name: l.name,
                    a: l.a.map(Into::into),
                    b: l.b.map(Into::into),
                    found: l.found,
                })
                .collect(),
            crossings: v.crossings.into_iter().map(Into::into).collect(),
        }
    }
}
#[derive(Serialize, Type)]
pub struct LineDraftDto {
    #[specta(type=specta_typescript::Number)]
    pub id: i64,
    #[specta(type=specta_typescript::Number)]
    pub view_id: i64,
    #[specta(type=Option<specta_typescript::Number>)]
    pub set_id: Option<i64>,
    #[specta(type=Option<specta_typescript::Number>)]
    pub line_id: Option<i64>,
    #[specta(type=Option<specta_typescript::Number>)]
    pub dimension_id: Option<i64>,
    #[specta(type=Vec<specta_typescript::Number>)]
    pub sum_of: Vec<i64>,
    pub kind: String,
    pub placement: String,
    pub side: String,
    pub beside: bool,
    pub a: EndDto,
    pub b: EndDto,
    pub state: String,
    pub sentence: Option<String>,
    pub question: Option<String>,
    pub add_field: Option<String>,
    pub part: Option<String>,
    pub reason: Option<String>,
    pub history: String,
    #[specta(type=specta_typescript::Number)]
    pub created_at: i64,
}

#[derive(Serialize, Type)]
pub struct AssistantStatusDto {
    pub available: bool,
    pub reason: Option<String>,
}

#[derive(Deserialize, Type)]
pub struct SetupAnswerDto {
    pub choice: Option<String>,
    pub text: Option<String>,
}
impl From<LineDraft> for LineDraftDto {
    fn from(v: LineDraft) -> Self {
        Self {
            id: v.id,
            view_id: v.view_id,
            set_id: v.set_id,
            line_id: v.line_id,
            dimension_id: v.dimension_id,
            sum_of: v.sum_of,
            kind: string(&v.kind),
            placement: string(&v.placement),
            side: string(&v.side),
            beside: v.beside,
            a: v.a.into(),
            b: v.b.into(),
            state: string(&v.state),
            sentence: v.sentence,
            question: v.question.and_then(|v| serde_json::to_string(&v).ok()),
            add_field: v.add_field,
            part: v.part,
            reason: v.reason,
            history: serde_json::to_string(&v.history).unwrap_or_default(),
            created_at: v.created_at,
        }
    }
}
#[derive(Deserialize, Type)]
pub struct NewDraftDto {
    #[specta(type=Option<specta_typescript::Number>)]
    pub line_id: Option<i64>,
    #[specta(type=Option<specta_typescript::Number>)]
    pub dimension_id: Option<i64>,
    #[specta(type=Vec<specta_typescript::Number>)]
    pub sum_of: Vec<i64>,
    pub kind: String,
    pub placement: String,
    pub side: String,
    /// BE9 (d): absent reads false (a client from before CR39 sends none).
    #[serde(default)]
    pub beside: bool,
    pub a: EndDto,
    pub b: EndDto,
    pub part: Option<String>,
}
/// A present key replaces the value, `null` included (clears it); an absent key keeps it.
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}
#[derive(Deserialize, Type)]
pub struct DraftPatchDto {
    #[serde(default, deserialize_with = "present")]
    #[specta(type=Option<Option<specta_typescript::Number>>)]
    pub dimension_id: Option<Option<i64>>,
    #[specta(type=Option<Vec<specta_typescript::Number>>)]
    pub sum_of: Option<Vec<i64>>,
    pub kind: Option<String>,
    pub placement: Option<String>,
    pub side: Option<String>,
    pub beside: Option<bool>,
    pub a: Option<EndDto>,
    pub b: Option<EndDto>,
    pub state: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type=Option<Option<String>>)]
    pub part: Option<Option<String>>,
}
#[derive(Serialize, Type)]
pub struct ConfirmedDto {
    pub guide: DimensionGuideDto,
    pub set_view: Option<GuideSetViewDto>,
    #[specta(type=specta_typescript::Number)]
    pub line_id: i64,
}
impl From<Confirmed> for ConfirmedDto {
    fn from(v: Confirmed) -> Self {
        Self {
            guide: v.guide.into(),
            set_view: v.set_view.map(Into::into),
            line_id: v.line_id,
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn view_example_get(
    state: State<'_, AppState>,
    view_id: CommandId,
    container_id: CommandId,
) -> Result<Option<ViewExampleDto>, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        api.example_get(view_id.0, container_id.0)
            .and_then(|row| {
                row.map(|row| ViewExampleDto::with_path(row, api.as_ref()))
                    .transpose()
            })
            .map_err(CommandError::from)
    })
    .await
    .map_err(invalid)?
}
#[tauri::command]
#[specta::specta]
pub async fn view_example_sources(
    state: State<'_, AppState>,
    item_type: String,
    view_id: Option<CommandId>,
    container_id: CommandId,
) -> Result<Vec<ExampleSourceDto>, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        api.example_sources(&item_type, view_id.map(|v| v.0), container_id.0)
            .map(|v| v.into_iter().map(Into::into).collect())
            .map_err(CommandError::from)
    })
    .await
    .map_err(invalid)?
}
#[tauri::command]
#[specta::specta]
pub async fn view_example_make(
    state: State<'_, AppState>,
    view_id: CommandId,
    container_id: CommandId,
) -> Result<ViewExampleDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    let api = app.illustrator.clone().ok_or_else(unavailable)?;
    let events = app.events.clone();
    let (view_id, container_id) = (view_id.0, container_id.0);
    let begin = tauri::async_runtime::spawn_blocking({
        let api = api.clone();
        move || {
            api.example_begin(view_id, container_id)
                .map_err(CommandError::from)
        }
    })
    .await
    .map_err(invalid)??;
    if begin.state == psm_core::domain::dimension_guide::ExampleState::Generating {
        // EX.5: the paid part runs after the command has answered `generating`; the window hears the end.
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(e) = api.example_finish(view_id, container_id) {
                tracing::warn!(
                    "view_setup.example view={view_id} shot={container_id} finish failed: {e}"
                );
            }
            events.emit(AppEvent::GuideExampleChanged {
                view_id,
                container_id,
            });
        });
    } else {
        events.emit(AppEvent::GuideExampleChanged {
            view_id,
            container_id,
        });
    }
    Ok(begin.into())
}
#[tauri::command]
#[specta::specta]
pub async fn view_example_use(
    state: State<'_, AppState>,
    view_id: CommandId,
    container_id: CommandId,
    source: ExampleSourceDto,
) -> Result<ViewExampleDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    let api = app.illustrator.clone().ok_or_else(unavailable)?;
    let source = source.try_into()?;
    tauri::async_runtime::spawn_blocking(move || {
        let row = api.example_use(view_id.0, container_id.0, &source)?;
        app.events.emit(AppEvent::GuideExampleChanged {
            view_id: row.view_id,
            container_id: row.container_id,
        });
        ViewExampleDto::with_path(row, api.as_ref())
    })
    .await
    .map_err(invalid)?
    .map_err(CommandError::from)
}
#[tauri::command]
#[specta::specta]
pub async fn view_example_outline(
    state: State<'_, AppState>,
    view_id: CommandId,
    container_id: CommandId,
) -> Result<OutlineDto, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        api.example_outline_for(view_id.0, container_id.0)
            .and_then(|v| v.ok_or_else(|| psm_core::Error::NotFound("ready example".into())))
            .map(Into::into)
            .map_err(CommandError::from)
    })
    .await
    .map_err(invalid)?
}
#[tauri::command]
#[specta::specta]
pub async fn view_lines_on_example(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
) -> Result<Vec<ExampleLineDto>, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        api.lines_on_example(view_id.0, set_id.map(|v| v.0))
            .map(|v| v.into_iter().map(Into::into).collect())
            .map_err(CommandError::from)
    })
    .await
    .map_err(invalid)?
}
/// XG8 (c) (CR40): the lines that cross on the view's ready example drawing (a read; no call).
#[tauri::command]
#[specta::specta]
pub async fn view_example_crossings(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
) -> Result<Vec<CrossingDto>, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        api.example_crossings(view_id.0, set_id.map(|v| v.0))
            .map(|v| v.into_iter().map(Into::into).collect())
            .map_err(CommandError::from)
    })
    .await
    .map_err(invalid)?
}
#[tauri::command]
#[specta::specta]
pub async fn view_try_candidates(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
) -> Result<Vec<TryCandidateDto>, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        api.try_candidates(view_id.0, set_id.map(|v| v.0))
            .map(|v| v.into_iter().map(Into::into).collect())
            .map_err(CommandError::from)
    })
    .await
    .map_err(invalid)?
}
#[tauri::command]
#[specta::specta]
pub async fn view_try_on(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
    illustration_ids: Vec<CommandId>,
) -> Result<Vec<TryResultDto>, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        api.try_on(
            view_id.0,
            set_id.map(|v| v.0),
            &illustration_ids
                .into_iter()
                .map(|v| v.0)
                .collect::<Vec<_>>(),
        )
        .map(|v| v.into_iter().map(Into::into).collect())
        .map_err(|e| match &e {
            psm_core::Error::InvalidValue(reason)
                if matches!(reason.as_str(), "no_key" | "day_limit" | "offline") =>
            {
                CommandError {
                    code: reason.clone(),
                    message: e.to_string(),
                    data: Default::default(),
                }
            }
            _ => CommandError::from(e),
        })
    })
    .await
    .map_err(invalid)?
}
#[tauri::command]
#[specta::specta]
pub async fn view_example_render(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
    highlight: Option<CommandId>,
) -> Result<String, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        api.example_render(view_id.0, set_id.map(|v| v.0), highlight.map(|v| v.0))
            .map(|p| p.to_string_lossy().into_owned())
            .map_err(CommandError::from)
    })
    .await
    .map_err(invalid)?
}
#[tauri::command]
#[specta::specta]
pub async fn view_drafts(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
) -> Result<Vec<LineDraftDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    if app.illustrator.is_none() {
        return Err(unavailable());
    }
    tauri::async_runtime::spawn_blocking(move || {
        DimensionGuideService::new(app.store.as_ref())
            .drafts(view_id.0, set_id.map(|v| v.0))
            .map(|v| v.into_iter().map(Into::into).collect())
            .map_err(CommandError::from)
    })
    .await
    .map_err(invalid)?
}
#[tauri::command]
#[specta::specta]
pub async fn view_draft_add(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
    draft: NewDraftDto,
) -> Result<LineDraftDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    if app.illustrator.is_none() {
        return Err(unavailable());
    }
    let new = NewDraft {
        view_id: view_id.0,
        set_id: set_id.map(|v| v.0),
        line_id: draft.line_id,
        dimension_id: draft.dimension_id,
        sum_of: draft.sum_of,
        kind: word::<DraftKind>(&draft.kind)?,
        placement: word::<LinePlacement>(&draft.placement)?,
        side: word::<LineSide>(&draft.side)?,
        beside: draft.beside,
        a: draft.a.into(),
        b: draft.b.into(),
        part: draft.part,
    };
    tauri::async_runtime::spawn_blocking(move || {
        let row = DimensionGuideService::new(app.store.as_ref()).draft_add(new)?;
        app.events.emit(AppEvent::GuideDraftsChanged {
            view_id: row.view_id,
        });
        Ok::<_, psm_core::Error>(row.into())
    })
    .await
    .map_err(invalid)?
    .map_err(CommandError::from)
}
#[tauri::command]
#[specta::specta]
pub async fn view_draft_update(
    state: State<'_, AppState>,
    id: CommandId,
    patch: DraftPatchDto,
) -> Result<LineDraftDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    if app.illustrator.is_none() {
        return Err(unavailable());
    }
    let patch = DraftPatch {
        dimension_id: patch.dimension_id,
        sum_of: patch.sum_of,
        kind: patch.kind.as_deref().map(word).transpose()?,
        placement: patch.placement.as_deref().map(word).transpose()?,
        side: patch.side.as_deref().map(word).transpose()?,
        beside: patch.beside,
        a: patch.a.map(Into::into),
        b: patch.b.map(Into::into),
        state: patch.state.as_deref().map(word::<DraftState>).transpose()?,
        part: patch.part,
    };
    tauri::async_runtime::spawn_blocking(move || {
        let row = DimensionGuideService::new(app.store.as_ref()).draft_update(id.0, patch)?;
        app.events.emit(AppEvent::GuideDraftsChanged {
            view_id: row.view_id,
        });
        Ok::<_, psm_core::Error>(row.into())
    })
    .await
    .map_err(invalid)?
    .map_err(CommandError::from)
}
#[tauri::command]
#[specta::specta]
pub async fn view_draft_remove(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    if app.illustrator.is_none() {
        return Err(unavailable());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let service = DimensionGuideService::new(app.store.as_ref());
        let row = service.draft_get(id.0)?;
        service.draft_remove(id.0)?;
        app.events.emit(AppEvent::GuideDraftsChanged {
            view_id: row.view_id,
        });
        Ok::<_, psm_core::Error>(())
    })
    .await
    .map_err(invalid)?
    .map_err(CommandError::from)
}
fn rule_draft(
    row: &LineDraft,
    guide: &psm_core::domain::dimension_guide::DimensionGuide,
) -> RuleDraft {
    let name = row
        .dimension_id
        .and_then(|id| guide.dimensions.iter().find(|d| d.id == id))
        .map(|d| d.label.clone().unwrap_or_else(|| d.attribute_key.clone()));
    RuleDraft {
        a: row.a.clone(),
        b: row.b.clone(),
        kind: string(&row.kind),
        placement: row.placement,
        side: row.side,
        part: row.part.clone(),
        dimension_name: name,
    }
}
pub(crate) fn emit_confirmation(row: &LineDraft, line_id: i64, rule: &str) {
    let proposed = row.last_proposal.is_some();
    let changed = row.last_proposal.as_ref().is_some_and(|last| {
        *last != psm_core::domain::dimension_guide::DraftProposal::from_draft(row)
    });
    tracing::info!(target:"psm::illustrator", "view_setup.confirmed view={} line={} rule={} proposed={} changed={}",
        row.view_id, line_id, rule, proposed, changed);
}
#[tauri::command]
#[specta::specta]
pub async fn view_draft_confirm(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<ConfirmedDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    let api = app.illustrator.clone().ok_or_else(unavailable)?;
    tauri::async_runtime::spawn_blocking(move || {
        let service = DimensionGuideService::new(app.store.as_ref());
        let row = service.draft_get(id.0)?;
        let guide = service.view_guide(row.view_id, row.set_id)?;
        let spec = api.rule_for(row.view_id, row.set_id, &rule_draft(&row, &guide))?;
        let rule = serde_json::to_value(&spec)
            .ok()
            .and_then(|v| v["rule"].as_str().map(str::to_owned))
            .unwrap_or_default();
        let confirmed = service.draft_confirm(id.0, spec)?;
        api.guide_saved(&confirmed.guide.item_type);
        emit_confirmation(&row, confirmed.line_id, &rule);
        app.events.emit(AppEvent::GuideDraftsChanged {
            view_id: row.view_id,
        });
        Ok::<_, psm_core::Error>(confirmed.into())
    })
    .await
    .map_err(invalid)?
    .map_err(CommandError::from)
}
#[tauri::command]
#[specta::specta]
pub async fn view_line_move(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
    dimension_id: CommandId,
    a: EndDto,
    b: EndDto,
) -> Result<ConfirmedDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    let api = app.illustrator.clone().ok_or_else(unavailable)?;
    tauri::async_runtime::spawn_blocking(move || {
        let confirmed = api.line_move(
            view_id.0,
            set_id.map(|v| v.0),
            dimension_id.0,
            a.into(),
            b.into(),
        )?;
        api.guide_saved(&confirmed.guide.item_type);
        app.events
            .emit(AppEvent::GuideDraftsChanged { view_id: view_id.0 });
        Ok::<_, psm_core::Error>(confirmed.into())
    })
    .await
    .map_err(invalid)?
    .map_err(CommandError::from)
}

#[tauri::command]
#[specta::specta]
pub async fn view_assistant_status(
    state: State<'_, AppState>,
) -> Result<AssistantStatusDto, CommandError> {
    // AV (master plan v6): without a research engine the status answers `no_research`, never a refusal,
    // so the Views page can say why the Assistant is off. Every other VA4a command refuses.
    let app = state.handles().map_err(CommandError::from)?;
    let Some(api) = app.illustrator.clone() else {
        return Ok(AssistantStatusDto {
            available: false,
            reason: Some("no_research".into()),
        });
    };
    tauri::async_runtime::spawn_blocking(move || {
        api.assistant_status().map(|s| AssistantStatusDto {
            available: s.available,
            reason: s.reason,
        })
    })
    .await
    .map_err(invalid)?
    .map_err(CommandError::from)
}

#[tauri::command]
#[specta::specta]
pub async fn view_setup_ask(
    state: State<'_, AppState>,
    draft_id: CommandId,
) -> Result<LineDraftDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    let api = app.illustrator.clone().ok_or_else(unavailable)?;
    let row = api.setup_begin(draft_id.0).map_err(CommandError::from)?;
    app.events.emit(AppEvent::GuideDraftsChanged {
        view_id: row.view_id,
    });
    if row.state == DraftState::Thinking {
        let events = app.events.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Ok(done) = api.setup_finish(draft_id.0) {
                events.emit(AppEvent::GuideDraftsChanged {
                    view_id: done.view_id,
                });
            }
        });
    }
    Ok(row.into())
}

#[tauri::command]
#[specta::specta]
pub async fn view_setup_answer(
    state: State<'_, AppState>,
    draft_id: CommandId,
    answer: SetupAnswerDto,
) -> Result<LineDraftDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    let api = app.illustrator.clone().ok_or_else(unavailable)?;
    let row = api
        .setup_answer_begin(
            draft_id.0,
            psm_research::illustrator::setup::SetupUserAnswer {
                choice: answer.choice,
                text: answer.text,
            },
        )
        .map_err(CommandError::from)?;
    app.events.emit(AppEvent::GuideDraftsChanged {
        view_id: row.view_id,
    });
    if row.state == DraftState::Thinking {
        let events = app.events.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Ok(done) = api.setup_finish(draft_id.0) {
                events.emit(AppEvent::GuideDraftsChanged {
                    view_id: done.view_id,
                });
            }
        });
    }
    Ok(row.into())
}

#[tauri::command]
#[specta::specta]
pub async fn view_setup_by_hand(
    state: State<'_, AppState>,
    draft_id: CommandId,
) -> Result<LineDraftDto, CommandError> {
    let api = engine(&state)?;
    tauri::async_runtime::spawn_blocking(move || api.setup_by_hand(draft_id.0).map(Into::into))
        .await
        .map_err(invalid)?
        .map_err(CommandError::from)
}

#[tauri::command]
#[specta::specta]
pub async fn view_setup_fix(
    state: State<'_, AppState>,
    view_id: CommandId,
    set_id: Option<CommandId>,
    dimension_id: CommandId,
    illustration_id: CommandId,
    at: EndDto,
) -> Result<LineDraftDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    let api = app.illustrator.clone().ok_or_else(unavailable)?;
    let row = api
        .setup_fix_begin(
            view_id.0,
            set_id.map(|v| v.0),
            dimension_id.0,
            illustration_id.0,
            at.into(),
        )
        .map_err(CommandError::from)?;
    app.events.emit(AppEvent::GuideDraftsChanged {
        view_id: row.view_id,
    });
    if row.state == DraftState::Thinking {
        let id = row.id;
        let events = app.events.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Ok(done) = api.setup_finish(id) {
                events.emit(AppEvent::GuideDraftsChanged {
                    view_id: done.view_id,
                });
            }
        });
    }
    Ok(row.into())
}
