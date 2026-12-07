//! Thin dimension-guide commands over `DimensionGuideService` (ID2; master plan illustrator §4.6).
//! The guide belongs to the illustrator: every command answers `research_unavailable` when the
//! research engine could not be built (HA4/HD5), like the illustration commands.

use psm_core::{
    domain::dimension_guide::{
        DimensionGuide, EligibleDimensionField, GuideDimension, GuideLine, GuideLineSpec,
        GuideView, ReferenceDrawing,
    },
    services::dimension_guide::DimensionGuideService,
};
use serde::Serialize;
use specta::Type;
use tauri::State;

use crate::{
    commands::{
        illustrations::unavailable,
        items::{CommandError, CommandId},
    },
    state::AppState,
};

#[derive(Serialize, Type)]
pub struct GuideDimensionDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub attribute_key: String,
    pub label: Option<String>,
    pub hint: Option<String>,
    pub required: bool,
    /// The field is no longer among the eligible dimension fields.
    pub field_missing: bool,
}

#[derive(Serialize, Type)]
pub struct GuideViewDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub name: String,
    #[specta(type = Option<specta_typescript::Number>)]
    pub container_id: Option<i64>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub detail_of: Option<i64>,
}

#[derive(Serialize, Type)]
pub struct GuideLineDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    #[specta(type = specta_typescript::Number)]
    pub view_id: i64,
    #[specta(type = specta_typescript::Number)]
    pub dimension_id: i64,
    /// The line's rule (`GuideLineSpec`) as JSON text.
    pub spec: String,
}

#[derive(Serialize, Type)]
pub struct ReferenceDrawingDto {
    #[specta(type = specta_typescript::Number)]
    pub view_id: i64,
    pub drawing_sha: String,
    #[specta(type = specta_typescript::Number)]
    pub kept_at: i64,
}

#[derive(Serialize, Type)]
pub struct DimensionGuideDto {
    pub item_type: String,
    pub dimensions: Vec<GuideDimensionDto>,
    pub views: Vec<GuideViewDto>,
    pub lines: Vec<GuideLineDto>,
    pub references: Vec<ReferenceDrawingDto>,
}

#[derive(Serialize, Type)]
pub struct DimensionFieldDto {
    pub key: String,
    pub label: String,
    /// The field's unit names (JSON text).
    pub unit_names: String,
}

impl From<GuideDimension> for GuideDimensionDto {
    fn from(d: GuideDimension) -> Self {
        Self {
            id: d.id,
            attribute_key: d.attribute_key,
            label: d.label,
            hint: d.hint,
            required: d.required,
            field_missing: d.field_missing,
        }
    }
}

impl From<GuideView> for GuideViewDto {
    fn from(v: GuideView) -> Self {
        Self {
            id: v.id,
            name: v.name,
            container_id: v.container_id,
            detail_of: v.detail_of,
        }
    }
}

impl From<GuideLine> for GuideLineDto {
    fn from(l: GuideLine) -> Self {
        Self {
            id: l.id,
            view_id: l.view_id,
            dimension_id: l.dimension_id,
            spec: serde_json::to_string(&l.spec).unwrap_or_default(),
        }
    }
}

impl From<ReferenceDrawing> for ReferenceDrawingDto {
    fn from(r: ReferenceDrawing) -> Self {
        Self {
            view_id: r.view_id,
            drawing_sha: r.drawing_sha,
            kept_at: r.kept_at,
        }
    }
}

