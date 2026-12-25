//! SX1–SX7 (`master_plan_corrections.md` §5 SX, §4.22; book 10J LV-D26 (1)–(8), changelog D32;
//! CR23): one set of session actions for the Mac and the phone. The Mac's `sessions_page`,
//! `session_activate` and `session_deactivate` and the phone's session routes call these
//! functions; neither side keeps a copy of a rule. Tauri-free.
//!
//! `origin` is [`RequestOrigin::Mac`] (request id `None`: done each time, as today) or the phone's
//! (the route calls inside `action()`: the pairing's turn and its request memory, RQ1–RQ3; the
//! request id is passed here for the log line only). Each executed action logs one
//! `action.done … subject=sessions … by=mac|phone` line (SX7); a phone action emits
//! [`AppEvent::PhoneOpenedSession`] after its switch returned (the Mac window follows, MF1).
//!
//! CR24 (SX8–SX10): the item actions the Mac's New session dialog and the phone's start share
//! (item search, shop search, next SKU, types, adopt, refresh, create item, create session, rule
//! keys), `start` and the set fields (`fields`, `set_field`).
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use psm_core::{
    Error, Result,
    domain::{
        attribute::{CoreType, Definition, FormField, Provenance},
        item::Item,
        measuring::{MeasuringSnapshot, SequenceFrom, SequencePage, View},
        photo::Classification,
        remote::RemoteState,
        session::{ListFilter, SessionDto, SessionPage, SessionStatus},
    },
    events::AppEvent,
    mechanisms::remote::PAGE_SIZE,
    ports::{events::EventSink, store::Store},
    services::{
        attributes::AttributesService, dimension_guide::DimensionGuideService, items::ItemsService,
        measuring::MeasureRead, phone_view, remote::CoverSource, requests::RequestOrigin,
        sessions::SessionsService, template_placement, template_rules::TemplateRulesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use serde::{Deserialize, Serialize};

use crate::{AppHandles, measuring::MeasuringRuntime};

/// SX2–SX4: one session as the phone's Sessions screen shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRow {
    pub id: i64,
    pub sku: String,
    pub title: String,
    pub item_type: String,
    /// The session's photos that are not denied (Main, Condition and unreviewed).
    pub photos: u32,
    pub published: bool,
    pub arranged: bool,
    /// SX4: the cover thumbnail's version token; `None` without a thumbnail file (and for a
    /// remote item's session).
    pub cover: Option<String>,
}

/// SX3: one page of the open sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionsPage {
    pub rows: Vec<SessionRow>,
    pub page: u32,
    pub pages: u32,
}

/// SX6: what `finish` did besides leaving: whether research was queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finished {
    pub research_queued: bool,
}

/// SX7's action kinds (the `kind=` of the log line).
pub const KIND_OPEN: &str = "session_open";
pub const KIND_LEAVE: &str = "session_leave";
pub const KIND_FINISH: &str = "session_finish";
/// SX9 (CR24).
pub const KIND_START: &str = "session_start";
/// SX10 (CR24).
pub const KIND_FIELD_SET: &str = "session_field_set";
/// 10I MC-MT15 (DS12).
pub const KIND_SEQUENCE: &str = "session_sequence";

fn by(origin: RequestOrigin) -> &'static str {
    match origin {
        RequestOrigin::Mac => "mac",
        RequestOrigin::Phone(_) => "phone",
    }
}

/// SX7 (§4.22): `action.done kind=<kind> subject=sessions request=<id>|- ms=<integer>
/// outcome=ok|refused:<code>[ repeat=true] by=<mac|phone>` (target `psm::instant`).
fn log_done(
    kind: &str,
    origin: RequestOrigin,
    request: Option<&str>,
    started: Instant,
    outcome: &str,
    repeat: bool,
) {
    tracing::info!(
        target: "psm::instant",
        "action.done kind={kind} subject=sessions request={} ms={} outcome={outcome}{} by={}",
        request.unwrap_or("-"),
        started.elapsed().as_millis(),
        if repeat { " repeat=true" } else { "" },
        by(origin),
    );
}

/// SX7: the line of a remembered request id (the phone's `action()` answered its first outcome
/// and did nothing again); `outcome` is `ok` or `refused:<code>`.
pub fn log_repeat(
    kind: &str,
    origin: RequestOrigin,
    request: Option<&str>,
    started: Instant,
    outcome: &str,
) {
    log_done(kind, origin, request, started, outcome, true);
}

/// Runs one executed action and logs its line.
fn logged<T>(
    kind: &str,
    origin: RequestOrigin,
    request: Option<&str>,
    f: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let started = Instant::now();
    let result = f();
    let outcome = match &result {
        Ok(_) => "ok".to_owned(),
        Err(error) => format!("refused:{}", error.code()),
    };
    log_done(kind, origin, request, started, &outcome, false);
    result
}

