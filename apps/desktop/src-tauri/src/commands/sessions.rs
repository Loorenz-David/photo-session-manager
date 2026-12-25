use crate::{
    commands::{
        compositions::CompositionDto,
        items::{CommandError, CommandId, ItemDto},
        photos::PhotoClassification,
    },
    state::AppState,
};
use psm_core::{
    domain::{
        photo::Photo,
        session::{LatestPublish, PublishStep, SessionDto, SessionView},
    },
    ports::clock::SystemClock,
    services::{requests::RequestOrigin, sessions::SessionsService},
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

#[derive(Serialize, Type)]
pub struct LatestPublishResponse {
    #[specta(type = specta_typescript::Number)]
    pub item_id: i64,
    pub step: String,
    pub failed_step: Option<String>,
    pub error: Option<String>,
    #[specta(type = specta_typescript::Number)]
    pub uploaded: i64,
    #[specta(type = specta_typescript::Number)]
    pub total: i64,
}

fn step_name(step: PublishStep) -> String {
    format!("{step:?}").to_lowercase()
}

impl From<LatestPublish> for LatestPublishResponse {
    fn from(value: LatestPublish) -> Self {
        Self {
            item_id: value.item_id,
            step: step_name(value.step),
            failed_step: value.failed_step.map(step_name),
            error: value.error,
            uploaded: value.uploaded,
            total: value.total,
        }
    }
}

#[derive(Serialize, Type)]
pub struct SessionResponse {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    #[specta(type = Option<specta_typescript::Number>)]
    pub item_id: Option<i64>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub published_at: Option<i64>,
    #[specta(type = specta_typescript::Number)]
    pub published_seq: i64,
    #[specta(type = specta_typescript::Number)]
    pub change_seq: i64,
    pub dirty: bool,
    #[specta(type = specta_typescript::Number)]
    pub last_activity_at: i64,
    #[specta(type = specta_typescript::Number)]
    pub created_at: i64,
    #[specta(type = Option<specta_typescript::Number>)]
    pub arranged_at: Option<i64>,
    #[specta(type = specta_typescript::Number)]
    pub photo_count: i64,
    #[specta(type = specta_typescript::Number)]
    pub unreviewed_count: i64,
    #[specta(type = specta_typescript::Number)]
    pub main_count: i64,
    #[specta(type = specta_typescript::Number)]
    pub condition_count: i64,
    pub publish: Option<LatestPublishResponse>,
    /// A10: why a published session is open again (null unless it changed since publishing).
    pub changes: Option<PublishedChangesResponse>,
}

/// A10: what changed in a published session since it was published.
#[derive(Serialize, Deserialize, Type, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublishedChangesResponse {
    #[specta(type = specta_typescript::Number)]
    pub new_photos: i64,
    #[specta(type = specta_typescript::Number)]
    pub editor_edits: i64,
    /// PD3 (CR33): dimension drawings a run delivered since the publish.
    #[specta(type = specta_typescript::Number)]
    pub new_drawings: i64,
    /// PD3 (CR33): a dimension drawing was redrawn without a call since the publish.
    pub drawings_redrawn: bool,
    pub app_edits: bool,
    pub unrecorded: bool,
}

impl From<psm_core::domain::session::PublishedChanges> for PublishedChangesResponse {
    fn from(c: psm_core::domain::session::PublishedChanges) -> Self {
        Self {
            new_photos: c.new_photos,
            editor_edits: c.editor_edits,
            new_drawings: c.new_drawings,
            drawings_redrawn: c.drawings_redrawn,
            app_edits: c.app_edits,
            unrecorded: c.unrecorded,
        }
    }
}

