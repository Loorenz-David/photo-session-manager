//! MG1 (book 09D §4; master plan §4.6): the Settings → Manager commands. Thin (H8): each calls
//! `WorkService` inside `spawn_blocking`. The key goes in and never comes back out: the window
//! only learns whether one is stored.
use crate::{commands::items::CommandError, state::AppState};
use psm_core::{
    domain::work::{PauseReasonChoice, Photographer},
    services::work::{
        Connection, TestResult, WorkConnection, WorkSettingsPatch, WorkSettingsView, WorkTest,
    },
};
use psm_integrations::AppHandles;
use serde::{Deserialize, Deserializer, Serialize};
use specta::Type;
use tauri::State;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct PhotographerDto {
    pub worker_id: String,
    pub username: String,
}

impl From<Photographer> for PhotographerDto {
    fn from(v: Photographer) -> Self {
        Self {
            worker_id: v.worker_id,
            username: v.username,
        }
    }
}

impl From<PhotographerDto> for Photographer {
    fn from(v: PhotographerDto) -> Self {
        Self {
            worker_id: v.worker_id,
            username: v.username,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct PauseReasonDto {
    pub id: String,
    pub name: String,
}

impl From<PauseReasonChoice> for PauseReasonDto {
    fn from(v: PauseReasonChoice) -> Self {
        Self {
            id: v.id,
            name: v.name,
        }
    }
}

impl From<PauseReasonDto> for PauseReasonChoice {
    fn from(v: PauseReasonDto) -> Self {
        Self {
            id: v.id,
            name: v.name,
        }
    }
}

/// The connection pill's state.
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum WorkConnectionStateDto {
    NotConnected,
    Configured,
    Connected,
    KeyRefused,
    NotReady,
    Waking,
    Network,
}

impl From<Connection> for WorkConnectionStateDto {
    fn from(v: Connection) -> Self {
        match v {
            Connection::NotConnected => Self::NotConnected,
            Connection::Configured => Self::Configured,
            Connection::Connected => Self::Connected,
            Connection::KeyRefused => Self::KeyRefused,
            Connection::NotReady => Self::NotReady,
            Connection::Waking => Self::Waking,
            Connection::Network => Self::Network,
        }
    }
}

#[derive(Debug, Serialize, Type)]
pub struct WorkConnectionDto {
    pub connection: WorkConnectionStateDto,
    pub detail: Option<String>,
    /// Why tracking is off (MG3): `disabled`, `not_configured`, `key_refused`, `worker_refused`,
    /// `reason_refused`, `invalid_request`.
    pub off: Option<String>,
    pub wake_refused: bool,
}

impl From<WorkConnection> for WorkConnectionDto {
    fn from(v: WorkConnection) -> Self {
        Self {
            connection: v.connection.into(),
            detail: v.detail,
            off: v.off.and_then(|off| {
                serde_json::to_value(off)
                    .ok()
                    .and_then(|o| o.as_str().map(snake))
            }),
            wake_refused: v.wake_refused,
        }
    }
}

/// `KeyRefused` → `key_refused`.
fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// A completion held for the owner (MG7).
#[derive(Debug, Serialize, Type)]
pub struct HeldRowDto {
    pub sku: String,
    pub reason: String,
}

#[derive(Debug, Serialize, Type)]
pub struct WorkSettingsDto {
    pub enabled: bool,
    pub server: String,
    pub wake_server: String,
    pub photographers: Vec<PhotographerDto>,
    pub current: Option<String>,
    pub pause_reason: Option<PauseReasonDto>,
    pub idle_minutes: u32,
    pub key_stored: bool,
    pub status: WorkConnectionDto,
    pub held: Vec<HeldRowDto>,
}

impl From<WorkSettingsView> for WorkSettingsDto {
    fn from(v: WorkSettingsView) -> Self {
        Self {
            enabled: v.enabled,
            server: v.server,
            wake_server: v.wake_server,
            photographers: v.photographers.into_iter().map(Into::into).collect(),
            current: v.current,
            pause_reason: v.pause_reason.map(Into::into),
            idle_minutes: v.idle_minutes,
            key_stored: v.key_stored,
            status: v.status.into(),
            held: v
                .held
                .into_iter()
                .map(|r| HeldRowDto {
                    sku: r.sku,
                    reason: r.reason,
                })
                .collect(),
        }
    }
}

/// `Some(None)` for an explicit `null`, `None` when the key is absent.
fn explicit<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

/// A save of Settings → Manager: only the fields present change; `current` and `pause_reason`
/// are cleared by `null`.
#[derive(Debug, Default, Deserialize, Type)]
pub struct WorkSettingsPatchDto {
    pub enabled: Option<bool>,
    pub server: Option<String>,
    pub wake_server: Option<String>,
    pub photographers: Option<Vec<PhotographerDto>>,
    #[serde(default, deserialize_with = "explicit")]
    #[specta(type = Option<String>)]
    pub current: Option<Option<String>>,
    #[serde(default, deserialize_with = "explicit")]
    #[specta(type = Option<PauseReasonDto>)]
    pub pause_reason: Option<Option<PauseReasonDto>>,
    pub idle_minutes: Option<u32>,
}

impl From<WorkSettingsPatchDto> for WorkSettingsPatch {
    fn from(v: WorkSettingsPatchDto) -> Self {
        Self {
            enabled: v.enabled,
            server: v.server,
            wake_server: v.wake_server,
            photographers: v
                .photographers
                .map(|list| list.into_iter().map(Into::into).collect()),
            current: v.current,
            pause_reason: v.pause_reason.map(|reason| reason.map(Into::into)),
            idle_minutes: v.idle_minutes,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum WorkTestResultDto {
    Connected,
    KeyRefused,
    NotReady,
    Waking,
    Network,
}

#[derive(Debug, Serialize, Type)]
pub struct WorkTestDto {
    pub result: WorkTestResultDto,
    pub detail: Option<String>,
}

impl From<WorkTest> for WorkTestDto {
    fn from(v: WorkTest) -> Self {
        Self {
            result: match v.result {
                TestResult::Connected => WorkTestResultDto::Connected,
                TestResult::KeyRefused => WorkTestResultDto::KeyRefused,
                TestResult::NotReady => WorkTestResultDto::NotReady,
                TestResult::Waking => WorkTestResultDto::Waking,
                TestResult::Network => WorkTestResultDto::Network,
            },
            detail: v.detail,
        }
    }
}

async fn blocking<T: Send + 'static>(
    state: State<'_, AppState>,
    work: impl FnOnce(&AppHandles) -> psm_core::Result<T> + Send + 'static,
) -> Result<T, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || work(&app).map_err(CommandError::from))
        .await
        .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn work_settings_get(
    state: State<'_, AppState>,
) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, |app| app.work.settings().map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn work_settings_save(
    state: State<'_, AppState>,
    patch: WorkSettingsPatchDto,
) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, move |app| {
        app.work.save(patch.into()).map(Into::into)
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn work_key_set(
    state: State<'_, AppState>,
    key: String,
) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, move |app| app.work.key_set(&key).map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn work_key_clear(state: State<'_, AppState>) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, |app| app.work.key_clear().map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn work_test(state: State<'_, AppState>) -> Result<WorkTestDto, CommandError> {
    blocking(state, |app| app.work.test().map(Into::into)).await
}

#[tauri::command]
#[specta::specta]
pub async fn work_workers(
    state: State<'_, AppState>,
) -> Result<Vec<PhotographerDto>, CommandError> {
    blocking(state, |app| {
        app.work
            .workers()
            .map(|list| list.into_iter().map(Into::into).collect())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn work_pause_reasons(
    state: State<'_, AppState>,
    worker_id: String,
) -> Result<Vec<PauseReasonDto>, CommandError> {
    blocking(state, move |app| {
        app.work
            .pause_reasons(&worker_id)
            .map(|list| list.into_iter().map(Into::into).collect())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn work_photographer_set(
    state: State<'_, AppState>,
    worker_id: Option<String>,
) -> Result<WorkSettingsDto, CommandError> {
    blocking(state, move |app| {
        app.work.photographer(worker_id).map(Into::into)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The patch's `null` clears a choice; an absent key leaves it (MG1·C15(a)'s "nobody").
    #[test]
    fn mg1_c15a_a_null_photographer_clears_the_choice() {
        let cleared: WorkSettingsPatch =
            serde_json::from_str::<WorkSettingsPatchDto>(r#"{"current": null}"#)
                .unwrap()
                .into();
        assert_eq!(cleared.current, Some(None));
        let untouched: WorkSettingsPatch = serde_json::from_str::<WorkSettingsPatchDto>("{}")
            .unwrap()
            .into();
        assert_eq!(untouched.current, None);
    }
}