/// SX7: the Mac window follows a phone's switch (never a Mac's own). MG3 (MC-MG8 §1, §3): the
/// phone's switch also sets the tracked session (the window's follow is not reported).
fn tell_the_mac(h: &AppHandles, origin: RequestOrigin, session_id: Option<i64>) {
    if matches!(origin, RequestOrigin::Phone(_)) {
        track_the_phone(h, origin, session_id);
        h.events.emit(AppEvent::PhoneOpenedSession { session_id });
    }
}

/// MG3 (MC-MG8 §1): the session a phone works in is the tracked one (never from a Mac's action).
fn track_the_phone(h: &AppHandles, origin: RequestOrigin, session_id: Option<i64>) {
    if matches!(origin, RequestOrigin::Phone(_))
        && let Err(error) = h
            .work
            .target(session_id, psm_core::services::work::Cause::Phone)
    {
        tracing::warn!(target: "psm::work", %error, "work.target not recorded");
    }
}

/// SX6: an action that names a session acts only while it is the active one.
fn guard(h: &AppHandles, session_id: i64) -> Result<()> {
    if h.store.active_session_id()? == Some(session_id) {
        Ok(())
    } else {
        Err(Error::SessionChanged)
    }
}

fn sessions(h: &AppHandles) -> SessionsService<'_> {
    SessionsService::new(h.store.as_ref(), h.clock.as_ref()).with_remote(h.remote.as_ref())
}

/// MC-H3.1: the session's item is `Remote(_)` (a shop-only or archived item).
fn is_remote(h: &AppHandles, session_id: i64) -> Result<bool> {
    Ok(matches!(
        h.remote.state(session_id)?,
        RemoteState::Remote(_)
    ))
}

/// SX4: the cover thumbnail of a session (Main photo 1's `thumbnail_path`, when its file is on
/// disk) and its version token; `None` otherwise and for a remote item's session.
pub fn cover(h: &AppHandles, session_id: i64) -> Result<Option<(PathBuf, String)>> {
    if is_remote(h, session_id)? {
        return Ok(None);
    }
    let thumbnail = h
        .store
        .photos_in_session(session_id)?
        .into_iter()
        .find(|p| p.classification == Classification::Main && p.position == Some(1))
        .and_then(|p| p.thumbnail_path);
    Ok(thumbnail.and_then(|path| {
        let metadata = Path::new(&path).metadata().ok().filter(|m| m.is_file())?;
        let token = phone_view::preview_token(&path, &metadata)?;
        Some((PathBuf::from(path), token))
    }))
}

fn row_of(h: &AppHandles, row: psm_core::domain::session::SessionRow) -> Result<SessionRow> {
    let cover = cover(h, row.id)?.map(|(_, token)| token);
    let photos = row.main_count + row.condition_count + row.unreviewed_count;
    Ok(SessionRow {
        id: row.id,
        sku: row.sku,
        title: row.title,
        item_type: row.item_type,
        photos: u32::try_from(photos.max(0)).unwrap_or(u32::MAX),
        published: row.status == SessionStatus::Published,
        arranged: row.arranged,
        cover,
    })
}

/// `sessions_page`'s body (moved unchanged from the desktop crate, MC-H2.2): one page of the
/// Sessions page's list; the page's pending covers are requested and fetched in the background.
pub fn session_page(
    h: &AppHandles,
    filter: ListFilter,
    query: Option<String>,
    created_from: Option<i64>,
    only_ids: Option<&[i64]>,
    page: u32,
) -> Result<SessionPage> {
    sessions(h).page(filter, query, created_from, only_ids, page)
}

/// SX2: the sessions whose item's SKU, title or barcode contains the trimmed query (any status,
/// newest created first, at most `PAGE_SIZE`); an empty query finds nothing.
pub fn search_sessions(h: &AppHandles, query: &str) -> Result<Vec<SessionRow>> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let list = sessions(h).list(ListFilter::All, Some(query.to_owned()))?;
    list.groups
        .into_iter()
        .flat_map(|group| group.rows)
        .take(PAGE_SIZE)
        .map(|row| row_of(h, row))
        .collect()
}

/// SX3: the Sessions page with its Open filter and no query, `PAGE_SIZE` rows per page.
pub fn open_sessions(h: &AppHandles, page: u32) -> Result<SessionsPage> {
    let page = session_page(h, ListFilter::Open, None, None, None, page.max(1))?;
    let rows = page
        .groups
        .into_iter()
        .flat_map(|group| group.rows)
        .map(|row| row_of(h, row))
        .collect::<Result<Vec<_>>>()?;
    Ok(SessionsPage {
        rows,
        page: page.page,
        pages: page.pages.max(1),
    })
}

/// SX5: opens `session_id` (A16's claim, CAPTURE_TARGET_ORDER, Capture One as today). An unknown
/// session is `not_found`; a remote item's session is `remote_item` and nothing changes (10H §6).
/// Not guarded by the active session (it chooses it).
pub fn open(
    h: &AppHandles,
    origin: RequestOrigin,
    request_id: Option<&str>,
    session_id: i64,
) -> Result<()> {
    logged(KIND_OPEN, origin, request_id, || {
        switch_to(h, session_id)?;
        tell_the_mac(h, origin, Some(session_id));
        Ok(())
    })
}

