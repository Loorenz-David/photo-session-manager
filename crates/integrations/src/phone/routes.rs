//! PH3–PH4: the phone's HTTP routes. Handlers parse, check the token and the session guard, call
//! the core services on a blocking thread and serialize (H8: no rule lives here). Every API
//! request logs `phone.request route= status= pairing= ms= request= repeat=` (never the token).
//! CR12: answers carry the session revision and the new session (SY2); files carry SY4's cache
//! headers. CR13: an action's `X-PSM-Request` id is acted on once while remembered, and a phone's
//! actions are handled one at a time in arrival order (RQ1–RQ3, [`action`]).
use std::{
    net::{IpAddr, SocketAddr},
    path::{Component, Path, PathBuf},
    sync::Arc,
    time::{Instant, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    body::Body,
    extract::{ConnectInfo, Path as UrlPath, Query, RawQuery, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use psm_core::{
    Error, Result,
    domain::{
        live::{FocusPoint, PhonePairing},
        photo::Classification,
    },
    ports::store::Store,
    services::{
        camera::CameraService,
        current_shot::Current,
        live_view, phone_view,
        quick_framing::QuickFraming,
        requests::{Outcome, RequestOrigin},
        review::ReviewService,
        template_placement::{self, HandAction, MoveTarget},
    },
};

use crate::{
    AppHandles,
    phone::{
        auth::token_of,
        host::mac_name,
        pairing::PhonePairings,
        server::Shared,
        wire::{
            self, CacheRule, CaptureBody, ClassifyBody, ClassifyToDto, CompositionBody,
            CurrentBody, FEATURES, FieldBody, FocusBody, Hello, MoveBody, MoveTargetDto,
            PairingRef, REQUEST_HEADER, ResetBody, RetakeBody, SequenceBody, SessionBody,
            StartBody,
        },
    },
    session_actions::{
        self, ItemHit, KIND_FIELD_SET, KIND_FINISH, KIND_LEAVE, KIND_OPEN, KIND_SEQUENCE,
        KIND_START,
    },
};

type Shared_ = State<Arc<Shared>>;

pub(crate) fn router(shared: Arc<Shared>) -> Router {
    Router::new()
        .route("/phone", get(phone_page))
        .route("/phone/", get(phone_page))
        .route("/phone/icon.png", get(phone_icon))
        .route("/phone/manifest.webmanifest", get(manifest))
        .route("/assets/{*file}", get(asset))
        .route("/api/phone/v1/hello", get(hello))
        .route("/api/phone/v1/measuring", get(super::measuring::get))
        .route("/api/phone/v1/tape", get(super::measuring::tape))
        .route("/api/phone/v1/measuring/open", post(super::measuring::open))
        .route(
            "/api/phone/v1/measuring/leave",
            post(super::measuring::leave),
        )
        .route(
            "/api/phone/v1/measuring/continue",
            post(super::measuring::r#continue),
        )
        .route("/api/phone/v1/measuring/back", post(super::measuring::back))
        .route("/api/phone/v1/measuring/done", post(super::measuring::done))
        .route(
            "/api/phone/v1/measuring/start_over",
            post(super::measuring::start_over),
        )
        .route(
            "/api/phone/v1/measuring/choose",
            post(super::measuring::choose),
        )
        .route(
            "/api/phone/v1/measuring/type",
            post(super::measuring::r#type),
        )
        .route(
            "/api/phone/v1/measuring/count",
            post(super::measuring::count),
        )
        .route(
            "/api/phone/v1/measuring/properties",
            get(super::measuring::properties),
        )
        .route(
            "/api/phone/v1/measuring/field",
            post(super::measuring::field),
        )
        .route(
            "/api/phone/v1/measuring/item_type",
            post(super::measuring::item_type),
        )
        .route(
            "/api/phone/v1/tape/reconnect",
            post(super::measuring::reconnect),
        )
        .route(
            "/api/phone/v1/measuring/drawings",
            get(super::measuring::drawings),
        )
        .route(
            "/api/phone/v1/measuring/view_drawing",
            get(super::measuring::view_drawing),
        )
        .route("/api/phone/v1/session", get(session))
        .route("/api/phone/v1/capture", post(capture))
        .route("/api/phone/v1/focus", post(focus))
        .route("/api/phone/v1/focus/clear", post(focus_clear))
        .route("/api/phone/v1/current", post(current))
        .route("/api/phone/v1/retake", post(retake))
        .route("/api/phone/v1/photos/{id}/move", post(move_photo))
        .route("/api/phone/v1/photos/{id}/classify", post(classify_photo))
        .route("/api/phone/v1/photos/{id}/delete", post(delete_photo))
        .route(
            "/api/phone/v1/photos/{id}/composition",
            post(save_composition),
        )
        .route(
            "/api/phone/v1/photos/{id}/composition/reset",
            post(reset_composition),
        )
        .route("/api/phone/v1/photos/{id}/preview", get(preview))
        .route("/api/phone/v1/containers/{id}/example", get(example))
        .route("/api/phone/v1/exposures/{id}/quick", get(quick))
        .route(
            "/api/phone/v1/exposures/{id}/composition",
            post(save_exposure_composition),
        )
        .route(
            "/api/phone/v1/exposures/{id}/composition/reset",
            post(reset_exposure_composition),
        )
        // CR23 (§4.22): the session routes (SX2–SX6).
        .route("/api/phone/v1/sessions", get(sessions_open))
        .route("/api/phone/v1/sessions/search", get(sessions_search))
        .route("/api/phone/v1/sessions/{id}/cover", get(session_cover))
        .route("/api/phone/v1/sessions/{id}/open", post(session_open))
        .route("/api/phone/v1/session/leave", post(session_leave))
        .route("/api/phone/v1/session/finish", post(session_finish))
        .route("/api/phone/v1/items/search", get(items_search))
        .route("/api/phone/v1/items/search/shop", get(items_search_shop))
        .route(
            "/api/phone/v1/items/search/manager",
            get(items_search_manager),
        )
        .route(
            "/api/phone/v1/items/search/manager/image",
            get(items_search_manager_image),
        )
        .route("/api/phone/v1/items/new", get(items_new))
        .route("/api/phone/v1/items/sku", get(items_sku))
        .route("/api/phone/v1/sessions/start", post(session_start))
        .route(
            "/api/phone/v1/sessions/{id}/sequence",
            post(session_sequence),
        )
        .route("/api/phone/v1/sessions/{id}/fields", get(session_fields))
        .route(
            "/api/phone/v1/sessions/{id}/fields/{key}",
            post(session_field_set),
        )
        // SC1 (master plan §4.8): Retake wide plate and Cancel.
        .route("/api/phone/v1/plates/arm", post(super::studio::arm))
        .route("/api/phone/v1/plates/cancel", post(super::studio::cancel))
        .route("/api/phone/v1/ws", get(crate::phone::ws::upgrade))
        .layer(middleware::from_fn(peers))
        .with_state(shared)
}

/// PH2: only this Mac and the private ranges of 10E MC-32 reach the server.
async fn peers(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let ip = match addr.ip() {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(IpAddr::V6(v6), IpAddr::V4),
        ip => ip,
    };
    let nets = psm_infra::ftp::ReceiverConfig::default_allowed_peers();
    if ip.is_loopback() || psm_infra::ftp::peers::is_allowed(ip, &nets) {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}

/// The live pairing of a token (`last_seen_at` updated), else `pairing_unknown`.
pub(crate) fn verify(handles: &AppHandles, token: Option<&str>) -> Result<PhonePairing> {
    PhonePairings::new(handles.store.as_ref(), handles.clock.as_ref())
        .verify(token.unwrap_or_default())?
        .ok_or(Error::PairingUnknown)
}

/// The session guard (PH4): a POST acts only on the active session.
fn guard(handles: &AppHandles, session_id: i64) -> Result<()> {
    if handles.store.active_session_id()? == Some(session_id) {
        Ok(())
    } else {
        Err(Error::SessionChanged)
    }
}

fn status_of(error: &Error) -> StatusCode {
    StatusCode::from_u16(wire::error_code(error).0).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
}

/// `phone.request route= status= pairing= ms= request= repeat= view=` (SY6: `ms` from the
/// handler's start to its response; RQ5: the request id or `-`, and whether it was a remembered
/// repeat; SA2: whether the answer's session view was `built`, `cached`, or `-` (none)).
fn log(route: &str, status: StatusCode, pairing: Option<i64>, started: Instant) {
    log_request(route, status, pairing, started, None, false, NO_VIEW);
}

/// SA2: the `view=` of an answer without a session view.
const NO_VIEW: &str = "-";

fn log_request(
    route: &str,
    status: StatusCode,
    pairing: Option<i64>,
    started: Instant,
    request: Option<&str>,
    repeat: bool,
    view: &str,
) {
    tracing::info!(
        target: "psm::phone",
        "phone.request route={route} status={} pairing={} ms={} request={} repeat={repeat} view={view}",
        status.as_u16(),
        pairing.map_or("none".into(), |id| id.to_string()),
        started.elapsed().as_millis(),
        request.unwrap_or("-"),
    );
}

/// Sets `Cache-Control` (SY4).
fn cached(mut response: Response, rule: CacheRule) -> Response {
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(wire::cache_control(rule)),
    );
    response
}

/// An error answer `{error: {code, message}}`, never kept (SY4).
fn error_response(error: &Error) -> Response {
    cached(
        (status_of(error), Json(wire::error_body(error))).into_response(),
        CacheRule::NoStore,
    )
}

fn not_found() -> Response {
    cached(StatusCode::NOT_FOUND.into_response(), CacheRule::NoStore)
}

/// SY2: an action's answer: its own `fields`, the session revision and the active session as the
/// phone shows it. The revision is read **before** the view is built (SY1's reading rule: the view
/// holds every change announced up to it). A view that fails to build leaves `session` out. The
/// second value is the answer's `view=` (SA2).
fn with_session(
    shared: &Shared,
    h: &AppHandles,
    mut fields: serde_json::Value,
) -> (serde_json::Value, &'static str) {
    let rev = shared.feed.rev();
    let view = session_at(shared, h, rev);
    let mut key = NO_VIEW;
    if let Some(object) = fields.as_object_mut() {
        object.insert("rev".into(), rev.into());
        if let Ok((session, k)) = view {
            object.insert("session".into(), session);
            key = k;
        }
    }
    (fields, key)
}

/// SA2–SA4: the active session's view (serialized `PhoneSession`, or `null` without an active
/// session) for an answer that read revision `rev`: the view kept for that session and revision
/// while it is valid (`cached`), else a new build (`built`: logged `phone.view` and kept). A build
/// that fails keeps nothing.
fn session_at(
    shared: &Shared,
    h: &AppHandles,
    rev: u64,
) -> Result<(serde_json::Value, &'static str)> {
    let now = h.clock.now_ms();
    let active = h.store.active_session_id()?;
    // KV4 (CR28): the kept view first (fresh at `rev`, nothing on its way); it goes into SA2's
    // entry too.
    if let Some(s) = active
        && let Some(session) = crate::kept::phone_served(h, s, rev)
    {
        shared.view_cache.put(s, rev, session.clone(), now, None);
        return Ok((session, "kept"));
    }
    if let Some(session) = active.and_then(|s| shared.view_cache.get(s, rev, now)) {
        return Ok((session, "cached"));
    }
    let ticket = active.and_then(|s| crate::kept::phone_ticket(h, s));
    let built = crate::kept::phone_view(h, active, now)?;
    let session =
        serde_json::to_value(&built.view.session).map_err(|e| Error::InvalidData(e.to_string()))?;
    let c = built.cost;
    tracing::info!(
        target: "psm::phone",
        "phone.view session={} rev={rev} ms={:.1} current_ms={:.1} build_ms={:.1} files_ms={:.1} photos={}",
        active.map_or("-".into(), |s| s.to_string()),
        c.ms,
        c.current_ms,
        c.build_ms,
        c.files_ms,
        c.photos,
    );
    if let Some(s) = active {
        shared
            .view_cache
            .put(s, rev, session.clone(), now, built.holds_until);
        crate::kept::phone_offer(h, s, ticket, rev, session.clone(), built.holds_until);
    }
    Ok((session, "built"))
}

/// Runs `f` with the current handles and the request's pairing on a blocking thread; its value
/// is the JSON body, its error `{error: {code, message}}`.
pub(crate) async fn api<T, F>(
    shared: Arc<Shared>,
    route: &'static str,
    token: Option<String>,
    f: F,
) -> Response
where
    T: serde::Serialize + Send + 'static,
    F: FnOnce(&AppHandles, &PhonePairing) -> Result<T> + Send + 'static,
{
    api_viewed(shared, route, token, move |h, p| {
        f(h, p).map(|v| (v, NO_VIEW))
    })
    .await
}

/// [`api`] for a body that carries the session view: `f` also gives its `view=` (SA2).
async fn api_viewed<T, F>(
    shared: Arc<Shared>,
    route: &'static str,
    token: Option<String>,
    f: F,
) -> Response
where
    T: serde::Serialize + Send + 'static,
    F: FnOnce(&AppHandles, &PhonePairing) -> Result<(T, &'static str)> + Send + 'static,
{
    let started = Instant::now();
    type Viewed = (Option<i64>, Result<(serde_json::Value, &'static str)>);
    let joined = tokio::task::spawn_blocking(move || -> Viewed {
        let handles = match (shared.handles)() {
            Ok(handles) => handles,
            Err(e) => return (None, Err(e)),
        };
        let pairing = match verify(&handles, token.as_deref()) {
            Ok(pairing) => pairing,
            Err(e) => return (None, Err(e)),
        };
        crate::phone::ws::ensure_fed(&shared, &handles);
        let value = f(&handles, &pairing).and_then(|(v, view)| {
            serde_json::to_value(v)
                .map(|v| (v, view))
                .map_err(|e| Error::InvalidData(e.to_string()))
        });
        (Some(pairing.id), value)
    })
    .await
    .unwrap_or_else(|e| (None, Err(Error::InvalidData(e.to_string()))));
    match joined {
        (pairing, Ok((value, view))) => {
            log_request(route, StatusCode::OK, pairing, started, None, false, view);
            (StatusCode::OK, Json(value)).into_response()
        }
        (pairing, Err(error)) => {
            log(route, status_of(&error), pairing, started);
            error_response(&error)
        }
    }
}

/// RQ1: the request id an action carries: none without the header, else the parsed value (a value
/// that is not 1–64 of `[A-Za-z0-9_-]`, or not text, is `invalid_value`).
fn request_of(headers: &HeaderMap) -> Result<Option<String>> {
    headers
        .get(REQUEST_HEADER)
        .map(|value| {
            value
                .to_str()
                .map_err(|_| Error::InvalidValue(format!("{REQUEST_HEADER} is not text")))
                .and_then(wire::request_id)
        })
        .transpose()
}

/// An action POST (RQ1–RQ3, SY2; not `/capture`, which has its own lane, SF1). The phone's turn
/// is taken before anything else, so its actions run one at a time in the order they reached the
/// server; inside it, a remembered request id answers its first outcome (with `rev` and `session`
/// read now) and nothing is done again; otherwise `f` runs and, with an id, its outcome is stored.
/// SA1 (CR15): the turn is released once the outcome is stored, before the answer's view is built.
/// `f`'s value is the answer's own fields; the session is added here.
pub(crate) async fn action<F>(
    shared: Arc<Shared>,
    route: &'static str,
    headers: &HeaderMap,
    query: Option<&str>,
    f: F,
) -> Response
where
    F: FnOnce(&AppHandles) -> Result<serde_json::Value> + Send + 'static,
{
    action_by(shared, route, headers, query, None, move |h, _, _| f(h)).await
}

/// MG3 (MC-MG9 §1 (b)): records a paired phone's action as an activity signal (it only records:
/// the work tracker's lane sends).
fn phone_signal(handles: &AppHandles) {
    use psm_core::ports::activity::{ActivitySignal, ActivitySource};
    // MT1A: through the one activity signal.
    handles.work.signal(ActivitySource::PhoneAction);
}

/// SX7 (CR23): the `outcome=` of a remembered outcome (`ok` or `refused:<code>`).
fn outcome_text(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Done(_) => "ok".to_owned(),
        Outcome::Refused { body, .. } => format!(
            "refused:{}",
            body["error"]["code"].as_str().unwrap_or("internal")
        ),
    }
}

/// [`action`] for a session action (CR23 SX1, SX7): `f` also gets the phone's origin and the
/// request id (for its `action.done` line), and a remembered id logs `kind`'s line with
/// `repeat=true` (nothing is done again, no event).
pub(crate) async fn action_by<F>(
    shared: Arc<Shared>,
    route: &'static str,
    headers: &HeaderMap,
    query: Option<&str>,
    kind: Option<&'static str>,
    f: F,
) -> Response
where
    F: FnOnce(&AppHandles, RequestOrigin, Option<&str>) -> Result<serde_json::Value>
        + Send
        + 'static,
{
    let started = Instant::now();
    let token = token_of(headers, query);
    let request = request_of(headers);
    let turn = match &token {
        Some(token) => Some(shared.requests.turn(token).await),
        None => None,
    };
    let id = request.as_ref().ok().cloned().flatten();
    type Handled = (Option<i64>, bool, Outcome, &'static str);
    let joined = tokio::task::spawn_blocking(move || -> Handled {
        let refused = |e: &Error| Outcome::Refused {
            status: status_of(e).as_u16(),
            body: wire::error_body(e),
        };
        let handles = match (shared.handles)() {
            Ok(handles) => handles,
            Err(e) => return (None, false, refused(&e), NO_VIEW),
        };
        let pairing = match verify(&handles, token.as_deref()) {
            Ok(pairing) => pairing,
            Err(e) => return (None, false, refused(&e), NO_VIEW),
        };
        // MG3 (MC-MG9 §1 (b), D6): a phone action is the photographer at work.
        phone_signal(&handles);
        crate::phone::ws::ensure_fed(&shared, &handles);
        let id = match request {
            Ok(id) => id,
            Err(e) => return (Some(pairing.id), false, refused(&e), NO_VIEW),
        };
        let now = handles.clock.now_ms();
        let memory = handles.requests();
        let origin = RequestOrigin::Phone(pairing.id);
        let remembered = id.as_deref().and_then(|id| memory.recall(origin, id, now));
        let repeat = remembered.is_some();
        if let (Some(kind), Some(outcome)) = (kind, remembered.as_ref()) {
            crate::session_actions::log_repeat(
                kind,
                origin,
                id.as_deref(),
                started,
                &outcome_text(outcome),
            );
        }
        let outcome = remembered.unwrap_or_else(|| {
            let outcome = match f(&handles, origin, id.as_deref()) {
                Ok(fields) => Outcome::Done(fields),
                Err(e) => refused(&e),
            };
            if let Some(id) = id.as_deref() {
                memory.store(origin, id, outcome.clone(), handles.clock.now_ms());
            }
            outcome
        });
        // SA1: the turn ends at the stored outcome; the next action need not wait for this view.
        drop(turn);
        match outcome {
            Outcome::Done(fields) => {
                if route == "/api/phone/v1/tape/reconnect" {
                    return (Some(pairing.id), repeat, Outcome::Done(fields), NO_VIEW);
                }
                let (fields, view) = with_session(&shared, &handles, fields);
                (Some(pairing.id), repeat, Outcome::Done(fields), view)
            }
            refusal => (Some(pairing.id), repeat, refusal, NO_VIEW),
        }
    })
    .await
    .unwrap_or_else(|e| {
        let e = Error::InvalidData(e.to_string());
        (
            None,
            false,
            Outcome::Refused {
                status: status_of(&e).as_u16(),
                body: wire::error_body(&e),
            },
            NO_VIEW,
        )
    });
    let (pairing, repeat, outcome, view) = joined;
    match outcome {
        Outcome::Done(value) => {
            log_request(
                route,
                StatusCode::OK,
                pairing,
                started,
                id.as_deref(),
                repeat,
                view,
            );
            let mut response = (StatusCode::OK, Json(value)).into_response();
            response.extensions_mut().insert(ViewOf(view));
            response
        }
        Outcome::Refused { status, body } => {
            let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            log_request(route, status, pairing, started, id.as_deref(), repeat, view);
            cached((status, Json(body)).into_response(), CacheRule::NoStore)
        }
    }
}

/// The `view=` an action's answer carried (KV4: `kept` when its session view was kept).
#[derive(Clone, Copy)]
struct ViewOf(&'static str);

/// The `v` of a picture's URL (SY4), if any.
fn version_of(query: Option<&str>) -> Option<String> {
    query?
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == "v")
        .map(|(_, value)| value.to_owned())
}

/// Runs `f` like [`api`]; its value is a file served with its content type, and the file's
/// current token. SY4: kept for a year when the request's `v` is that token, else not kept.
pub(crate) async fn file<F>(
    shared: Arc<Shared>,
    route: &'static str,
    token: Option<String>,
    version: Option<String>,
    f: F,
) -> Response
where
    F: FnOnce(&AppHandles) -> Result<(PathBuf, Option<String>)> + Send + 'static,
{
    let started = Instant::now();
    type Read = (PathBuf, Vec<u8>, Option<String>);
    let joined = tokio::task::spawn_blocking(move || -> (Option<i64>, Result<Read>) {
        let handles = match (shared.handles)() {
            Ok(handles) => handles,
            Err(e) => return (None, Err(e)),
        };
        let pairing = match verify(&handles, token.as_deref()) {
            Ok(pairing) => pairing,
            Err(e) => return (None, Err(e)),
        };
        crate::phone::ws::ensure_fed(&shared, &handles);
        let read = f(&handles).and_then(|(path, current)| {
            std::fs::read(&path)
                .map(|bytes| (path.clone(), bytes, current))
                .map_err(|_| Error::NotFound(path.to_string_lossy().into_owned()))
        });
        (Some(pairing.id), read)
    })
    .await
    .unwrap_or_else(|e| (None, Err(Error::InvalidData(e.to_string()))));
    match joined {
        (pairing, Ok((path, bytes, current))) => {
            log(route, StatusCode::OK, pairing, started);
            let rule = match (version, current) {
                (Some(v), Some(current)) if v == current => CacheRule::Versioned,
                _ => CacheRule::NoStore,
            };
            bytes_response(&path, bytes, rule)
        }
        (pairing, Err(error)) => {
            log(route, status_of(&error), pairing, started);
            error_response(&error)
        }
    }
}

fn bytes_response(path: &Path, bytes: Vec<u8>, rule: CacheRule) -> Response {
    let mut response = Response::new(Body::from(bytes));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(wire::content_type(path)),
    );
    cached(response, rule)
}

/// A file under the web root (no token, PH3), with its cache rule (SY4). A path that is not plain
/// names below the root, or that leaves it, is 404 (no directory traversal).
fn static_file(shared: &Shared, relative: &str, rule: CacheRule) -> Response {
    match web_file(shared, relative) {
        Some(path) => match std::fs::read(&path) {
            Ok(bytes) => bytes_response(&path, bytes, rule),
            Err(_) => not_found(),
        },
        None => not_found(),
    }
}

/// The path of a plain file under the web root.
fn web_file(shared: &Shared, relative: &str) -> Option<PathBuf> {
    let root = shared.web_root.as_ref()?;
    let rel = Path::new(relative);
    if relative.is_empty() || rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    let path = root.join(rel);
    match (path.canonicalize(), root.canonicalize()) {
        (Ok(file), Ok(root)) if file.starts_with(&root) && file.is_file() => Some(path),
        _ => None,
    }
}

/// SY4: the phone page is asked again each time; a request whose `If-None-Match` equals its
/// `ETag` (`"<byte length>-<modified ms>"`) is answered `304` with no body.
async fn phone_page(State(shared): Shared_, headers: HeaderMap) -> Response {
    let Some(path) = web_file(&shared, "phone.html") else {
        return not_found();
    };
    let Ok(metadata) = path.metadata() else {
        return not_found();
    };
    let modified_ms = metadata
        .modified()
        .ok()
        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    let tag = wire::etag(metadata.len(), modified_ms);
    let Ok(tag_value) = HeaderValue::from_str(&tag) else {
        return not_found();
    };
    let matches = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == tag || t.trim() == "*"));
    let mut response = if matches {
        cached(
            StatusCode::NOT_MODIFIED.into_response(),
            CacheRule::Revalidate,
        )
    } else {
        match std::fs::read(&path) {
            Ok(bytes) => bytes_response(&path, bytes, CacheRule::Revalidate),
            Err(_) => return not_found(),
        }
    };
    response.headers_mut().insert(header::ETAG, tag_value);
    response
}

async fn phone_icon(State(shared): Shared_) -> Response {
    static_file(&shared, "phone/icon.png", CacheRule::Day)
}

async fn asset(State(shared): Shared_, UrlPath(file): UrlPath<String>) -> Response {
    static_file(&shared, &format!("assets/{file}"), CacheRule::Immutable)
}

async fn manifest(State(shared): Shared_, headers: HeaderMap, RawQuery(q): RawQuery) -> Response {
    let started = Instant::now();
    let token = token_of(&headers, q.as_deref());
    let joined = tokio::task::spawn_blocking({
        let token = token.clone();
        move || -> Result<i64> {
            let handles = (shared.handles)()?;
            Ok(verify(&handles, token.as_deref())?.id)
        }
    })
    .await
    .unwrap_or_else(|e| Err(Error::InvalidData(e.to_string())));
    match (joined, token) {
        (Ok(pairing), Some(token)) => {
            log(
                "/phone/manifest.webmanifest",
                StatusCode::OK,
                Some(pairing),
                started,
            );
            let mut response = Json(wire::manifest(&token)).into_response();
            response.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/manifest+json"),
            );
            cached(response, CacheRule::NoStore)
        }
        (Err(error), _) => {
            log(
                "/phone/manifest.webmanifest",
                status_of(&error),
                None,
                started,
            );
            error_response(&error)
        }
        (Ok(_), None) => error_response(&Error::PairingUnknown),
    }
}

async fn hello(State(shared): Shared_, headers: HeaderMap, RawQuery(q): RawQuery) -> Response {
    let host = shared.host.clone();
    let boot = shared.boot.clone();
    api(
        shared,
        "/api/phone/v1/hello",
        token_of(&headers, q.as_deref()),
        move |_, pairing| {
            Ok(Hello {
                api: 1,
                pairing: PairingRef {
                    id: pairing.id,
                    name: pairing.name.clone(),
                },
                mac_name: mac_name(host.as_ref()),
                features: FEATURES.to_vec(),
                boot: boot.clone(),
            })
        },
    )
    .await
}

/// SY2: `{session, rev}` (the revision read before the view, SY1).
async fn session(State(shared): Shared_, headers: HeaderMap, RawQuery(q): RawQuery) -> Response {
    let feed = shared.clone();
    api_viewed(
        shared,
        "/api/phone/v1/session",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let rev = feed.feed.rev();
            let (session, view) = session_at(&feed, h, rev)?;
            Ok((serde_json::json!({"session": session, "rev": rev}), view))
        },
    )
    .await
}

/// Parses a JSON body; a malformed one is `invalid_value`.
pub(crate) fn body<T: serde::de::DeserializeOwned>(bytes: &axum::body::Bytes) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|e| Error::InvalidValue(e.to_string()))
}

/// SF1–SF3, SF5 (CR15): the shutter lane. `POST /capture` never takes the pairing's action turn
/// (so it never waits behind another phone action) and builds no session view. Before the camera
/// command it does only the pairing check, the session guard, the request-id lookup and the named
/// shot's record; with an `X-PSM-Request` id its own per-pairing capture lock covers recall →
/// command → store, so one id fires the camera at most once while remembered (RQ2's memory). The
/// answer is `{capture_id, rev}` (SF2; a repeat answers the first `capture_id` with the current
/// `rev`); the capture ends on the phone by PH5's `capture` message.
async fn capture(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/capture";
    let started = Instant::now();
    let token = token_of(&headers, q.as_deref());
    let request = request_of(&headers);
    let id = request.as_ref().ok().cloned().flatten();
    type Handled = (Option<i64>, bool, Outcome);
    let joined = tokio::task::spawn_blocking(move || -> Handled {
        let refused = |e: &Error| Outcome::Refused {
            status: status_of(e).as_u16(),
            body: wire::error_body(e),
        };
        let handles = match (shared.handles)() {
            Ok(handles) => handles,
            Err(e) => return (None, false, refused(&e)),
        };
        let started_ms = handles.clock.now_ms();
        let pairing = match verify(&handles, token.as_deref()) {
            Ok(pairing) => pairing,
            Err(e) => return (None, false, refused(&e)),
        };
        // MG3 (MC-MG9 §1 (b), D6): the shutter is an action too.
        phone_signal(&handles);
        let id = match request {
            Ok(id) => id,
            Err(e) => return (Some(pairing.id), false, refused(&e)),
        };
        let lock = id
            .as_ref()
            .map(|_| shared.requests.capture_lock(pairing.id));
        let held = lock
            .as_ref()
            .map(|lock| lock.lock().unwrap_or_else(|e| e.into_inner()));
        let memory = handles.requests();
        let origin = RequestOrigin::Phone(pairing.id);
        let remembered = id
            .as_deref()
            .and_then(|id| memory.recall(origin, id, handles.clock.now_ms()));
        let repeat = remembered.is_some();
        let outcome = remembered.unwrap_or_else(|| {
            let outcome = match fire(&handles, &bytes, started_ms, id.as_deref()) {
                Ok(fields) => Outcome::Done(fields),
                Err(e) => refused(&e),
            };
            if let Some(id) = id.as_deref() {
                memory.store(origin, id, outcome.clone(), handles.clock.now_ms());
            }
            outcome
        });
        drop(held);
        crate::phone::ws::ensure_fed(&shared, &handles);
        let answered = match outcome {
            Outcome::Done(mut fields) => {
                if let Some(object) = fields.as_object_mut() {
                    object.insert("rev".into(), shared.feed.rev().into());
                }
                Outcome::Done(fields)
            }
            refusal => refusal,
        };
        (Some(pairing.id), repeat, answered)
    })
    .await
    .unwrap_or_else(|e| {
        let e = Error::InvalidData(e.to_string());
        (
            None,
            false,
            Outcome::Refused {
                status: status_of(&e).as_u16(),
                body: wire::error_body(&e),
            },
        )
    });
    let (pairing, repeat, outcome) = joined;
    match outcome {
        Outcome::Done(value) => {
            log_request(
                route,
                StatusCode::OK,
                pairing,
                started,
                id.as_deref(),
                repeat,
                NO_VIEW,
            );
            (StatusCode::OK, Json(value)).into_response()
        }
        Outcome::Refused { status, body } => {
            let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            log_request(
                route,
                status,
                pairing,
                started,
                id.as_deref(),
                repeat,
                NO_VIEW,
            );
            cached((status, Json(body)).into_response(), CacheRule::NoStore)
        }
    }
}

/// The capture itself (SF1, SF3, SF5): the session guard, then the camera command (through the
/// named shot's record when the phone named one), then the tap-time line. `started_ms` is the
/// handler's start on the App's clock. Its value is the answer's own fields.
fn fire(
    h: &AppHandles,
    bytes: &axum::body::Bytes,
    started_ms: i64,
    request: Option<&str>,
) -> Result<serde_json::Value> {
    let b: CaptureBody = body(bytes)?;
    guard(h, b.session_id)?;
    let camera = CameraService::new(h.camera.as_ref(), h.health.as_ref());
    let id = match &b.shot {
        Some(shot) => h.camera_runtime.current_shots().capture_named(
            b.session_id,
            shot.container_id,
            h.clock.now_ms(),
            || camera.capture(),
        )?,
        None => camera.capture()?,
    };
    let or_dash = |v: Option<i64>| v.map_or("-".to_owned(), |v| v.to_string());
    tracing::info!(
        target: "psm::phone",
        "capture.tap capture={} request={} tap_to_mac_ms={} phone_wait_ms={}",
        id.0,
        request.unwrap_or("-"),
        or_dash(b.tapped_at.map(|tapped| started_ms - tapped)),
        or_dash(b.wait_ms),
    );
    Ok(serde_json::json!({"capture_id": id.0}))
}

async fn focus(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    api(
        shared,
        "/api/phone/v1/focus",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let b: FocusBody = body(&bytes)?;
            guard(h, b.session_id)?;
            let id = live_view::focus(h.camera.as_ref(), FocusPoint { x: b.x, y: b.y })?;
            Ok(serde_json::json!({"focus_id": id.0}))
        },
    )
    .await
}

