//! NE5 (master plan §4.8; book `10K` §Design 3, `10M` MC-ND10 §4): the develop reads of the
//! window. Thin: the answer is `DevelopService::view`'s.
//!
//! NE8 (master plan §4.8; book `10K` §What the photographer gets 2, NS7; `10M` MC-ND9 §2,
//! MC-ND15 §6): the Look section's actions. Each is one call into `DevelopService` (the
//! interactive render: one call into `develop::interactive::request`), run off the async
//! runtime; none awaits a render.
use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::{
    Error,
    domain::develop::{
        ControlDefault, DevelopControlValue, DevelopControlsView, DevelopLookView, DevelopSource,
        DevelopView, Layer, LayerName, LookOrigin, PinState, RecipeLayers,
    },
    mechanisms::develop::CONTROLS,
    ports::events::EventSink,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use specta::Type;
use std::{collections::BTreeMap, sync::Arc};
use tauri::State;

/// Where a photo's pixels come from (MC-ND14): `capture_one` or `native`.
#[derive(Serialize, Deserialize, Type, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum DevelopSourceDto {
    CaptureOne,
    Native,
}

impl From<DevelopSourceDto> for DevelopSource {
    fn from(value: DevelopSourceDto) -> Self {
        match value {
            DevelopSourceDto::CaptureOne => Self::CaptureOne,
            DevelopSourceDto::Native => Self::Native,
        }
    }
}

impl From<DevelopSource> for DevelopSourceDto {
    fn from(value: DevelopSource) -> Self {
        match value {
            DevelopSource::CaptureOne => Self::CaptureOne,
            DevelopSource::Native => Self::Native,
        }
    }
}

/// MC-ND9 §2's pin state of the photo.
#[derive(Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PinStateDto {
    Following,
    LookPinned,
    Pinned,
}

impl From<PinState> for PinStateDto {
    fn from(value: PinState) -> Self {
        match value {
            PinState::Following => Self::Following,
            PinState::LookPinned => Self::LookPinned,
            PinState::Pinned => Self::Pinned,
        }
    }
}

/// NE8: where the photo's look came from.
#[derive(Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum LookOriginDto {
    TemplateShot,
    SettingsMain,
    SettingsCondition,
    Picked,
}

impl From<LookOrigin> for LookOriginDto {
    fn from(value: LookOrigin) -> Self {
        match value {
            LookOrigin::TemplateShot => Self::TemplateShot,
            LookOrigin::SettingsMain => Self::SettingsMain,
            LookOrigin::SettingsCondition => Self::SettingsCondition,
            LookOrigin::Picked => Self::Picked,
        }
    }
}

/// NE8: the photo's look (the picker's value) and where it came from.
#[derive(Serialize, Type)]
pub struct DevelopLookDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub name: String,
    pub origin: LookOriginDto,
    /// With `template_shot`: the shot's name (`null` when the shot has none).
    pub shot_name: Option<String>,
}

impl From<DevelopLookView> for DevelopLookDto {
    fn from(value: DevelopLookView) -> Self {
        Self {
            id: value.id,
            name: value.name,
            origin: value.origin.into(),
            shot_name: value.shot_name,
        }
    }
}

/// One control's resolved value (its unit's JSON) and whether the photo layer holds it.
#[derive(Serialize, Type)]
pub struct ControlValueDto {
    #[specta(type = specta_typescript::Any)]
    pub value: Value,
    pub held_by_photo: bool,
}

/// Per layer, control id → its value (empty before the photo's first resolve).
#[derive(Serialize, Type)]
pub struct DevelopControlsDto {
    pub global: BTreeMap<String, ControlValueDto>,
    pub subject: BTreeMap<String, ControlValueDto>,
    pub background: BTreeMap<String, ControlValueDto>,
}

impl From<DevelopControlsView> for DevelopControlsDto {
    fn from(value: DevelopControlsView) -> Self {
        let layer = |values: BTreeMap<String, DevelopControlValue>| {
            values
                .into_iter()
                .map(|(id, v)| {
                    (
                        id,
                        ControlValueDto {
                            value: v.value,
                            held_by_photo: v.held_by_photo,
                        },
                    )
                })
                .collect()
        };
        Self {
            global: layer(value.global),
            subject: layer(value.subject),
            background: layer(value.background),
        }
    }
}

/// The photo's own source and the asset paths of its two Adjusted renderings (the native one
/// only while current); NE8: its look, `by_hand`, pin state and controls.
#[derive(Serialize, Type)]
pub struct DevelopViewDto {
    #[specta(type = specta_typescript::Number)]
    pub photo_id: i64,
    pub source: DevelopSourceDto,
    pub native_preview: Option<String>,
    pub capture_one_preview: Option<String>,
    pub render12: Option<String>,
    pub stale: bool,
    pub look: Option<DevelopLookDto>,
    pub by_hand: bool,
    pub pin_state: PinStateDto,
    pub controls: DevelopControlsDto,
}

