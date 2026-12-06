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
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use psm_core::{
    Error, Result,
    domain::{
        photo::Classification,
        remote::RemoteState,
        session::{ListFilter, SessionPage, SessionStatus},
    },
    events::AppEvent,
    mechanisms::remote::PAGE_SIZE,
    ports::{events::EventSink, store::Store},
    services::{phone_view, requests::RequestOrigin, sessions::SessionsService},
};
use serde::{Deserialize, Serialize};

use crate::AppHandles;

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

/// SX7: the Mac window follows a phone's switch (never a Mac's own).
fn tell_the_mac(h: &AppHandles, origin: RequestOrigin, session_id: Option<i64>) {
    if matches!(origin, RequestOrigin::Phone(_)) {
        h.events.emit(AppEvent::PhoneOpenedSession { session_id });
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
        if h.store.session_list_record(session_id)?.is_none() {
            return Err(Error::NotFound(format!("session {session_id}")));
        }
        if is_remote(h, session_id)? {
            return Err(Error::RemoteItem);
        }
        crate::session_switch::open(h, session_id)?;
        tell_the_mac(h, origin, Some(session_id));
        Ok(())
    })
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