async fn focus_clear(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    api(
        shared,
        "/api/phone/v1/focus/clear",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let b: SessionBody = body(&bytes)?;
            guard(h, b.session_id)?;
            let id = live_view::focus_clear(h.camera.as_ref())?;
            Ok(serde_json::json!({"focus_id": id.0}))
        },
    )
    .await
}

fn hand(h: &AppHandles) -> HandAction<'_> {
    HandAction {
        store: h.store.as_ref(),
        clock: h.clock.as_ref(),
        events: h.events.as_ref(),
        history: h.history.as_ref(),
        shots: h.camera_runtime.current_shots(),
    }
}

const OK: fn() -> serde_json::Value = || serde_json::json!({"ok": true});

async fn current(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    action(
        shared,
        "/api/phone/v1/current",
        &headers,
        q.as_deref(),
        move |h| {
            let b: CurrentBody = body(&bytes)?;
            guard(h, b.session_id)?;
            h.camera_runtime.current_shots().set(
                h.store.as_ref(),
                h.events.as_ref(),
                b.session_id,
                b.container_id.map_or(Current::Free, Current::Shot),
                h.clock.now_ms(),
            )?;
            Ok(OK())
        },
    )
    .await
}

async fn retake(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    action(
        shared,
        "/api/phone/v1/retake",
        &headers,
        q.as_deref(),
        move |h| {
            let b: RetakeBody = body(&bytes)?;
            guard(h, b.session_id)?;
            template_placement::retake(&hand(h), b.session_id, b.container_id)?;
            Ok(OK())
        },
    )
    .await
}