/// SX5's checks and switch (shared by `open` and `start`, which log their own line).
fn switch_to(h: &AppHandles, session_id: i64) -> Result<()> {
    if h.store.session_list_record(session_id)?.is_none() {
        return Err(Error::NotFound(format!("session {session_id}")));
    }
    if is_remote(h, session_id)? {
        return Err(Error::RemoteItem);
    }
    crate::session_switch::open(h, session_id)
}

/// SX6: back to no session. With a `session_id` (always from the phone) it must be the active
/// session, else `session_changed` and nothing is done; the Mac passes `None` (no guard).
pub fn leave(
    h: &AppHandles,
    origin: RequestOrigin,
    request_id: Option<&str>,
    session_id: Option<i64>,
) -> Result<()> {
    logged(KIND_LEAVE, origin, request_id, || {
        match (origin, session_id) {
            (_, Some(id)) => guard(h, id)?,
            (RequestOrigin::Phone(_), None) => {
                return Err(Error::InvalidValue("session_id is required".into()));
            }
            (RequestOrigin::Mac, None) => {}
        }
        crate::session_switch::leave(h)?;
        tell_the_mac(h, origin, None);
        Ok(())
    })
}

/// SX6: the active session `session_id` marked arranged (research queued), then left. If the
/// arrange fails nothing is left. Not `instant::arrange` (its memory is the Mac's, IA3).
pub fn finish(
    h: &AppHandles,
    origin: RequestOrigin,
    request_id: Option<&str>,
    session_id: i64,
) -> Result<Finished> {
    logged(KIND_FINISH, origin, request_id, || {
        guard(h, session_id)?;
        let research_queued = crate::arranged::arrange(h, session_id)?;
        crate::session_switch::leave(h)?;
        tell_the_mac(h, origin, None);
        Ok(Finished { research_queued })
    })
}

// ---- CR24 (SX8–SX10): items, start, the set fields ----

/// SX8 (§4.22): one item search hit. `kind` is `"item"` (a local item: `item_id`) or `"shop"` (a
/// shop product not yet linked: `external_id`). `picture` and `session_id` are the Mac's (the
/// phone's wire leaves them out); `item` is the whole record the Mac's `ItemDto` is built from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemHit {
    pub kind: &'static str,
    pub item_id: Option<i64>,
    pub external_id: Option<String>,
    pub sku: String,
    pub title: String,
    pub item_type: String,
    pub barcode: Option<String>,
    pub picture: Option<String>,
    pub session_id: Option<i64>,
    #[serde(skip)]
    pub item: Item,
}

impl ItemHit {
    fn of(
        kind: &'static str,
        item: Item,
        picture: Option<PathBuf>,
        session_id: Option<i64>,
    ) -> Self {
        Self {
            kind,
            item_id: (kind == "item").then_some(item.id),
            external_id: if kind == "shop" {
                item.external_id.clone()
            } else {
                None
            },
            sku: item.sku.clone(),
            title: item.title.clone(),
            item_type: item.item_type.clone(),
            barcode: item.barcode.clone(),
            picture: picture.map(|p| p.to_string_lossy().into_owned()),
            session_id,
            item,
        }
    }
}

/// SX9: where a started session's item comes from (serde tag `kind`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StartFrom {
    Shop {
        external_id: String,
    },
    Item {
        item_id: i64,
    },
    New {
        sku: String,
        #[serde(default)]
        title: String,
        #[serde(default)]
        item_type: String,
    },
    /// MG6·U4 (master plan §11): a supplier hit, picked as `item_pick_supplier` picks it.
    Supplier {
        supplier_id: String,
        #[serde(default)]
        folded: Option<Folded>,
        sku: String,
        #[serde(default)]
        title: String,
        #[serde(default)]
        item_type: String,
        #[serde(default)]
        barcode: Option<String>,
    },
}

/// SX10: one set field as the phone's set-fields step shows it. `kind` is `choice`, `choices`,
/// `boolean`, `integer`, `decimal`, `text` or `other`; `value` the item's current value (its
/// stored JSON), `null` when there is none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldView {
    pub key: String,
    pub label: String,
    pub kind: String,
    pub choices: Vec<String>,
    pub unit: Option<String>,
    pub value: Option<serde_json::Value>,
}

/// SX9: what `start` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    pub session_id: i64,
    pub opened: bool,
    pub fields: Vec<FieldView>,
    pub set_in_use: Option<String>,
    /// 10I MC-MT15: what the sequence opened, and its run.
    pub page: SequencePage,
    pub measuring: Option<MeasuringSnapshot>,
}

/// 10I MC-MT15: where New session (or "Dimensions to take") goes: the page, and the measuring
/// snapshot after it (its run, when the page is not `session`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sequence {
    pub page: SequencePage,
    pub measuring: Option<MeasuringSnapshot>,
}

