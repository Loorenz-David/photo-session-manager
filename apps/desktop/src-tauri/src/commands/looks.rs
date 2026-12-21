//! NE10 (master plan §4.8; book `10K` §Design 4, MC-ND7; `10M` MC-ND8 §1, §4, MC-ND17): the
//! commands of Settings › Looks. Each is one call into `DevelopService`, run off the async
//! runtime; `look_get` also asks the lane for the reference photo's Before / After at
//! `visible_preview` (announced by `develop_rendered`, served at `psm-img://`), and `look_match`
//! decodes the approved picture the person chose (MC-ND17 §1) before the service fits it.
use crate::{
    commands::{
        develop::{DevelopChangesDto, DevelopLayerDto, InteractiveAddressDto},
        items::{CommandError, CommandId},
    },
    state::AppState,
};
use psm_core::{
    Error,
    domain::develop::{CameraBaseline, ChartResult, Layer, LookId, RenderSpec},
    events::AppEvent,
    mechanisms::develop::{hash12, spec_render_key},
    ports::{develop::DevelopLane, events::EventSink},
    services::{develop::DevelopService, looks::LookView},
};
use psm_integrations::develop::{
    DevelopRuntime,
    interactive::{encode_jpeg, image_url},
};
use serde::Serialize;
use specta::Type;
use std::{collections::BTreeMap, path::Path, sync::Arc};
use tauri::State;

/// A look's newest revision: its number and its three layers (control id → value).
#[derive(Serialize, Type)]
pub struct LookRevisionDto {
    #[specta(type = specta_typescript::Number)]
    pub rev: i64,
    #[specta(type = BTreeMap<String, specta_typescript::Any>)]
    pub global: Layer,
    #[specta(type = BTreeMap<String, specta_typescript::Any>)]
    pub subject: Layer,
    #[specta(type = BTreeMap<String, specta_typescript::Any>)]
    pub background: Layer,
}

/// One place that names the look: `kind` is `template_shot`, `rule_shot` or `settings`;
/// `label` reads "Chair · Front", "Chair · Big ones · Front" or "Settings: main look".
#[derive(Serialize, Type)]
pub struct LookPlaceDto {
    pub kind: String,
    pub label: String,
}

/// Where a look is used: the places in order (template shots, rules, Settings) and how many
/// photos name it.
#[derive(Serialize, Type)]
pub struct WhereUsedDto {
    pub places: Vec<LookPlaceDto>,
    #[specta(type = specta_typescript::Number)]
    pub photos: i64,
}

/// One entry of Settings › Looks. `matched`: `none`, `fitted` or `fitted_on_earlier_version`
/// ("Fitted on an earlier version of this look").
#[derive(Serialize, Type)]
pub struct LookViewDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub name: String,
    pub revision: LookRevisionDto,
    pub matched: String,
    pub where_used: WhereUsedDto,
    #[specta(type = Option<specta_typescript::Number>)]
    pub reference_photo_id: Option<i64>,
}

impl From<LookView> for LookViewDto {
    fn from(view: LookView) -> Self {
        let revision = view.look.revision;
        Self {
            id: view.look.id,
            name: view.look.name,
            revision: LookRevisionDto {
                rev: revision.rev,
                global: revision.layers.global,
                subject: revision.layers.subject,
                background: revision.layers.background,
            },
            matched: view.matched.as_str().into(),
            where_used: WhereUsedDto {
                places: view
                    .where_used
                    .places
                    .into_iter()
                    .map(|place| LookPlaceDto {
                        kind: place.kind.as_str().into(),
                        label: place.label,
                    })
                    .collect(),
                photos: view.where_used.photos,
            },
            reference_photo_id: view.reference_photo_id,
        }
    }
}

/// The reference photo of `look_get`: its Original (Capture One's first preview, when it has
/// one) and the addresses its Before and After will be served at (`develop_rendered` follows).
#[derive(Serialize, Type)]
pub struct LookReferenceDto {
    #[specta(type = specta_typescript::Number)]
    pub photo_id: i64,
    pub original: Option<String>,
    pub before: InteractiveAddressDto,
    pub after: InteractiveAddressDto,
}