async fn move_photo(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(photo_id): UrlPath<i64>,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/photos/{id}/move";
    action(shared, route, &headers, q.as_deref(), move |h| {
        let b: MoveBody = body(&bytes)?;
        guard(h, b.session_id)?;
        phone_view::session_photo(h.store.as_ref(), Some(b.session_id), photo_id)?;
        let target = match b.target {
            MoveTargetDto::Container { container_id } => {
                MoveTarget::Container(template_placement::container_final_no(
                    h.store.as_ref(),
                    b.session_id,
                    container_id,
                )?)
            }
            MoveTargetDto::MainPosition { position } => MoveTarget::MainPosition(position),
            MoveTargetDto::ExtraEnd => MoveTarget::ExtraEnd,
            MoveTargetDto::Condition { position } => MoveTarget::Condition(position),
            MoveTargetDto::ConditionEnd => MoveTarget::ConditionEnd,
            MoveTargetDto::ExtraInsert { index } => MoveTarget::ExtraInsert(index),
            MoveTargetDto::ConditionInsert { index } => MoveTarget::ConditionInsert(index),
        };
        template_placement::move_to(&hand(h), photo_id, target)?;
        Ok(OK())
    })
    .await
}

/// PH4a: the phone's swipe to Main or to Condition (and a drop into the other group).
async fn classify_photo(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(photo_id): UrlPath<i64>,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/photos/{id}/classify";
    action(shared, route, &headers, q.as_deref(), move |h| {
        let b: ClassifyBody = body(&bytes)?;
        guard(h, b.session_id)?;
        phone_view::session_photo(h.store.as_ref(), Some(b.session_id), photo_id)?;
        let to = match b.to {
            ClassifyToDto::Main => Classification::Main,
            ClassifyToDto::Condition => Classification::Condition,
        };
        // IA7: the one classify rule (the Mac's `photos_classify` reaches the same function).
        template_placement::classify(&hand(h), photo_id, to)?;
        Ok(OK())
    })
    .await
}