impl From<DevelopView> for DevelopViewDto {
    fn from(value: DevelopView) -> Self {
        Self {
            photo_id: value.photo_id,
            source: value.source.into(),
            native_preview: value.native_preview,
            capture_one_preview: value.capture_one_preview,
            render12: value.render12,
            stale: value.stale,
            look: value.look.map(Into::into),
            by_hand: value.by_hand,
            pin_state: value.pin_state.into(),
            controls: value.controls.into(),
        }
    }
}

/// `develop_get(photo_id)` (READ, `qk.develop(photoId)`; `develop_changed` invalidates it).
#[tauri::command]
#[specta::specta]
pub async fn develop_get(
    state: State<'_, AppState>,
    photo_id: CommandId,
) -> Result<DevelopViewDto, CommandError> {
    // The service is the App build's; its Arc is taken under the lock and the read runs outside it.
    let service = state.mutate(|app| Ok(app.develop_service.clone()))?;
    let view = tauri::async_runtime::spawn_blocking(move || service.view(photo_id.0))
        .await
        .map_err(|e| Error::InvalidData(e.to_string()))??;
    Ok(view.into())
}

// --- NE8 ---

/// One registered control (MC-ND8 §2): its unit, range and default, so no screen hard-codes one.
#[derive(Serialize, Type)]
pub struct ControlDto {
    pub id: String,
    pub unit: String,
    #[specta(type = specta_typescript::Number)]
    pub min: i64,
    #[specta(type = specta_typescript::Number)]
    pub max: i64,
    /// The default in the control's own JSON (an integer, `null` = as shot, `[]`, or the wheel).
    #[specta(type = specta_typescript::Any)]
    pub default: Value,
}

/// The adjustment layer a change is written to.
#[derive(Deserialize, Type, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum DevelopLayerDto {
    Global,
    Subject,
    Background,
}

impl From<DevelopLayerDto> for LayerName {
    fn from(value: DevelopLayerDto) -> Self {
        match value {
            DevelopLayerDto::Global => Self::Global,
            DevelopLayerDto::Subject => Self::Subject,
            DevelopLayerDto::Background => Self::Background,
        }
    }
}

/// A change set: control id → its new value in the control's unit, or `null` for "not held".
#[derive(Deserialize, Type, Default)]
pub struct DevelopChangesDto(#[specta(type = BTreeMap<String, specta_typescript::Any>)] pub Layer);

/// The session layer's changes per layer (each as [`DevelopChangesDto`]; a missing layer is no
/// change).
#[derive(Deserialize, Type)]
pub struct SessionChangesDto {
    #[serde(default)]
    pub global: DevelopChangesDto,
    #[serde(default)]
    pub subject: DevelopChangesDto,
    #[serde(default)]
    pub background: DevelopChangesDto,
}

/// What `develop_interactive` answers at once: the address the image will be served at.
#[derive(Serialize, Type)]
pub struct InteractiveAddressDto {
    pub url: String,
    pub render12: String,
}

/// Runs `work` on the App build's develop service off the async runtime.
async fn on_service<T: Send + 'static>(
    state: &AppState,
    work: impl FnOnce(&psm_core::services::develop::DevelopService) -> psm_core::Result<T>
    + Send
    + 'static,
) -> Result<T, CommandError> {
    let service = state.mutate(|app| Ok(app.develop_service.clone()))?;
    Ok(tauri::async_runtime::spawn_blocking(move || work(&service))
        .await
        .map_err(|e| Error::InvalidData(e.to_string()))??)
}

fn views(views: Vec<DevelopView>) -> Vec<DevelopViewDto> {
    views.into_iter().map(Into::into).collect()
}

fn ids(ids: Vec<CommandId>) -> Vec<i64> {
    ids.into_iter().map(|id| id.0).collect()
}

/// `develop_controls()` (READ, `qk.developControls()`): the registry, in its order.
#[tauri::command]
#[specta::specta]
pub async fn develop_controls() -> Vec<ControlDto> {
    CONTROLS
        .iter()
        .map(|spec| ControlDto {
            id: spec.id.into(),
            unit: spec.unit.into(),
            min: spec.min,
            max: spec.max,
            default: match spec.default {
                ControlDefault::Integer(value) => json!(value),
                ControlDefault::Null => Value::Null,
                ControlDefault::EmptyList => json!([]),
                ControlDefault::ZeroWheel => {
                    json!({"shadows": [0, 0, 0], "midtones": [0, 0, 0], "highlights": [0, 0, 0]})
                }
            },
        })
        .collect()
}

