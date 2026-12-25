//! SH1 (CR17; `master_plan_corrections.md` §5 SH, book 09 amendment 2026-12-01): picking a shop
//! product for a new session. A picked product (newly linked or already linked) brings all its
//! shop values into the item before the session-creation step shows: the same read the item form
//! does (`AttributesService::read_integration_values`, whose precedence is SH2's). A read that
//! fails never fails the pick (the step shows what the Mac has). Nothing is written to the shop.
use std::time::Instant;

use psm_core::{
    Result,
    domain::item::Item,
    ports::store::Store,
    services::{
        attributes::{AttributesService, RemoteRead},
        items::ItemsService,
    },
};

use crate::AppHandles;

/// `item_adopt`: the shop product `external_id` becomes a linked item, then its values are read.
pub fn adopt(h: &AppHandles, external_id: &str) -> Result<Item> {
    let item = ItemsService::new(h.store.as_ref(), h.clock.as_ref())
        .with_commerce(h.commerce.as_deref())
        .adopt(external_id)?;
    read_values(h, item.id);
    h.store.item(item.id)
}

/// `item_refresh`: an item already linked reads its product's values again (type, title and
/// fields; the type rule is `ItemsService::refresh`'s, held by `read_integration_values`).
pub fn refresh(h: &AppHandles, item_id: i64) -> Result<Item> {
    read_values(h, item_id);
    h.store.item(item_id)
}

/// The integration whose definitions the form shows (the settings' `integration.kind`).
fn integration(h: &AppHandles) -> Option<String> {
    h.settings
        .integration
        .as_ref()
        .and_then(|value| value.get("kind"))
        .and_then(|kind| kind.as_str())
        .map(str::to_owned)
}

/// The shop read of SH1, best effort: one line `item.shop_read`, never an error.
fn read_values(h: &AppHandles, item_id: i64) {
    let started = Instant::now();
    let integration = integration(h);
    let read = AttributesService::new(h.store.as_ref(), h.clock.as_ref(), integration.as_deref())
        .with_history(h.history.as_ref())
        .read_integration_values(h.commerce.as_deref(), item_id);
    // CR28 review r1 B1-1: the read may have written the item's type, title and values.
    h.kept.item_changed(item_id);
    crate::session_actions::note_drawings(h, item_id);
    let ms = started.elapsed().as_millis();
    let sku = h
        .store
        .item(item_id)
        .map(|item| item.sku)
        .unwrap_or_default();
    match read {
        Ok(RemoteRead::Read) => {
            tracing::info!(target: "psm::items", "item.shop_read item={sku} outcome=read ms={ms}")
        }
        Ok(RemoteRead::NotLinked) => tracing::info!(
            target: "psm::items",
            "item.shop_read item={sku} outcome=not_linked ms={ms}"
        ),
        Ok(RemoteRead::Failed(error)) => tracing::warn!(
            target: "psm::items",
            "item.shop_read item={sku} outcome=failed ms={ms} reason={}",
            reason_code(&error)
        ),
        Err(error) => tracing::warn!(
            target: "psm::items",
            "item.shop_read item={sku} outcome=failed ms={ms} reason={}",
            reason_code(&error.to_string())
        ),
    }
}

/// The error's code: its text up to the first `:`, spaces as `_` (`provider`, `no_integration`).
pub(crate) fn reason_code(error: &str) -> String {
    let head = error.split(':').next().unwrap_or_default().trim();
    let code: String = head
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect();
    if code.is_empty() {
        "error".into()
    } else {
        code
    }
}
