//! Thin dimension-guide commands over `DimensionGuideService` (ID2; master plan illustrator §4.6).
//! The guide belongs to the illustrator: every command answers `research_unavailable` when the
//! research engine could not be built (HA4/HD5), like the illustration commands.

use psm_core::{
    domain::dimension_guide::{
        DimensionGuide, DrawnAt, EligibleDimensionField, GuideDimension, GuideEntity, GuideLine,
        GuideLineSpec, GuideMark, GuideSetView, GuideShot, GuideShotGroup, GuideView,
        ReferenceDrawing,
    },
    services::{
        dimension_guide::{DimensionGuideService, DrawnAtView, shot_groups},
        template_rules::TemplateRulesService,
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::{
    commands::{
        attributes::integration,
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
    #[specta(optional)]
    pub count_key: Option<String>,
}

#[derive(Serialize, Deserialize, Type)]
pub struct DrawnAtDto {
    pub horizontal: Vec<String>,
    pub vertical: Vec<String>,
}
impl From<DrawnAt> for DrawnAtDto {
    fn from(d: DrawnAt) -> Self {
        Self {
            horizontal: d.horizontal,
            vertical: d.vertical,
        }
    }
}
impl From<DrawnAtDto> for DrawnAt {
    fn from(d: DrawnAtDto) -> Self {
        Self {
            horizontal: d.horizontal,
            vertical: d.vertical,
        }
    }
}

#[derive(Serialize, Type)]
pub struct DrawnAtViewDto {
    #[specta(type = specta_typescript::Number)]
    pub view_id: i64,
    #[specta(optional)]
    pub drawn_at: Option<DrawnAtDto>,
    pub follows_original: bool,
    pub sizable: bool,
    pub reason: Option<String>,
    pub suggestion: DrawnAtDto,
}
impl From<DrawnAtView> for DrawnAtViewDto {
    fn from(v: DrawnAtView) -> Self {
        Self {
            view_id: v.view_id,
            drawn_at: v.drawn_at.map(Into::into),
            follows_original: v.follows_original,
            sizable: v.sizable,
            reason: v.reason,
            suggestion: v.suggestion.into(),
        }
    }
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
    #[specta(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drawn_at: Option<DrawnAtDto>,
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
    /// LC3 (a): `dimension`, `decimal` or `decimal_list`.
    pub core_type: String,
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
            count_key: d.count_key,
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
            drawn_at: v.drawn_at.map(Into::into),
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
            core_type: f.core_type.as_str().to_owned(),
        }
    }
}

/// IC2 (GS.2, §4.6): one mark of a set's guide: `entity` `dimension` | `view` | `line`, `mark`
/// `original` | `changed` | `added` | `left_out`.
#[derive(Serialize, Type)]
pub struct GuideMarkDto {
    pub entity: String,
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub mark: String,
}

/// IC2 (GS.3, §4.6): a template set's guide: the effective guide, the marks (left-out Original
/// entries included) and the left-out Original entries themselves.
#[derive(Serialize, Type)]
pub struct GuideSetViewDto {
    #[specta(type = specta_typescript::Number)]
    pub set_id: i64,
    pub set_name: String,
    pub guide: DimensionGuideDto,
    pub marks: Vec<GuideMarkDto>,
    pub left_out: DimensionGuideDto,
}

/// IC2 (GS.9): a shot of the shot picker.
#[derive(Serialize, Type)]
pub struct GuideShotDto {
    #[specta(type = specta_typescript::Number)]
    pub container_id: i64,
    #[specta(type = specta_typescript::Number)]
    pub shoot_no: i64,
    pub name: Option<String>,
    pub example_path: Option<String>,
}

/// IC2 (GS.9): the shots of the Original (`set_id` null) or of one template set.
#[derive(Serialize, Type)]
pub struct ShotGroupDto {
    #[specta(type = Option<specta_typescript::Number>)]
    pub set_id: Option<i64>,
    pub name: String,
    pub shots: Vec<GuideShotDto>,
}

fn entity_name(entity: GuideEntity) -> &'static str {
    match entity {
        GuideEntity::Dimension => "dimension",
        GuideEntity::View => "view",
        GuideEntity::Line => "line",
    }
}