/// `develop_adjust(photo_id, layer, changes, gesture_id)` (ACTION): a person's write of the photo
/// layer; writes with one `gesture_id` are one undo step.
#[tauri::command]
#[specta::specta]
pub async fn develop_adjust(
    state: State<'_, AppState>,
    photo_id: CommandId,
    layer: DevelopLayerDto,
    changes: DevelopChangesDto,
    gesture_id: Option<String>,
) -> Result<DevelopViewDto, CommandError> {
    on_service(&state, move |service| {
        service.adjust(photo_id.0, layer.into(), &changes.0, gesture_id)?;
        service.view(photo_id.0)
    })
    .await
    .map(Into::into)
}

/// `develop_back_to_look(photo_ids)` (ACTION): one undo step.
#[tauri::command]
#[specta::specta]
pub async fn develop_back_to_look(
    state: State<'_, AppState>,
    photo_ids: Vec<CommandId>,
) -> Result<Vec<DevelopViewDto>, CommandError> {
    let photo_ids = ids(photo_ids);
    on_service(&state, move |service| service.back_to_look_many(&photo_ids))
        .await
        .map(views)
}

/// `develop_set_look(photo_ids, look_id)` (ACTION): the look picker; `null` = no look.
#[tauri::command]
#[specta::specta]
pub async fn develop_set_look(
    state: State<'_, AppState>,
    photo_ids: Vec<CommandId>,
    look_id: Option<CommandId>,
) -> Result<Vec<DevelopViewDto>, CommandError> {
    let photo_ids = ids(photo_ids);
    let look_id = look_id.map(|id| id.0);
    on_service(&state, move |service| {
        service.set_look_many(&photo_ids, look_id)
    })
    .await
    .map(views)
}

/// `develop_copy_to(photo_id, photo_ids)` (ACTION): Copy to selected; answers the targets.
#[tauri::command]
#[specta::specta]
pub async fn develop_copy_to(
    state: State<'_, AppState>,
    photo_id: CommandId,
    photo_ids: Vec<CommandId>,
) -> Result<Vec<DevelopViewDto>, CommandError> {
    let photo_ids = ids(photo_ids);
    on_service(&state, move |service| {
        service.copy_develop(photo_id.0, &photo_ids)
    })
    .await
    .map(views)
}

// --- NE12 ---

/// `session_source_set(session_id, source)` (ACTION; book `10M` MC-ND14 §2): the session's source
/// for its unpinned photos (pinned ones keep theirs); answers how many photos switched. The
/// switched photos' develops run on the background lane; `develop_changed` follows per photo.
#[tauri::command]
#[specta::specta]
pub async fn session_source_set(
    state: State<'_, AppState>,
    session_id: CommandId,
    source: DevelopSourceDto,
) -> Result<u32, CommandError> {
    on_service(&state, move |service| {
        service.set_session_source(session_id.0, source.into())
    })
    .await
    .map(|switched| u32::try_from(switched.len()).unwrap_or(u32::MAX))
}

/// `develop_natively(photo_ids)` (ACTION; MC-ND14 §2): Develop natively on the chosen photos,
/// pinned ones included; answers their develop views.
#[tauri::command]
#[specta::specta]
pub async fn develop_natively(
    state: State<'_, AppState>,
    photo_ids: Vec<CommandId>,
) -> Result<Vec<DevelopViewDto>, CommandError> {
    let photo_ids = ids(photo_ids);
    on_service(&state, move |service| service.develop_natively(&photo_ids))
        .await
        .map(views)
}

/// A session or a selection is re-resolved by the current native engine as one undo step.
#[tauri::command]
#[specta::specta]
pub async fn redevelop(
    state: State<'_, AppState>,
    session_id: Option<CommandId>,
    photo_ids: Vec<CommandId>,
) -> Result<Vec<DevelopViewDto>, CommandError> {
    let photo_ids = ids(photo_ids);
    on_service(&state, move |service| {
        service.redevelop(session_id.map(|id| id.0), &photo_ids)
    })
    .await
    .map(views)
}

#[derive(Serialize, Type)]
pub struct ReadinessDto {
    pub ready: bool,
    pub nd1: CoverageDto,
    pub nd2: CalibrationDto,
    pub nd3: ApprovalDto,
    pub nd4: TimingsDto,
}
#[derive(Serialize, Type)]
pub struct CoverageDto {
    #[specta(type = specta_typescript::Number)]
    pub developed: i64,
    #[specta(type = specta_typescript::Number)]
    pub failed: i64,
    #[specta(type = specta_typescript::Number)]
    pub days_covered: i64,
    pub passed: bool,
}
#[derive(Serialize, Type)]
pub struct CalibrationDto {
    pub camera_key: Option<String>,
    pub delta_e_mean: Option<f64>,
    pub delta_e_max: Option<f64>,
    pub passed: bool,
    pub message: Option<String>,
}
#[derive(Serialize, Type)]
pub struct ApprovalDto {
    pub approved: bool,
    #[specta(type = Option<specta_typescript::Number>)]
    pub approved_at: Option<i64>,
}
#[derive(Serialize, Type)]
pub struct TimingsDto {
    #[specta(type = Option<specta_typescript::Number>)]
    pub arrival_p95_ms: Option<i64>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub interactive_p95_ms: Option<i64>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub output_p95_ms: Option<i64>,
    #[specta(type = [specta_typescript::Number; 3])]
    pub samples: [i64; 3],
    pub passed: bool,
}

