//! NE5 (master plan §4.8; book `10K` §Design 3, `10M` MC-ND10 §4): the develop reads of the
//! window. Thin: the answer is `DevelopService::view`'s.
use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::domain::develop::{DevelopSource, DevelopView};
use serde::Serialize;
use specta::Type;
use tauri::State;

/// Where a photo's pixels come from (MC-ND14): `capture_one` or `native`.
#[derive(Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum DevelopSourceDto {
    CaptureOne,
    Native,
}

impl From<DevelopSource> for DevelopSourceDto {
    fn from(value: DevelopSource) -> Self {
        match value {
            DevelopSource::CaptureOne => Self::CaptureOne,
            DevelopSource::Native => Self::Native,
        }
    }
}

/// The photo's own source and the asset paths of its two Adjusted renderings (the native one
/// only while current).
#[derive(Serialize, Type)]
pub struct DevelopViewDto {
    #[specta(type = specta_typescript::Number)]
    pub photo_id: i64,
    pub source: DevelopSourceDto,
    pub native_preview: Option<String>,
    pub capture_one_preview: Option<String>,
    pub render12: Option<String>,
    pub stale: bool,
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
        .map_err(|e| psm_core::Error::InvalidData(e.to_string()))??;
    Ok(view.into())
}