impl From<SessionDto> for SessionResponse {
    fn from(dto: SessionDto) -> Self {
        Self {
            id: dto.session.id,
            item_id: dto.session.item_id,
            published_at: dto.session.published_at,
            published_seq: dto.session.published_seq,
            change_seq: dto.session.change_seq,
            dirty: dto.dirty,
            last_activity_at: dto.session.last_activity_at,
            created_at: dto.session.created_at,
            arranged_at: dto.session.arranged_at,
            photo_count: dto.photo_count,
            unreviewed_count: dto.unreviewed_count,
            main_count: dto.main_count,
            condition_count: dto.condition_count,
            publish: None,
            changes: dto.changes.map(Into::into),
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn session_create(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<SessionResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<SessionResponse, CommandError> {
        // SX8 (CR24): the body the phone's start shares (one session per item).
        psm_integrations::session_actions::create_session(&app, item_id.0)
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// One visible photo of the workspace (P08): what the stage, grid and strip need.
#[derive(Serialize, Type)]
pub struct PhotoResponse {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    #[specta(type = specta_typescript::Number)]
    pub session_id: i64,
    pub classification: PhotoClassification,
    #[specta(type = Option<specta_typescript::Number>)]
    pub position: Option<i64>,
    #[specta(type = Option<specta_typescript::Number>)]
    pub captured_at: Option<i64>,
    pub original_preview_path: Option<String>,
    pub adjusted_preview_path: Option<String>,
    pub thumbnail_path: Option<String>,
    pub composition: CompositionDto,
    #[specta(type = Option<specta_typescript::Number>)]
    pub orientation: Option<i64>,
    pub source: String,
    pub integrity: String,
    pub upload_state: Option<String>,
    /// QP4 (CR14): the photo's quick picture while its file exists (shown after the adjusted
    /// preview and before the original).
    pub quick_preview_path: Option<String>,
    /// QF3 (CR16): the exposure of the photo's delivery (the Mac's editor goes on from a quick
    /// picture's exposure to its photo, QF8).
    #[specta(type = Option<specta_typescript::Number>)]
    pub exposure_id: Option<i64>,
}

impl PhotoResponse {
    fn from_photo(photo: Photo, composition: CompositionDto) -> Self {
        use psm_core::domain::photo::{Classification, Integrity, PhotoSource};
        Self {
            id: photo.id,
            session_id: photo.session_id,
            classification: match photo.classification {
                Classification::Unreviewed => PhotoClassification::Unreviewed,
                Classification::Main => PhotoClassification::Main,
                Classification::Condition => PhotoClassification::Condition,
                Classification::Deleted => PhotoClassification::Deleted,
            },
            position: photo.position,
            captured_at: photo.captured_at,
            original_preview_path: photo.original_preview_path,
            adjusted_preview_path: photo.adjusted_preview_path,
            thumbnail_path: photo.thumbnail_path,
            composition,
            orientation: photo.orientation,
            source: match photo.source {
                PhotoSource::Capture => "capture",
                PhotoSource::Import => "import",
            }
            .into(),
            integrity: match photo.integrity {
                Integrity::Ok => "ok",
                Integrity::RawChanged => "raw_changed",
                Integrity::RawMissing => "raw_missing",
            }
            .into(),
            upload_state: None,
            quick_preview_path: None,
            exposure_id: None,
        }
    }
}

/// `session_get`: the session, its item (null for Unassigned) and its visible photos.
#[derive(Serialize, Type)]
pub struct SessionViewResponse {
    pub session: SessionResponse,
    pub item: Option<ItemDto>,
    pub photos: Vec<PhotoResponse>,
    /// IA4 (CR21): the session's revision, read before the view was built (`0` where a view is
    /// built outside `session_get`).
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
    /// DS12 (10I MC-MT20): the labels of the required dimensions still missing (empty where a view
    /// is built outside `session_get`).
    #[specta(optional)]
    pub dimensions_to_take: Vec<String>,
}

impl From<SessionView> for SessionViewResponse {
    fn from(view: SessionView) -> Self {
        let mut session: SessionResponse = view.session.into();
        session.publish = view.publish.map(Into::into);
        Self {
            session,
            item: view.item.map(Into::into),
            photos: view
                .photos
                .into_iter()
                .zip(view.upload_states)
                .zip(view.quick_previews)
                .zip(view.compositions)
                .zip(view.exposures)
                .map(
                    |((((photo, upload_state), quick), composition), exposure)| {
                        let mut response = PhotoResponse::from_photo(photo, composition.into());
                        response.upload_state = upload_state;
                        response.quick_preview_path = quick;
                        response.exposure_id = exposure;
                        response
                    },
                )
                .collect(),
            rev: 0,
            dimensions_to_take: Vec::new(),
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn session_get(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<SessionViewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<SessionViewResponse, CommandError> {
        psm_integrations::instant::session_open_view(&app, session_id.0)
            .map(|(view, dimensions_to_take, rev)| SessionViewResponse {
                rev,
                dimensions_to_take,
                ..view.into()
            })
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[derive(serde::Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SessionFilter {
    Open,
    Published,
    All,
}

impl From<SessionFilter> for psm_core::domain::session::ListFilter {
    fn from(value: SessionFilter) -> Self {
        use psm_core::domain::session::ListFilter;
        match value {
            SessionFilter::Open => ListFilter::Open,
            SessionFilter::Published => ListFilter::Published,
            SessionFilter::All => ListFilter::All,
        }
    }
}

#[derive(Serialize, Type)]
pub struct SessionListCountsResponse {
    #[specta(type = specta_typescript::Number)]
    pub open: i64,
    #[specta(type = specta_typescript::Number)]
    pub published: i64,
    #[specta(type = specta_typescript::Number)]
    pub all: i64,
}

#[derive(Serialize, Type)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum RowLabelResponse {
    WaitingForYou(#[specta(type = specta_typescript::Number)] i64),
    Publishing(u8),
    PublishFailed,
    /// Changelog 44: `Publish cancelled · Publish`.
    PublishCancelled,
    DescriptionFailed,
    Published,
    Ready,
    InProgress(#[specta(type = specta_typescript::Number)] i64),
    /// P62: published, local files cleared, photos shown from Shopify.
    Archived,
    /// Changelog 45 (P65): the publish waits for Capture One (`Waiting for Capture One…`).
    WaitingForEditor,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatusResponse {
    Publishing,
    Failed,
    Published,
    Ready,
    InProgress,
}

#[derive(Serialize, Type)]
pub struct SessionRowResponse {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub sku: String,
    pub item_type: String,
    pub title: String,
    #[specta(type = specta_typescript::Number)]
    pub main_count: i64,
    #[specta(type = specta_typescript::Number)]
    pub condition_count: i64,
    #[specta(type = specta_typescript::Number)]
    pub unreviewed_count: i64,
    pub status: SessionStatusResponse,
    pub label: RowLabelResponse,
    pub progress: Option<u8>,
    #[specta(type = specta_typescript::Number)]
    pub last_activity_at: i64,
    /// Changelog 46 (1): the list's order, time groups and time filter.
    #[specta(type = specta_typescript::Number)]
    pub created_at: i64,
    pub arranged: bool,
    /// MC-H1.1: never a path whose file is missing (M-H4).
    pub cover_preview_path: Option<String>,
    /// MC-H1.1: the item is remote and its cover is being fetched (a `picture_ready` follows).
    pub cover_pending: bool,
    pub publish: Option<LatestPublishResponse>,
    /// A10: why a published session is open again.
    pub changes: Option<PublishedChangesResponse>,
}
#[derive(Serialize, Type)]
pub struct SessionListGroupResponse {
    pub label: String,
    pub rows: Vec<SessionRowResponse>,
}
#[derive(Serialize, Type)]
pub struct SessionListResponse {
    pub groups: Vec<SessionListGroupResponse>,
    pub counts: SessionListCountsResponse,
    #[specta(type = specta_typescript::Number)]
    pub unassigned_count: i64,
}

impl From<psm_core::domain::session::SessionRow> for SessionRowResponse {
    fn from(row: psm_core::domain::session::SessionRow) -> Self {
        use psm_core::domain::session::{RowLabel, SessionStatus};
        Self {
            id: row.id,
            sku: row.sku,
            item_type: row.item_type,
            title: row.title,
            main_count: row.main_count,
            condition_count: row.condition_count,
            unreviewed_count: row.unreviewed_count,
            status: match row.status {
                SessionStatus::Publishing => SessionStatusResponse::Publishing,
                SessionStatus::Failed => SessionStatusResponse::Failed,
                SessionStatus::Published => SessionStatusResponse::Published,
                SessionStatus::Ready => SessionStatusResponse::Ready,
                SessionStatus::InProgress => SessionStatusResponse::InProgress,
            },
            label: match row.label {
                RowLabel::WaitingForYou(n) => RowLabelResponse::WaitingForYou(n),
                RowLabel::Publishing(p) => RowLabelResponse::Publishing(p),
                RowLabel::PublishFailed => RowLabelResponse::PublishFailed,
                RowLabel::PublishCancelled => RowLabelResponse::PublishCancelled,
                RowLabel::DescriptionFailed => RowLabelResponse::DescriptionFailed,
                RowLabel::Published => RowLabelResponse::Published,
                RowLabel::Ready => RowLabelResponse::Ready,
                RowLabel::InProgress(n) => RowLabelResponse::InProgress(n),
                RowLabel::Archived => RowLabelResponse::Archived,
                RowLabel::WaitingForEditor => RowLabelResponse::WaitingForEditor,
            },
            progress: row.progress,
            last_activity_at: row.last_activity_at,
            created_at: row.created_at,
            arranged: row.arranged,
            cover_preview_path: row.cover_preview_path,
            cover_pending: row.cover_pending,
            publish: row.publish.map(Into::into),
            changes: row.changes.map(Into::into),
        }
    }
}

impl From<psm_core::domain::session::SessionList> for SessionListResponse {
    fn from(list: psm_core::domain::session::SessionList) -> Self {
        Self {
            groups: list
                .groups
                .into_iter()
                .map(|group| SessionListGroupResponse {
                    label: group.label,
                    rows: group.rows.into_iter().map(Into::into).collect(),
                })
                .collect(),
            counts: SessionListCountsResponse {
                open: list.counts.open,
                published: list.counts.published,
                all: list.counts.all,
            },
            unassigned_count: list.unassigned_count,
        }
    }
}

/// MC-H2.1: one group of a page: its rows on the page and its row count before the cut.
#[derive(Serialize, Type)]
pub struct SessionPageGroupResponse {
    pub label: String,
    pub total: u32,
    pub rows: Vec<SessionRowResponse>,
}
/// MC-H2.2: one page of the sessions list (the Sessions page only).
#[derive(Serialize, Type)]
pub struct SessionPageResponse {
    pub groups: Vec<SessionPageGroupResponse>,
    pub counts: SessionListCountsResponse,
    #[specta(type = specta_typescript::Number)]
    pub unassigned_count: i64,
    pub page: u32,
    pub pages: u32,
    pub total: u32,
}

impl From<psm_core::domain::session::SessionPage> for SessionPageResponse {
    fn from(page: psm_core::domain::session::SessionPage) -> Self {
        Self {
            groups: page
                .groups
                .into_iter()
                .map(|group| SessionPageGroupResponse {
                    label: group.label,
                    total: group.total as u32,
                    rows: group.rows.into_iter().map(Into::into).collect(),
                })
                .collect(),
            counts: SessionListCountsResponse {
                open: page.counts.open,
                published: page.counts.published,
                all: page.counts.all,
            },
            unassigned_count: page.unassigned_count,
            page: page.page,
            pages: page.pages,
            total: page.total as u32,
        }
    }
}

/// MC-H2.2: the Sessions page's list, one page of `PAGE_SIZE` rows; the page's pending covers
/// are requested and fetched in the background (a `picture_ready` per cover).
#[tauri::command]
#[specta::specta]
pub async fn sessions_page(
    state: State<'_, AppState>,
    filter: SessionFilter,
    query: Option<String>,
    created_from: Option<CommandId>,
    only_ids: Option<Vec<CommandId>>,
    page: u32,
) -> Result<SessionPageResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<SessionPageResponse, CommandError> {
        session_page(&app, filter, query, created_from, only_ids, page)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// A screen reports when its first data-bearing render appeared. The report never delays it.
#[tauri::command]
#[specta::specta]
pub async fn screen_shown(screen: String, id: Option<CommandId>, ms: u32, from: String) {
    let _ = psm_integrations::views::screen_shown(&screen, id.map(|id| id.0), ms, &from);
}

/// The body of `sessions_page`: `psm_integrations::session_actions::session_page` (SX1, CR23).
fn session_page(
    app: &psm_integrations::AppHandles,
    filter: SessionFilter,
    query: Option<String>,
    created_from: Option<CommandId>,
    only_ids: Option<Vec<CommandId>>,
    page: u32,
) -> Result<SessionPageResponse, CommandError> {
    let only_ids: Option<Vec<i64>> = only_ids.map(|ids| ids.into_iter().map(|id| id.0).collect());
    psm_integrations::views::sessions_page(
        app,
        filter.into(),
        query,
        created_from.map(|at| at.0),
        only_ids.as_deref(),
        page,
    )
    .map(Into::into)
    .map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn session_row(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<Option<SessionRowResponse>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(
        move || -> Result<Option<SessionRowResponse>, CommandError> {
            SessionsService::new(app.store.as_ref(), &SystemClock)
                .with_remote(app.remote.as_ref())
                .row(session_id.0)
                .map(|row| row.map(Into::into))
                .map_err(Into::into)
        },
    )
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn sessions_list(
    state: State<'_, AppState>,
    filter: SessionFilter,
    query: Option<String>,
) -> Result<SessionListResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<SessionListResponse, CommandError> {
        SessionsService::new(app.store.as_ref(), &SystemClock)
            .with_remote(app.remote.as_ref())
            .list(filter.into(), query)
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn session_active(
    state: State<'_, AppState>,
) -> Result<Option<SessionResponse>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(
        move || -> Result<Option<SessionResponse>, CommandError> {
            let sessions = SessionsService::new(app.store.as_ref(), &SystemClock);
            match sessions.active()? {
                Some(id) => Ok(Some(sessions.get(id)?.into())),
                None => Ok(None),
            }
        },
    )
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[derive(Serialize, Type)]
pub struct ArrangeNextResponse {
    pub research_queued: bool,
    /// IA4 (CR21): the session's revision read after the arranging.
    #[specta(type = specta_typescript::Number)]
    pub rev: u64,
}

#[tauri::command]
#[specta::specta]
pub async fn session_arrange_next(
    state: State<'_, AppState>,
    session_id: CommandId,
    request_id: Option<String>,
) -> Result<ArrangeNextResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::instant::arrange(&app, request_id, session_id.0)
            .map(|answered| ArrangeNextResponse {
                research_queued: answered.value.research_queued,
                rev: answered.rev.unwrap_or_default(),
            })
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// DF2 (CR12): returns once the filing target is stored when the camera does not shoot through
/// Capture One; Capture One follows on its own thread (`psm_integrations::session_switch`).
#[tauri::command]
#[specta::specta]
pub async fn session_activate(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        // SX1, SX5 (CR23): the shared session action, from the Mac (no request id, no event). MF3: the Mac's answer
        // is unchanged: a remote item's session changes nothing and answers `Ok`, as before (the phone's 409).
        match psm_integrations::session_actions::open(&app, RequestOrigin::Mac, None, session_id.0)
        {
            Err(psm_core::Error::RemoteItem) => Ok(()),
            other => other,
        }
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
    .map_err(Into::into)
}

/// DF2 (CR12): as `session_activate`, back to the list.
#[tauri::command]
#[specta::specta]
pub async fn session_deactivate(state: State<'_, AppState>) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    // SX1, SX6 (CR23): the shared session action, from the Mac (no guard, no event).
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::session_actions::leave(&app, RequestOrigin::Mac, None, None)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
    .map_err(Into::into)
}

/// A17: what the "Delete session" confirm dialog shows.
#[derive(Serialize, Type)]
pub struct SessionDeletePreviewResponse {
    #[specta(type = specta_typescript::Number)]
    pub session_id: i64,
    pub sku: String,
    pub title: String,
    pub item_type: String,
    #[specta(type = specta_typescript::Number)]
    pub photos: i64,
    pub published: bool,
    pub archived: bool,
    pub active: bool,
}

/// A17: what one "Delete session" did.
#[derive(Serialize, Type)]
pub struct SessionDeletedResponse {
    pub sku: String,
    #[specta(type = specta_typescript::Number)]
    pub photos: i64,
    #[specta(type = specta_typescript::Number)]
    pub files_trashed: i64,
    #[specta(type = specta_typescript::Number)]
    pub files_missing: i64,
    pub folder_trashed: bool,
}

#[tauri::command]
#[specta::specta]
pub async fn session_delete_preview(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<SessionDeletePreviewResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::session_delete::preview(&app, session_id.0)
            .map(|p| SessionDeletePreviewResponse {
                session_id: p.session_id,
                sku: p.sku,
                title: p.title,
                item_type: p.item_type,
                photos: p.photos,
                published: p.published,
                archived: p.archived,
                active: p.active,
            })
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// A17 (owner 2026-11-18): deletes the session in Session Manager only (files to the Trash,
/// rows removed); Shopify is not touched.
#[tauri::command]
#[specta::specta]
pub async fn session_delete(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<SessionDeletedResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::session_delete::delete(&app, session_id.0)
            .map(|d| SessionDeletedResponse {
                sku: d.sku,
                photos: d.photos,
                files_trashed: d.files_trashed as i64,
                files_missing: d.files_missing as i64,
                folder_trashed: d.folder_trashed,
            })
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// A21: one photo the "Fix photo files location" action would leave where it is, and why.
#[derive(Serialize, Type)]
pub struct PhotoFileLeftResponse {
    pub file: String,
    pub reason: String,
}

/// A21: photos of the session whose files are in another folder.
#[derive(Serialize, Type)]
pub struct MisplacedFilesResponse {
    #[specta(type = specta_typescript::Number)]
    pub photos: i64,
}

/// A21: what "Fix photo files location" did.
#[derive(Serialize, Type)]
pub struct FilesFixedResponse {
    #[specta(type = specta_typescript::Number)]
    pub moved: i64,
    #[specta(type = specta_typescript::Number)]
    pub sidecars: i64,
    pub left: Vec<PhotoFileLeftResponse>,
}

/// A21 (owner 2026-11-18): how many of the session's photos have their files in another
/// session's folder (the ⋯ menu shows "Fix photo files location" only when this is above 0).
#[tauri::command]
#[specta::specta]
pub async fn session_files_misplaced(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<MisplacedFilesResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::photo_files::misplaced(&app, session_id.0)
            .map(|photos| MisplacedFilesResponse {
                photos: photos.len() as i64,
            })
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// A21: moves the session's photo files (and Capture One's files of them) into its folder.
#[tauri::command]
#[specta::specta]
pub async fn session_files_fix(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<FilesFixedResponse, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        psm_integrations::photo_files::fix(&app, session_id.0)
            .map(|placed| FilesFixedResponse {
                moved: placed.moved as i64,
                sidecars: placed.sidecars as i64,
                left: placed
                    .skipped
                    .into_iter()
                    .map(|(file, reason)| PhotoFileLeftResponse { file, reason })
                    .collect(),
            })
            .map_err(CommandError::from)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[cfg(test)]
mod list_tests {
    use super::*;
    use psm_core::domain::session::{
        ListCounts, ListGroup, RowLabel, SessionList, SessionRow, SessionStatus,
    };

    #[test]
    fn c5a_sessions_list_command_dto_fields() {
        let list = SessionList {
            groups: vec![ListGroup {
                label: "Today".into(),
                rows: vec![SessionRow {
                    id: 5,
                    sku: "OAK-2".into(),
                    item_type: "Furniture".into(),
                    title: "Oak sideboard".into(),
                    main_count: 2,
                    condition_count: 1,
                    unreviewed_count: 3,
                    status: SessionStatus::Publishing,
                    label: RowLabel::Publishing(42),
                    progress: Some(42),
                    last_activity_at: 123,
                    created_at: 100,
                    cover_preview_path: Some("/cover.jpg".into()),
                    cover_pending: false,
                    publish: None,
                    changes: None,
                    arranged: false,
                }],
            }],
            counts: ListCounts {
                open: 1,
                published: 0,
                all: 1,
            },
            unassigned_count: 2,
        };
        let response = SessionListResponse::from(list);
        assert_eq!(response.groups[0].label, "Today");
        let row = &response.groups[0].rows[0];
        assert_eq!(
            (
                row.id,
                row.sku.as_str(),
                row.item_type.as_str(),
                row.title.as_str()
            ),
            (5, "OAK-2", "Furniture", "Oak sideboard")
        );
        assert_eq!(
            (row.main_count, row.condition_count, row.unreviewed_count),
            (2, 1, 3)
        );
        assert!(matches!(row.status, SessionStatusResponse::Publishing));
        assert!(matches!(row.label, RowLabelResponse::Publishing(42)));
        assert_eq!(
            (
                row.progress,
                row.last_activity_at,
                row.cover_preview_path.as_deref()
            ),
            (Some(42), 123, Some("/cover.jpg"))
        );
        assert_eq!(
            (
                response.counts.open,
                response.counts.published,
                response.counts.all,
                response.unassigned_count
            ),
            (1, 0, 1, 2)
        );
    }
}
