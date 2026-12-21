//! SC1 (master plan §4.8; book `10L` SR17, `10M` MC-SR7 §1, §5): the studio commands. `studio_get`
//! reads the active set with its wide plate and the open arm; `plate_arm` (Retake wide plate),
//! `plate_arm_cancel`, `studio_set_name` and `studio_set_active` change it and answer the studio
//! as `studio_get` shows it; each change is announced by `studio_changed`. Each command is one
//! call into `StudioService`, run off the async runtime. SC3 (book `10M` MC-SR9 §5–§6): the set's
//! method order (`studio_set_methods`), the roller kinds (`roller_kind_create`, `roller_kind_save`,
//! `roller_kind_remove`) and the person's marks on a photo (`cleanup_mark_roller`,
//! `cleanup_unmark`). SC4 (MC-SR10, 10L §What the photographer gets 4): `cleanup_get`.
use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::{
    Error,
    domain::studio::{
        CleanupMark, CleanupView, ColourParams, LocationParams, MarkBox, RollerKind,
        RollerKindDraft, RollerParams, ShapeParams, StudioSet, StudioView, WidePlateState,
    },
    services::studio::StudioService,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

/// One studio set.
#[derive(Serialize, Type)]
pub struct StudioSetDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub name: String,
    pub active: bool,
    /// SC3: the methods tried per region, in order (`["surround"]` by default).
    pub methods: Vec<String>,
    pub set_region: Option<Vec<[f64; 2]>>,
    pub reference_white: [f64; 3],
    pub even_background: bool,
}

impl From<StudioSet> for StudioSetDto {
    fn from(set: StudioSet) -> Self {
        Self {
            id: set.id,
            name: set.name,
            active: set.active,
            methods: set.methods,
            set_region: set.set_region,
            reference_white: set.reference_white,
            even_background: set.even_background,
        }
    }
}

/// SC3: the colour finder's hue band (degrees, wrapping through 0 when `hue_from > hue_to`) and
/// least saturation (0…1).
#[derive(Serialize, Deserialize, Type)]
pub struct ColourParamsDto {
    pub hue_from: f64,
    pub hue_to: f64,
    pub min_saturation: f64,
}

/// SC3: the shape finder's outline (analysis pixels from the roller's bottom-centre, y down).
#[derive(Serialize, Deserialize, Type)]
pub struct ShapeParamsDto {
    pub outline: Vec<[f64; 2]>,
}

/// SC3: the location gate's radius (analysis pixels).
#[derive(Serialize, Deserialize, Type)]
pub struct LocationParamsDto {
    pub radius_px: f64,
}

/// SC3: a kind's parameters per finder (`null` until given).
#[derive(Serialize, Deserialize, Type, Default)]
pub struct RollerParamsDto {
    #[serde(default)]
    pub colour: Option<ColourParamsDto>,
    #[serde(default)]
    pub shape: Option<ShapeParamsDto>,
    #[serde(default)]
    pub location: Option<LocationParamsDto>,
}

impl From<RollerParams> for RollerParamsDto {
    fn from(p: RollerParams) -> Self {
        Self {
            colour: p.colour.map(|c| ColourParamsDto {
                hue_from: c.hue_from,
                hue_to: c.hue_to,
                min_saturation: c.min_saturation,
            }),
            shape: p.shape.map(|s| ShapeParamsDto { outline: s.outline }),
            location: p.location.map(|l| LocationParamsDto {
                radius_px: l.radius_px,
            }),
        }
    }
}

impl From<RollerParamsDto> for RollerParams {
    fn from(p: RollerParamsDto) -> Self {
        Self {
            colour: p.colour.map(|c| ColourParams {
                hue_from: c.hue_from,
                hue_to: c.hue_to,
                min_saturation: c.min_saturation,
            }),
            shape: p.shape.map(|s| ShapeParams { outline: s.outline }),
            location: p.location.map(|l| LocationParams {
                radius_px: l.radius_px,
            }),
        }
    }
}

/// SC3 (10L §Domain model): one roller kind of the active set. `role` = `roller` (the only value
/// of the first build); `finders` ordered (`colour`, `shape`, `location`); `rev` + 1 on each save.
#[derive(Serialize, Type)]
pub struct RollerKindDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    #[specta(type = specta_typescript::Number)]
    pub set_id: i64,
    pub name: String,
    pub role: String,
    pub height_mm: f64,
    pub finders: Vec<String>,
    pub params: RollerParamsDto,
    pub threshold: f64,
    #[specta(type = specta_typescript::Number)]
    pub rev: i64,
}

