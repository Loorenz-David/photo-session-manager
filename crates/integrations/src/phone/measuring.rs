//! Paired phone access to the one measuring run held by the Mac.
use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{Query, RawQuery, State},
    http::HeaderMap,
    response::Response,
};
use psm_core::{
    Error, Result, domain::measuring::View, ports::store::Store, services::requests::RequestOrigin,
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    auth::token_of,
    routes::{action_by, api, body, file},
    server::Shared,
};

fn runtime(shared: &Shared) -> Result<Arc<crate::measuring::MeasuringRuntime>> {
    shared.measuring.get().cloned().ok_or(Error::RunChanged)
}

pub(crate) async fn get(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
) -> Response {
    let rt = runtime(&shared);
    api(
        shared,
        "/api/phone/v1/measuring",
        token_of(&headers, q.as_deref()),
        move |_, _| Ok(rt?.snapshot()),
    )
    .await
}

pub(crate) async fn tape(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
) -> Response {
    let rt = runtime(&shared);
    api(
        shared,
        "/api/phone/v1/tape",
        token_of(&headers, q.as_deref()),
        move |_, _| Ok(rt?.tape_state()),
    )
    .await
}

#[derive(Deserialize)]
pub(crate) struct Open {
    session_id: i64,
}
#[derive(Deserialize)]
pub(crate) struct Run {
    run_id: u64,
}
#[derive(Deserialize)]
pub(crate) struct Choose {
    run_id: u64,
    step: u32,
    entry: Option<u32>,
}
#[derive(Deserialize)]
pub(crate) struct Type {
    run_id: u64,
    step: u32,
    entry: Option<u32>,
    text: String,
}
#[derive(Deserialize)]
pub(crate) struct Count {
    run_id: u64,
    step: u32,
    count: i64,
}
#[derive(Deserialize)]
pub(crate) struct Field {
    run_id: u64,
    key: String,
    value: Option<Value>,
}
#[derive(Deserialize)]
pub(crate) struct ItemType {
    run_id: u64,
    item_type: String,
}
#[derive(Deserialize)]
pub(crate) struct Session {
    session_id: i64,
}
#[derive(Deserialize)]
pub(crate) struct ViewDrawing {
    run_id: u64,
    view_id: i64,
    sha: String,
}

fn phone(origin: RequestOrigin) -> i64 {
    match origin {
        RequestOrigin::Phone(id) => id,
        RequestOrigin::Mac => unreachable!(),
    }
}

pub(crate) async fn open(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: Bytes,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/measuring/open",
        &headers,
        q.as_deref(),
        Some("measuring.open"),
        move |h, origin, _| {
            let b: Open = body(&bytes)?;
            if h.store.active_session_id()? != Some(b.session_id) {
                return Err(Error::SessionChanged);
            }
            let snapshot = rt?.open(View::Phone(phone(origin)), b.session_id)?;
            h.work
                .target(Some(b.session_id), psm_core::services::work::Cause::Phone)?;
            Ok(json!({"measuring": snapshot}))
        },
    )
    .await
}

macro_rules! run_action {
    ($name:ident, $method:ident) => {
        pub(crate) async fn $name(State(shared): State<Arc<Shared>>, headers: HeaderMap, RawQuery(q): RawQuery, bytes: Bytes) -> Response {
            let rt = runtime(&shared);
            action_by(shared, concat!("/api/phone/v1/measuring/", stringify!($name)), &headers, q.as_deref(), Some(concat!("measuring.", stringify!($name))), move |_, origin, _| {
                let b: Run = body(&bytes)?;
                let snapshot = rt?.$method(b.run_id)?;
                let _ = origin;
                Ok(json!({"measuring": snapshot}))
            }).await
        }
    }
}
run_action!(back, back_to_properties);
run_action!(done, done);
// MTC2 (10I §Corrections 8): Start over, through `action_by` with its request id as `/measuring/type`.
run_action!(start_over, start_over);
pub(crate) async fn r#continue(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: Bytes,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/measuring/continue",
        &headers,
        q.as_deref(),
        Some("measuring.continue"),
        move |_, _, _| {
            let b: Run = body(&bytes)?;
            Ok(json!({"measuring": rt?.continue_to_dimensions(b.run_id)?}))
        },
    )
    .await
}

pub(crate) async fn leave(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: Bytes,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/measuring/leave",
        &headers,
        q.as_deref(),
        Some("measuring.leave"),
        move |_, origin, _| {
            let b: Run = body(&bytes)?;
            Ok(json!({"measuring": rt?.leave(View::Phone(phone(origin)), b.run_id)?}))
        },
    )
    .await
}