fn entity_of(name: &str) -> Result<GuideEntity, CommandError> {
    match name {
        "dimension" => Ok(GuideEntity::Dimension),
        "view" => Ok(GuideEntity::View),
        "line" => Ok(GuideEntity::Line),
        other => Err(CommandError::from(psm_core::Error::InvalidValue(format!(
            "unknown guide entity {other}"
        )))),
    }
}

impl From<GuideSetView> for GuideSetViewDto {
    fn from(v: GuideSetView) -> Self {
        Self {
            set_id: v.set_id,
            set_name: v.set_name,
            guide: v.guide.into(),
            marks: v
                .marks
                .into_iter()
                .map(|(entity, id, mark)| GuideMarkDto {
                    entity: entity_name(entity).into(),
                    id,
                    mark: match mark {
                        GuideMark::Original => "original",
                        GuideMark::Changed => "changed",
                        GuideMark::Added => "added",
                        GuideMark::LeftOut => "left_out",
                    }
                    .into(),
                })
                .collect(),
            left_out: v.left_out.into(),
        }
    }
}

impl From<GuideShot> for GuideShotDto {
    fn from(s: GuideShot) -> Self {
        Self {
            container_id: s.container_id,
            shoot_no: s.shoot_no,
            name: s.name,
            example_path: s.example_path,
        }
    }
}