async fn delete_photo(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(photo_id): UrlPath<i64>,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/photos/{id}/delete";
    action(shared, route, &headers, q.as_deref(), move |h| {
        let b: SessionBody = body(&bytes)?;
        guard(h, b.session_id)?;
        phone_view::session_photo(h.store.as_ref(), Some(b.session_id), photo_id)?;
        ReviewService::new(h.store.as_ref(), h.clock.as_ref(), h.history.as_ref())
            .delete_announced(h.events.as_ref(), photo_id)?;
        Ok(OK())
    })
    .await
}

/// PH4b: the phone's Reframe saved into the Mac's own composition.
async fn save_composition(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(photo_id): UrlPath<i64>,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/photos/{id}/composition";
    action(shared, route, &headers, q.as_deref(), move |h| {
        let b: CompositionBody = body(&bytes)?;
        guard(h, b.session_id)?;
        phone_view::session_photo(h.store.as_ref(), Some(b.session_id), photo_id)?;
        let saved = h
            .compositions
            .set_at_revision_made_on(photo_id, b.revision, b.values, b.made_on)?;
        Ok(serde_json::json!({"revision": saved.revision}))
    })
    .await
}

/// PH4b: the phone's Reset then Done (the default framing, as the Mac's reset).
async fn reset_composition(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(photo_id): UrlPath<i64>,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/photos/{id}/composition/reset";
    action(shared, route, &headers, q.as_deref(), move |h| {
        let b: ResetBody = body(&bytes)?;
        guard(h, b.session_id)?;
        phone_view::session_photo(h.store.as_ref(), Some(b.session_id), photo_id)?;
        let saved = h.compositions.reset_at_revision(photo_id, b.revision)?;
        Ok(serde_json::json!({"revision": saved.revision}))
    })
    .await
}