/// SX10: the set fields of a session and the set in use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fields {
    pub fields: Vec<FieldView>,
    pub set_in_use: Option<String>,
}

/// SX10: one field after its write and the set in use then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldSet {
    pub field: FieldView,
    pub set_in_use: Option<String>,
}

fn items(h: &AppHandles) -> ItemsService<'_> {
    ItemsService::new(h.store.as_ref(), h.clock.as_ref()).with_commerce(h.commerce.as_deref())
}

/// The configured integration's kind, whose definitions are the active set (none without one).
pub(crate) fn integration(h: &AppHandles) -> Option<String> {
    h.settings
        .integration
        .as_ref()
        .and_then(|value| value.get("kind"))
        .and_then(|kind| kind.as_str())
        .map(str::to_owned)
}

/// SX8 (`items_search`'s body, MC-H2.4): the local items whose SKU, title or barcode contains the
/// query, each with its session's row picture and its session; their pending covers are
/// requested (source `Search`) and arrive as `picture_ready`. Never downloads here.
pub fn search_items(h: &AppHandles, query: &str) -> Result<Vec<ItemHit>> {
    let found = ItemsService::new(h.store.as_ref(), h.clock.as_ref()).search_local(query)?;
    let ids: Vec<i64> = found.iter().map(|item| item.id).collect();
    let pictures = h.remote.item_pictures(&ids)?;
    let pending: Vec<i64> = pictures
        .iter()
        .filter(|(_, _, pending)| *pending)
        .filter_map(|(_, session, _)| *session)
        .collect();
    h.remote.request_covers(CoverSource::Search, &pending)?;
    Ok(found
        .into_iter()
        .zip(pictures)
        .map(|(item, (path, session_id, _))| ItemHit::of("item", item, path, session_id))
        .collect())
}

/// SX8 (`items_search_shop`'s body, MC-H2.5, SH5): the shop's products not yet linked, with
/// their picture when it is on this Mac; the others' pictures are queued for the background.
pub fn search_shop(h: &AppHandles, query: &str) -> Result<Vec<ItemHit>> {
    let results = items(h).search_shop_pictures(query)?;
    let mut out = Vec::with_capacity(results.len());
    for result in results {
        let picture = match (&result.item.external_id, &result.thumbnail_url) {
            (Some(external_id), Some(url)) => h.remote.search_picture(external_id, url)?,
            _ => None,
        };
        out.push(ItemHit::of("shop", result.item, picture, None));
    }
    Ok(out)
}

/// MG6 (`items_search_supplier`'s body, 09D §5): the item supplier's hits for `query`, each with
/// its item type proposed from the shop's product types (read only when a hit has a category; a
/// failed read proposes none).
pub fn search_supplier(
    h: &AppHandles,
    query: &str,
) -> Result<psm_core::services::work::SupplierSearch> {
    h.work.search(query, &|| item_types(h).unwrap_or_default())
}

/// MG6·U4 (master plan §11): the phone's supplier search — the same `WorkService` search as
/// `items_search_supplier` (a phone ask keeps a waking search for 10 s), each hit with the row it
/// folds into among this query's own Mac items without a session and shop products (MC-MG14 §2;
/// a shop that cannot be read folds nothing).
pub fn search_supplier_folded(
    h: &AppHandles,
    query: &str,
) -> Result<(
    psm_core::services::work::SupplierSearch,
    Vec<Option<Folded>>,
)> {
    use psm_core::{
        domain::work::SupplierHit,
        mechanisms::work::{FoldRow, FoldTarget, fold},
        services::work::SupplierSearch,
    };
    let answer = h
        .work
        .search_from_phone(query, &|| item_types(h).unwrap_or_default())?;
    let SupplierSearch::Hits { hits, .. } = &answer else {
        return Ok((answer, Vec::new()));
    };
    if hits.is_empty() {
        return Ok((answer, Vec::new()));
    }
    let mac: Vec<ItemHit> = search_items(h, query)?
        .into_iter()
        .filter(|hit| hit.session_id.is_none())
        .collect();
    let shop = search_shop(h, query).unwrap_or_default();
    let rows = |list: &[ItemHit]| -> Vec<FoldRow> {
        list.iter()
            .map(|hit| FoldRow {
                sku: Some(hit.sku.clone()),
                barcode: hit.barcode.clone(),
            })
            .collect()
    };
    let wire: Vec<SupplierHit> = hits
        .iter()
        .map(|hit| SupplierHit {
            supplier_id: hit.supplier_id.clone(),
            sku: hit.sku.clone(),
            barcode: hit.barcode.clone(),
            category: None,
            preview: None,
        })
        .collect();
    let mut folded = vec![None; hits.len()];
    for (target, index) in fold(&wire, &rows(&mac), &rows(&shop)).folded {
        folded[index] = match target {
            FoldTarget::Mac(i) => mac[i].item_id.map(|item_id| Folded::Item { item_id }),
            FoldTarget::Shop(i) => shop[i]
                .external_id
                .clone()
                .map(|external_id| Folded::Shop { external_id }),
        };
    }
    Ok((answer, folded))
}

