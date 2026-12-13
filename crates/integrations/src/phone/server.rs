//! PH2: one phone server per app process, on its own thread with its own tokio runtime (as
//! `psm_infra::nudge` does). It resolves the current `AppHandles` per request (App rebuilds are
//! invisible to it) and holds the runtime's live view hub. A bind failure is reported in
//! [`PhoneServer::status`] and the app runs on.
use std::{
    collections::{HashMap, HashSet},
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use psm_core::{
    Result,
    domain::{
        camera::Link,
        live::{LiveState, PhoneSettings},
    },
    services::live_view::LiveViewHub,
};

use crate::{
    AppHandles,
    phone::{
        host::HostInfo,
        link::{LinkProbe, link_line},
        requests::RecentRequests,
        ws::{Feed, PhoneOutlet},
    },
};

/// Resolves the App's current handles (called per request; never kept across requests).
pub type HandlesFn = Arc<dyn Fn() -> Result<AppHandles> + Send + Sync>;

/// PH5a: WebSocket keep-alive and stalled-write limits; CR5 LM3/LM4: the period of the
/// `live.viewer` window and `live.link` lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhoneTimings {
    pub ping: Duration,
    pub idle_close: Duration,
    pub stall_close: Duration,
    pub report: Duration,
}

impl Default for PhoneTimings {
    fn default() -> Self {
        Self {
            ping: Duration::from_secs(5),
            idle_close: Duration::from_secs(15),
            stall_close: Duration::from_secs(15),
            report: Duration::from_secs(10),
        }
    }
}

/// How the server is started.
#[derive(Clone)]
pub struct PhoneConfig {
    /// `phone.enabled`.
    pub enabled: bool,
    /// `0.0.0.0` in the app (the phones on the Wi-Fi); `127.0.0.1` in tests.
    pub bind: IpAddr,
    /// `phone.port` (`0` = any free port, tests).
    pub port: u16,
    /// Where `phone.html` and `assets/` are (`web_root::resolve`); `None` serves no page.
    pub web_root: Option<PathBuf>,
    pub timings: PhoneTimings,
    /// The Mac's name for `hello`.
    pub host: Arc<dyn HostInfo>,
    /// The Mac's link for `live.link` and `via=` (CR5 LM3).
    pub link: Arc<dyn LinkProbe>,
}

impl PhoneConfig {
    /// The app's configuration for `phone` settings.
    pub fn for_settings(
        settings: PhoneSettings,
        web_root: Option<PathBuf>,
        host: Arc<dyn HostInfo>,
        link: Arc<dyn LinkProbe>,
    ) -> Self {
        Self {
            enabled: settings.enabled,
            bind: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            port: settings.port,
            web_root,
            timings: PhoneTimings::default(),
            host,
            link,
        }
    }
}

/// `phone_server_status`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneServerStatus {
    pub enabled: bool,
    pub running: bool,
    pub port: u16,
    pub error: Option<String>,
}

/// The open WebSockets by pairing (PH1: a removed phone's sockets close; Settings shows which
/// phones are connected; App events reach every socket).
#[derive(Default)]
pub(crate) struct Sockets {
    next: AtomicU64,
    open: Mutex<HashMap<u64, OpenSocket>>,
}

struct OpenSocket {
    pairing: i64,
    revoked: Arc<tokio::sync::Notify>,
    outlet: Arc<PhoneOutlet>,
}

impl Sockets {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, OpenSocket>> {
        self.open.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// A socket of `pairing` opened: its id and the signal that closes it (4401).
    pub fn add(&self, pairing: i64, outlet: Arc<PhoneOutlet>) -> (u64, Arc<tokio::sync::Notify>) {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let revoked = Arc::new(tokio::sync::Notify::new());
        self.lock().insert(
            id,
            OpenSocket {
                pairing,
                revoked: revoked.clone(),
                outlet,
            },
        );
        (id, revoked)
    }
    pub fn remove(&self, id: u64) {
        self.lock().remove(&id);
    }
    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }
    pub fn pairings(&self) -> HashSet<i64> {
        self.lock().values().map(|s| s.pairing).collect()
    }
    pub fn close_pairing(&self, pairing: i64) {
        for socket in self.lock().values() {
            if socket.pairing == pairing {
                socket.revoked.notify_one();
            }
        }
    }
    /// Queues a text message on every open socket.
    pub fn broadcast(&self, message: &str) {
        let outlets: Vec<Arc<PhoneOutlet>> =
            self.lock().values().map(|s| s.outlet.clone()).collect();
        for outlet in outlets {
            outlet.push(message.to_owned());
        }
    }
}