impl From<psm_core::domain::develop::Readiness> for ReadinessDto {
    fn from(value: psm_core::domain::develop::Readiness) -> Self {
        Self {
            ready: value.ready,
            nd1: CoverageDto {
                developed: value.nd1.developed as i64,
                failed: value.nd1.failed as i64,
                days_covered: value.nd1.days_covered as i64,
                passed: value.nd1.passed,
            },
            nd2: CalibrationDto {
                camera_key: value.nd2.camera_key,
                delta_e_mean: value.nd2.delta_e_mean,
                delta_e_max: value.nd2.delta_e_max,
                passed: value.nd2.passed,
                message: value.nd2.message,
            },
            nd3: ApprovalDto {
                approved: value.nd3.approved,
                approved_at: value.nd3.approved_at,
            },
            nd4: TimingsDto {
                arrival_p95_ms: value.nd4.arrival_p95_ms,
                interactive_p95_ms: value.nd4.interactive_p95_ms,
                output_p95_ms: value.nd4.output_p95_ms,
                samples: value.nd4.samples.map(|n| n as i64),
                passed: value.nd4.passed,
            },
        }
    }
}

/// The report is read-only: the owner switches the source separately after their checks.
#[tauri::command]
#[specta::specta]
pub async fn readiness_get(state: State<'_, AppState>) -> Result<ReadinessDto, CommandError> {
    let service = state.mutate(|app| Ok(app.readiness.clone()))?;
    let report = tauri::async_runtime::spawn_blocking(move || service.get())
        .await
        .map_err(|e| Error::InvalidData(e.to_string()))??;
    Ok(report.into())
}

#[tauri::command]
#[specta::specta]
pub async fn readiness_mark_look_approved(
    state: State<'_, AppState>,
    on: bool,
) -> Result<ReadinessDto, CommandError> {
    let service = state.mutate(|app| Ok(app.readiness.clone()))?;
    let report = tauri::async_runtime::spawn_blocking(move || service.mark_look_approved(on))
        .await
        .map_err(|e| Error::InvalidData(e.to_string()))??;
    Ok(report.into())
}

/// `develop_save_as_look(photo_id, name)` (ACTION).
#[tauri::command]
#[specta::specta]
pub async fn develop_save_as_look(
    state: State<'_, AppState>,
    photo_id: CommandId,
    name: String,
) -> Result<DevelopViewDto, CommandError> {
    on_service(&state, move |service| {
        service.save_as_look(photo_id.0, &name)
    })
    .await
    .map(Into::into)
}

/// `develop_session_layer_set(session_id, changes)` (ACTION): answers the session's photos.
#[tauri::command]
#[specta::specta]
pub async fn develop_session_layer_set(
    state: State<'_, AppState>,
    session_id: CommandId,
    changes: SessionChangesDto,
) -> Result<Vec<DevelopViewDto>, CommandError> {
    let changes = RecipeLayers {
        global: changes.global.0,
        subject: changes.subject.0,
        background: changes.background.0,
    };
    on_service(&state, move |service| {
        service.set_session_layer_changes(session_id.0, &changes)
    })
    .await
    .map(views)
}

/// `develop_interactive(photo_id, layer, changes)` (ACTION): an unsaved change rendered on the
/// lane for the calling window; answers its address at once (`develop_rendered` follows).
#[tauri::command]
#[specta::specta]
pub async fn develop_interactive<R: tauri::Runtime>(
    webview: tauri::Webview<R>,
    state: State<'_, AppState>,
    photo_id: CommandId,
    layer: DevelopLayerDto,
    changes: DevelopChangesDto,
) -> Result<InteractiveAddressDto, CommandError> {
    let (runtime, service, events) = state.mutate(|app| {
        let events: Arc<dyn EventSink> = app.events.clone();
        Ok((app.develop.clone(), app.develop_service.clone(), events))
    })?;
    let window = webview.label().to_owned();
    let address = tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::develop::interactive::request(
            &runtime,
            &service,
            events,
            &window,
            photo_id.0,
            layer.into(),
            &changes.0,
        )
    })
    .await
    .map_err(|e| Error::InvalidData(e.to_string()))??;
    Ok(InteractiveAddressDto {
        url: address.url,
        render12: address.render12,
    })
}
