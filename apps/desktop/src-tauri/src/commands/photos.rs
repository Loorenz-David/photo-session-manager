use crate::{
    commands::{
        items::{CommandError, CommandId},
        sessions::SessionResponse,
    },
    state::AppState,
};
use psm_core::{
    domain::photo::Classification,
    ports::clock::SystemClock,
    services::photos::PhotosService,
    services::review::{ReviewResult, ReviewService},
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

#[derive(Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PhotoClassification {
    Unreviewed,
    Main,
    Condition,
    Deleted,
}

impl From<PhotoClassification> for Classification {
    fn from(value: PhotoClassification) -> Self {
        match value {
            PhotoClassification::Unreviewed => Self::Unreviewed,
            PhotoClassification::Main => Self::Main,
            PhotoClassification::Condition => Self::Condition,
            PhotoClassification::Deleted => Self::Deleted,
        }
    }
}

#[derive(Serialize, Type)]
pub struct ReviewResponse {
    pub sessions: Vec<SessionResponse>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub active_photo_id: Option<i64>,
    /// IA4 (CR21): the session's revision read after an instant command (`0` for the commands
    /// not yet on the standard).
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
}

impl From<ReviewResult> for ReviewResponse {
    fn from(value: ReviewResult) -> Self {
        Self {
            sessions: value.sessions.into_iter().map(Into::into).collect(),
            active_photo_id: value.active_photo_id,
            rev: 0,
        }
    }
}

impl From<psm_integrations::instant::Answered<ReviewResult>> for ReviewResponse {
    fn from(answered: psm_integrations::instant::Answered<ReviewResult>) -> Self {
        Self {
            rev: answered.rev.unwrap_or_default(),
            ..answered.value.into()
        }
    }
}

fn with_review(
    app: &psm_integrations::AppHandles,
    op: impl FnOnce(&ReviewService<'_>) -> psm_core::Result<ReviewResult>,
) -> Result<ReviewResponse, CommandError> {
    op(&ReviewService::new(
        app.store.as_ref(),
        &SystemClock,
        app.history.as_ref(),
    ))
    .map(Into::into)
    .map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn photos_classify(
    state: State<'_, AppState>,
    photo_id: CommandId,
    classification: PhotoClassification,
    request_id: Option<String>,
) -> Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ReviewResponse, CommandError> {
        psm_integrations::instant::classify(&app, request_id, photo_id.0, classification.into())
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn photos_reorder(
    state: State<'_, AppState>,
    photo_id: CommandId,
    position: CommandId,
    request_id: Option<String>,
) -> Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ReviewResponse, CommandError> {
        psm_integrations::instant::reorder(&app, request_id, photo_id.0, position.0)
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn photos_delete(
    state: State<'_, AppState>,
    photo_id: CommandId,
    request_id: Option<String>,
) -> Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ReviewResponse, CommandError> {
        psm_integrations::instant::delete(&app, request_id, photo_id.0)
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// "Keep as published" (A10): a published session that changed since is marked published again
/// as it is; photos that arrived after the publish are denied. One undo step.
#[tauri::command]
#[specta::specta]
pub async fn session_keep_published(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ReviewResponse, CommandError> {
        with_review(&app, |service| service.keep_published(session_id.0))
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn photos_move(
    state: State<'_, AppState>,
    photo_ids: Vec<CommandId>,
    target_session_id: CommandId,
    request_id: Option<String>,
) -> Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ReviewResponse, CommandError> {
        // A21: the RAWs and Capture One's files of them move into the target's folder.
        psm_integrations::instant::move_photos(
            &app,
            request_id,
            &photo_ids.into_iter().map(|id| id.0).collect::<Vec<_>>(),
            target_session_id.0,
        )
        .map(Into::into)
        .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn photos_copy(
    state: State<'_, AppState>,
    photo_ids: Vec<CommandId>,
    target_session_id: CommandId,
    request_id: Option<String>,
) -> Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ReviewResponse, CommandError> {
        psm_integrations::instant::copy_photos(
            &app,
            request_id,
            &photo_ids.into_iter().map(|id| id.0).collect::<Vec<_>>(),
            target_session_id.0,
        )
        .map(Into::into)
        .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn photos_import(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), CommandError> {
        PhotosService {
            arrival: app.arrival.as_ref(),
            editing: app.editing.as_ref(),
            store: app.store.as_ref(),
            clock: &SystemClock,
            history: app.history.as_ref(),
        }
        .import(&paths)
        .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn photos_assign_unassigned(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<ReviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ReviewResponse, CommandError> {
        // A21: the photos' files follow them into the item's folder.
        psm_integrations::photo_files::assign_unassigned(&app, item_id.0)
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// The photo on the stage or in the editor (`None`: none); its pending preview is the next one the
/// editing provider renders (P58, book changelog 39).
#[tauri::command]
#[specta::specta]
pub async fn photos_preview_focus(
    state: State<'_, AppState>,
    photo_id: Option<CommandId>,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || app.previews.set_focus(photo_id.map(|id| id.0)))
        .await
        .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
        .map_err(CommandError::from)
}