/// MG6 (MC-MG14 §2): the row of this Mac or of the shop a supplier hit folded into.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Folded {
    Item { item_id: i64 },
    Shop { external_id: String },
}

/// MG6 (MC-MG14 §3, card 5): a supplier hit picked, with the fields the photographer confirmed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupplierPick {
    pub supplier_id: String,
    pub folded: Option<Folded>,
    pub sku: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub item_type: String,
    pub barcode: Option<String>,
}

/// MG6 (`item_pick_supplier`'s body; also the phone's `start` from a supplier hit): a folded
/// Mac row reuses its item, a folded shop row is adopted as `item_adopt` adopts, an unfolded hit
/// creates a local item under 05B (title, else the SKU; a taken SKU is refused and nothing is
/// created). Then, in one transaction, the supplier link (a different existing one is kept) and
/// the barcode when the item has none (MC-MG14 §3). Only the reference crosses (MC-MG6).
pub fn pick_supplier(h: &AppHandles, pick: &SupplierPick) -> Result<Item> {
    let item = match &pick.folded {
        Some(Folded::Item { item_id }) => h.store.item(*item_id)?,
        Some(Folded::Shop { external_id }) => adopt(h, external_id)?,
        None => {
            let title = pick.title.trim();
            let title = if title.is_empty() {
                pick.sku.as_str()
            } else {
                title
            };
            create_item(h, &pick.sku, title, &pick.item_type, None)?
        }
    };
    h.work
        .link_pick(item.id, &pick.supplier_id, pick.barcode.as_deref())?;
    h.kept.item_changed(item.id);
    h.store.item(item.id)
}

/// E38: propose a house SKU for the item type, or the configured prefix's earlier proposal.
pub fn next_sku(h: &AppHandles, item_type: &str) -> Result<Option<String>> {
    items(h).propose_sku(item_type, h.settings.sku_prefix.as_deref(), &|sku| {
        h.work.holds_sku(sku)
    })
}

/// SX8 (`item_types_list`'s body): the shop's product types (`NoIntegration` without a shop).
pub fn item_types(h: &AppHandles) -> Result<Vec<String>> {
    items(h).item_types()
}

/// SX8 (`item_adopt`'s body, SH1): the shop product becomes a linked item, its values read.
pub fn adopt(h: &AppHandles, external_id: &str) -> Result<Item> {
    crate::item_pick::adopt(h, external_id)
}

/// SX8 (`item_refresh`'s body, SH1): a linked item reads its product's values again.
pub fn refresh(h: &AppHandles, item_id: i64) -> Result<Item> {
    crate::item_pick::refresh(h, item_id)
}

/// SX8 (`item_create`'s body): a local item (and its session); a SKU taken here or in the shop
/// is `SkuCollision` / `SkuInShop`.
pub fn create_item(
    h: &AppHandles,
    sku: &str,
    title: &str,
    item_type: &str,
    barcode: Option<&str>,
) -> Result<Item> {
    items(h)
        .create_local(sku, title, item_type, barcode)
        .map(|(item, _)| item)
}

/// MT1A (MC-MG9 §1 (d)): a photographer edit of `item_id` that records no history step is an
/// activity signal of the item's session (an item without a session is not tracked: nothing).
pub fn edit_signal(h: &AppHandles, item_id: i64) {
    use psm_core::ports::activity::{ActivitySignal, ActivitySource};
    if let Ok(Some(session_id)) = h.store.session_for_item(item_id) {
        h.work.signal(ActivitySource::Edit { session_id });
    }
}

/// DS6 (MC-DI12 "Start"): a write that sends no change message may give a waiting view its last
/// value or another set, so the illustrator looks at the item's session on the next turn.
pub fn note_drawings(h: &AppHandles, item_id: i64) {
    if let (Some(illustrator), Ok(Some(session_id))) =
        (&h.illustrator, h.store.session_for_item(item_id))
    {
        illustrator.noted(session_id);
    }
}

/// `item_type_set`'s body: the item's type, then its kept views are stale (CR28 review r1 B1-1:
/// the write sends no change message; the set in use and the drawings follow the type).
pub fn set_type(h: &AppHandles, item_id: i64, item_type: &str) -> Result<Item> {
    let item = items(h).set_type(item_id, item_type)?;
    h.kept.item_changed(item_id);
    note_drawings(h, item_id);
    // MT1A (MC-MG9 §1 (d)): the photographer's type choice records no history step, so it sends
    // the activity signal beside its write.
    edit_signal(h, item_id);
    Ok(item)
}

/// SX8 (`session_create`'s body): the item's session (one per item: an existing one is reused).
pub fn create_session(h: &AppHandles, item_id: i64) -> Result<SessionDto> {
    SessionsService::new(h.store.as_ref(), h.clock.as_ref()).create(item_id)
}

