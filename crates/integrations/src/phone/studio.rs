//! SC1 (master plan §4.8; book `10M` MC-SR7 §1, `10L` SR17): the phone's Retake wide plate.
//! `POST /plates/arm {session_id}` arms the active set's wide plate exactly as the Mac's
//! `plate_arm` does; `POST /plates/cancel` is Cancel. Both are actions (`routes::action`): the
//! answer carries the session revision and the session view, whose `wide_plate` shows the arm.
use std::sync::Arc;

use axum::{
    extract::{RawQuery, State},
    http::HeaderMap,
    response::Response,
};

use super::{
    routes::{action, body},
    server::Shared,
    wire::SessionBody,
};

pub(crate) async fn arm(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
    bytes: axum::body::Bytes,
) -> Response {
    action(
        shared,
        "/api/phone/v1/plates/arm",
        &headers,
        q.as_deref(),
        move |h| {
            let b: SessionBody = body(&bytes)?;
            crate::studio::service(h).arm(b.session_id)?;
            Ok(serde_json::json!({"ok": true}))
        },
    )
    .await
}

pub(crate) async fn cancel(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    RawQuery(q): RawQuery,
) -> Response {
    action(
        shared,
        "/api/phone/v1/plates/cancel",
        &headers,
        q.as_deref(),
        move |h| {
            crate::studio::service(h).cancel()?;
            Ok(serde_json::json!({"ok": true}))
        },
    )
    .await
}