impl From<RollerKind> for RollerKindDto {
    fn from(k: RollerKind) -> Self {
        Self {
            id: k.id,
            set_id: k.set_id,
            name: k.name,
            role: k.role.as_str().into(),
            height_mm: k.height_mm,
            finders: k.finders,
            params: k.params.into(),
            threshold: k.threshold,
            rev: k.rev,
        }
    }
}

/// SC3: what `roller_kind_create` / `roller_kind_save` write (`threshold` absent: 0.8 for a new
/// kind, unchanged on a save).
#[derive(Deserialize, Type)]
pub struct RollerKindInput {
    pub name: String,
    pub height_mm: f64,
    pub finders: Vec<String>,
    #[serde(default)]
    pub params: RollerParamsDto,
    #[serde(default)]
    pub threshold: Option<f64>,
}

impl From<RollerKindInput> for RollerKindDraft {
    fn from(k: RollerKindInput) -> Self {
        Self {
            name: k.name,
            height_mm: k.height_mm,
            finders: k.finders,
            params: k.params.into(),
            threshold: k.threshold,
        }
    }
}

/// SC3 (MC-SR9 §5): a Mark roller box, as fractions 0…1 of the photo's frame.
#[derive(Serialize, Deserialize, Type, Clone, Copy)]
pub struct MarkBoxDto {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// SC3: one of a photo's marks: the kind chosen and its box.
#[derive(Serialize, Type)]
pub struct CleanupMarkDto {
    #[specta(type = specta_typescript::Number)]
    pub kind_id: i64,
    pub bounds: MarkBoxDto,
}

impl From<CleanupMark> for CleanupMarkDto {
    fn from(m: CleanupMark) -> Self {
        Self {
            kind_id: m.kind_id,
            bounds: MarkBoxDto {
                x: m.bounds.x,
                y: m.bounds.y,
                w: m.bounds.w,
                h: m.bounds.h,
            },
        }
    }
}

/// The set's wide plate: `state` = `missing` | `present`; `taken_at` (ms) its capture time.
#[derive(Serialize, Type)]
pub struct WidePlateDto {
    pub state: String,
    #[specta(type = Option<specta_typescript::Number>)]
    pub taken_at: Option<i64>,
    /// SC8: the absolute path of the plate's analysis rendition on disk (`convertFileSrc`), or
    /// `null` when there is none.
    pub preview_path: Option<String>,
}

/// SC8: the newest contact-shadow calibration of the active set: its radius at analysis size,
/// its strength at contact (0…1) and its revision.
#[derive(Serialize, Type)]
pub struct ContactShadowDto {
    pub radius_px: f64,
    pub density: f64,
    #[specta(type = specta_typescript::Number)]
    pub rev: i64,
}

/// `studio_get`: the active set, every set, its wide plate, and whether Retake wide plate is armed
/// (with the session it was pressed in).
#[derive(Serialize, Type)]
pub struct StudioViewDto {
    pub set: StudioSetDto,
    pub sets: Vec<StudioSetDto>,
    pub wide_plate: WidePlateDto,
    pub armed: bool,
    #[specta(type = Option<specta_typescript::Number>)]
    pub armed_session_id: Option<i64>,
    /// SC3: the active set's roller kinds, by id.
    pub roller_kinds: Vec<RollerKindDto>,
    /// SC8: the newest contact-shadow calibration, or `null` when not calibrated.
    pub contact_shadow: Option<ContactShadowDto>,
}

impl From<StudioView> for StudioViewDto {
    fn from(view: StudioView) -> Self {
        Self {
            set: view.set.into(),
            sets: view.sets.into_iter().map(Into::into).collect(),
            wide_plate: WidePlateDto {
                state: match view.wide_plate.state {
                    WidePlateState::Missing => "missing",
                    WidePlateState::Present => "present",
                }
                .into(),
                taken_at: view.wide_plate.taken_at,
                preview_path: view.wide_plate.preview_path,
            },
            armed: view.armed,
            armed_session_id: view.armed_session_id,
            roller_kinds: view.roller_kinds.into_iter().map(Into::into).collect(),
            contact_shadow: view.contact_shadow.map(|c| ContactShadowDto {
                radius_px: c.radius_px,
                density: c.density,
                rev: c.rev,
            }),
        }
    }
}

async fn on_service(
    state: &AppState,
    work: impl FnOnce(&StudioService) -> psm_core::Result<StudioView> + Send + 'static,
) -> Result<StudioViewDto, CommandError> {
    Ok(run(state, work).await?.into())
}

async fn run<T: Send + 'static>(
    state: &AppState,
    work: impl FnOnce(&StudioService) -> psm_core::Result<T> + Send + 'static,
) -> Result<T, CommandError> {
    let service = state.mutate(|app| Ok(psm_integrations::studio::service_of_app(app)))?;
    Ok(tauri::async_runtime::spawn_blocking(move || work(&service))
        .await
        .map_err(|e| Error::InvalidData(e.to_string()))??)
}