/// SX8 (`template_rule_keys`'s body, CR9 RE2): the condition keys of the type's rules, distinct,
/// in rule order then condition order (`[]` without a template or rules).
pub fn rule_keys(h: &AppHandles, item_type: &str) -> Result<Vec<String>> {
    let integration = integration(h);
    TemplateRulesService::new(
        h.store.as_ref(),
        h.clock.as_ref(),
        &ImageOpsImpl,
        h.paths.root.join("templates"),
        integration.as_deref(),
    )
    .rule_keys(item_type)
}

fn attributes<'a>(h: &'a AppHandles, integration: Option<&'a str>) -> AttributesService<'a> {
    AttributesService::new(h.store.as_ref(), h.clock.as_ref(), integration)
        .with_history(h.history.as_ref())
}

/// SX10: the phone's kind of a definition (`kindOf`'s mapping folded to the phone's kinds).
pub(crate) fn kind_of(definition: &Definition) -> &'static str {
    let choices = !definition.choices.is_empty();
    match definition.core_type {
        CoreType::Choice if choices => "choice",
        CoreType::Choice | CoreType::Text | CoreType::Textarea | CoreType::RichText => "text",
        CoreType::MultiChoice if choices => "choices",
        CoreType::Boolean => "boolean",
        CoreType::Integer => "integer",
        CoreType::Decimal => "decimal",
        CoreType::DecimalList => "decimal_list",
        _ => "other",
    }
}

pub(crate) fn field_view(field: &FormField) -> FieldView {
    let value = field
        .value
        .as_ref()
        .filter(|v| v.valid)
        .and_then(|v| v.json());
    let unit = value
        .as_ref()
        .and_then(|v| v.get("unit"))
        .and_then(|u| u.as_str())
        .map(str::to_owned);
    FieldView {
        key: field.definition.key.clone(),
        label: field.definition.label.clone(),
        kind: kind_of(&field.definition).to_owned(),
        choices: field.definition.choices.clone(),
        unit,
        value,
    }
}

/// The item of a session (`None` for the Unassigned session); unknown → `not_found`.
pub(crate) fn item_of(h: &AppHandles, session_id: i64) -> Result<Option<i64>> {
    if h.store.session_list_record(session_id)?.is_none() {
        return Err(Error::NotFound(format!("session {session_id}")));
    }
    Ok(h.store.session(session_id)?.session.item_id)
}

/// 10I MC-MT16: the item's fields that stay on Properties, the one list for both screens. A
/// measuring field (a dimension the run can write, of the Original or any set) is never here.
pub(crate) struct PropertyFields {
    /// The type's rule keys, in their order, that the item's form has.
    pub conditions: Vec<FormField>,
    /// The count fields of the lists of the guide in use, unless a condition already names them.
    pub counts: Vec<FormField>,
}

pub(crate) fn property_fields(
    h: &AppHandles,
    session_id: i64,
    item: &Item,
) -> Result<PropertyFields> {
    let mut found = PropertyFields {
        conditions: Vec::new(),
        counts: Vec::new(),
    };
    if item.item_type.trim().is_empty() {
        return Ok(found);
    }
    let conditions = rule_keys(h, &item.item_type)?;
    let guide = DimensionGuideService::new(h.store.as_ref()).for_session(session_id)?;
    let counts: Vec<String> = guide
        .dimensions
        .into_iter()
        .filter_map(|dimension| dimension.count_key)
        .collect();
    if conditions.is_empty() && counts.is_empty() {
        return Ok(found);
    }
    let integration = integration(h);
    let measuring = measuring_read(h, integration.as_deref()).measuring_keys(session_id)?;
    let form: Vec<FormField> = attributes(h, integration.as_deref())
        .form_get(item.id)?
        .groups
        .into_iter()
        .flat_map(|g| g.fields)
        .collect();
    let field = |key: &String| form.iter().find(|f| &f.definition.key == key).cloned();
    found.conditions = conditions
        .iter()
        .filter(|key| !measuring.contains(key))
        .filter_map(field)
        .collect();
    for key in counts {
        let listed = found.conditions.iter().chain(&found.counts);
        if listed.into_iter().any(|f| f.definition.key == key) {
            continue;
        }
        found
            .counts
            .extend(field(&key).filter(|f| f.definition.core_type == CoreType::Integer));
    }
    Ok(found)
}

/// What the stored values say about measuring, with this app's handles.
pub(crate) fn measuring_read<'a>(
    h: &'a AppHandles,
    integration: Option<&'a str>,
) -> MeasureRead<'a> {
    MeasureRead {
        store: h.store.as_ref(),
        clock: h.clock.as_ref(),
        integration,
    }
}

/// 10I MC-MT20 "Dimensions to take" for the Mac's session view and the phone's feed.
pub(crate) fn dimensions_to_take(h: &AppHandles, session_id: i64) -> Result<Vec<String>> {
    let integration = integration(h);
    measuring_read(h, integration.as_deref()).dimensions_to_take(session_id)
}

