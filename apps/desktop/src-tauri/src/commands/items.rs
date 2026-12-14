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
        // SX8 (CR24): the body the phone's start shares.
        psm_integrations::session_actions::create_item(
            &app,
            &sku,
            &title,
            &item_type,
            barcode.as_deref(),
        )
        .map(Into::into)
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
        psm_integrations::session_actions::item_types(&app).map_err(Into::into)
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
        // CR28 review r1 B1-1: the body tells the kept views (the type sends no change message).
        psm_integrations::session_actions::set_type(&app, item_id.0, &item_type)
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
        psm_integrations::session_actions::refresh(&app, item_id.0)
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
            // CR28 review r1 B1-1: the kept views of the item's session are stale.
            .inspect(|_| app.kept.item_changed(item_id.0))
            // MT1A: the photographer's SKU or barcode edit records no step; it is activity.
            .inspect(|_| psm_integrations::session_actions::edit_signal(&app, item_id.0))
            .map(Into::into)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// SX8 (CR24): a search hit as the Mac's dialog reads it (the item, its picture, its session).
fn hit_dto(hit: psm_integrations::session_actions::ItemHit) -> ItemDto {
    ItemDto {
        picture_path: hit.picture,
        session_id: hit.session_id,
        ..hit.item.into()
    }
}

#[tauri::command]
#[specta::specta]
pub async fn items_search(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<ItemDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<ItemDto>, CommandError> {
        // SX8 (CR24), MC-H2.4: local results with their session's row picture.
        Ok(
            psm_integrations::session_actions::search_items(&app, &query)?
                .into_iter()
                .map(hit_dto)
                .collect(),
        )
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
        // SX8 (CR24), MC-H2.5: shop results with their picture when it is on this Mac.
        Ok(
            psm_integrations::session_actions::search_shop(&app, &query)?
                .into_iter()
                .map(hit_dto)
                .collect(),
        )
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

#[tauri::command]
#[specta::specta]
pub async fn items_next_sku(
    state: State<'_, AppState>,
    item_type: String,
) -> Result<Option<String>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Option<String>, CommandError> {
        // SX8 (CR24), MC-22.
        psm_integrations::session_actions::next_sku(&app, &item_type).map_err(Into::into)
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
        psm_integrations::session_actions::adopt(&app, &external_id)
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