/// QF4 (CR16): a framing saved on an exposure's quick picture (before its photo, or after it under
/// QF4 (d)); an action POST (RQ1–RQ3, SA1) answering `{revision, rev, session}` (SY2 v9).
async fn save_exposure_composition(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(exposure_id): UrlPath<i64>,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/exposures/{id}/composition";
    action(shared, route, &headers, q.as_deref(), move |h| {
        let b: CompositionBody = body(&bytes)?;
        guard(h, b.session_id)?;
        let revision =
            QuickFraming::new(&h.compositions).save(exposure_id, b.revision, b.values)?;
        Ok(serde_json::json!({"revision": revision}))
    })
    .await
}

/// QF4 (CR16): the phone's Reset then Done on an exposure's quick picture.
async fn reset_exposure_composition(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(exposure_id): UrlPath<i64>,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/exposures/{id}/composition/reset";
    action(shared, route, &headers, q.as_deref(), move |h| {
        let b: ResetBody = body(&bytes)?;
        guard(h, b.session_id)?;
        let revision = QuickFraming::new(&h.compositions).reset(exposure_id, b.revision)?;
        Ok(serde_json::json!({"revision": revision}))
    })
    .await
}

async fn preview(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(photo_id): UrlPath<i64>,
) -> Response {
    let route = "/api/phone/v1/photos/{id}/preview";
    let token = token_of(&headers, q.as_deref());
    file(shared, route, token, version_of(q.as_deref()), move |h| {
        let photo =
            phone_view::session_photo(h.store.as_ref(), h.store.active_session_id()?, photo_id)?;
        // QP4 (CR14): adjusted → the quick picture (while its file exists) → original → thumbnail.
        let quick = h
            .store
            .quick_picture_of_photo(photo_id)?
            .map(|q| q.file)
            .filter(|file| Path::new(file).is_file());
        let path = phone_view::preview_file(&photo, quick.as_deref())
            .map(PathBuf::from)
            .ok_or_else(|| Error::NotFound(format!("preview of photo {photo_id}")))?;
        Ok((path, phone_view::preview_version(&photo, quick.as_deref())))
    })
    .await
}