/// SX10, 10I MC-MT16: the session's property fields ([`property_fields`]) with the item's current
/// values, and the display name of the set the session's effective template uses (`None` for the
/// Original).
pub fn fields(h: &AppHandles, session_id: i64) -> Result<Fields> {
    let Some(item_id) = item_of(h, session_id)? else {
        return Ok(Fields {
            fields: Vec::new(),
            set_in_use: None,
        });
    };
    let found = property_fields(h, session_id, &h.store.item(item_id)?)?;
    let set_in_use =
        template_placement::session_view_at(h.store.as_ref(), h.clock.now_ms(), session_id)?
            .rule_name;
    Ok(Fields {
        fields: found
            .conditions
            .iter()
            .chain(&found.counts)
            .map(field_view)
            .collect(),
        set_in_use,
    })
}

/// SX10: one set field written as the Mac's properties step writes it — a value through
/// `attribute_values_set`'s path (validated there, provenance Human), `None` cleared as the step
/// clears — then the field and the set in use read again (RU6 chose the set anew). A key that is
/// not one of the session's set fields is `invalid_value` and nothing is written. Not guarded by
/// the active session.
pub fn set_field(
    h: &AppHandles,
    origin: RequestOrigin,
    request_id: Option<&str>,
    session_id: i64,
    key: &str,
    value: Option<serde_json::Value>,
) -> Result<FieldSet> {
    logged(KIND_FIELD_SET, origin, request_id, || {
        let before = fields(h, session_id)?;
        if !before.fields.iter().any(|f| f.key == key) {
            return Err(Error::InvalidValue(format!(
                "{key} is not a property of this session"
            )));
        }
        let item_id = item_of(h, session_id)?
            .ok_or_else(|| Error::NotFound(format!("item of session {session_id}")))?;
        write_field(h, item_id, key, value)?;
        let after = fields(h, session_id)?;
        let field = after
            .fields
            .into_iter()
            .find(|f| f.key == key)
            .ok_or_else(|| Error::NotFound(format!("field {key}")))?;
        Ok(FieldSet {
            field,
            set_in_use: after.set_in_use,
        })
    })
}

/// The form's established human write path, shared with the measuring Properties page.
pub(crate) fn write_field(
    h: &AppHandles,
    item_id: i64,
    key: &str,
    value: Option<serde_json::Value>,
) -> Result<()> {
    let integration = integration(h);
    let service = attributes(h, integration.as_deref());
    match value {
        Some(value) if !value.is_null() => {
            service.set_value(item_id, key, value, Provenance::Human)?;
        }
        _ => {
            service.clear(item_id, key)?;
        }
    }
    h.kept.item_changed(item_id);
    Ok(())
}

/// The shop's values of a picked item, before the sequence decides (10I MC-MT15 (2)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShopRead {
    /// This action already read them.
    Done,
    Wanted,
}

/// 10I MC-MT15 (2): a linked item whose type has set conditions or a guide (or that has no type
/// yet) reads its shop values now, within the read's own time limit; a read that fails leaves the
/// stored values. Any other linked item reads them in the background (SH1 v12 note, CR22·U3).
fn read_shop_first(h: &AppHandles, item_id: i64) -> Result<()> {
    if h.store.item_link(item_id, "shopify")?.is_none() {
        return Ok(());
    }
    let item_type = h.store.item(item_id)?.item_type;
    let decides = item_type.trim().is_empty()
        || !rule_keys(h, &item_type)?.is_empty()
        || !DimensionGuideService::new(h.store.as_ref())
            .get(&item_type)?
            .dimensions
            .is_empty();
    if decides {
        return refresh(h, item_id).map(drop);
    }
    let handles = h.clone();
    let _ = std::thread::Builder::new()
        .name("psm-start-shop-read".into())
        .spawn(move || {
            let _ = crate::item_pick::refresh(&handles, item_id);
        });
    Ok(())
}

/// 10I MC-MT15: the sequence New session starts, the same for the Mac and the phone, in its order:
/// the session is the active one, the shop's values are read, the page is decided, the run is
/// armed (or none is). `measuring` is `None` only where no run holder is bound.
fn sequence(
    h: &AppHandles,
    origin: RequestOrigin,
    measuring: Option<&MeasuringRuntime>,
    session_id: i64,
    from: SequenceFrom,
    shop: ShopRead,
) -> Result<Sequence> {
    let item_id = item_of(h, session_id)?.ok_or(Error::NothingToMeasure)?;
    let active = h.store.active_session_id()? == Some(session_id);
    if !active {
        switch_to(h, session_id)?;
    }
    if active && from == SequenceFrom::DimensionsToTake {
        // The session is open already: the Mac's window has nowhere to follow.
        track_the_phone(h, origin, Some(session_id));
    } else {
        tell_the_mac(h, origin, Some(session_id));
    }
    if shop == ShopRead::Wanted {
        read_shop_first(h, item_id)?;
    }
    let Some(runtime) = measuring else {
        return Ok(Sequence {
            page: page_without_a_run(h, session_id)?,
            measuring: None,
        });
    };
    let view = match origin {
        RequestOrigin::Mac => View::Mac,
        RequestOrigin::Phone(pairing) => View::Phone(pairing),
    };
    let (page, snapshot) = runtime.begin(view, session_id, from)?;
    Ok(Sequence {
        page,
        measuring: Some(snapshot),
    })
}

