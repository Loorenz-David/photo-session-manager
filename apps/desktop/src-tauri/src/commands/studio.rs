//! SC1 (master plan §4.8; book `10L` SR17, `10M` MC-SR7 §1, §5): the studio commands. `studio_get`
//! reads the active set with its wide plate and the open arm; `plate_arm` (Retake wide plate),
//! `plate_arm_cancel`, `studio_set_name` and `studio_set_active` change it and answer the studio
//! as `studio_get` shows it; each change is announced by `studio_changed`. Each command is one
//! call into `StudioService`, run off the async runtime.
use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::{
    Error,
    domain::studio::{StudioSet, StudioView, WidePlateState},
    services::studio::StudioService,
};
use serde::Serialize;
use specta::Type;
use tauri::State;

/// One studio set.
#[derive(Serialize, Type)]
pub struct StudioSetDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub name: String,
    pub active: bool,
}

impl From<StudioSet> for StudioSetDto {
    fn from(set: StudioSet) -> Self {
        Self {
            id: set.id,
            name: set.name,
            active: set.active,
        }
    }
}

/// The set's wide plate: `state` = `missing` | `present`; `taken_at` (ms) its capture time.
#[derive(Serialize, Type)]
pub struct WidePlateDto {
    pub state: String,
    #[specta(type = Option<specta_typescript::Number>)]
    pub taken_at: Option<i64>,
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
            },
            armed: view.armed,
            armed_session_id: view.armed_session_id,
        }
    }
}

async fn on_service(
    state: &AppState,
    work: impl FnOnce(&StudioService) -> psm_core::Result<StudioView> + Send + 'static,
) -> Result<StudioViewDto, CommandError> {
    let service = state.mutate(|app| Ok(psm_integrations::studio::service_of_app(app)))?;
    let view = tauri::async_runtime::spawn_blocking(move || work(&service))
        .await
        .map_err(|e| Error::InvalidData(e.to_string()))??;
    Ok(view.into())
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