fn marks(marks: Vec<CleanupMark>) -> Vec<CleanupMarkDto> {
    marks.into_iter().map(Into::into).collect()
}

/// `studio_get()` (READ, `qk.studio()`; `studio_changed` invalidates it).
#[tauri::command]
#[specta::specta]
pub async fn studio_get(state: State<'_, AppState>) -> Result<StudioViewDto, CommandError> {
    on_service(&state, StudioService::get).await
}

/// `plate_arm(session_id)` (ACTION): Retake wide plate — the next exposure becomes the active
/// set's wide plate. `session_id` must be the active session (`invalid_value` otherwise).
#[tauri::command]
#[specta::specta]
pub async fn plate_arm(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<StudioViewDto, CommandError> {
    on_service(&state, move |service| service.arm(session_id.0)).await
}

/// `plate_arm_cancel()` (ACTION): Cancel.
#[tauri::command]
#[specta::specta]
pub async fn plate_arm_cancel(state: State<'_, AppState>) -> Result<StudioViewDto, CommandError> {
    on_service(&state, StudioService::cancel).await
}

/// `studio_set_name(set_id, name)` (ACTION).
#[tauri::command]
#[specta::specta]
pub async fn studio_set_name(
    state: State<'_, AppState>,
    set_id: CommandId,
    name: String,
) -> Result<StudioViewDto, CommandError> {
    on_service(&state, move |service| service.set_name(set_id.0, &name)).await
}

/// `studio_set_active(set_id)` (ACTION): the one active set.
#[tauri::command]
#[specta::specta]
pub async fn studio_set_active(
    state: State<'_, AppState>,
    set_id: CommandId,
) -> Result<StudioViewDto, CommandError> {
    on_service(&state, move |service| service.set_active(set_id.0)).await
}

/// `studio_set_methods(order)` (ACTION; MC-SR9 §6, N14): the active set's method order. An
/// unknown or repeated name and the reserved `plate` are refused (`invalid_data`).
#[tauri::command]
#[specta::specta]
pub async fn studio_set_methods(
    state: State<'_, AppState>,
    order: Vec<String>,
) -> Result<StudioViewDto, CommandError> {
    on_service(&state, move |service| service.set_methods(&order)).await
}

/// `roller_kind_create(kind)` (ACTION): a new kind of the active set (`role` roller, `threshold`
/// 0.8 unless given, `rev` 1).
#[tauri::command]
#[specta::specta]
pub async fn roller_kind_create(
    state: State<'_, AppState>,
    kind: RollerKindInput,
) -> Result<StudioViewDto, CommandError> {
    on_service(&state, move |service| {
        service.roller_kind_create(kind.into())
    })
    .await
}

/// `roller_kind_save(kind_id, kind)` (ACTION): replaces the kind's fields (`rev` + 1).
#[tauri::command]
#[specta::specta]
pub async fn roller_kind_save(
    state: State<'_, AppState>,
    kind_id: CommandId,
    kind: RollerKindInput,
) -> Result<StudioViewDto, CommandError> {
    on_service(&state, move |service| {
        service.roller_kind_save(kind_id.0, kind.into())
    })
    .await
}

/// `roller_kind_remove(kind_id)` (ACTION).
#[tauri::command]
#[specta::specta]
pub async fn roller_kind_remove(
    state: State<'_, AppState>,
    kind_id: CommandId,
) -> Result<StudioViewDto, CommandError> {
    on_service(&state, move |service| service.roller_kind_remove(kind_id.0)).await
}

/// `cleanup_mark_roller(photo_id, kind_id, box)` (ACTION; MC-SR9 §5): Mark roller — the box
/// (`mark_box`, fractions of the photo) becomes a mark of that kind on that photo only. The
/// photo's marks after it.
#[tauri::command]
#[specta::specta]
pub async fn cleanup_mark_roller(
    state: State<'_, AppState>,
    photo_id: CommandId,
    kind_id: CommandId,
    mark_box: MarkBoxDto,
) -> Result<Vec<CleanupMarkDto>, CommandError> {
    let bounds = MarkBox {
        x: mark_box.x,
        y: mark_box.y,
        w: mark_box.w,
        h: mark_box.h,
    };
    run(&state, move |service| {
        service.mark_roller(photo_id.0, kind_id.0, bounds)
    })
    .await
    .map(marks)
}

/// SC4 (F3): one accepted region as `cleanup_get` shows it: its box in fractions 0…1 of the
/// photo's frame, the finders that found it (`mark` for a person's mark), its confidence and its
/// method (`name@version`; `null` = no method, the region stays).
#[derive(Serialize, Type)]
pub struct CleanupFoundDto {
    #[specta(type = specta_typescript::Number)]
    pub kind_id: i64,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub finders: Vec<String>,
    pub confidence: f64,
    pub method: Option<String>,
}

/// SC4 (F3): accepted roller regions, those rebuilt, those left.
#[derive(Serialize, Type)]
pub struct CleanupSummaryDto {
    pub rollers: u32,
    pub rebuilt: u32,
    pub unresolved: u32,
}

/// SC4 `cleanup_get`: the photo's clean-up as decided. `status` = `none_found` | `applied` |
/// `check` (`null` while nothing is decided); `reasons` from MC-SR12 §2's list.
#[derive(Serialize, Type)]
pub struct CleanupViewDto {
    #[specta(type = specta_typescript::Number)]
    pub photo_id: i64,
    pub enabled: bool,
    pub even_override: Option<bool>,
    pub evening: bool,
    pub status: Option<String>,
    pub reasons: Vec<String>,
    pub found: Vec<CleanupFoundDto>,
    pub summary: CleanupSummaryDto,
}

impl From<CleanupView> for CleanupViewDto {
    fn from(view: CleanupView) -> Self {
        Self {
            photo_id: view.photo_id,
            enabled: view.enabled,
            even_override: view.even_override,
            evening: view.evening,
            status: view.status.map(|s| s.as_str().to_owned()),
            reasons: view
                .reasons
                .iter()
                .filter_map(|r| serde_json::to_value(r).ok())
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
            found: view
                .found
                .into_iter()
                .map(|f| CleanupFoundDto {
                    kind_id: f.kind_id,
                    x: f.x,
                    y: f.y,
                    w: f.w,
                    h: f.h,
                    finders: f.finders,
                    confidence: f.confidence,
                    method: f.method,
                })
                .collect(),
            summary: CleanupSummaryDto {
                rollers: view.summary.rollers,
                rebuilt: view.summary.rebuilt,
                unresolved: view.summary.unresolved,
            },
        }
    }
}

/// `cleanup_get(photo_id)` (READ, `qk.cleanup(photo_id)`; `develop_changed {photo_id}`
/// invalidates it, L18): the photo's clean-up status, reasons and found regions with the summary.
#[tauri::command]
#[specta::specta]
pub async fn cleanup_get(
    state: State<'_, AppState>,
    photo_id: CommandId,
) -> Result<CleanupViewDto, CommandError> {
    run(&state, move |service| service.cleanup_get(photo_id.0))
        .await
        .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn studio_set_even_background(
    state: State<'_, AppState>,
    on: bool,
) -> Result<StudioViewDto, CommandError> {
    run(&state, move |service| service.set_even_background(on))
        .await
        .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn studio_set_reference_white(
    state: State<'_, AppState>,
    value: [f64; 3],
) -> Result<StudioViewDto, CommandError> {
    run(&state, move |service| service.set_reference_white(value))
        .await
        .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn studio_set_outline(
    state: State<'_, AppState>,
    points: Vec<[f64; 2]>,
) -> Result<StudioViewDto, CommandError> {
    run(&state, move |service| service.set_outline(points))
        .await
        .map(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn cleanup_set_evening(
    state: State<'_, AppState>,
    photo_id: CommandId,
    on: Option<bool>,
) -> Result<CleanupViewDto, CommandError> {
    run(&state, move |service| {
        service.cleanup_set_evening(photo_id.0, on)
    })
    .await
    .map(Into::into)
}

/// SC6 `cleanup_set_enabled(photo_id, on)` (ACTION; MC-SR11 §1, §6): the photo's clean-up
/// switch, a person's action (one undo step).
#[tauri::command]
#[specta::specta]
pub async fn cleanup_set_enabled(
    state: State<'_, AppState>,
    photo_id: CommandId,
    on: bool,
) -> Result<CleanupViewDto, CommandError> {
    run(&state, move |service| service.set_enabled(photo_id.0, on))
        .await
        .map(Into::into)
}

/// `cleanup_unmark(photo_id, index)` (ACTION): removes the photo's mark at `index`.
#[tauri::command]
#[specta::specta]
pub async fn cleanup_unmark(
    state: State<'_, AppState>,
    photo_id: CommandId,
    index: u32,
) -> Result<Vec<CleanupMarkDto>, CommandError> {
    run(&state, move |service| {
        service.unmark(photo_id.0, index as usize)
    })
    .await
    .map(marks)
}

/// SC7: runs one calibration of `StudioService` with the app's `AppCalibration`, off the async
/// runtime.
async fn calibrate(
    state: &AppState,
    work: impl FnOnce(
        &StudioService,
        &psm_integrations::studio::AppCalibration,
    ) -> psm_core::Result<StudioView>
    + Send
    + 'static,
) -> Result<StudioViewDto, CommandError> {
    let (service, source) = state.mutate(|app| {
        Ok((
            psm_integrations::studio::service_of_app(app),
            psm_integrations::studio::AppCalibration::of(app),
        ))
    })?;
    let view = tauri::async_runtime::spawn_blocking(move || work(&service, &source))
        .await
        .map_err(|e| Error::InvalidData(e.to_string()))??;
    Ok(view.into())
}

/// SC7 `roller_kind_calibrate(kind_id, photo_id)` (ACTION; book `10L` MC-SR5, SRS3): on a native
/// photo of the roller alone, the kind's hue band and outline are measured and saved (`rev` + 1;
/// `height_mm` unchanged). `invalid_value` "Shoot the roller alone, fully in the frame" when the
/// photo's mask is empty or touches the frame's edge.
#[tauri::command]
#[specta::specta]
pub async fn roller_kind_calibrate(
    state: State<'_, AppState>,
    kind_id: CommandId,
    photo_id: CommandId,
) -> Result<StudioViewDto, CommandError> {
    calibrate(&state, move |service, source| {
        service.roller_kind_calibrate(kind_id.0, photo_id.0, source)
    })
    .await
}

/// SC7 `contact_shadow_calibrate(photo_ids)` (ACTION; MC-SR5, MC-SR10 §5): three or more native
/// photos of pieces without rollers → a new contact-shadow calibration of the active set.
/// `invalid_value` "Choose at least three photos of pieces without rollers" for fewer.
#[tauri::command]
#[specta::specta]
pub async fn contact_shadow_calibrate(
    state: State<'_, AppState>,
    photo_ids: Vec<CommandId>,
) -> Result<StudioViewDto, CommandError> {
    let ids: Vec<i64> = photo_ids.into_iter().map(|id| id.0).collect();
    calibrate(&state, move |service, source| {
        service.contact_shadow_calibrate(&ids, source)
    })
    .await
}

/// SC7 `reference_white_measure()` (ACTION; MC-SR5, N14): the set region's median linear colour
/// on the active set's wide plate becomes its reference white (a set revision). `invalid_value`
/// "Take the wide plate first, or set the white by hand" without a wide plate.
#[tauri::command]
#[specta::specta]
pub async fn reference_white_measure(
    state: State<'_, AppState>,
) -> Result<StudioViewDto, CommandError> {
    calibrate(&state, |service, source| {
        service.reference_white_measure(source)
    })
    .await
}