#[derive(Serialize, Type)]
pub struct LookDetailDto {
    pub look: LookViewDto,
    pub reference: Option<LookReferenceDto>,
}

/// One camera's newest baseline (the Camera baseline card reads it).
#[derive(Serialize, Type)]
pub struct BaselineDto {
    pub camera_key: String,
    #[specta(type = specta_typescript::Number)]
    pub rev: i64,
    pub matrix: [[f64; 3]; 3],
    pub chart_edition: String,
    pub delta_e_mean: Option<f64>,
    pub delta_e_max: Option<f64>,
    /// When this revision was saved (ms since the epoch; NE19 "Calibrated <date>").
    #[specta(type = Option<specta_typescript::Number>)]
    pub created_at: Option<i64>,
}

impl From<CameraBaseline> for BaselineDto {
    fn from(b: CameraBaseline) -> Self {
        Self {
            camera_key: b.camera_key,
            rev: b.rev,
            matrix: b.calibration.matrix,
            chart_edition: b.chart_edition,
            delta_e_mean: b.delta_e_mean,
            created_at: b.created_at,
            delta_e_max: b.delta_e_max,
        }
    }
}

/// Runs `work` on the App build's develop service off the async runtime.
async fn on_service<T: Send + 'static>(
    state: &AppState,
    work: impl FnOnce(&DevelopService) -> psm_core::Result<T> + Send + 'static,
) -> Result<T, CommandError> {
    let service = state.mutate(|app| Ok(app.develop_service.clone()))?;
    Ok(tauri::async_runtime::spawn_blocking(move || work(&service))
        .await
        .map_err(|e| Error::InvalidData(e.to_string()))??)
}

/// `looks_list()` (READ, `qk.looks()`; `looks_changed` invalidates it).
#[tauri::command]
#[specta::specta]
pub async fn looks_list(state: State<'_, AppState>) -> Result<Vec<LookViewDto>, CommandError> {
    on_service(&state, |service| service.looks_list())
        .await
        .map(|views| views.into_iter().map(Into::into).collect())
}

/// Asks the lane for one reference rendering at `visible_preview` for the calling window; its
/// JPEG is kept in memory and `develop_rendered` announces it. Both renderings of one photo are
/// durable requests, so the After does not replace the Before in the queue (MC-ND15 §2 covers
/// one picture per photo).
fn request_reference(
    runtime: &DevelopRuntime,
    events: Arc<dyn EventSink>,
    window: &str,
    photo_id: i64,
    spec: RenderSpec,
) -> psm_core::Result<InteractiveAddressDto> {
    let render12 = hash12(&spec_render_key(&spec)?).to_owned();
    let url = image_url(photo_id, &render12);
    let cache = runtime.image_cache();
    let (window, key, address) = (window.to_owned(), render12.clone(), url.clone());
    let mut request = psm_core::domain::develop::LaneRequest::new(
        photo_id,
        psm_core::domain::develop::LanePurpose::VisiblePreview,
        spec,
        Box::new(move |result| match result.and_then(|f| encode_jpeg(&f)) {
            Ok(jpeg) => {
                cache.put(&window, photo_id, &key, jpeg);
                events.emit(AppEvent::DevelopRendered {
                    photo_id,
                    render12: key,
                    url: address,
                });
            }
            Err(error) => tracing::warn!(photo_id, %error, "look reference render failed"),
        }),
    );
    request.durable = true;
    runtime.request(request);
    Ok(InteractiveAddressDto { url, render12 })
}

