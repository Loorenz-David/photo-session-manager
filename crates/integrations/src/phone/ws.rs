//! PH5: `GET /api/phone/v1/ws?pair=<token>`. Each socket is a viewer of the live view hub (a
//! [`LiveOutlet`]): frames by demand through a one-slot mailbox, events through a queue of at most
//! 64 messages; a writer task sends them, drops a frame of an older demand generation, pings every
//! `ping`, and closes after `idle_close` without a message (4408), when a write stalls for
//! `stall_close` (4408), on a full event queue (4409) and when the pairing is removed (4401).
//! The hub's `offer`/`event` only `put` and wake the writer (HB: never blocking under the hub's
//! mutex).
use std::{
    collections::VecDeque,
    net::SocketAddr,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};

use axum::{
    Json,
    extract::{
        ConnectInfo, RawQuery, State,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use futures_util::{SinkExt, StreamExt};
use psm_core::{
    Error,
    domain::{
        camera::CameraStatus,
        live::{
            CaptureReportState, FocusFrameState, FocusOutcome, FocusRefusal, LiveEvent, LiveFrame,
            LiveState, ViewerDemand, ViewerId,
        },
    },
    events::AppEvent,
    ports::{events::EventSink, store::Store},
    services::{
        live_view::{FrameGaps, LatestSlot, LiveOutlet},
        revisions::Revisions,
    },
};
use serde_json::json;

use crate::{
    AppHandles,
    phone::{
        auth::token_of,
        client_stats::{self, dec1},
        clock, link,
        routes::verify,
        server::Shared,
        wire,
    },
};

/// PH5: at most this many event messages wait for a socket (then it is closed, 4409).
pub const EVENT_QUEUE_MAX: usize = 64;

/// The camera as the phone is told about it (`{type: "camera", …}`), shared by the server.
#[derive(Default, Clone, PartialEq)]
pub(crate) struct CameraView {
    status: Option<String>,
    live: Option<(String, Option<String>)>,
    exposure: Option<(String, String, String)>,
}

impl CameraView {
    fn message(&self) -> String {
        let (live, reason) = self
            .live
            .clone()
            .unwrap_or_else(|| ("off".to_owned(), None));
        json!({
            "type": "camera",
            "status": self.status.clone().unwrap_or_else(|| "disconnected".into()),
            "live": live,
            "reason": reason,
            "exposure": self.exposure.as_ref().map(|(shutter, aperture, iso)| json!({
                "shutter": shutter, "aperture": aperture, "iso": iso,
            })),
        })
        .to_string()
    }
}

fn status_name(status: &CameraStatus) -> &'static str {
    match status {
        CameraStatus::Connected { .. } => "connected",
        CameraStatus::Connecting { .. } => "connecting",
        CameraStatus::Busy { .. } => "busy",
        CameraStatus::NeedsAction { .. } => "needs_action",
        CameraStatus::Disconnected => "disconnected",
    }
}

fn live_of(state: &LiveState) -> (String, Option<String>) {
    match state {
        LiveState::Off => ("off".into(), None),
        LiveState::Unavailable { reason } => ("unavailable".into(), Some(reason.clone())),
        LiveState::Live { .. } => ("live".into(), None),
    }
}

/// The server's state for the sockets: the camera view, the active session and the session
/// revision (SY1, IA4: the App's one counter, read through the hub's `Revisions`), fed by the
/// App's events (one observer, carried across App rebuilds).
pub(crate) struct Feed {
    camera: Mutex<CameraView>,
    active: Mutex<Option<i64>>,
    /// IA4 (CR21): the App's revisions (the event hub's, set at each request by `ensure_fed`);
    /// before the first request, a counter of the server's own seeded as SY1.
    revisions: Mutex<Arc<Revisions>>,
    /// The one observer of the App's events (carried from hub to hub on a rebuild, LV3·C28).
    bridge: std::sync::OnceLock<Arc<dyn EventSink>>,
}

impl Feed {
    /// SY1: before the App's counter is known, the revision starts at `seed` (`max(1, now_ms) ×
    /// 1000` at the server's creation).
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            camera: Mutex::default(),
            active: Mutex::default(),
            revisions: Mutex::new(Arc::new(Revisions::new(seed))),
            bridge: std::sync::OnceLock::new(),
        }
    }

    fn revisions(&self) -> Arc<Revisions> {
        self.revisions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// SY1 / IA4: the session revision now: the active session's (`of(active)`, the value its last
    /// `session` message carried), or the counter's last value without an active session. An
    /// answer that carries a session reads it before it builds the view.
    pub(crate) fn rev(&self) -> u64 {
        let active = *self.active.lock().unwrap_or_else(|e| e.into_inner());
        let revisions = self.revisions();
        active.map_or_else(|| revisions.latest(), |id| revisions.of(id))
    }

    fn camera(&self) -> std::sync::MutexGuard<'_, CameraView> {
        self.camera.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Observes the App's event hub for the sockets (`session` and `camera` messages).
struct AppEventsBridge(Weak<Shared>);

impl EventSink for AppEventsBridge {
    fn emit(&self, event: AppEvent) {
        let Some(shared) = self.0.upgrade() else {
            return;
        };
        let feed = &shared.feed;
        let message = match event {
            AppEvent::ActiveSessionChanged { session_id } => {
                *feed.active.lock().unwrap_or_else(|e| e.into_inner()) = session_id;
                Some(session_message(feed, session_id))
            }
            AppEvent::SessionChanged { session_id }
            | AppEvent::PhotoAdded { session_id, .. }
            | AppEvent::PhotoChanged { session_id, .. } => {
                let active = *feed.active.lock().unwrap_or_else(|e| e.into_inner());
                (active == Some(session_id)).then(|| session_message(feed, active))
            }
            AppEvent::CameraStatusChanged { status } => {
                let mut camera = feed.camera();
                let name = Some(status_name(&status).to_owned());
                (camera.status != name).then(|| {
                    camera.status = name;
                    camera.message()
                })
            }
            AppEvent::MeasuringChanged { snapshot } => {
                let mut value = serde_json::to_value(snapshot).unwrap_or_default();
                value["type"] = json!("measuring");
                Some(value.to_string())
            }
            AppEvent::TapeChanged { state } => {
                let mut value = serde_json::to_value(state).unwrap_or_default();
                value["type"] = json!("tape");
                Some(value.to_string())
            }
            _ => None,
        };
        if let Some(message) = message {
            shared.sockets.broadcast(&message);
        }
    }
}

/// IA4: the hub took the change's revision before calling this observer, so the message carries
/// `of(active)` (the counter's last value without an active session).
fn session_message(feed: &Feed, session_id: Option<i64>) -> String {
    let rev = feed.rev();
    json!({"type": "session", "session_id": session_id, "rev": rev}).to_string()
}

/// Makes sure the App's event hub feeds the sockets, and reads the active session and the
/// camera's status (outside any store lock: called on a blocking thread). The observer is
/// registered as carried: a settings save that rebuilds the App hands it to the new hub, so open
/// sockets keep hearing without a request or a reconnect (LV3·C28).
pub(crate) fn ensure_fed(shared: &Arc<Shared>, handles: &AppHandles) {
    let bridge = shared
        .feed
        .bridge
        .get_or_init(|| Arc::new(AppEventsBridge(Arc::downgrade(shared))))
        .clone();
    handles.events.observe_carried(bridge);
    *shared
        .feed
        .revisions
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = handles.revisions();
    if let Ok(active) = handles.store.active_session_id() {
        *shared.feed.active.lock().unwrap_or_else(|e| e.into_inner()) = active;
    }
    if let Ok(status) = handles.camera.status() {
        shared.feed.camera().status = Some(status_name(&status).to_owned());
    }
    let live = live_of(&shared.hub.state());
    shared.feed.camera().live = Some(live);
}

/// CR5 LM4: one socket's window since its previous `live.viewer` line, and its pings in flight.
#[derive(Default)]
struct ViewerWindow {
    bytes: u64,
    sends: u32,
    send_sum: Duration,
    send_max: Duration,
    pings: u32,
    pongs: u32,
    ping_sum: Duration,
    ping_max: Duration,
    rejected: u32,
    /// DF4 (CR12): the gaps between completed binary writes (Mac → phone).
    gaps: FrameGaps,
    /// The last ping number written on this socket (numbers start at 1).
    last_ping: u64,
    /// Pings waiting for their pong (at most 8; older ones are dropped).
    outstanding: VecDeque<(u64, Instant)>,
}

/// At most this many pings wait for a pong on one socket.
const OUTSTANDING_PINGS_MAX: usize = 8;

fn avg_max(n: u32, sum: Duration, max: Duration) -> (String, String) {
    if n == 0 {
        return ("-".into(), "-".into());
    }
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    (dec1(ms(sum) / f64::from(n)), dec1(ms(max)))
}

/// One socket's mailboxes (the hub's outlet).
pub(crate) struct PhoneOutlet {
    frames: LatestSlot<(Arc<LiveFrame>, u32)>,
    events: Mutex<VecDeque<String>>,
    overflow: AtomicBool,
    wake: tokio::sync::Notify,
    feed: Weak<Shared>,
    offered: AtomicU32,
    sent: AtomicU32,
    window: Mutex<ViewerWindow>,
}

impl PhoneOutlet {
    fn new(feed: Weak<Shared>) -> Self {
        Self {
            frames: LatestSlot::default(),
            events: Mutex::new(VecDeque::new()),
            overflow: AtomicBool::new(false),
            wake: tokio::sync::Notify::new(),
            feed,
            offered: AtomicU32::new(0),
            sent: AtomicU32::new(0),
            window: Mutex::new(ViewerWindow::default()),
        }
    }

    fn window(&self) -> std::sync::MutexGuard<'_, ViewerWindow> {
        self.window.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The next ping's payload (its number, 8 bytes little-endian); counted as written, its send
    /// time kept for the pong.
    fn ping_payload(&self) -> Vec<u8> {
        let mut window = self.window();
        window.last_ping += 1;
        window.pings += 1;
        let number = window.last_ping;
        window.outstanding.push_back((number, Instant::now()));
        if window.outstanding.len() > OUTSTANDING_PINGS_MAX {
            window.outstanding.pop_front();
        }
        number.to_le_bytes().to_vec()
    }

    /// A pong that answers an outstanding ping of this socket is counted with its round trip.
    fn pong(&self, payload: &[u8]) {
        let Ok(bytes) = <[u8; 8]>::try_from(payload) else {
            return;
        };
        let number = u64::from_le_bytes(bytes);
        let mut window = self.window();
        if let Some(i) = window.outstanding.iter().position(|(n, _)| *n == number)
            && let Some((_, sent_at)) = window.outstanding.remove(i)
        {
            let rtt = sent_at.elapsed();
            window.pongs += 1;
            window.ping_sum += rtt;
            window.ping_max = window.ping_max.max(rtt);
        }
    }

    /// Queues a text message (≤ 64 waiting; more marks the socket for closing, 4409).
    pub(crate) fn push(&self, message: String) {
        let mut queue = self.events.lock().unwrap_or_else(|e| e.into_inner());
        if queue.len() >= EVENT_QUEUE_MAX {
            self.overflow.store(true, Ordering::Relaxed);
        } else {
            queue.push_back(message);
        }
        drop(queue);
        self.wake.notify_one();
    }

    fn pop(&self) -> Option<String> {
        self.events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop_front()
    }
}

impl LiveOutlet for PhoneOutlet {
    fn offer(&self, frame: Arc<LiveFrame>, generation: u32) {
        self.offered.fetch_add(1, Ordering::Relaxed);
        self.frames.put((frame, generation));
        self.wake.notify_one();
    }
    fn withdraw(&self) {
        self.frames.clear();
    }
    fn event(&self, event: &LiveEvent) {
        let message = match event {
            LiveEvent::Focus { focus_id, outcome } => {
                let (name, reason) = match outcome {
                    FocusOutcome::Focused => ("focused", None),
                    FocusOutcome::NotFocused => ("not_focused", None),
                    FocusOutcome::NoReport => ("no_report", None),
                    FocusOutcome::Superseded => ("superseded", None),
                    FocusOutcome::Failed => ("failed", None),
                    FocusOutcome::Refused(r) => (
                        "refused",
                        Some(match r {
                            FocusRefusal::AreaNotMovable => "focus_area_not_movable",
                            FocusRefusal::NotConnected => "not_connected",
                            FocusRefusal::Unsupported => "unsupported",
                            FocusRefusal::BadPoint => "bad_point",
                        }),
                    ),
                };
                json!({"type": "focus", "focus_id": focus_id.0, "outcome": name, "reason": reason})
            }
            LiveEvent::FocusFrames(frames) => json!({
                "type": "focus_frames",
                "frames": frames.iter().map(|f| json!({
                    "cx": f.cx, "cy": f.cy, "w": f.w, "h": f.h,
                    "state": match f.state {
                        FocusFrameState::Focused => "focused",
                        FocusFrameState::NotFocused => "not_focused",
                        FocusFrameState::Unknown => "unknown",
                    },
                })).collect::<Vec<_>>(),
            }),
            // SY2: the Feed's `rev` when the message is written (the ledger's binding has already
            // announced its `SessionChanged` when the hub reports `Exposed`).
            LiveEvent::Capture { capture_id, state } => json!({
                "type": "capture",
                "capture_id": capture_id,
                "state": match state {
                    CaptureReportState::Acknowledged => "acknowledged",
                    CaptureReportState::Exposed => "exposed",
                    CaptureReportState::Failed => "failed",
                },
                "rev": self.feed.upgrade().map(|shared| shared.feed.rev()),
            }),
            LiveEvent::State(state) => {
                let Some(shared) = self.feed.upgrade() else {
                    return;
                };
                let mut camera = shared.feed.camera();
                camera.live = Some(live_of(state));
                self.push(camera.message());
                return;
            }
            LiveEvent::Exposure(e) => {
                let Some(shared) = self.feed.upgrade() else {
                    return;
                };
                let mut camera = shared.feed.camera();
                camera.exposure = Some((e.shutter.clone(), e.aperture.clone(), e.iso.clone()));
                self.push(camera.message());
                return;
            }
        };
        self.push(message.to_string());
    }
}

/// The upgrade: the token is checked first (401, no upgrade).
pub(crate) async fn upgrade(
    State(shared): State<Arc<Shared>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    ws: WebSocketUpgrade,
) -> Response {
    let started = Instant::now();
    let token = token_of(&headers, query.as_deref());
    let checked = tokio::task::spawn_blocking({
        let shared = shared.clone();
        move || -> psm_core::Result<i64> {
            let handles = (shared.handles)()?;
            let pairing = verify(&handles, token.as_deref())?;
            ensure_fed(&shared, &handles);
            Ok(pairing.id)
        }
    })
    .await
    .unwrap_or_else(|e| Err(Error::InvalidData(e.to_string())));
    match checked {
        Ok(pairing) => ws.on_upgrade(move |socket| serve(shared, pairing, peer, socket)),
        Err(error) => {
            let status = StatusCode::from_u16(wire::error_code(&error).0)
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            tracing::info!(
                target: "psm::phone",
                "phone.request route=/api/phone/v1/ws status={} pairing=none ms={}",
                status.as_u16(),
                started.elapsed().as_millis()
            );
            (status, Json(wire::error_body(&error))).into_response()
        }
    }
}

fn close(code: u16, reason: &'static str) -> Message {
    Message::Close(Some(CloseFrame {
        code,
        reason: reason.into(),
    }))
}

/// Keep one WebSocket send future alive while control events and timers are polled. A newer
/// frame stays in LatestSlot until this send completes. Dropping the send closes the socket.
#[allow(clippy::too_many_arguments)]
async fn write_wait(
    sink: &mut futures_util::stream::SplitSink<WebSocket, Message>,
    message: Message,
    timings: crate::phone::server::PhoneTimings,
    last_heard: &Mutex<Instant>,
    revoked: &tokio::sync::Notify,
    reader_done: &tokio::sync::Notify,
    ping: &mut tokio::time::Interval,
    report: &mut tokio::time::Interval,
    viewer: ViewerId,
    pairing: i64,
    outlet: &PhoneOutlet,
) -> std::result::Result<(), &'static str> {
    let send = sink.send(message);
    tokio::pin!(send);
    let stall = tokio::time::sleep(timings.stall_close);
    tokio::pin!(stall);
    loop {
        tokio::select! {
            result = &mut send => return result.map_err(|_| "write"),
            _ = &mut stall => return Err("stalled"),
            _ = revoked.notified() => return Err("revoked"),
            _ = reader_done.notified() => return Err("closed"),
            _ = ping.tick() => {
                if last_heard.lock().unwrap_or_else(|e| e.into_inner()).elapsed() >= timings.idle_close {
                    return Err("idle");
                }
            }
            _ = report.tick() => log_demand_counts(viewer, pairing, outlet),
        }
    }
}