impl From<DimensionGuide> for DimensionGuideDto {
    fn from(g: DimensionGuide) -> Self {
        Self {
            item_type: g.item_type,
            dimensions: g.dimensions.into_iter().map(Into::into).collect(),
            views: g.views.into_iter().map(Into::into).collect(),
            lines: g.lines.into_iter().map(Into::into).collect(),
            references: g.references.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<EligibleDimensionField> for DimensionFieldDto {
    fn from(f: EligibleDimensionField) -> Self {
        Self {
            key: f.key,
            label: f.label,
            unit_names: f.unit_names.to_string(),
        }
    }
}

/// Runs `op` on the guide service, off the async runtime; `research_unavailable` without the
/// engine.
async fn guide<T: Send + 'static>(
    state: &State<'_, AppState>,
    op: impl FnOnce(&DimensionGuideService<'_>) -> psm_core::Result<T> + Send + 'static,
) -> Result<T, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    if app.illustrator.is_none() {
        return Err(unavailable());
    }
    tauri::async_runtime::spawn_blocking(move || {
        op(&DimensionGuideService::new(app.store.as_ref())).map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_get(
    state: State<'_, AppState>,
    item_type: String,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| s.get(&item_type).map(Into::into)).await
}

/// The dimension fields a guide can use (eligible fields of the form).
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_fields(
    state: State<'_, AppState>,
) -> Result<Vec<DimensionFieldDto>, CommandError> {
    guide(&state, |s| {
        s.fields()
            .map(|fields| fields.into_iter().map(Into::into).collect())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_dimension_add(
    state: State<'_, AppState>,
    item_type: String,
    attribute_key: String,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| {
        s.dimension_add(&item_type, &attribute_key).map(Into::into)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_dimension_update(
    state: State<'_, AppState>,
    id: CommandId,
    label: Option<String>,
    hint: Option<String>,
    required: bool,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| {
        s.dimension_update(id.0, label, hint, required)
            .map(Into::into)
    })
    .await
}

/// The names of the views whose lines use the dimension.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_dimension_usage(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<Vec<String>, CommandError> {
    guide(&state, move |s| s.dimension_usage(id.0)).await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_dimension_remove(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| s.dimension_remove(id.0).map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_dimensions_reorder(
    state: State<'_, AppState>,
    item_type: String,
    ids: Vec<CommandId>,
) -> Result<DimensionGuideDto, CommandError> {
    let ids: Vec<i64> = ids.into_iter().map(|id| id.0).collect();
    guide(&state, move |s| {
        s.dimensions_reorder(&item_type, &ids).map(Into::into)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_view_add(
    state: State<'_, AppState>,
    item_type: String,
    name: String,
    container_id: Option<CommandId>,
    detail_of: Option<CommandId>,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| {
        s.view_add(
            &item_type,
            &name,
            container_id.map(|c| c.0),
            detail_of.map(|d| d.0),
        )
        .map(Into::into)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_view_update(
    state: State<'_, AppState>,
    id: CommandId,
    name: String,
    container_id: Option<CommandId>,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| {
        s.view_update(id.0, &name, container_id.map(|c| c.0))
            .map(Into::into)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_view_remove(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| s.view_remove(id.0).map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_views_reorder(
    state: State<'_, AppState>,
    item_type: String,
    ids: Vec<CommandId>,
) -> Result<DimensionGuideDto, CommandError> {
    let ids: Vec<i64> = ids.into_iter().map(|id| id.0).collect();
    guide(&state, move |s| {
        s.views_reorder(&item_type, &ids).map(Into::into)
    })
    .await
}

/// Adds the dimension's line to the view; `spec` is the line's rule as JSON text.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_line_add(
    state: State<'_, AppState>,
    view_id: CommandId,
    dimension_id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| {
        s.line_add(view_id.0, dimension_id.0).map(Into::into)
    })
    .await
}

/// Adds or edits the dimension's line in the view.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_line_set(
    state: State<'_, AppState>,
    view_id: CommandId,
    dimension_id: CommandId,
    spec: String,
) -> Result<DimensionGuideDto, CommandError> {
    let spec: GuideLineSpec = serde_json::from_str(&spec)
        .map_err(|e| CommandError::from(psm_core::Error::InvalidValue(e.to_string())))?;
    guide(&state, move |s| {
        s.line_set(view_id.0, dimension_id.0, spec).map(Into::into)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_line_remove(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| s.line_remove(id.0).map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_reference_remove(
    state: State<'_, AppState>,
    view_id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide(&state, move |s| {
        s.reference_remove(view_id.0).map(Into::into)
    })
    .await
}