/// What every request reads (no App: the handles are resolved per request).
pub(crate) struct Shared {
    pub handles: HandlesFn,
    pub hub: Arc<LiveViewHub>,
    pub web_root: Option<PathBuf>,
    pub timings: PhoneTimings,
    pub host: Arc<dyn HostInfo>,
    pub link: Arc<dyn LinkProbe>,
    pub sockets: Sockets,
    pub feed: Feed,
    /// RQ4: this start of the server (16 lowercase hex characters).
    pub boot: String,
    /// RQ2–RQ3: each pairing's turn and remembered request ids.
    pub requests: RecentRequests,
    /// SA2 (CR15): the last session view built, reused per revision.
    pub view_cache: crate::phone::view_cache::ViewCache,
    pub measuring: std::sync::OnceLock<Arc<crate::measuring::MeasuringRuntime>>,
}

/// RQ4: 8 random bytes as 16 lowercase hex characters (`getrandom`; the clock if it fails, so a
/// server always has a start that differs from the last one).
fn draw_boot(now_ms: i64) -> String {
    let mut bytes = [0u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        bytes = now_ms.to_le_bytes();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

struct Listening {
    addr: SocketAddr,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Listening {
    fn stop(mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct State {
    enabled: bool,
    bind: IpAddr,
    port: u16,
    listening: Option<Listening>,
    error: Option<String>,
}

/// SF1 (CR15): a held action turn (`PhoneServer::hold_turn`); dropping it releases the turn.
pub struct TurnGuard(#[allow(dead_code)] tokio::sync::OwnedMutexGuard<()>);

/// The phone server (PH2).
pub struct PhoneServer {
    shared: Arc<Shared>,
    state: Mutex<State>,
}

impl PhoneServer {
    /// Creates the server and, when enabled, listens on `config.bind:config.port`.
    pub fn start(config: PhoneConfig, handles: HandlesFn, hub: Arc<LiveViewHub>) -> Self {
        // SY1: the session revision starts at the App's time × 1000 (`SystemClock` when the
        // handles cannot be resolved yet).
        let now_ms = handles().map_or_else(
            |_| psm_core::ports::clock::Clock::now_ms(&psm_core::ports::clock::SystemClock),
            |h| h.clock.now_ms(),
        );
        let seed = u64::try_from(now_ms.max(1))
            .unwrap_or(1)
            .saturating_mul(1000);
        let server = Self {
            shared: Arc::new(Shared {
                handles,
                hub,
                web_root: config.web_root,
                timings: config.timings,
                host: config.host,
                link: config.link,
                sockets: Sockets::default(),
                feed: Feed::new(seed),
                boot: draw_boot(now_ms),
                requests: RecentRequests::default(),
                view_cache: Default::default(),
                measuring: std::sync::OnceLock::new(),
            }),
            state: Mutex::new(State {
                enabled: config.enabled,
                bind: config.bind,
                port: config.port,
                listening: None,
                error: None,
            }),
        };
        server.restart();
        server
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Stops listening, then listens again with the stored switch and port.
    fn restart(&self) {
        let mut state = self.lock();
        if let Some(listening) = state.listening.take() {
            listening.stop();
        }
        state.error = None;
        if !state.enabled {
            return;
        }
        match listen(self.shared.clone(), SocketAddr::new(state.bind, state.port)) {
            Ok(listening) => {
                tracing::info!(
                    target: "psm::phone",
                    "phone.server listening port={} addresses={}",
                    listening.addr.port(),
                    addresses(state.bind)
                );
                state.listening = Some(listening);
            }
            Err(error) => {
                tracing::warn!(target: "psm::phone", "phone.server error={error}");
                state.error = Some(error);
            }
        }
    }

    /// A saved port change (§4.5): listens on `port` from now on.
    pub fn rebind(&self, port: u16) {
        self.lock().port = port;
        self.restart();
    }

    /// Saved `phone` settings: rebinds or stops only when the switch or the port changed.
    pub fn apply(&self, settings: PhoneSettings) {
        {
            let mut state = self.lock();
            if state.enabled == settings.enabled
                && state.port == settings.port
                && (state.listening.is_some() || state.error.is_some() || !state.enabled)
            {
                return;
            }
            state.enabled = settings.enabled;
            state.port = settings.port;
        }
        self.restart();
    }

    /// Stops listening (app exit); open sockets are closed.
    pub fn stop(&self) {
        let mut state = self.lock();
        if let Some(listening) = state.listening.take() {
            listening.stop();
        }
    }

    pub fn status(&self) -> PhoneServerStatus {
        let state = self.lock();
        PhoneServerStatus {
            enabled: state.enabled,
            running: state.listening.is_some(),
            port: state
                .listening
                .as_ref()
                .map_or(state.port, |l| l.addr.port()),
            error: state.error.clone(),
        }
    }

    /// The pairings with an open WebSocket now.
    pub fn connected_pairings(&self) -> HashSet<i64> {
        self.shared.sockets.pairings()
    }

    pub fn set_measuring(&self, runtime: Arc<crate::measuring::MeasuringRuntime>) {
        let _ = self.shared.measuring.set(runtime);
    }

    /// PH1: closes every open socket of `pairing` (code 4401); its token no longer verifies.
    pub fn close_pairing(&self, pairing: i64) {
        self.shared.sockets.close_pairing(pairing);
    }

    /// SF1 (CR15): holds the action turn of the pairing whose requests carry `token` until the
    /// guard is dropped (tests and diagnostics only; nothing in the app calls it). Blocks until the
    /// turn is free; call it outside the async runtime.
    pub fn hold_turn(&self, token: &str) -> TurnGuard {
        TurnGuard(self.shared.requests.hold_turn(token))
    }

    /// The address listened on (tests bind port 0).
    pub fn local_addr(&self) -> Option<SocketAddr> {
        self.lock().listening.as_ref().map(|l| l.addr)
    }
}

impl Drop for PhoneServer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The phone-reachable addresses for the log line.
fn addresses(bind: IpAddr) -> String {
    if !bind.is_unspecified() {
        return bind.to_string();
    }
    let found: Vec<String> = psm_infra::net::local_addresses()
        .into_iter()
        .filter(|a| a.is_ipv4())
        .map(|a| a.to_string())
        .collect();
    if found.is_empty() {
        "none".into()
    } else {
        found.join(",")
    }
}

/// HB4: the send buffer of the phone sockets (inherited from the listener). Fixed, so the network
/// stack never holds more than about one live frame for a phone that stops reading: the frame
/// waits in the viewer's slot instead, where a newer one replaces it.
pub const SEND_BUFFER_BYTES: u32 = 256 * 1024;

fn bind(addr: SocketAddr) -> std::io::Result<tokio::net::TcpListener> {
    let socket = if addr.is_ipv4() {
        tokio::net::TcpSocket::new_v4()?
    } else {
        tokio::net::TcpSocket::new_v6()?
    };
    socket.set_reuseaddr(true)?;
    socket.set_send_buffer_size(SEND_BUFFER_BYTES)?;
    socket.bind(addr)?;
    socket.listen(1024)
}

/// LM3: one `live.link` line per `report` while live view runs or a phone socket is open (one
/// task per server; it ends with the server's runtime). The sample is read off the runtime's
/// threads (CoreWLAN and `getifaddrs`).
async fn link_reports(shared: Arc<Shared>) {
    let mut tick = tokio::time::interval(shared.timings.report);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tick.tick().await;
        let camera = match shared.hub.state() {
            LiveState::Live { link: Link::Cable } => "usb",
            LiveState::Live {
                link: Link::Wireless,
            } => "wifi",
            _ => "off",
        };
        if camera == "off" && shared.sockets.is_empty() {
            continue;
        }
        let probe = shared.link.clone();
        if let Ok(sample) = tokio::task::spawn_blocking(move || probe.sample()).await {
            tracing::info!(target: "psm::live", "{}", link_line(&sample, camera));
        }
    }
}

/// Binds `addr` on a new thread with its own runtime and serves until stopped.
fn listen(shared: Arc<Shared>, addr: SocketAddr) -> std::result::Result<Listening, String> {
    let (tx, rx) = mpsc::sync_channel(1);
    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
    let thread = thread::Builder::new()
        .name("phone-server".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .thread_name("phone-server-rt")
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(e) => {
                    let _ = tx.send(Err(e.to_string()));
                    return;
                }
            };
            runtime.block_on(async move {
                let listener = match bind(addr) {
                    Ok(listener) => listener,
                    Err(e) => {
                        let _ = tx.send(Err(match e.kind() {
                            std::io::ErrorKind::AddrInUse => format!("port {} in use", addr.port()),
                            _ => format!("port {}: {e}", addr.port()),
                        }));
                        return;
                    }
                };
                let local = match listener.local_addr() {
                    Ok(local) => local,
                    Err(e) => {
                        let _ = tx.send(Err(e.to_string()));
                        return;
                    }
                };
                let _ = tx.send(Ok(local));
                tokio::spawn(link_reports(shared.clone()));
                let app = crate::phone::routes::router(shared)
                    .into_make_service_with_connect_info::<SocketAddr>();
                tokio::select! {
                    _ = axum::serve(listener, app) => {}
                    _ = stop_rx => {}
                }
            });
            // Open sockets (WebSockets included) end with the runtime.
            runtime.shutdown_timeout(Duration::from_millis(300));
        })
        .map_err(|e| e.to_string())?;
    let addr = rx
        .recv_timeout(Duration::from_secs(5))
        .map_err(|e| e.to_string())
        .and_then(|r| r);
    match addr {
        Ok(addr) => Ok(Listening {
            addr,
            stop: Some(stop_tx),
            thread: Some(thread),
        }),
        Err(error) => {
            let _ = thread.join();
            Err(error)
        }
    }
}
