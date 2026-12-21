use crate::{
    commands::{
        attributes::integration,
        items::{CommandError, CommandId},
        photos::ReviewResponse,
    },
    state::AppState,
};
use psm_core::{
    Result,
    domain::{
        attribute::Definition,
        composition::Shape,
        property_rule::TestKind,
        studio::{CleanupPreset, Margins},
        template::{
            CardRef, ComparisonView, Container, FramePosition, OrderKind, Presets, RuleView,
            Template, TemplateSummary, TemplateView,
        },
    },
    services::{
        template_comparisons::TemplateComparisonsService,
        template_rules::{ConditionInput, ShotChangeInput, TemplateRulesService},
        templates::{TemplateRef, TemplatesService},
    },
};
use psm_infra::imaging::ImageOpsImpl;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

/// CR7 FP1: where the zoomed crop sits (% of the room the zoom leaves, from the left and the top).
#[derive(Serialize, Deserialize, Type)]
pub struct FramePositionDto {
    pub x: u8,
    pub y: u8,
}
#[derive(Serialize, Type)]
pub struct PresetsDto {
    pub split: bool,
    pub shape: Option<String>,
    pub zoom: u8,
    pub frame_position: FramePositionDto,
    /// NE10 (MC-ND9 §1): the look a photo placed in this shot is stamped with (absent =
    /// Settings' main look); set by the `…_look_set` commands, kept by a presets edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Option<specta_typescript::Number>)]
    pub look: Option<i64>,
    /// SC3 (10L §Domain model): the shot's clean-up (absent = all on, no margins); set by the
    /// `…_cleanup_set` commands, kept by a presets edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cleanup: Option<CleanupPresetDto>,
}
/// SC3 (MC-SR13 §1): how far the framing may reach past each side (fractions of the turned
/// frame, at most 0.5; a side not named has none).
#[derive(Serialize, Deserialize, Type, Default)]
pub struct MarginsDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom: Option<f64>,
}
/// SC3 (10L §Domain model, SR12): a shot's clean-up — rollers, set extension, margins.
#[derive(Serialize, Deserialize, Type)]
pub struct CleanupPresetDto {
    pub rollers: bool,
    pub set_extension: bool,
    #[serde(default)]
    pub margins: Option<MarginsDto>,
}
impl From<CleanupPreset> for CleanupPresetDto {
    fn from(c: CleanupPreset) -> Self {
        Self {
            rollers: c.rollers,
            set_extension: c.set_extension,
            margins: c.margins.map(|m| MarginsDto {
                left: m.left,
                top: m.top,
                right: m.right,
                bottom: m.bottom,
            }),
        }
    }
}
impl From<CleanupPresetDto> for CleanupPreset {
    fn from(c: CleanupPresetDto) -> Self {
        Self {
            rollers: c.rollers,
            set_extension: c.set_extension,
            margins: c.margins.map(|m| Margins {
                left: m.left,
                top: m.top,
                right: m.right,
                bottom: m.bottom,
            }),
        }
    }
}
#[derive(Deserialize, Type)]
pub struct PresetsInput {
    pub split: bool,
    pub shape: Option<String>,
    pub zoom: u8,
    pub frame_position: FramePositionDto,
}
#[derive(Serialize, Type)]
pub struct ContainerDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    #[specta(type = specta_typescript::Number)]
    pub final_no: i64,
    #[specta(type = specta_typescript::Number)]
    pub shoot_no: i64,
    pub example_file: Option<String>,
    pub example_path: Option<String>,
    pub presets: PresetsDto,
    pub name: Option<String>,
    pub description: Option<String>,
}
#[derive(Serialize, Type)]
pub struct TemplateDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub item_type: String,
    pub containers: Vec<ContainerDto>,
}
#[derive(Serialize, Type)]
pub struct TemplateSummaryDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub item_type: String,
    #[specta(type = specta_typescript::Number)]
    pub container_count: i64,
}
#[derive(Serialize, Type)]
pub struct TemplatePhotoViewDto {
    #[specta(type = specta_typescript::Number)]
    pub photo_id: i64,
    #[specta(type = Option<specta_typescript::Number>)]
    pub slot: Option<i64>,
    pub by_hand: bool,
    pub differs: bool,
}
/// QP3 (CR14): a shutter on the way and its quick picture.
#[derive(Serialize, Type)]
pub struct IncomingShotDto {
    #[specta(type = specta_typescript::Number)]
    pub exposure_id: i64,
    #[specta(type = Option<specta_typescript::Number>)]
    pub container_id: Option<i64>,
    pub quick_preview_path: Option<String>,
    /// QF3 (CR16): the framing on the quick picture (`null` without one).
    pub framing: Option<HeldFramingDto>,
}
/// QF3 (CR16): a framing held on an exposure's quick picture: the quick frame, the values, the
/// revision to save at.
#[derive(Serialize, Type)]
pub struct HeldFramingDto {
    pub frame: crate::commands::compositions::FrameDto,
    pub values: crate::commands::compositions::CompositionValuesDto,
    #[specta(type = specta_typescript::Number)]
    pub revision: i64,
}
#[derive(Serialize, Type)]
pub struct TemplateViewDto {
    pub templated: bool,
    #[specta(type = Option<specta_typescript::Number>)]
    pub template_id: Option<i64>,
    pub containers: Vec<ContainerDto>,
    pub photos: Vec<TemplatePhotoViewDto>,
    #[specta(type = specta_typescript::Number)]
    pub differs: i64,
    pub can_shift_back: bool,
    #[specta(type = Option<specta_typescript::Number>)]
    pub next_shot: Option<i64>,
    /// CR8 RU7: the property rule in use (its display name), `null` for the type's template.
    pub rule_name: Option<String>,
    /// CR8 RU7: the template's item type (`""` when untemplated).
    pub item_type: String,
    /// QP3 (CR14): the shutters on the way (container, or `null`: Condition / end of Main).
    pub incoming: Vec<IncomingShotDto>,
    /// IA4 (CR21): the session's revision, read before the view was built (`0` outside
    /// `template_session_view`).
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
}
impl From<Template> for TemplateDto {
    fn from(t: Template) -> Self {
        Self {
            id: t.id,
            item_type: t.item_type,
            containers: t.containers.into_iter().map(ContainerDto::from).collect(),
        }
    }
}
impl From<Container> for ContainerDto {
    fn from(c: Container) -> Self {
        Self {
            id: c.id,
            final_no: c.final_no,
            shoot_no: c.shoot_no,
            example_file: c.example_file,
            example_path: c.example_path,
            presets: PresetsDto {
                split: c.presets.split,
                shape: c.presets.shape.map(|s| s.as_str().to_owned()),
                zoom: c.presets.zoom,
                frame_position: FramePositionDto {
                    x: c.presets.frame_position.x,
                    y: c.presets.frame_position.y,
                },
                look: c.presets.look,
                cleanup: c.presets.cleanup.map(Into::into),
            },
            name: c.name,
            description: c.description,
        }
    }
}
impl From<TemplateSummary> for TemplateSummaryDto {
    fn from(s: TemplateSummary) -> Self {
        Self {
            id: s.id,
            item_type: s.item_type,
            container_count: s.container_count,
        }
    }
}
impl From<TemplateView> for TemplateViewDto {
    fn from(v: TemplateView) -> Self {
        Self {
            templated: v.templated,
            template_id: v.template_id,
            containers: TemplateDto::from(Template {
                id: 0,
                item_type: String::new(),
                containers: v.containers,
                rule: None,
            })
            .containers,
            photos: v
                .photos
                .into_iter()
                .map(|p| TemplatePhotoViewDto {
                    photo_id: p.photo_id,
                    slot: p.slot,
                    by_hand: p.by_hand,
                    differs: p.differs,
                })
                .collect(),
            differs: v.differs,
            can_shift_back: v.can_shift_back,
            next_shot: v.next_shot,
            rule_name: v.rule_name,
            item_type: v.item_type,
            incoming: v
                .incoming
                .into_iter()
                .map(|i| IncomingShotDto {
                    exposure_id: i.exposure_id,
                    container_id: i.container_id,
                    quick_preview_path: i.quick_preview_path,
                    framing: i.framing.map(|f| HeldFramingDto {
                        frame: crate::commands::compositions::FrameDto {
                            w: f.frame.w,
                            h: f.frame.h,
                        },
                        values: f.values.into(),
                        revision: f.revision,
                    }),
                })
                .collect(),
            rev: 0,
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn template_session_view(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> std::result::Result<TemplateViewDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::template_view(&app, session_id.0).map(|(view, rev)| {
            TemplateViewDto {
                rev,
                ..TemplateViewDto::from(view)
            }
        })
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
    .map_err(CommandError::from)
}
/// Runs a person's template action (drop, Back to template) on the wired app.
async fn hand_action(
    state: State<'_, AppState>,
    op: impl FnOnce(
        &psm_core::services::template_placement::HandAction<'_>,
    ) -> Result<psm_core::services::review::ReviewResult>
    + Send
    + 'static,
) -> std::result::Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        op(&psm_core::services::template_placement::HandAction {
            store: app.store.as_ref(),
            clock: app.clock.as_ref(),
            events: app.events.as_ref(),
            history: app.history.as_ref(),
            shots: app.camera_runtime.current_shots(),
        })
        .map(ReviewResponse::from)
        .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// T3: drop a photo onto container `container_no` (its final number); the touched session (CR22:
/// through `instant`, with a request id and the session's revision).
#[tauri::command]
#[specta::specta]
pub async fn template_drop(
    state: State<'_, AppState>,
    photo_id: CommandId,
    container_no: CommandId,
    request_id: Option<String>,
) -> std::result::Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::template_drop(&app, request_id, photo_id.0, container_no.0)
            .map(ReviewResponse::from)
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// T3: Back to template for the session's differing photos; the touched session.
#[tauri::command]
#[specta::specta]
pub async fn template_back(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> std::result::Result<ReviewResponse, CommandError> {
    hand_action(state, move |h| {
        psm_core::services::template_placement::back_to_template(h, session_id.0)
    })
    .await
}

/// T4: Shift the rest back for the session; the touched session.
#[tauri::command]
#[specta::specta]
pub async fn template_shift_back(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> std::result::Result<ReviewResponse, CommandError> {
    hand_action(state, move |h| {
        psm_core::services::template_placement::shift_back(h, session_id.0)
    })
    .await
}

async fn run<T: Send + 'static>(
    state: State<'_, AppState>,
    op: impl FnOnce(&TemplatesService<'_>) -> Result<T> + Send + 'static,
) -> std::result::Result<T, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let imaging = ImageOpsImpl;
        let service = TemplatesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &imaging,
            app.paths.root.join("templates"),
        );
        op(&service).map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// UCl VW.5: the item type a template write changes, resolved before the write.
enum Noted {
    /// What the command names (template, container, rule or rule shot).
    Ref(TemplateRef),
    /// `template_create`: its own trimmed item type.
    ItemType(String),
}

/// UCl VW.5: `of`'s item type (`shooting_templates.item_type`); `None` when it names nothing.
fn noted_type(app: &psm_integrations::AppHandles, of: Noted) -> Option<String> {
    match of {
        Noted::ItemType(item_type) => Some(item_type.trim().to_owned()),
        Noted::Ref(of) => TemplatesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &ImageOpsImpl,
            app.paths.root.join("templates"),
        )
        .item_type_of(of)
        .ok()
        .flatten(),
    }
}

/// UCl VW.5: what an editor command's target names.
fn target_ref(target: psm_integrations::instant::EditorTarget) -> TemplateRef {
    use psm_integrations::instant::EditorTarget;
    match target {
        EditorTarget::Template(id) => TemplateRef::Template(id),
        EditorTarget::Container(id) => TemplateRef::Container(id),
        EditorTarget::Rule(id) => TemplateRef::Rule(id),
        EditorTarget::Shot(id) => TemplateRef::Shot(id),
    }
}

/// KV5 (CR28): a template write is announced to the kept views once it succeeded (every
/// `Template` and `Phone` part is rebuilt); UCl VW.5: and the illustrator notes the sessions of
/// the item type it changed (`item_type`, resolved before the write), as a guide save does.
fn announce<T>(
    app: &psm_integrations::AppHandles,
    item_type: Option<String>,
    answer: std::result::Result<T, CommandError>,
) -> std::result::Result<T, CommandError> {
    if answer.is_ok() {
        app.kept.templates_changed();
        if let (Some(api), Some(item_type)) = (&app.illustrator, item_type) {
            api.guide_saved(&item_type);
        }
    }
    answer
}

/// [`run`] for a write (KV5, VW.5).
async fn write<T: Send + 'static>(
    state: State<'_, AppState>,
    of: Noted,
    op: impl FnOnce(&TemplatesService<'_>) -> Result<T> + Send + 'static,
) -> std::result::Result<T, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let item_type = noted_type(&app, of);
        let imaging = ImageOpsImpl;
        let service = TemplatesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &imaging,
            app.paths.root.join("templates"),
        );
        let answer = op(&service).map_err(CommandError::from);
        announce(&app, item_type, answer)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// IA1, IA3, IA9 (CR22): a predicted command of the template editor on its template's lane
/// (`psm_integrations::instant::editor`): a request id and one `action.done` line; it answers the
/// template (IA5 (a) by answer).
async fn editor_run(
    state: State<'_, AppState>,
    kind: &'static str,
    target: psm_integrations::instant::EditorTarget,
    request_id: Option<String>,
    op: impl FnOnce(&TemplatesService<'_>) -> Result<Template> + Send + 'static,
) -> std::result::Result<TemplateDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let item_type = noted_type(&app, Noted::Ref(target_ref(target)));
        let imaging = ImageOpsImpl;
        let service = TemplatesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &imaging,
            app.paths.root.join("templates"),
        );
        let answer =
            psm_integrations::instant::editor(&app, kind, target, request_id, || op(&service))
                .map(|answered| answered.value.into())
                .map_err(CommandError::from);
        announce(&app, item_type, answer)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn templates_list(
    state: State<'_, AppState>,
) -> std::result::Result<Vec<TemplateSummaryDto>, CommandError> {
    run(state, |s| {
        s.list().map(|v| v.into_iter().map(Into::into).collect())
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_get(
    state: State<'_, AppState>,
    item_type: String,
) -> std::result::Result<Option<TemplateDto>, CommandError> {
    run(state, move |s| s.get(&item_type).map(|v| v.map(Into::into))).await
}
#[tauri::command]
#[specta::specta]
pub async fn template_create(
    state: State<'_, AppState>,
    item_type: String,
) -> std::result::Result<TemplateDto, CommandError> {
    let noted = Noted::ItemType(item_type.clone());
    write(state, noted, move |s| s.create(&item_type).map(Into::into)).await
}
#[tauri::command]
#[specta::specta]
pub async fn template_delete(
    state: State<'_, AppState>,
    template_id: CommandId,
) -> std::result::Result<(), CommandError> {
    write(
        state,
        Noted::Ref(TemplateRef::Template(template_id.0)),
        move |s| s.delete(template_id.0),
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_container_add(
    state: State<'_, AppState>,
    template_id: CommandId,
    source: Option<String>,
) -> std::result::Result<TemplateDto, CommandError> {
    write(
        state,
        Noted::Ref(TemplateRef::Template(template_id.0)),
        move |s| {
            s.container_add(template_id.0, source.as_deref().map(std::path::Path::new))
                .map(Into::into)
        },
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_container_remove(
    state: State<'_, AppState>,
    container_id: CommandId,
) -> std::result::Result<TemplateDto, CommandError> {
    write(
        state,
        Noted::Ref(TemplateRef::Container(container_id.0)),
        move |s| s.container_remove(container_id.0).map(Into::into),
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_container_example_set(
    state: State<'_, AppState>,
    container_id: CommandId,
    source: String,
) -> std::result::Result<TemplateDto, CommandError> {
    write(
        state,
        Noted::Ref(TemplateRef::Container(container_id.0)),
        move |s| {
            s.container_example_set(container_id.0, std::path::Path::new(&source))
                .map(Into::into)
        },
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_containers_reorder(
    state: State<'_, AppState>,
    template_id: CommandId,
    container_ids: Vec<CommandId>,
    request_id: Option<String>,
) -> std::result::Result<TemplateDto, CommandError> {
    editor_run(
        state,
        "template_containers_reorder",
        psm_integrations::instant::EditorTarget::Template(template_id.0),
        request_id,
        move |s| {
            s.containers_reorder(
                template_id.0,
                &container_ids.iter().map(|id| id.0).collect::<Vec<_>>(),
            )
        },
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_shooting_order_set(
    state: State<'_, AppState>,
    template_id: CommandId,
    container_ids: Vec<CommandId>,
    request_id: Option<String>,
) -> std::result::Result<TemplateDto, CommandError> {
    editor_run(
        state,
        "template_shooting_order_set",
        psm_integrations::instant::EditorTarget::Template(template_id.0),
        request_id,
        move |s| {
            s.shooting_order_set(
                template_id.0,
                &container_ids.iter().map(|id| id.0).collect::<Vec<_>>(),
            )
        },
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_container_label_set(
    state: State<'_, AppState>,
    container_id: CommandId,
    name: String,
    description: String,
    request_id: Option<String>,
) -> std::result::Result<TemplateDto, CommandError> {
    editor_run(
        state,
        "template_container_label_set",
        psm_integrations::instant::EditorTarget::Container(container_id.0),
        request_id,
        move |s| s.container_label_set(container_id.0, &name, &description),
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_container_presets_set(
    state: State<'_, AppState>,
    container_id: CommandId,
    presets: PresetsInput,
    request_id: Option<String>,
) -> std::result::Result<TemplateDto, CommandError> {
    editor_run(
        state,
        "template_container_presets_set",
        psm_integrations::instant::EditorTarget::Container(container_id.0),
        request_id,
        move |s| s.container_presets_set(container_id.0, presets.into_presets()?),
    )
    .await
}
/// NE10 Task 5: a look a template shot names exists and is not removed (`invalid_data`).
fn check_look(
    state: &State<'_, AppState>,
    look: Option<i64>,
) -> std::result::Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    crate::commands::looks::check_look(app.store.as_ref(), look).map_err(CommandError::from)
}

/// NE10 Task 5 (MC-ND9 §1, 10G §7): the look a type shot names (`null` = Settings' main look);
/// later arrivals only. Its other presets stay.
#[tauri::command]
#[specta::specta]
pub async fn template_container_look_set(
    state: State<'_, AppState>,
    container_id: CommandId,
    look_id: Option<CommandId>,
    request_id: Option<String>,
) -> std::result::Result<TemplateDto, CommandError> {
    let look = look_id.map(|id| id.0);
    check_look(&state, look)?;
    editor_run(
        state,
        "template_container_look_set",
        psm_integrations::instant::EditorTarget::Container(container_id.0),
        request_id,
        move |s| s.container_look_set(container_id.0, look),
    )
    .await
}
/// SC3 (10L §Domain model, SR12): the type shot's clean-up (`null` = all on, no margins); its
/// other presets stay; later arrivals only. A margin above 0.5 is refused (`invalid_data`).
#[tauri::command]
#[specta::specta]
pub async fn template_container_cleanup_set(
    state: State<'_, AppState>,
    container_id: CommandId,
    cleanup: Option<CleanupPresetDto>,
    request_id: Option<String>,
) -> std::result::Result<TemplateDto, CommandError> {
    let cleanup = cleanup.map(CleanupPreset::from);
    editor_run(
        state,
        "template_container_cleanup_set",
        psm_integrations::instant::EditorTarget::Container(container_id.0),
        request_id,
        move |s| s.container_cleanup_set(container_id.0, cleanup),
    )
    .await
}
impl PresetsInput {
    fn into_presets(self) -> Result<Presets> {
        presets_of(self.split, self.shape, self.zoom, self.frame_position)
    }
}
fn presets_of(
    split: bool,
    shape: Option<String>,
    zoom: u8,
    frame_position: FramePositionDto,
) -> Result<Presets> {
    Ok(Presets {
        split,
        shape: shape.as_deref().map(Shape::parse).transpose_shape()?,
        zoom,
        frame_position: FramePosition {
            x: frame_position.x,
            y: frame_position.y,
        },
        look: None,
        cleanup: None,
    })
}
trait ParseShape {
    fn transpose_shape(self) -> Result<Option<Shape>>;
}
impl ParseShape for Option<Option<Shape>> {
    fn transpose_shape(self) -> Result<Option<Shape>> {
        match self {
            None => Ok(None),
            Some(Some(v)) => Ok(Some(v)),
            Some(None) => Err(psm_core::Error::InvalidValue("unknown shape".into())),
        }
    }
}

// ---- CR9 (corrections master plan §4.10, §5 RE2): the property-rule editor's commands. ----

/// RE1: one condition as the editor shows it.
#[derive(Serialize, Type)]
pub struct RuleConditionDto {
    pub key: String,
    pub label: String,
    /// `CoreType::as_str`.
    pub kind: String,
    /// The test's serde name (`any_of`, `yes`, `no`, `is`, `at_least`, `at_most`, `between`).
    pub test: String,
    pub values: Vec<String>,
    pub unit: Option<String>,
    /// `ready`, `incomplete` or `unavailable`.
    pub state: String,
    pub stale_values: Vec<String>,
}
/// RE1: one shot of a rule (left-out shots included, numbered 0).
#[derive(Serialize, Type)]
pub struct RuleShotDto {
    pub container: ContainerDto,
    /// `template`, `changed`, `added` or `left_out`.
    pub mark: String,
    #[specta(type = specta_typescript::Number)]
    pub final_index: i64,
    #[specta(type = specta_typescript::Number)]
    pub shoot_index: i64,
    /// OP3 (CR20): the set gives this type shot its own example photo.
    pub own_example: bool,
    /// OP3 (CR20): the set's own name / description of this type shot (`null` = the Original's).
    pub own_name: Option<String>,
    pub own_description: Option<String>,
}
/// RE1: one rule of a template as the editor shows it.
#[derive(Serialize, Type)]
pub struct RuleDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    #[specta(type = specta_typescript::Number)]
    pub position: i64,
    pub name: Option<String>,
    pub display_name: String,
    pub sentence: String,
    pub usable: bool,
    pub conditions: Vec<RuleConditionDto>,
    pub shots: Vec<RuleShotDto>,
    /// CR10 ET6: the set keeps its own final / shooting order.
    pub own_final: bool,
    pub own_shooting: bool,
}
/// A unit of a dimension/weight property: its code and its neutral short name.
#[derive(Serialize, Type)]
pub struct RuleUnitDto {
    pub code: String,
    pub short: String,
}
/// PR2: a property a rule may test (the editor's property picker).
#[derive(Serialize, Type)]
pub struct RuleFieldDto {
    pub key: String,
    pub label: String,
    pub kind: String,
    pub choices: Vec<String>,
    pub units: Vec<RuleUnitDto>,
    /// NC5 (CR19): the field compares as a number (`numeric_keys`): the editor offers number tests.
    pub numeric: bool,
    /// CU2 (CR25): the unit a new condition on this measured field starts in (`null` for other
    /// fields): the preset default's unit, else the one the type's values use most, else the first.
    pub default_unit: Option<String>,
}
#[derive(Deserialize, Type)]
pub struct ConditionInputDto {
    pub key: String,
    pub test: String,
    pub values: Vec<String>,
    pub unit: Option<String>,
}
#[derive(Deserialize, Type)]
pub struct ShotChangeInputDto {
    pub left_out: bool,
    pub split: bool,
    pub shape: Option<String>,
    pub zoom: u8,
    pub frame_position: FramePositionDto,
}

fn serde_name<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

impl From<RuleView> for RuleDto {
    fn from(v: RuleView) -> Self {
        Self {
            id: v.id,
            position: v.position,
            name: v.name,
            display_name: v.display_name,
            sentence: v.sentence,
            usable: v.usable,
            own_final: v.own_final,
            own_shooting: v.own_shooting,
            conditions: v
                .conditions
                .into_iter()
                .map(|c| RuleConditionDto {
                    key: c.condition.key,
                    label: c.label,
                    kind: c.condition.kind.as_str().to_owned(),
                    test: c.condition.test.as_str().to_owned(),
                    values: c.condition.values,
                    unit: c.condition.unit,
                    state: serde_name(&c.state),
                    stale_values: c.stale_values,
                })
                .collect(),
            shots: v
                .shots
                .into_iter()
                .map(|s| RuleShotDto {
                    container: s.container.into(),
                    mark: serde_name(&s.mark),
                    final_index: s.final_index,
                    shoot_index: s.shoot_index,
                    own_example: s.own_example,
                    own_name: s.own_name,
                    own_description: s.own_description,
                })
                .collect(),
        }
    }
}
impl From<Definition> for RuleFieldDto {
    fn from(d: Definition) -> Self {
        let names = d.validations.get("unit_names").and_then(|n| n.as_object());
        let units = d
            .units()
            .unwrap_or_default()
            .into_iter()
            .map(|code| RuleUnitDto {
                code: code.to_owned(),
                short: names
                    .and_then(|names| {
                        names
                            .iter()
                            .find(|(_, v)| v.as_str() == Some(code))
                            .map(|(k, _)| k.clone())
                    })
                    .unwrap_or_else(|| code.to_owned()),
            })
            .collect();
        Self {
            key: d.key,
            label: d.label,
            kind: d.core_type.as_str().to_owned(),
            choices: d.choices,
            units,
            numeric: false,
            default_unit: None,
        }
    }
}

fn rule_dtos(views: Vec<RuleView>) -> Vec<RuleDto> {
    views.into_iter().map(Into::into).collect()
}

/// Runs `op` on the rules service of the wired app (the configured integration's fields).
async fn rules_run<T: Send + 'static>(
    state: State<'_, AppState>,
    op: impl FnOnce(&TemplateRulesService<'_>) -> Result<T> + Send + 'static,
) -> std::result::Result<T, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let imaging = ImageOpsImpl;
        let integration = integration(&app);
        let service = TemplateRulesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &imaging,
            app.paths.root.join("templates"),
            integration.as_deref(),
        );
        op(&service).map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// [`rules_run`] for a write (KV5, VW.5).
async fn rules_write<T: Send + 'static>(
    state: State<'_, AppState>,
    of: TemplateRef,
    op: impl FnOnce(&TemplateRulesService<'_>) -> Result<T> + Send + 'static,
) -> std::result::Result<T, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let item_type = noted_type(&app, Noted::Ref(of));
        let imaging = ImageOpsImpl;
        let integration = integration(&app);
        let service = TemplateRulesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &imaging,
            app.paths.root.join("templates"),
            integration.as_deref(),
        );
        let answer = op(&service).map_err(CommandError::from);
        announce(&app, item_type, answer)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// IA1, IA3, IA9 (CR22): a predicted command of a set (rule) on its template's lane
/// (`psm_integrations::instant::editor`); it answers the template's rules (IA5 (a) by answer).
async fn rules_editor_run(
    state: State<'_, AppState>,
    kind: &'static str,
    target: psm_integrations::instant::EditorTarget,
    request_id: Option<String>,
    op: impl FnOnce(&TemplateRulesService<'_>) -> Result<Vec<RuleView>> + Send + 'static,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let item_type = noted_type(&app, Noted::Ref(target_ref(target)));
        let imaging = ImageOpsImpl;
        let integration = integration(&app);
        let service = TemplateRulesService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            &imaging,
            app.paths.root.join("templates"),
            integration.as_deref(),
        );
        let answer =
            psm_integrations::instant::editor(&app, kind, target, request_id, || op(&service))
                .map(|answered| rule_dtos(answered.value))
                .map_err(CommandError::from);
        announce(&app, item_type, answer)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

fn ids_of(ids: &[CommandId]) -> Vec<i64> {
    ids.iter().map(|id| id.0).collect()
}

#[tauri::command]
#[specta::specta]
pub async fn template_rules_list(
    state: State<'_, AppState>,
    template_id: CommandId,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_run(state, move |s| s.rules(template_id.0).map(rule_dtos)).await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_add(
    state: State<'_, AppState>,
    template_id: CommandId,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Template(template_id.0), move |s| {
        s.rule_add(template_id.0).map(rule_dtos)
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_delete(
    state: State<'_, AppState>,
    rule_id: CommandId,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Rule(rule_id.0), move |s| {
        s.rule_delete(rule_id.0).map(rule_dtos)
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rules_reorder(
    state: State<'_, AppState>,
    template_id: CommandId,
    ids: Vec<CommandId>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Template(template_id.0), move |s| {
        s.rules_reorder(template_id.0, &ids_of(&ids)).map(rule_dtos)
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_name_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    name: String,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Rule(rule_id.0), move |s| {
        s.rule_name_set(rule_id.0, &name).map(rule_dtos)
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_conditions_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    conditions: Vec<ConditionInputDto>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Rule(rule_id.0), move |s| {
        let inputs = conditions
            .into_iter()
            .map(|c| {
                Ok(ConditionInput {
                    key: c.key,
                    test: TestKind::parse(&c.test).ok_or_else(|| {
                        psm_core::Error::InvalidValue(
                            "the condition does not fit the property".into(),
                        )
                    })?,
                    values: c.values,
                    unit: c.unit,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        s.rule_conditions_set(rule_id.0, inputs).map(rule_dtos)
    })
    .await
}
/// CU3 (CR25): the unit picker of a set condition: the condition at `index` replaced by
/// `condition`, whose values were typed in `from_unit` and are converted (in core) to its unit.
#[tauri::command]
#[specta::specta]
pub async fn template_rule_condition_unit_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    index: u32,
    condition: ConditionInputDto,
    from_unit: String,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Rule(rule_id.0), move |s| {
        let input = ConditionInput {
            key: condition.key,
            test: TestKind::parse(&condition.test).ok_or_else(|| {
                psm_core::Error::InvalidValue("the condition does not fit the property".into())
            })?,
            values: condition.values,
            unit: condition.unit,
        };
        s.rule_condition_unit_set(rule_id.0, index as usize, input, &from_unit)
            .map(rule_dtos)
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shot_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    container_id: CommandId,
    change: ShotChangeInputDto,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_editor_run(
        state,
        "template_rule_shot_set",
        psm_integrations::instant::EditorTarget::Rule(rule_id.0),
        request_id,
        move |s| {
            let presets = presets_of(
                change.split,
                change.shape,
                change.zoom,
                change.frame_position,
            )?;
            s.rule_shot_set(
                rule_id.0,
                container_id.0,
                ShotChangeInput {
                    left_out: change.left_out,
                    presets,
                },
            )
        },
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shot_add(
    state: State<'_, AppState>,
    rule_id: CommandId,
    source: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Rule(rule_id.0), move |s| {
        s.rule_shot_add(rule_id.0, source.as_deref().map(std::path::Path::new))
            .map(rule_dtos)
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shot_remove(
    state: State<'_, AppState>,
    shot_id: CommandId,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Shot(shot_id.0), move |s| {
        s.rule_shot_remove(shot_id.0).map(rule_dtos)
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shot_example_set(
    state: State<'_, AppState>,
    shot_id: CommandId,
    source: String,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Shot(shot_id.0), move |s| {
        s.rule_shot_example_set(shot_id.0, std::path::Path::new(&source))
            .map(rule_dtos)
    })
    .await
}
/// OP3 (CR20) "Replace photo" on a type shot in a set.
#[tauri::command]
#[specta::specta]
pub async fn template_rule_type_example_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    container_id: CommandId,
    path: String,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_write(state, TemplateRef::Rule(rule_id.0), move |s| {
        s.rule_type_example_set(rule_id.0, container_id.0, std::path::Path::new(&path))
            .map(rule_dtos)
    })
    .await
}
/// OP3 (CR20) "Use the Original's photo".
#[tauri::command]
#[specta::specta]
pub async fn template_rule_type_example_reset(
    state: State<'_, AppState>,
    rule_id: CommandId,
    container_id: CommandId,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_editor_run(
        state,
        "template_rule_type_example_reset",
        psm_integrations::instant::EditorTarget::Rule(rule_id.0),
        request_id,
        move |s| s.rule_type_example_reset(rule_id.0, container_id.0),
    )
    .await
}
/// OP3 (CR20): a set's own name and description of a type shot (blank → the Original's).
#[tauri::command]
#[specta::specta]
pub async fn template_rule_type_label_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    container_id: CommandId,
    name: String,
    description: String,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_editor_run(
        state,
        "template_rule_type_label_set",
        psm_integrations::instant::EditorTarget::Rule(rule_id.0),
        request_id,
        move |s| s.rule_type_label_set(rule_id.0, container_id.0, &name, &description),
    )
    .await
}
/// NE10 Task 5 (MC-ND9 §1): a set's look of a type shot. `inherit` = the type shot's look
/// (`look_id` ignored); else `look_id` (`null` = no look).
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shot_look_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    container_id: CommandId,
    inherit: bool,
    look_id: Option<CommandId>,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    let look = if inherit {
        None
    } else {
        Some(look_id.map(|id| id.0))
    };
    check_look(&state, look.flatten())?;
    rules_editor_run(
        state,
        "template_rule_shot_look_set",
        psm_integrations::instant::EditorTarget::Rule(rule_id.0),
        request_id,
        move |s| s.rule_shot_look_set(rule_id.0, container_id.0, look),
    )
    .await
}
/// NE10 Task 5 (MC-ND9 §1): the look of a set's added shot (`null` = none).
#[tauri::command]
#[specta::specta]
pub async fn template_rule_added_shot_look_set(
    state: State<'_, AppState>,
    shot_id: CommandId,
    look_id: Option<CommandId>,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    let look = look_id.map(|id| id.0);
    check_look(&state, look)?;
    rules_editor_run(
        state,
        "template_rule_added_shot_look_set",
        psm_integrations::instant::EditorTarget::Shot(shot_id.0),
        request_id,
        move |s| s.rule_added_shot_look_set(shot_id.0, look),
    )
    .await
}
/// SC3 (10L §Domain model): a set's clean-up of a type shot. `inherit` = the type shot's
/// (`cleanup` ignored); else `cleanup` (`null` = all on, no margins).
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shot_cleanup_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    container_id: CommandId,
    inherit: bool,
    cleanup: Option<CleanupPresetDto>,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    let cleanup = if inherit {
        None
    } else {
        Some(cleanup.map(CleanupPreset::from))
    };
    rules_editor_run(
        state,
        "template_rule_shot_cleanup_set",
        psm_integrations::instant::EditorTarget::Rule(rule_id.0),
        request_id,
        move |s| s.rule_shot_cleanup_set(rule_id.0, container_id.0, cleanup),
    )
    .await
}
/// SC3: the clean-up of a set's added shot (`null` = all on, no margins).
#[tauri::command]
#[specta::specta]
pub async fn template_rule_added_shot_cleanup_set(
    state: State<'_, AppState>,
    shot_id: CommandId,
    cleanup: Option<CleanupPresetDto>,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    let cleanup = cleanup.map(CleanupPreset::from);
    rules_editor_run(
        state,
        "template_rule_added_shot_cleanup_set",
        psm_integrations::instant::EditorTarget::Shot(shot_id.0),
        request_id,
        move |s| s.rule_added_shot_cleanup_set(shot_id.0, cleanup),
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shot_presets_set(
    state: State<'_, AppState>,
    shot_id: CommandId,
    presets: PresetsInput,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_editor_run(
        state,
        "template_rule_shot_presets_set",
        psm_integrations::instant::EditorTarget::Shot(shot_id.0),
        request_id,
        move |s| s.rule_shot_presets_set(shot_id.0, presets.into_presets()?),
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shot_label_set(
    state: State<'_, AppState>,
    shot_id: CommandId,
    name: String,
    description: String,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_editor_run(
        state,
        "template_rule_shot_label_set",
        psm_integrations::instant::EditorTarget::Shot(shot_id.0),
        request_id,
        move |s| s.rule_shot_label_set(shot_id.0, &name, &description),
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_shots_order_set(
    state: State<'_, AppState>,
    rule_id: CommandId,
    shooting: bool,
    ids: Vec<CommandId>,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_editor_run(
        state,
        "template_rule_shots_order_set",
        psm_integrations::instant::EditorTarget::Rule(rule_id.0),
        request_id,
        move |s| {
            let order = if shooting {
                OrderKind::Shooting
            } else {
                OrderKind::Final
            };
            s.rule_shots_order_set(rule_id.0, order, &ids_of(&ids))
        },
    )
    .await
}
/// CR10 RE1: the set follows the Original's order again in that order.
#[tauri::command]
#[specta::specta]
pub async fn template_rule_order_reset(
    state: State<'_, AppState>,
    rule_id: CommandId,
    shooting: bool,
    request_id: Option<String>,
) -> std::result::Result<Vec<RuleDto>, CommandError> {
    rules_editor_run(
        state,
        "template_rule_order_reset",
        psm_integrations::instant::EditorTarget::Rule(rule_id.0),
        request_id,
        move |s| {
            let order = if shooting {
                OrderKind::Shooting
            } else {
                OrderKind::Final
            };
            s.rule_order_reset(rule_id.0, order)
        },
    )
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_fields(
    state: State<'_, AppState>,
    item_type: String,
) -> std::result::Result<Vec<RuleFieldDto>, CommandError> {
    rules_run(state, move |s| {
        let numeric = s.numeric_keys(&item_type)?;
        let default_units = s.default_units(&item_type)?;
        Ok(s.rule_fields(&item_type)?
            .into_iter()
            .map(|d| {
                let is_numeric = numeric.contains(&d.key);
                let default_unit = default_units.get(&d.key).cloned();
                RuleFieldDto {
                    numeric: is_numeric,
                    default_unit,
                    ..d.into()
                }
            })
            .collect())
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_rule_keys(
    state: State<'_, AppState>,
    item_type: String,
) -> std::result::Result<Vec<String>, CommandError> {
    // SX8 (CR24): the body the phone's start and set fields share.
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::session_actions::rule_keys(&app, &item_type).map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// CR11 CP2: a card's comparison as the editor reads it (`rule_id` `null` = the Original).
#[derive(Serialize, Type)]
pub struct ComparisonDto {
    #[specta(type = Option<specta_typescript::Number>)]
    pub rule_id: Option<i64>,
    #[specta(type = specta_typescript::Number)]
    pub container_id: i64,
    #[specta(type = specta_typescript::Number)]
    pub other_template_id: i64,
    pub other_item_type: String,
    #[specta(type = Option<specta_typescript::Number>)]
    pub other_rule_id: Option<i64>,
    pub other_set_name: String,
    pub other_shot: ContainerDto,
}
impl From<ComparisonView> for ComparisonDto {
    fn from(v: ComparisonView) -> Self {
        Self {
            rule_id: v.card.rule_id,
            container_id: v.card.container_id,
            other_template_id: v.other.template_id,
            other_item_type: v.other_item_type,
            other_rule_id: v.other.rule_id,
            other_set_name: v.other_set_name,
            other_shot: v.other_shot.into(),
        }
    }
}

/// Runs `op` on the comparisons service of the wired app (CP4: only the editor reads it).
async fn comparisons_run(
    state: State<'_, AppState>,
    op: impl FnOnce(&TemplateComparisonsService<'_>) -> Result<Vec<ComparisonView>> + Send + 'static,
) -> std::result::Result<Vec<ComparisonDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let service = TemplateComparisonsService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            app.paths.root.join("templates"),
        );
        op(&service)
            .map(|views| views.into_iter().map(Into::into).collect())
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// [`comparisons_run`] for a write (KV5, VW.5: the card's template's item type is noted).
async fn comparisons_write(
    state: State<'_, AppState>,
    template_id: i64,
    op: impl FnOnce(&TemplateComparisonsService<'_>) -> Result<Vec<ComparisonView>> + Send + 'static,
) -> std::result::Result<Vec<ComparisonDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        let item_type = noted_type(&app, Noted::Ref(TemplateRef::Template(template_id)));
        let service = TemplateComparisonsService::new(
            app.store.as_ref(),
            app.clock.as_ref(),
            app.paths.root.join("templates"),
        );
        let answer = op(&service)
            .map(|views| views.into_iter().map(Into::into).collect())
            .map_err(CommandError::from);
        announce(&app, item_type, answer)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn template_comparisons_list(
    state: State<'_, AppState>,
    template_id: CommandId,
) -> std::result::Result<Vec<ComparisonDto>, CommandError> {
    comparisons_run(state, move |s| s.comparisons(template_id.0)).await
}
#[tauri::command]
#[specta::specta]
#[allow(clippy::too_many_arguments)]
pub async fn template_comparison_set(
    state: State<'_, AppState>,
    template_id: CommandId,
    rule_id: Option<CommandId>,
    container_id: CommandId,
    other_template_id: CommandId,
    other_rule_id: Option<CommandId>,
    other_container_id: CommandId,
) -> std::result::Result<Vec<ComparisonDto>, CommandError> {
    let card = CardRef {
        template_id: template_id.0,
        rule_id: rule_id.map(|id| id.0),
        container_id: container_id.0,
    };
    let other = CardRef {
        template_id: other_template_id.0,
        rule_id: other_rule_id.map(|id| id.0),
        container_id: other_container_id.0,
    };
    comparisons_write(state, card.template_id, move |s| {
        s.comparison_set(card, other)
    })
    .await
}
#[tauri::command]
#[specta::specta]
pub async fn template_comparison_remove(
    state: State<'_, AppState>,
    template_id: CommandId,
    rule_id: Option<CommandId>,
    container_id: CommandId,
) -> std::result::Result<Vec<ComparisonDto>, CommandError> {
    let card = CardRef {
        template_id: template_id.0,
        rule_id: rule_id.map(|id| id.0),
        container_id: container_id.0,
    };
    comparisons_write(state, card.template_id, move |s| s.comparison_remove(card)).await
}