/// `session_sequence_begin` and the phone's `/sessions/<id>/sequence`: [`sequence`] for a session
/// that exists.
pub fn sequence_begin(
    h: &AppHandles,
    origin: RequestOrigin,
    request_id: Option<&str>,
    measuring: Option<&MeasuringRuntime>,
    session_id: i64,
    from: SequenceFrom,
) -> Result<Sequence> {
    logged(KIND_SEQUENCE, origin, request_id, || {
        sequence(h, origin, measuring, session_id, from, ShopRead::Wanted)
    })
}

/// Until DS14: a phone page that asks `open_when_no_fields` has its own set-fields step and cannot
/// show the run. It gets the shop's values and the property fields as before: opened at once when
/// there is none, else nothing is switched. No run is armed (a press would write unseen); `page` says
/// what the sequence would open.
fn start_for_the_older_page(
    h: &AppHandles,
    origin: RequestOrigin,
    session_id: i64,
    item_id: i64,
    shop: ShopRead,
) -> Result<Started> {
    if shop == ShopRead::Wanted {
        read_shop_first(h, item_id)?;
    }
    let Fields { fields, set_in_use } = fields(h, session_id)?;
    let opened = fields.is_empty();
    if opened {
        switch_to(h, session_id)?;
        tell_the_mac(h, origin, Some(session_id));
    }
    Ok(Started {
        session_id,
        opened,
        fields,
        set_in_use,
        page: page_without_a_run(h, session_id)?,
        measuring: None,
    })
}

/// The page the sequence would open (10I MC-MT15), from the stored values alone.
fn page_without_a_run(h: &AppHandles, session_id: i64) -> Result<SequencePage> {
    let integration = integration(h);
    let needs = crate::measuring::properties::needs_properties(h, session_id);
    measuring_read(h, integration.as_deref()).sequence_page(session_id, needs)
}

/// SX9: a session started for an item from the shop, from this Mac or new. The item: a shop
/// product is adopted (SH1's read); a Mac item is that item (unknown → `not_found`, remote →
/// `remote_item`); a new item is created with the trimmed title or the SKU, no barcode (a taken
/// SKU → `SkuCollision` / `SkuInShop`, nothing created). Then its session (reused when it has one)
/// and the sequence (10I MC-MT15): the session is active, and the answer names the page.
/// `open_when_no_fields` asks for the older answer instead ([`start_for_the_older_page`]).
pub fn start(
    h: &AppHandles,
    origin: RequestOrigin,
    request_id: Option<&str>,
    measuring: Option<&MeasuringRuntime>,
    from: StartFrom,
    open_when_no_fields: bool,
) -> Result<Started> {
    logged(KIND_START, origin, request_id, || {
        let mut shop = ShopRead::Wanted;
        let item = match from {
            StartFrom::Shop { external_id } => {
                shop = ShopRead::Done;
                adopt(h, &external_id)?
            }
            StartFrom::Item { item_id } => {
                let item = h.store.item(item_id)?;
                if let Some(session) = h.store.session_for_item(item_id)?
                    && is_remote(h, session)?
                {
                    return Err(Error::RemoteItem);
                }
                item
            }
            StartFrom::New {
                sku,
                title,
                item_type,
            } => {
                let title = title.trim();
                let title = if title.is_empty() {
                    sku.as_str()
                } else {
                    title
                };
                create_item(h, &sku, title, &item_type, None)?
            }
            StartFrom::Supplier {
                supplier_id,
                folded,
                sku,
                title,
                item_type,
                barcode,
            } => {
                if matches!(folded, Some(Folded::Shop { .. })) {
                    shop = ShopRead::Done;
                }
                pick_supplier(
                    h,
                    &SupplierPick {
                        supplier_id,
                        folded,
                        sku,
                        title,
                        item_type,
                        barcode,
                    },
                )?
            }
        };
        let session_id = create_session(h, item.id)?.session.id;
        if open_when_no_fields {
            return start_for_the_older_page(h, origin, session_id, item.id, shop);
        }
        let sequence = sequence(
            h,
            origin,
            measuring,
            session_id,
            SequenceFrom::NewSession,
            shop,
        )?;
        let Fields { fields, set_in_use } = fields(h, session_id)?;
        Ok(Started {
            session_id,
            opened: true,
            fields,
            set_in_use,
            page: sequence.page,
            measuring: sequence.measuring,
        })
    })
}