/// `look_get(id)` (READ, `qk.look(id)`): the look, and with a reference photo its Original and
/// the addresses of its Before (the camera baseline only) and After (the look's newest revision);
/// both are asked of the lane now and announced by `develop_rendered`.
#[tauri::command]
#[specta::specta]
pub async fn look_get<R: tauri::Runtime>(
    webview: tauri::Webview<R>,
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<LookDetailDto, CommandError> {
    let (runtime, service, events, store) = state.mutate(|app| {
        let events: Arc<dyn EventSink> = app.events.clone();
        Ok((
            app.develop.clone(),
            app.develop_service.clone(),
            events,
            app.store.clone(),
        ))
    })?;
    let window = webview.label().to_owned();
    let detail = tauri::async_runtime::spawn_blocking(move || -> psm_core::Result<_> {
        let look = service.look_get(id.0)?;
        let reference = match service.look_reference_specs(id.0)? {
            Some((photo_id, before, after)) => {
                let original = psm_core::ports::store::Store::photo(store.as_ref(), photo_id)?
                    .original_preview_path;
                let before =
                    request_reference(&runtime, events.clone(), &window, photo_id, before)?;
                let after = request_reference(&runtime, events, &window, photo_id, after)?;
                Some(LookReferenceDto {
                    photo_id,
                    original,
                    before,
                    after,
                })
            }
            None => None,
        };
        Ok(LookDetailDto {
            look: look.into(),
            reference,
        })
    })
    .await
    .map_err(|e| Error::InvalidData(e.to_string()))??;
    Ok(detail)
}

/// `baselines_list()` (READ, `qk.baselines()`): each camera's newest baseline.
#[tauri::command]
#[specta::specta]
pub async fn baselines_list(state: State<'_, AppState>) -> Result<Vec<BaselineDto>, CommandError> {
    on_service(&state, |service| service.baselines())
        .await
        .map(|list| list.into_iter().map(Into::into).collect())
}

/// `look_create(name, from)` (ACTION): a new look, empty or holding look `from`'s layers.
#[tauri::command]
#[specta::specta]
pub async fn look_create(
    state: State<'_, AppState>,
    name: String,
    from: Option<CommandId>,
) -> Result<LookViewDto, CommandError> {
    let from: Option<LookId> = from.map(|id| id.0);
    on_service(&state, move |service| service.look_create(&name, from))
        .await
        .map(Into::into)
}

/// `look_rename(id, name)` (ACTION): no new revision.
#[tauri::command]
#[specta::specta]
pub async fn look_rename(
    state: State<'_, AppState>,
    id: CommandId,
    name: String,
) -> Result<LookViewDto, CommandError> {
    on_service(&state, move |service| service.look_rename(id.0, &name))
        .await
        .map(Into::into)
}

/// `look_save(id, layer, changes)` (ACTION): a new revision; the photos following it re-resolve.
#[tauri::command]
#[specta::specta]
pub async fn look_save(
    state: State<'_, AppState>,
    id: CommandId,
    layer: DevelopLayerDto,
    changes: DevelopChangesDto,
) -> Result<LookViewDto, CommandError> {
    on_service(&state, move |service| {
        service.look_save_changes(id.0, layer.into(), &changes.0)
    })
    .await
    .map(Into::into)
}

/// `look_duplicate(id)` (ACTION): "<name> copy" at revision 1.
#[tauri::command]
#[specta::specta]
pub async fn look_duplicate(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<LookViewDto, CommandError> {
    on_service(&state, move |service| service.look_duplicate(id.0))
        .await
        .map(Into::into)
}

/// `look_remove(id)` (ACTION): `look_in_use` while anything names it.
#[tauri::command]
#[specta::specta]
pub async fn look_remove(state: State<'_, AppState>, id: CommandId) -> Result<(), CommandError> {
    on_service(&state, move |service| service.look_remove(id.0)).await
}

/// `look_set_reference(id, photo_id)` (ACTION): `null` clears it.
#[tauri::command]
#[specta::specta]
pub async fn look_set_reference(
    state: State<'_, AppState>,
    id: CommandId,
    photo_id: Option<CommandId>,
) -> Result<LookViewDto, CommandError> {
    let photo_id = photo_id.map(|p| p.0);
    on_service(&state, move |service| {
        service.look_set_reference(id.0, photo_id)
    })
    .await
    .map(Into::into)
}

/// `look_match(id, approved_path)` (ACTION, MC-ND17): fits the look's `matched` from the chosen
/// approved picture of its reference photo; `not_same_photo` when the frames differ by more
/// than 1 %.
#[tauri::command]
#[specta::specta]
pub async fn look_match(
    state: State<'_, AppState>,
    id: CommandId,
    approved_path: String,
) -> Result<LookViewDto, CommandError> {
    let runtime = state.mutate(|app| Ok(app.develop.clone()))?;
    on_service(&state, move |service| {
        let approved = psm_infra::imaging::read_approved(Path::new(&approved_path))?;
        let lane: &dyn DevelopLane = runtime.as_ref();
        service.look_match(id.0, lane, &approved)
    })
    .await
    .map(Into::into)
}

/// `look_clear_match(id)` (ACTION): a new revision without `matched`.
#[tauri::command]
#[specta::specta]
pub async fn look_clear_match(
    state: State<'_, AppState>,
    id: CommandId,
) -> Result<LookViewDto, CommandError> {
    on_service(&state, move |service| service.look_clear_match(id.0))
        .await
        .map(Into::into)
}

/// Whether a look id may be named by a template shot or Settings (exists, not removed); an
/// unknown or removed one is refused with `invalid_data` (NE10 Task 5).
pub fn check_look(
    store: &dyn psm_core::ports::develop::DevelopStore,
    look: Option<i64>,
) -> psm_core::Result<()> {
    match look {
        Some(id) if !psm_core::services::looks::LooksService::new(store).usable(id)? => {
            Err(Error::InvalidData(format!("look {id} does not exist")))
        }
        _ => Ok(()),
    }
}

/// NE18 (MC-ND16 §A.5): one chart measurement as the card shows it; nothing is stored until
/// `chart_confirm(token)`.
#[derive(Serialize, Type)]
pub struct ChartResultDto {
    pub token: String,
    pub camera_key: String,
    pub mean: f64,
    pub max: f64,
    /// ΔE2000 per patch, patch 1 first.
    pub per_patch: Vec<f64>,
    /// NE19: per patch (patch 1 first), the reference colour in linear sRGB.
    pub reference: Vec<[f64; 3]>,
    /// NE19: per patch (patch 1 first), the measured colour after calibration in linear sRGB.
    pub measured: Vec<[f64; 3]>,
}

impl From<ChartResult> for ChartResultDto {
    fn from(r: ChartResult) -> Self {
        Self {
            token: r.token,
            camera_key: r.camera_key,
            mean: r.mean,
            max: r.max,
            per_patch: r.per_patch,
            reference: r.reference,
            measured: r.measured,
        }
    }
}

/// `chart_measure(photo_id, corners, edition)` (ACTION, MC-ND16 §A): `corners` are the outer
/// corners of the chart's 24-patch area as fractions of the photo (patch 1, 6, 24, 19 as seen);
/// `edition` is `"2014"`. The photo is developed neutrally on the lane (the command awaits it, as
/// `look_match` does), then sampled, fitted and evaluated; `perspective_invalid` for unusable
/// corners, `invalid_data` for an unknown edition or camera.
#[tauri::command]
#[specta::specta]
pub async fn chart_measure(
    state: State<'_, AppState>,
    photo_id: CommandId,
    corners: [[f64; 2]; 4],
    edition: String,
) -> Result<ChartResultDto, CommandError> {
    let runtime = state.mutate(|app| Ok(app.develop.clone()))?;
    on_service(&state, move |service| {
        let lane: &dyn DevelopLane = runtime.as_ref();
        service.chart_measure(photo_id.0, corners, &edition, lane)
    })
    .await
    .map(Into::into)
}

/// `chart_confirm(token)` (ACTION): the measurement becomes the camera's new baseline revision;
/// `invalid_data` for an unknown or already used token.
#[tauri::command]
#[specta::specta]
pub async fn chart_confirm(
    state: State<'_, AppState>,
    token: String,
) -> Result<BaselineDto, CommandError> {
    on_service(&state, move |service| service.chart_confirm(&token))
        .await
        .map(Into::into)
}