/// QP3 (CR14): the quick picture of an exposure of the active session (else 404), SY4's cache rule.
async fn quick(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(exposure_id): UrlPath<i64>,
) -> Response {
    let route = "/api/phone/v1/exposures/{id}/quick";
    let token = token_of(&headers, q.as_deref());
    file(shared, route, token, version_of(q.as_deref()), move |h| {
        phone_view::quick_file(h.store.as_ref(), h.store.active_session_id()?, exposure_id)
    })
    .await
}

async fn example(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(container_id): UrlPath<i64>,
) -> Response {
    let route = "/api/phone/v1/containers/{id}/example";
    let token = token_of(&headers, q.as_deref());
    file(shared, route, token, version_of(q.as_deref()), move |h| {
        phone_view::example_file(
            h.store.as_ref(),
            &h.paths.root.join("templates"),
            h.store.active_session_id()?,
            container_id,
        )
        .map(|(path, version)| (path, Some(version)))
    })
    .await
}

// ---- CR23 (§4.22, SX2–SX6): the session routes ----

type Params = Query<std::collections::HashMap<String, String>>;

/// SX3 `GET /sessions?page=<n>`: `{rows, page, pages}` (the open sessions, newest created first).
async fn sessions_open(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    Query(params): Params,
) -> Response {
    let started = Instant::now();
    let page = params
        .get("page")
        .and_then(|p| p.parse::<u32>().ok())
        .unwrap_or(1);
    // KV4 (CR28): the kept page when it is fresh.
    let kept = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let served = kept.clone();
    let answer = api(
        shared,
        "/api/phone/v1/sessions",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            crate::kept::open_sessions(h, page).map(|(page, kept)| {
                served.store(kept, std::sync::atomic::Ordering::SeqCst);
                page
            })
        },
    )
    .await;
    if answer.status().is_success() {
        let from = if kept.load(std::sync::atomic::Ordering::SeqCst) {
            "kept"
        } else {
            "read"
        };
        let _ = crate::views::screen_shown(
            "phone_sessions",
            None,
            started.elapsed().as_millis() as u32,
            from,
        );
    }
    answer
}

