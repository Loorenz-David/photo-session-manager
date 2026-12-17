use crate::{
    commands::items::{CommandError, CommandId},
    state::AppState,
};
use psm_core::{
    Error,
    domain::publish::{
        Notification, PreviewConflict, PublishActivity, PublishPreview, ShownSuggestions,
        StockChoice,
    },
    ports::store::Store,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

#[derive(Serialize, Type)]
pub struct PreviewItemDto {
    #[specta(type = specta_typescript::Number)]
    pub session_id: i64,
    pub name: String,
    pub sku: String,
    #[specta(type = Vec<specta_typescript::Number>)]
    pub main: Vec<i64>,
    #[specta(type = Vec<specta_typescript::Number>)]
    pub condition: Vec<i64>,
    pub main_thumbnails: Vec<Option<String>>,
    pub condition_thumbnails: Vec<Option<String>>,
    #[specta(type = specta_typescript::Number)]
    pub details_filled: usize,
    #[specta(type = specta_typescript::Number)]
    pub details_total: usize,
    #[specta(type = specta_typescript::Number)]
    pub unreviewed: usize,
    pub announced_removals: Vec<String>,
    pub create_item: bool,
    /// MC-A10: low-confidence suggestions without a prior that will not be published.
    #[specta(type = specta_typescript::Number)]
    pub n_withheld: usize,
    /// MC-A10: the conflicts this item waits on once confirmed.
    pub conflicts: Vec<PreviewConflictDto>,
    pub researching: bool,
    /// H4 (MC-H3.6): a remote item publishes its details only; its photos stay as they are in
    /// the shop. Left out when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub details_only: bool,
    /// PA2: the dimension drawings this publish sends and approves, and those not ready.
    /// Left out when 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[specta(type = specta_typescript::Number)]
    pub drawings_sent: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    #[specta(type = specta_typescript::Number)]
    pub drawings_approved_now: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    #[specta(type = specta_typescript::Number)]
    pub drawings_flagged_now: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    #[specta(type = specta_typescript::Number)]
    pub drawings_not_ready: usize,
    /// UCo CP.6: drawings this publish sends with a line without a place. Left out when 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[specta(type = specta_typescript::Number)]
    pub drawings_lines_missing: usize,
}
fn is_zero(n: &usize) -> bool {
    *n == 0
}
/// One conflict as the confirmation shows it: values are canonical JSON text; `prior_provenance`
/// is `default` (preset default) or `integration` (from Shopify).
#[derive(Serialize, Type)]
pub struct PreviewConflictDto {
    pub key: String,
    pub label: String,
    pub prior_value: String,
    pub prior_valid: bool,
    pub prior_provenance: String,
    pub suggestion: String,
    pub confidence: Option<String>,
}
impl From<PreviewConflict> for PreviewConflictDto {
    fn from(c: PreviewConflict) -> Self {
        Self {
            key: c.key,
            label: c.label,
            prior_value: c.prior_value,
            prior_valid: c.prior_valid,
            prior_provenance: c.prior_provenance.as_str().into(),
            suggestion: c.suggestion,
            confidence: c.confidence.map(|c| c.as_str().into()),
        }
    }
}
/// What the confirmation popover showed for one session (MC-A10): passed back to
/// `publish_confirm`, which refuses with `suggestions_changed` when either part changed.
#[derive(Deserialize, Type)]
pub struct ShownSuggestionsDto {
    pub session_id: CommandId,
    #[specta(type = specta_typescript::Number)]
    pub n_withheld: usize,
    pub conflict_keys: Vec<String>,
}
#[derive(Serialize, Type)]
pub struct PreviewDto {
    pub items: Vec<PreviewItemDto>,
    pub summary: String,
}
impl From<PublishPreview> for PreviewDto {
    fn from(preview: PublishPreview) -> Self {
        Self {
            items: preview
                .items
                .into_iter()
                .map(|p| PreviewItemDto {
                    session_id: p.session_id,
                    name: p.name,
                    sku: p.sku,
                    main: p.main,
                    condition: p.condition,
                    main_thumbnails: p.main_thumbnails,
                    condition_thumbnails: p.condition_thumbnails,
                    details_filled: p.details_filled,
                    details_total: p.details_total,
                    unreviewed: p.unreviewed,
                    announced_removals: p.announced_removals,
                    create_item: p.create_item,
                    n_withheld: p.n_withheld,
                    conflicts: p.conflicts.into_iter().map(Into::into).collect(),
                    researching: false,
                    details_only: p.details_only,
                    drawings_sent: p.drawings_sent,
                    drawings_approved_now: p.drawings_approved_now,
                    drawings_flagged_now: p.drawings_flagged_now,
                    drawings_not_ready: p.drawings_not_ready,
                    drawings_lines_missing: p.drawings_lines_missing,
                })
                .collect(),
            summary: preview.summary,
        }
    }
}
#[derive(Serialize, Type)]
pub struct NotificationDto {
    #[specta(type = specta_typescript::Number)]
    pub id: i64,
    #[specta(type = specta_typescript::Number)]
    pub item_id: i64,
    #[specta(type = specta_typescript::Number)]
    pub session_id: i64,
    #[specta(type = specta_typescript::Number)]
    pub run_id: i64,
    pub kind: String,
    pub text: String,
    #[specta(type = specta_typescript::Number)]
    pub created_at: i64,
}
impl From<Notification> for NotificationDto {
    fn from(n: Notification) -> Self {
        Self {
            id: n.id,
            item_id: n.item_id,
            session_id: n.session_id,
            run_id: n.run_id,
            kind: n.kind,
            text: n.text,
            created_at: n.created_at,
        }
    }
}

#[tauri::command]
#[specta::specta]
pub async fn publish_preview(
    state: State<'_, AppState>,
    session_ids: Vec<CommandId>,
) -> Result<PreviewDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<PreviewDto, CommandError> {
        let selected = session_ids.into_iter().map(|id| id.0).collect::<Vec<_>>();
        let result = psm_integrations::arranged::preview_for_publish(&app, &selected)?;
        let mut dto: PreviewDto = result.preview.into();
        for (item, researching) in dto.items.iter_mut().zip(result.researching) {
            item.researching = researching;
        }
        Ok(dto)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
#[tauri::command]
#[specta::specta]
pub async fn publish_confirm(
    state: State<'_, AppState>,
    session_ids: Vec<CommandId>,
    summary_text: String,
    shown: Vec<ShownSuggestionsDto>,
) -> Result<CommandId, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<CommandId, CommandError> {
        let service = app
            .publish
            .as_ref()
            .ok_or(CommandError::from(Error::NoIntegration))?;
        service
            .confirm(
                &session_ids.into_iter().map(|id| id.0).collect::<Vec<_>>(),
                &summary_text,
                &shown
                    .into_iter()
                    .map(|s| ShownSuggestions {
                        session_id: s.session_id.0,
                        n_withheld: s.n_withheld,
                        conflict_keys: s.conflict_keys,
                    })
                    .collect::<Vec<_>>(),
            )
            .map(CommandId)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
#[tauri::command]
#[specta::specta]
pub async fn publish_retry(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), CommandError> {
        app.publish
            .as_ref()
            .ok_or(CommandError::from(Error::NoIntegration))?
            .retry(item_id.0)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
/// P64: what the publish progress popover shows (step in words, elapsed time, last error).
#[derive(Serialize, Type)]
pub struct PublishActivityDto {
    #[specta(type = specta_typescript::Number)]
    pub item_id: i64,
    pub step: String,
    pub text: String,
    pub percent: u8,
    #[specta(type = specta_typescript::Number)]
    pub elapsed_ms: i64,
    pub error: Option<String>,
    /// `retrying` or `retry_available`.
    pub retry: Option<String>,
    pub can_cancel: bool,
    /// P69: `Masters ready in advance: n of m` while publishing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub masters_ready: Option<String>,
}
impl From<PublishActivity> for PublishActivityDto {
    fn from(a: PublishActivity) -> Self {
        Self {
            item_id: a.item_id,
            step: serde_json::to_value(a.step)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default(),
            text: a.text,
            percent: a.percent,
            elapsed_ms: a.elapsed_ms,
            error: a.error,
            retry: a.retry,
            can_cancel: a.can_cancel,
            masters_ready: a.masters_ready,
        }
    }
}
#[tauri::command]
#[specta::specta]
pub async fn publish_activity(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<Option<PublishActivityDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(
        move || -> Result<Option<PublishActivityDto>, CommandError> {
            Ok(app
                .publish
                .as_ref()
                .ok_or(CommandError::from(Error::NoIntegration))?
                .activity(session_id.0)?
                .map(Into::into))
        },
    )
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
/// PV1 (CR27): the photo ids the shop page's gallery will show, in publish order (the page view).
#[tauri::command]
#[specta::specta]
pub async fn publish_page_photos(
    state: State<'_, AppState>,
    session_id: CommandId,
) -> Result<Vec<CommandId>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<CommandId>, CommandError> {
        Ok(app
            .publish
            .as_ref()
            .ok_or(CommandError::from(Error::NoIntegration))?
            .page_photos(session_id.0)?
            .into_iter()
            .map(CommandId)
            .collect())
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
/// Changelog 44 (P64): Cancel publish, after the photographer confirmed it in the popover.
#[tauri::command]
#[specta::specta]
pub async fn publish_cancel(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), CommandError> {
        app.publish
            .as_ref()
            .ok_or(CommandError::from(Error::NoIntegration))?
            .cancel(item_id.0)
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
#[tauri::command]
#[specta::specta]
pub async fn notifications_list(
    state: State<'_, AppState>,
    session_id: Option<CommandId>,
) -> Result<Vec<NotificationDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Vec<NotificationDto>, CommandError> {
        app.store
            .notifications(session_id.map(|id| id.0))
            .map(|rows| rows.into_iter().map(Into::into).collect())
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}

/// Changelog 45 (P65): a stock location and quantity for a new product.
#[derive(Serialize, Deserialize, Type, Clone)]
pub struct StockChoiceDto {
    pub location_id: String,
    pub location_name: String,
    #[specta(type = specta_typescript::Number)]
    pub quantity: i64,
}
impl From<StockChoice> for StockChoiceDto {
    fn from(c: StockChoice) -> Self {
        Self {
            location_id: c.location_id,
            location_name: c.location_name,
            quantity: c.quantity,
        }
    }
}
impl From<StockChoiceDto> for StockChoice {
    fn from(c: StockChoiceDto) -> Self {
        Self {
            location_id: c.location_id,
            location_name: c.location_name,
            quantity: c.quantity,
        }
    }
}
#[derive(Serialize, Type)]
pub struct StockLocationDto {
    pub id: String,
    pub name: String,
}
/// The shop's active locations, or the sentence saying the app lacks the permissions.
#[derive(Serialize, Type)]
pub struct StockLocationsDto {
    pub locations: Vec<StockLocationDto>,
    pub missing_access: Option<String>,
}

fn publish_service(
    app: &psm_integrations::AppHandles,
) -> Result<&std::sync::Arc<psm_core::services::publish::PublishService>, CommandError> {
    app.publish
        .as_ref()
        .ok_or(CommandError::from(Error::NoIntegration))
}

/// P65: the shop's locations (read once per app run).
#[tauri::command]
#[specta::specta]
pub async fn stock_locations(
    state: State<'_, AppState>,
) -> Result<StockLocationsDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<StockLocationsDto, CommandError> {
        let found = publish_service(&app)?.stock_locations()?;
        Ok(StockLocationsDto {
            locations: found
                .locations
                .into_iter()
                .map(|l| StockLocationDto {
                    id: l.id,
                    name: l.name,
                })
                .collect(),
            missing_access: found.missing_access,
        })
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
/// P65: Settings → Shopify: the remembered location and quantity for new products.
#[tauri::command]
#[specta::specta]
pub async fn stock_default_get(
    state: State<'_, AppState>,
) -> Result<Option<StockChoiceDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Option<StockChoiceDto>, CommandError> {
        Ok(publish_service(&app)?.stock_default().map(Into::into))
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
#[tauri::command]
#[specta::specta]
pub async fn stock_default_set(
    state: State<'_, AppState>,
    choice: StockChoiceDto,
) -> Result<Option<StockChoiceDto>, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<Option<StockChoiceDto>, CommandError> {
        let service = publish_service(&app)?;
        service.set_stock_default(&choice.into())?;
        Ok(service.stock_default().map(Into::into))
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
/// P65: whether the item will be created by a publish, and its stock (its own choice, else the
/// default; `null` when none).
#[derive(Serialize, Type)]
pub struct ItemStockDto {
    pub new_item: bool,
    pub choice: Option<StockChoiceDto>,
}
#[tauri::command]
#[specta::specta]
pub async fn item_stock_get(
    state: State<'_, AppState>,
    item_id: CommandId,
) -> Result<ItemStockDto, CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<ItemStockDto, CommandError> {
        let service = publish_service(&app)?;
        Ok(ItemStockDto {
            new_item: service.is_new_item(item_id.0)?,
            choice: service.item_stock(item_id.0)?.map(Into::into),
        })
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
#[tauri::command]
#[specta::specta]
pub async fn item_stock_set(
    state: State<'_, AppState>,
    item_id: CommandId,
    choice: Option<StockChoiceDto>,
) -> Result<(), CommandError> {
    let app = state.handles().map_err(CommandError::from)?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), CommandError> {
        let choice: Option<StockChoice> = choice.map(Into::into);
        publish_service(&app)?
            .set_item_stock(item_id.0, choice.as_ref())
            .map_err(Into::into)
    })
    .await
    .map_err(|e| CommandError::from(psm_core::Error::InvalidData(e.to_string())))?
}