/// CK1: the Mac's time for a `clock` answer: `SystemClock`, the clock that stamps `captured_at_ms`.
fn mac_now_ms() -> i64 {
    use psm_core::ports::clock::{Clock, SystemClock};
    SystemClock.now_ms()
}

/// One socket: a hub viewer until it closes.
async fn serve(shared: Arc<Shared>, pairing: i64, peer: SocketAddr, socket: WebSocket) {
    let opened = Instant::now();
    let outlet = Arc::new(PhoneOutlet::new(Arc::downgrade(&shared)));
    let viewer = shared.hub.subscribe(outlet.clone());
    let (socket_id, revoked) = shared.sockets.add(pairing, outlet.clone());
    if let Some(runtime) = shared.measuring.get() {
        let _ = runtime.phone_sockets(pairing, true);
    }
    let via = link::via(peer.ip(), &shared.link.interfaces());
    tracing::info!(
        target: "psm::phone",
        "phone.viewer opened viewer={} pairing={pairing} reason=open via={via}",
        viewer.0
    );
    // LM5: the socket's life totals (binary frames written and their bytes).
    let (mut life_frames, mut life_bytes) = (0u64, 0u64);
    let (mut sink, mut stream) = socket.split();
    let timings = shared.timings;
    let generation = Arc::new(AtomicU32::new(0));
    let last_heard = Arc::new(Mutex::new(Instant::now()));
    let reader_done = Arc::new(tokio::sync::Notify::new());
    let reader = tokio::spawn({
        let (shared, outlet, generation, last_heard, reader_done) = (
            shared.clone(),
            outlet.clone(),
            generation.clone(),
            last_heard.clone(),
            reader_done.clone(),
        );
        async move {
            while let Some(Ok(message)) = stream.next().await {
                *last_heard.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                match message {
                    Message::Text(text) => {
                        if let Some(demand) = demand_of(text.as_str()) {
                            generation.store(demand.r#gen, Ordering::Relaxed);
                            shared.hub.set_demand(viewer, demand);
                            log_demand(viewer, pairing, demand, &outlet);
                            outlet.push(
                                json!({"type": "demand_ack", "gen": demand.r#gen}).to_string(),
                            );
                        } else if let Some(t) = clock::parse(text.as_str()) {
                            // CK1: answered at once with the clock that stamps `captured_at_ms`.
                            outlet.push(clock::reply(t, mac_now_ms()));
                        } else {
                            // LM6: the phone's own report; anything else is counted, never logged.
                            match client_stats::parse(text.as_str()) {
                                Ok(stats) => tracing::info!(
                                    target: "psm::phone",
                                    "{}",
                                    client_stats::line(viewer, pairing, &stats)
                                ),
                                Err(_) => outlet.window().rejected += 1,
                            }
                        }
                    }
                    Message::Pong(payload) => outlet.pong(&payload),
                    Message::Close(_) => break,
                    _ => {}
                }
            }
            reader_done.notify_one();
        }
    });
    let _ = sink
        .send(Message::Text(
            json!({"type": "hello", "viewer_id": viewer.0, "features": crate::phone::wire::FEATURES})
                .to_string()
                .into(),
        ))
        .await;
    // The camera as it is now (later messages follow its changes).
    let camera = shared.feed.camera().message();
    outlet.push(camera);
    let mut ping = tokio::time::interval(timings.ping);
    ping.tick().await;
    let mut report = tokio::time::interval(timings.report);
    report.tick().await;
    let reason = 'socket: loop {
        // Events retain FIFO order; a frame is taken only when no send is in progress.
        tokio::select! {
            _ = outlet.wake.notified() => {}
            _ = ping.tick() => {
                if last_heard.lock().unwrap_or_else(|e| e.into_inner()).elapsed() >= timings.idle_close {
                    break 'socket "idle";
                }
                let payload = outlet.ping_payload();
                if let Err(reason) = write_wait(&mut sink, Message::Ping(payload.into()), timings,
                    &last_heard, &revoked, &reader_done, &mut ping, &mut report, viewer, pairing, &outlet).await {
                    break 'socket reason;
                }
                continue;
            }
            _ = report.tick() => {
                log_demand_counts(viewer, pairing, &outlet);
                continue;
            }
            _ = revoked.notified() => break 'socket "revoked",
            _ = reader_done.notified() => break 'socket "closed",
        }
        if outlet.overflow.load(Ordering::Relaxed) {
            break 'socket "overflow";
        }
        while let Some(text) = outlet.pop() {
            if let Err(reason) = write_wait(
                &mut sink,
                Message::Text(text.into()),
                timings,
                &last_heard,
                &revoked,
                &reader_done,
                &mut ping,
                &mut report,
                viewer,
                pairing,
                &outlet,
            )
            .await
            {
                break 'socket reason;
            }
        }
        if let Some((frame, frame_gen)) = outlet.frames.take() {
            if frame_gen != generation.load(Ordering::Relaxed) {
                continue;
            }
            let mut bytes = Vec::with_capacity(32 + frame.jpeg.len());
            bytes.extend_from_slice(&wire::frame_header(
                frame.seq,
                frame_gen,
                frame.width,
                frame.height,
                frame.captured_at_ms,
            ));
            bytes.extend_from_slice(&frame.jpeg);
            let length = bytes.len() as u64;
            let started = Instant::now();
            if let Err(reason) = write_wait(
                &mut sink,
                Message::Binary(bytes.into()),
                timings,
                &last_heard,
                &revoked,
                &reader_done,
                &mut ping,
                &mut report,
                viewer,
                pairing,
                &outlet,
            )
            .await
            {
                break 'socket reason;
            }
            let took = started.elapsed();
            {
                let mut window = outlet.window();
                window.gaps.frame(Instant::now());
                window.bytes += length;
                window.sends += 1;
                window.send_sum += took;
                window.send_max = window.send_max.max(took);
            }
            outlet.sent.fetch_add(1, Ordering::Relaxed);
            life_frames += 1;
            life_bytes += length;
        }
    };
    let heard_ms_ago = last_heard
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .elapsed()
        .as_millis();
    let closing = match reason {
        "revoked" => Some(close(4401, "pairing removed")),
        "stalled" => Some(close(4408, "stalled")),
        "idle" => Some(close(4408, "idle")),
        "overflow" => Some(close(4409, "too many events")),
        _ => None,
    };
    if let Some(message) = closing {
        let _ = tokio::time::timeout(Duration::from_millis(200), sink.send(message)).await;
    }
    shared.hub.unsubscribe(viewer);
    shared.sockets.remove(socket_id);
    if let Some(runtime) = shared.measuring.get() {
        let _ = runtime.phone_sockets(pairing, false);
    }
    reader.abort();
    tracing::info!(
        target: "psm::phone",
        "phone.viewer closed viewer={} pairing={pairing} reason={reason} heard_ms_ago={heard_ms_ago} \
         life_ms={} frames={life_frames} bytes={life_bytes}",
        viewer.0,
        opened.elapsed().as_millis(),
    );
}

/// `{type: "demand", gen, live, visible}`.
fn demand_of(text: &str) -> Option<ViewerDemand> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    if value.get("type")?.as_str()? != "demand" {
        return None;
    }
    Some(ViewerDemand {
        r#gen: u32::try_from(value.get("gen")?.as_u64()?).ok()?,
        live: value.get("live")?.as_bool()?,
        visible: value.get("visible")?.as_bool()?,
    })
}

/// `(sent, skipped)` since the last report: a frame offered and not sent was skipped (HB4).
fn counts(outlet: &PhoneOutlet, reset: bool) -> (u32, u32) {
    let (offered, sent) = if reset {
        (
            outlet.offered.swap(0, Ordering::Relaxed),
            outlet.sent.swap(0, Ordering::Relaxed),
        )
    } else {
        (
            outlet.offered.load(Ordering::Relaxed),
            outlet.sent.load(Ordering::Relaxed),
        )
    };
    (sent, offered.saturating_sub(sent))
}

fn log_demand(viewer: ViewerId, pairing: i64, demand: ViewerDemand, outlet: &PhoneOutlet) {
    let (sent, skipped) = counts(outlet, false);
    tracing::info!(
        target: "psm::live",
        "live.viewer viewer={} pairing={pairing} live={} visible={} sent_10s={sent} skipped_10s={skipped}",
        viewer.0,
        demand.live,
        demand.visible,
    );
}

/// The periodic `live.viewer` line: HB4's counts and the LM4 window, which restarts.
fn log_demand_counts(viewer: ViewerId, pairing: i64, outlet: &PhoneOutlet) {
    let (sent, skipped) = counts(outlet, true);
    let (window, gap_max, gaps_400) = {
        let mut window = outlet.window();
        let outstanding = std::mem::take(&mut window.outstanding);
        let last_ping = window.last_ping;
        // DF4: the window's gaps; the last write is kept (the next gap may span the windows).
        let mut gaps = std::mem::take(&mut window.gaps);
        let (gap_max, gaps_400) = gaps.take();
        let taken = std::mem::take(&mut *window);
        window.outstanding = outstanding;
        window.last_ping = last_ping;
        window.gaps = gaps;
        (taken, gap_max, gaps_400)
    };
    let (send_avg, send_max) = avg_max(window.sends, window.send_sum, window.send_max);
    let (ping_avg, ping_max) = avg_max(window.pongs, window.ping_sum, window.ping_max);
    tracing::info!(
        target: "psm::live",
        "live.viewer viewer={} pairing={pairing} sent_10s={sent} skipped_10s={skipped} bytes_10s={} \
         send_ms_avg={send_avg} send_ms_max={send_max} pings_10s={} pongs_10s={} ping_ms_avg={ping_avg} \
         ping_ms_max={ping_max} client_rejected_10s={} gap_ms_max={} gaps_400={gaps_400}",
        viewer.0,
        window.bytes,
        window.pings,
        window.pongs,
        window.rejected,
        gap_max.map_or_else(|| "-".to_owned(), dec1),
    );
}