/// SX2 `GET /sessions/search?q=`: `{rows}` (SKU, title or barcode; any status).
async fn sessions_search(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    Query(params): Params,
) -> Response {
    let query = params.get("q").cloned().unwrap_or_default();
    api(
        shared,
        "/api/phone/v1/sessions/search",
        token_of(&headers, q.as_deref()),
        move |h, _| Ok(serde_json::json!({"rows": session_actions::search_sessions(h, &query)?})),
    )
    .await
}

/// SX4 `GET /sessions/<id>/cover?v=`: the cover thumbnail only (never a full preview), SY4's cache
/// rule; no thumbnail is 404.
async fn session_cover(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(session_id): UrlPath<i64>,
) -> Response {
    let route = "/api/phone/v1/sessions/{id}/cover";
    let token = token_of(&headers, q.as_deref());
    file(shared, route, token, version_of(q.as_deref()), move |h| {
        session_actions::cover(h, session_id)?
            .map(|(path, version)| (path, Some(version)))
            .ok_or_else(|| Error::NotFound(format!("cover of session {session_id}")))
    })
    .await
}

/// SX5 `POST /sessions/<id>/open` (an action: RQ1–RQ3, SY2).
async fn session_open(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(session_id): UrlPath<i64>,
) -> Response {
    let started = Instant::now();
    let route = "/api/phone/v1/sessions/{id}/open";
    let answer = action_by(
        shared,
        route,
        &headers,
        q.as_deref(),
        Some(KIND_OPEN),
        move |h, origin, request| {
            session_actions::open(h, origin, request, session_id)?;
            Ok(OK())
        },
    )
    .await;
    if answer.status().is_success() {
        let from = match answer.extensions().get::<ViewOf>() {
            Some(ViewOf("kept")) => "kept",
            _ => "read",
        };
        let _ = crate::views::screen_shown(
            "phone_session",
            Some(session_id),
            started.elapsed().as_millis() as u32,
            from,
        );
    }
    answer
}

/// SX6 `POST /session/leave {session_id}` (guarded: the active session only).
async fn session_leave(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/session/leave";
    action_by(
        shared,
        route,
        &headers,
        q.as_deref(),
        Some(KIND_LEAVE),
        move |h, origin, request| {
            let b: SessionBody = body(&bytes)?;
            session_actions::leave(h, origin, request, Some(b.session_id))?;
            Ok(OK())
        },
    )
    .await
}

/// SX6 `POST /session/finish {session_id}`: arranged, then left; answers `research_queued`.
async fn session_finish(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    let route = "/api/phone/v1/session/finish";
    action_by(
        shared,
        route,
        &headers,
        q.as_deref(),
        Some(KIND_FINISH),
        move |h, origin, request| {
            let b: SessionBody = body(&bytes)?;
            let finished = session_actions::finish(h, origin, request, b.session_id)?;
            serde_json::to_value(finished).map_err(|e| Error::InvalidData(e.to_string()))
        },
    )
    .await
}

// ---- CR24 (§4.22, SX8–SX10): the item routes, start and the set fields ----

/// SX8: a hit as the phone's wire carries it (no picture, no session): a Mac item with its
/// `item_id`, a shop product with its `external_id`.
fn phone_hit(hit: &ItemHit) -> serde_json::Value {
    let mut out = serde_json::json!({
        "kind": hit.kind,
        "sku": hit.sku,
        "title": hit.title,
        "item_type": hit.item_type,
        "barcode": hit.barcode,
    });
    match (hit.item_id, &hit.external_id) {
        (Some(id), _) => out["item_id"] = id.into(),
        (None, Some(external_id)) => out["external_id"] = external_id.clone().into(),
        (None, None) => {}
    }
    out
}

/// SX8 `GET /items/search?q=`: `{items}` — the Mac's items **without** a session (an item with
/// one is found as a session, SX2).
async fn items_search(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    Query(params): Params,
) -> Response {
    let query = params.get("q").cloned().unwrap_or_default();
    api(
        shared,
        "/api/phone/v1/items/search",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let items: Vec<serde_json::Value> = session_actions::search_items(h, &query)?
                .iter()
                .filter(|hit| hit.session_id.is_none())
                .map(phone_hit)
                .collect();
            Ok(serde_json::json!({ "items": items }))
        },
    )
    .await
}

/// SX8, SH5 `GET /items/search/shop?q=`: `{items}` — the shop's products not yet linked.
async fn items_search_shop(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    Query(params): Params,
) -> Response {
    let query = params.get("q").cloned().unwrap_or_default();
    api(
        shared,
        "/api/phone/v1/items/search/shop",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let items: Vec<serde_json::Value> = session_actions::search_shop(h, &query)?
                .iter()
                .map(phone_hit)
                .collect();
            Ok(serde_json::json!({ "items": items }))
        },
    )
    .await
}