impl From<GuideShotGroup> for ShotGroupDto {
    fn from(g: GuideShotGroup) -> Self {
        Self {
            set_id: g.set_id,
            name: g.name,
            shots: g.shots.into_iter().map(Into::into).collect(),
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

/// A successful Settings write tells the illustrator which item type to scan next turn.
async fn guide_save<T: Send + 'static>(
    state: &State<'_, AppState>,
    op: impl FnOnce(&DimensionGuideService<'_>) -> psm_core::Result<T> + Send + 'static,
    item_type: impl FnOnce(&T) -> &str + Send + 'static,
) -> Result<T, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    let api = app.illustrator.clone().ok_or_else(unavailable)?;
    tauri::async_runtime::spawn_blocking(move || {
        let result =
            op(&DimensionGuideService::new(app.store.as_ref())).map_err(CommandError::from)?;
        api.guide_saved(item_type(&result));
        Ok(result)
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
    guide_save(
        &state,
        move |s| s.dimension_add(&item_type, &attribute_key),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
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
    guide_save(
        &state,
        move |s| s.dimension_update(id.0, label, hint, required),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

/// LC4 (CR34): the dimension shows another field; everything else of it stays, no drawing is
/// redrawn by the change itself.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_dimension_field(
    state: State<'_, AppState>,
    id: CommandId,
    attribute_key: String,
) -> Result<DimensionGuideDto, CommandError> {
    guide_save(
        &state,
        move |s| s.dimension_field(id.0, &attribute_key),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

/// LC4 (CR34): a set's own dimension shows another field.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_dimension_field(
    state: State<'_, AppState>,
    set_id: CommandId,
    id: CommandId,
    attribute_key: String,
) -> Result<GuideSetViewDto, CommandError> {
    guide_save(
        &state,
        move |s| s.set_dimension_field(set_id.0, id.0, &attribute_key),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_count_field_set(
    state: State<'_, AppState>,
    id: CommandId,
    count_key: Option<String>,
) -> Result<DimensionGuideDto, CommandError> {
    let integration = integration(&state.handles().map_err(CommandError::from)?);
    guide_save(
        &state,
        move |s| s.dimension_count_field(id.0, count_key.as_deref(), integration.as_deref()),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_count_field_set(
    state: State<'_, AppState>,
    set_id: CommandId,
    id: CommandId,
    count_key: Option<String>,
) -> Result<GuideSetViewDto, CommandError> {
    let integration = integration(&state.handles().map_err(CommandError::from)?);
    guide_save(
        &state,
        move |s| {
            s.set_dimension_count_field(
                set_id.0,
                id.0,
                count_key.as_deref(),
                integration.as_deref(),
            )
        },
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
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
    guide_save(
        &state,
        move |s| s.dimension_remove(id.0),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_dimensions_reorder(
    state: State<'_, AppState>,
    item_type: String,
    ids: Vec<CommandId>,
) -> Result<DimensionGuideDto, CommandError> {
    let ids: Vec<i64> = ids.into_iter().map(|id| id.0).collect();
    guide_save(
        &state,
        move |s| s.dimensions_reorder(&item_type, &ids),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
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
    guide_save(
        &state,
        move |s| {
            s.view_add(
                &item_type,
                &name,
                container_id.map(|c| c.0),
                detail_of.map(|d| d.0),
            )
        },
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_view_update(
    state: State<'_, AppState>,
    id: CommandId,
    name: String,
    container_id: Option<CommandId>,
) -> Result<DimensionGuideDto, CommandError> {
    guide_save(
        &state,
        move |s| s.view_update(id.0, &name, container_id.map(|c| c.0)),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_view_drawn_at_set(
    state: State<'_, AppState>,
    view_id: CommandId,
    drawn_at: Option<DrawnAtDto>,
) -> Result<DimensionGuideDto, CommandError> {
    guide_save(
        &state,
        move |s| s.view_drawn_at_set(view_id.0, drawn_at.map(Into::into)),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_view_drawn_at_set(
    state: State<'_, AppState>,
    set_id: CommandId,
    view_id: CommandId,
    drawn_at: Option<DrawnAtDto>,
) -> Result<GuideSetViewDto, CommandError> {
    guide_save(
        &state,
        move |s| s.set_view_drawn_at_set(set_id.0, view_id.0, drawn_at.map(Into::into)),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_drawn_at(
    state: State<'_, AppState>,
    item_type: String,
    set_id: Option<CommandId>,
) -> Result<Vec<DrawnAtViewDto>, CommandError> {
    guide(&state, move |s| {
        s.drawn_at_view(&item_type, set_id.map(|id| id.0))
            .map(|views| views.into_iter().map(Into::into).collect())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_view_remove(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide_save(
        &state,
        move |s| s.view_remove(id.0),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_views_reorder(
    state: State<'_, AppState>,
    item_type: String,
    ids: Vec<CommandId>,
) -> Result<DimensionGuideDto, CommandError> {
    let ids: Vec<i64> = ids.into_iter().map(|id| id.0).collect();
    guide_save(
        &state,
        move |s| s.views_reorder(&item_type, &ids),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

/// Adds the dimension's line to the view; `spec` is the line's rule as JSON text.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_line_add(
    state: State<'_, AppState>,
    view_id: CommandId,
    dimension_id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide_save(
        &state,
        move |s| s.line_add(view_id.0, dimension_id.0),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_line_sum_add(
    state: State<'_, AppState>,
    view_id: CommandId,
    dimension_ids: Vec<CommandId>,
) -> Result<DimensionGuideDto, CommandError> {
    let ids: Vec<i64> = dimension_ids.into_iter().map(|id| id.0).collect();
    guide_save(
        &state,
        move |s| s.line_sum_add(view_id.0, &ids),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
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
    guide_save(
        &state,
        move |s| s.line_set(view_id.0, dimension_id.0, spec),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_line_remove(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide_save(
        &state,
        move |s| s.line_remove(id.0),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_reference_remove(
    state: State<'_, AppState>,
    view_id: CommandId,
) -> Result<DimensionGuideDto, CommandError> {
    guide_save(
        &state,
        move |s| s.reference_remove(view_id.0),
        |result| &result.item_type,
    )
    .await
    .map(Into::into)
}

// ---- IC2: the guide's set differences (GS.3, GS.9; §4.6 amended) ------------------------------

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_get(
    state: State<'_, AppState>,
    item_type: String,
    set_id: CommandId,
) -> Result<GuideSetViewDto, CommandError> {
    guide(&state, move |s| {
        s.set_get(&item_type, set_id.0).map(Into::into)
    })
    .await
}

/// Leave out (an Original entry) or delete (an entry the set added) in the set; `entity`
/// `dimension` | `view` | `line`.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_leave_out(
    state: State<'_, AppState>,
    set_id: CommandId,
    entity: String,
    id: CommandId,
) -> Result<GuideSetViewDto, CommandError> {
    let entity = entity_of(&entity)?;
    guide_save(
        &state,
        move |s| s.set_leave_out(set_id.0, entity, id.0),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

/// Bring back / "Use the Original's": the set's change of the entry is cleared.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_restore(
    state: State<'_, AppState>,
    set_id: CommandId,
    entity: String,
    id: CommandId,
) -> Result<GuideSetViewDto, CommandError> {
    let entity = entity_of(&entity)?;
    guide_save(
        &state,
        move |s| s.set_restore(set_id.0, entity, id.0),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_dimension_add(
    state: State<'_, AppState>,
    set_id: CommandId,
    attribute_key: String,
) -> Result<GuideSetViewDto, CommandError> {
    guide_save(
        &state,
        move |s| s.set_dimension_add(set_id.0, &attribute_key),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_view_add(
    state: State<'_, AppState>,
    set_id: CommandId,
    name: String,
    container_id: Option<CommandId>,
    detail_of: Option<CommandId>,
) -> Result<GuideSetViewDto, CommandError> {
    guide_save(
        &state,
        move |s| {
            s.set_view_add(
                set_id.0,
                &name,
                container_id.map(|c| c.0),
                detail_of.map(|d| d.0),
            )
        },
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_view_update(
    state: State<'_, AppState>,
    set_id: CommandId,
    view_id: CommandId,
    name: String,
    container_id: Option<CommandId>,
) -> Result<GuideSetViewDto, CommandError> {
    guide_save(
        &state,
        move |s| s.set_view_update(set_id.0, view_id.0, &name, container_id.map(|c| c.0)),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_line_add(
    state: State<'_, AppState>,
    set_id: CommandId,
    view_id: CommandId,
    dimension_id: CommandId,
) -> Result<GuideSetViewDto, CommandError> {
    guide_save(
        &state,
        move |s| s.set_line_add(set_id.0, view_id.0, dimension_id.0),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_line_sum_add(
    state: State<'_, AppState>,
    set_id: CommandId,
    view_id: CommandId,
    dimension_ids: Vec<CommandId>,
) -> Result<GuideSetViewDto, CommandError> {
    let ids: Vec<i64> = dimension_ids.into_iter().map(|id| id.0).collect();
    guide_save(
        &state,
        move |s| s.set_line_sum_add(set_id.0, view_id.0, &ids),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

/// `spec` is the line's rule (`GuideLineSpec`) as JSON text.
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_set_line_set(
    state: State<'_, AppState>,
    set_id: CommandId,
    view_id: CommandId,
    dimension_id: CommandId,
    spec: String,
) -> Result<GuideSetViewDto, CommandError> {
    let spec: GuideLineSpec = serde_json::from_str(&spec)
        .map_err(|e| CommandError::from(psm_core::Error::InvalidValue(e.to_string())))?;
    guide_save(
        &state,
        move |s| s.set_line_set(set_id.0, view_id.0, dimension_id.0, spec),
        |result| &result.guide.item_type,
    )
    .await
    .map(Into::into)
}

/// GS.9: the shots a view can be drawn from, grouped by set (Original first, then the sets in
/// priority order).
#[tauri::command]
#[specta::specta]
pub async fn dimension_guide_shots(
    state: State<'_, AppState>,
    item_type: String,
) -> Result<Vec<ShotGroupDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    if app.illustrator.is_none() {
        return Err(unavailable());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let imaging = ImageOpsImpl;
        let folder = app.paths.root.join("templates");
        let integration = integration(&app);
        let templates = TemplatesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &imaging,
            folder.clone(),
        );
        let rules = TemplateRulesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &imaging,
            folder,
            integration.as_deref(),
        );
        shot_groups(&templates, &rules, &item_type)
            .map(|groups| groups.into_iter().map(Into::into).collect())
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