pub(crate) async fn choose(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: Bytes,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/measuring/choose",
        &headers,
        q.as_deref(),
        Some("measuring.choose"),
        move |_, _, _| {
            let b: Choose = body(&bytes)?;
            Ok(json!({"measuring": rt?.choose(b.run_id, b.step, b.entry)?}))
        },
    )
    .await
}
pub(crate) async fn r#type(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: Bytes,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/measuring/type",
        &headers,
        q.as_deref(),
        Some("measuring.type"),
        move |_, _, _| {
            let b: Type = body(&bytes)?;
            Ok(json!({"measuring": rt?.type_value(b.run_id, b.step, b.entry, &b.text)?}))
        },
    )
    .await
}
pub(crate) async fn count(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: Bytes,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/measuring/count",
        &headers,
        q.as_deref(),
        Some("measuring.count"),
        move |_, _, _| {
            let b: Count = body(&bytes)?;
            Ok(json!({"measuring": rt?.answer_count(b.run_id, b.step, b.count)?}))
        },
    )
    .await
}

pub(crate) async fn properties(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    Query(query): Query<Session>,
    RawQuery(q): RawQuery,
) -> Response {
    let rt = runtime(&shared);
    api(
        shared,
        "/api/phone/v1/measuring/properties",
        token_of(&headers, q.as_deref()),
        move |_, _| rt?.properties(query.session_id),
    )
    .await
}
pub(crate) async fn field(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: Bytes,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/measuring/field",
        &headers,
        q.as_deref(),
        Some("measuring.field"),
        move |_, _, _| {
            let b: Field = body(&bytes)?;
            Ok(json!({"properties": rt?.field_set(b.run_id, &b.key, b.value)?}))
        },
    )
    .await
}
pub(crate) async fn item_type(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: Bytes,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/measuring/item_type",
        &headers,
        q.as_deref(),
        Some("measuring.item_type"),
        move |_, _, _| {
            let b: ItemType = body(&bytes)?;
            Ok(json!({"properties": rt?.item_type_set(b.run_id, &b.item_type)?}))
        },
    )
    .await
}
pub(crate) async fn reconnect(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
) -> Response {
    let rt = runtime(&shared);
    action_by(
        shared,
        "/api/phone/v1/tape/reconnect",
        &headers,
        q.as_deref(),
        Some("tape.reconnect"),
        move |_, _, _| {
            rt?.reconnect();
            Ok(json!({}))
        },
    )
    .await
}

pub(crate) async fn drawings(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
) -> Response {
    let rt = runtime(&shared);
    api(
        shared,
        "/api/phone/v1/measuring/drawings",
        token_of(&headers, q.as_deref()),
        move |h, _| {
            let run = rt?.snapshot().run.ok_or(Error::RunChanged)?;
            let mut answer = h.measuring_drawings(run.session_id)?;
            for view in &mut answer.views {
                if let Some(drawing) = &mut view.drawing {
                    drawing.path = format!(
                        "/api/phone/v1/measuring/view_drawing?run_id={}&view_id={}&sha={}",
                        run.run_id, view.view_id, drawing.sha
                    )
                    .into();
                }
            }
            Ok(answer)
        },
    )
    .await
}
pub(crate) async fn view_drawing(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    Query(query): Query<ViewDrawing>,
    RawQuery(q): RawQuery,
) -> Response {
    let rt = runtime(&shared);
    let version = Some(query.sha.clone());
    file(
        shared,
        "/api/phone/v1/measuring/view_drawing",
        token_of(&headers, q.as_deref()),
        version,
        move |h| {
            let run = rt?.snapshot().run.ok_or(Error::RunChanged)?;
            if run.run_id != query.run_id {
                return Err(Error::RunChanged);
            }
            let guide =
                psm_core::services::dimension_guide::DimensionGuideService::new(h.store.as_ref())
                    .for_session(run.session_id)?;
            let shot = guide
                .views
                .iter()
                .find(|v| v.id == query.view_id)
                .and_then(|v| v.container_id)
                .ok_or_else(|| Error::NotFound("drawing".into()))?;
            let api = h
                .illustrator
                .as_ref()
                .ok_or_else(|| Error::NotFound("drawing".into()))?;
            let row = api
                .example_get(query.view_id, shot)?
                .ok_or_else(|| Error::NotFound("drawing".into()))?;
            if row.state != psm_core::domain::dimension_guide::ExampleState::Ready {
                return Err(Error::NotFound("drawing".into()));
            }
            let sha = row
                .drawing_sha
                .ok_or_else(|| Error::NotFound("drawing".into()))?;
            let path = api
                .example_path(query.view_id, shot)?
                .ok_or_else(|| Error::NotFound("drawing".into()))?;
            Ok((path, Some(sha)))
        },
    )
    .await
}