/// MG6·U4 (master plan §11) `GET /items/search/manager?q=`: `{state, items, truncated, phase}` —
/// the item supplier's hits, each with the Mac or shop row it folds into; never a URL.
async fn items_search_manager(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    Query(params): Params,
) -> Response {
    use psm_core::{domain::work::WakePhase, services::work::SupplierSearch};
    let query = params.get("q").cloned().unwrap_or_default();
    api(
        shared,
        "/api/phone/v1/items/search/manager",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let (answer, folded) = session_actions::search_supplier_folded(h, &query)?;
            let empty = |state: &str| {
                serde_json::json!({"state": state, "items": [], "truncated": false, "phase": null})
            };
            Ok(match answer {
                SupplierSearch::Hits { hits, truncated } => {
                    let items: Vec<serde_json::Value> = hits
                        .iter()
                        .zip(folded.into_iter().chain(std::iter::repeat(None)))
                        .map(|(hit, folded)| {
                            serde_json::json!({
                                "kind": "manager",
                                "supplier_id": hit.supplier_id,
                                "sku": hit.sku,
                                "barcode": hit.barcode,
                                "category": hit.category,
                                "proposed_type": hit.proposed_type,
                                "folded": folded,
                            })
                        })
                        .collect();
                    serde_json::json!({
                        "state": "hits", "items": items, "truncated": truncated, "phase": null,
                    })
                }
                SupplierSearch::Waking { phase } => {
                    let mut out = empty("waking");
                    out["phase"] = match phase {
                        Some(WakePhase::Database) => "database".into(),
                        Some(WakePhase::Server) => "server".into(),
                        Some(WakePhase::Application) => "application".into(),
                        Some(WakePhase::HealthCheck) => "health_check".into(),
                        None => serde_json::Value::Null,
                    };
                    out
                }
                SupplierSearch::Unavailable => empty("unavailable"),
                SupplierSearch::Off => empty("off"),
            })
        },
    )
    .await
}

/// MG6·U4 (master plan §11) `GET /items/search/manager/image?q=&supplier_id=&which=`:
/// `{data_url}` — a kept hit's preview as data, `null` when there is none.
async fn items_search_manager_image(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    Query(params): Params,
) -> Response {
    use psm_core::services::work::ImageKind;
    let query = params.get("q").cloned().unwrap_or_default();
    let supplier_id = params.get("supplier_id").cloned().unwrap_or_default();
    let which = params.get("which").cloned().unwrap_or_default();
    api(
        shared,
        "/api/phone/v1/items/search/manager/image",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let which = match which.as_str() {
                "preview" => ImageKind::Preview,
                _ => return Err(Error::InvalidData("which: preview".into())),
            };
            let data_url = h.work.image(&query, &supplier_id, which)?;
            Ok(serde_json::json!({ "data_url": data_url }))
        },
    )
    .await
}

/// SX8, MC-22 `GET /items/new`: `{sku, types, types_failed}` — the next free SKU and the shop's
/// types (`[]` and `types_failed: true` when they cannot be read).
async fn items_new(State(shared): Shared_, headers: HeaderMap, RawQuery(q): RawQuery) -> Response {
    api(
        shared,
        "/api/phone/v1/items/new",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let sku = session_actions::next_sku(h, "")?;
            let (types, types_failed) = match session_actions::item_types(h) {
                Ok(types) => (types, false),
                Err(_) => (Vec::new(), true),
            };
            Ok(serde_json::json!({"sku": sku, "types": types, "types_failed": types_failed}))
        },
    )
    .await
}

/// A type's current SKU proposal for the paired phone.
async fn items_sku(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    Query(params): Params,
) -> Response {
    let item_type = params.get("item_type").cloned().unwrap_or_default();
    api(
        shared,
        "/api/phone/v1/items/sku",
        token_of(&headers, q.as_deref()),
        move |h, _| Ok(serde_json::json!({"sku": session_actions::next_sku(h, &item_type)?})),
    )
    .await
}

/// SX9 `POST /sessions/start {from, open_when_no_fields}` (an action: RQ1–RQ3, SY2): `Started`
/// with `rev` and `session` beside.
async fn session_start(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    let measuring = shared.measuring.get().cloned();
    action_by(
        shared,
        "/api/phone/v1/sessions/start",
        &headers,
        q.as_deref(),
        Some(KIND_START),
        move |h, origin, request| {
            let b: StartBody = body(&bytes)?;
            let started = session_actions::start(
                h,
                origin,
                request,
                measuring.as_deref(),
                b.from,
                b.open_when_no_fields,
            )?;
            serde_json::to_value(started).map_err(|e| Error::InvalidData(e.to_string()))
        },
    )
    .await
}

/// 10I MC-MT15, MC-MT20 `POST /sessions/<id>/sequence {from}` (an action): `{page, measuring}` with
/// `rev` and `session` beside.
async fn session_sequence(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(session_id): UrlPath<i64>,
    bytes: axum::body::Bytes,
) -> Response {
    let measuring = shared.measuring.get().cloned();
    action_by(
        shared,
        "/api/phone/v1/sessions/{id}/sequence",
        &headers,
        q.as_deref(),
        Some(KIND_SEQUENCE),
        move |h, origin, request| {
            let b: SequenceBody = body(&bytes)?;
            let sequence = session_actions::sequence_begin(
                h,
                origin,
                request,
                measuring.as_deref(),
                session_id,
                b.from,
            )?;
            serde_json::to_value(sequence).map_err(|e| Error::InvalidData(e.to_string()))
        },
    )
    .await
}

/// SX10 `GET /sessions/<id>/fields`: `{fields, set_in_use}`.
async fn session_fields(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath(session_id): UrlPath<i64>,
) -> Response {
    api(
        shared,
        "/api/phone/v1/sessions/{id}/fields",
        token_of(&headers, q.as_deref()),
        move |h, _| session_actions::fields(h, session_id),
    )
    .await
}

/// SX10 `POST /sessions/<id>/fields/<key> {value}` (an action): `{field, set_in_use}` with `rev`
/// and `session` beside.
async fn session_field_set(
    State(shared): Shared_,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    UrlPath((session_id, key)): UrlPath<(i64, String)>,
    bytes: axum::body::Bytes,
) -> Response {
    action_by(
        shared,
        "/api/phone/v1/sessions/{id}/fields/{key}",
        &headers,
        q.as_deref(),
        Some(KIND_FIELD_SET),
        move |h, origin, request| {
            let b: FieldBody = body(&bytes)?;
            let set = session_actions::set_field(h, origin, request, session_id, &key, b.value)?;
            serde_json::to_value(set).map_err(|e| Error::InvalidData(e.to_string()))
        },
    )
    .await
}
