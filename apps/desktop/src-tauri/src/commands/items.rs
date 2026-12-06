use crate::state::AppState;
use psm_core::{
    Error, domain::item::Item, ports::clock::SystemClock, services::items::ItemsService,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::BTreeMap;
use tauri::State;

#[derive(Serialize, Type)]
pub struct ItemDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    pub sku: String,
    pub folder_key: String,
    pub barcode: Option<String>,
    pub item_type: String,
    pub title: String,
    pub origin: String,
    pub external_id: Option<String>,
    #[specta(type = specta_typescript::Number)]
    pub created_at: i64,
    #[specta(type = specta_typescript::Number)]
    pub updated_at: i64,
    /// H2 (MC-H2.4, MC-H2.5): the search result's picture on this Mac (only from the searches;
    /// never a path whose file is missing). Left out when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture_path: Option<String>,
    /// H2 (MC-H2.4): a local result's session (only from `items_search`). Left out when there is
    /// none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[specta(type = Option<specta_typescript::Number>)]
    pub session_id: Option<i64>,
}

#[derive(Serialize, Type)]
pub struct CommandError {
    pub code: String,
    pub message: String,
    pub data: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Type)]
#[specta(type = specta_typescript::Number)]
pub struct CommandId(pub i64);

impl From<Error> for CommandError {
    fn from(error: Error) -> Self {
        let (code, data) = error.code_and_data();
        Self {
            code: code.into(),
            message: error.to_string(),
            data,
        }
    }
}

/// IA (CR21): an instant command's refusal (a remembered one too) is the same `CommandError`.
impl From<psm_integrations::instant::Refusal> for CommandError {
    fn from(refusal: psm_integrations::instant::Refusal) -> Self {
        Self {
            code: refusal.code,
            message: refusal.message,
            data: refusal.data,
        }
    }
}

impl From<Item> for ItemDto {
    fn from(item: Item) -> Self {
        Self {
            id: item.id,
            sku: item.sku,
            folder_key: item.folder_key,
            barcode: item.barcode,
            item_type: item.item_type,
            title: item.title,
            origin: match item.origin {
                psm_core::domain::item::ItemOrigin::Local => "local",
                psm_core::domain::item::ItemOrigin::Linked => "linked",
            }
            .into(),
            external_id: item.external_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            picture_path: None,
            session_id: None,
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn item_create(
    state: State<'_, AppState>,
    sku: String,
    title: String,
    item_type: String,
    barcode: Option<String>,
) -> Result<ItemDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ItemDto, CommandError> {
        let service = ItemsService::new(app.store.as_ref(), &SystemClock)
            .with_commerce(app.commerce.as_deref());
        service
            .create_local(&sku, &title, &item_type, barcode.as_deref())
            .map(|(item, _)| item.into())
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn item_types_list(state: State<'_, AppState>) -> Result<Vec<String>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        ItemsService::new(app.store.as_ref(), &SystemClock)
            .with_commerce(app.commerce.as_deref())
            .item_types()
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn item_type_set(
    state: State<'_, AppState>,
    item_id: CommandId,
    item_type: String,
) -> Result<ItemDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        ItemsService::new(app.store.as_ref(), &SystemClock)
            .set_type(item_id.0, &item_type)
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn item_refresh(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<ItemDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || {
        // SH1 (CR17): the item's shop values are read (best effort) before the step shows.
        psm_integrations::item_pick::refresh(&app, item_id.0)
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
/// `barcode: null` keeps the current barcode; `barcode: ""` clears it.
pub async fn item_update_identity(
    state: State<'_, AppState>,
    item_id: CommandId,
    sku: Option<String>,
    barcode: Option<String>,
) -> Result<ItemDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ItemDto, CommandError> {
        ItemsService::new(app.store.as_ref(), &SystemClock)
            .with_commerce(app.commerce.as_deref())
            .update_identity(item_id.0, sku.as_deref(), barcode.as_deref())
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// MC-H2.4: local results with their session's row picture; their pending covers are requested
/// (source `Search`) and arrive as `picture_ready`. Never downloads here.
fn search_local(
    app: &psm_integrations::AppHandles,
    query: &str,
) -> Result<Vec<ItemDto>, CommandError> {
    let items = ItemsService::new(app.store.as_ref(), &SystemClock).search_local(query)?;
    let ids: Vec<i64> = items.iter().map(|item| item.id).collect();
    let pictures = app.remote.item_pictures(&ids)?;
    let pending: Vec<i64> = pictures
        .iter()
        .filter(|(_, _, pending)| *pending)
        .filter_map(|(_, session, _)| *session)
        .collect();
    app.remote
        .request_covers(psm_core::services::remote::CoverSource::Search, &pending)?;
    Ok(items
        .into_iter()
        .zip(pictures)
        .map(|(item, (path, session_id, _))| ItemDto {
            picture_path: path.map(|p| p.to_string_lossy().into_owned()),
            session_id,
            ..item.into()
        })
        .collect())
}

/// MC-H2.5: shop results with their picture when it is on this Mac; the others' pictures are
/// queued for the background and arrive as `picture_ready`. Never downloads here.
fn search_shop(
    app: &psm_integrations::AppHandles,
    query: &str,
) -> Result<Vec<ItemDto>, CommandError> {
    let results = ItemsService::new(app.store.as_ref(), &SystemClock)
        .with_commerce(app.commerce.as_deref())
        .search_shop_pictures(query)?;
    let mut out = Vec::with_capacity(results.len());
    for result in results {
        let picture = match (&result.item.external_id, &result.thumbnail_url) {
            (Some(external_id), Some(url)) => app.remote.search_picture(external_id, url)?,
            _ => None,
        };
        out.push(ItemDto {
            picture_path: picture.map(|p| p.to_string_lossy().into_owned()),
            ..result.item.into()
        });
    }
    Ok(out)
}

#[tauri::command]
#[specta::specta]
pub async fn items_search(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<ItemDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<ItemDto>, CommandError> {
        search_local(&app, &query)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn items_search_shop(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<ItemDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<ItemDto>, CommandError> {
        search_shop(&app, &query)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn items_next_sku(state: State<'_, AppState>) -> Result<Option<String>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Option<String>, CommandError> {
        ItemsService::new(app.store.as_ref(), &SystemClock)
            .with_commerce(app.commerce.as_deref())
            .next_sku(app.settings.sku_prefix.as_deref())
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn item_adopt(
    state: State<'_, AppState>,
    external_id: String,
) -> Result<ItemDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ItemDto, CommandError> {
        // SH1 (CR17): adopt, then read all the product's values (a failed read keeps the pick).
        psm_integrations::item_pick::adopt(&app, &external_id)
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// "Keep files on this Mac" (10F Q2): the pinned item is never cleared by retention or by the
/// storage budget. Answers the session's remote view (`null` for the Unassigned session).
#[tauri::command]
#[specta::specta]
pub async fn item_keep_files_set(
    state: State<'_, AppState>,
    session_id: CommandId,
    keep: bool,
) -> Result<Option<crate::commands::remote::RemoteViewDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(
        move || -> Result<Option<crate::commands::remote::RemoteViewDto>, CommandError> {
            let Some(item_id) =
                psm_core::ports::store::Store::session(app.store.as_ref(), session_id.0)?
                    .session
                    .item_id
            else {
                return Ok(None);
            };
            app.remote.set_keep_files(item_id, keep)?;
            app.storage.request_scan();
            Ok(app.remote.view(session_id.0)?.map(Into::into))
        },
    )
    .await
    .map_err(|e| CommandError::from(Error::InvalidData(e.to_string())))?
}
