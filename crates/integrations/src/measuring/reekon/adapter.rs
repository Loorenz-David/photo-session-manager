//! `ReekonTape`: the REEKON T1M behind `TapePort` (book 10I MC-MT4, MC-MT5, MC-MT13).
//!
//! One engine owns the Bluetooth link (made lazily by the factory: only when a tape is chosen or
//! Settings › Tape scans), the reconnect policy and the connect sequence. Commands from the port
//! are queued and applied by `step`, which then reads the link's events and performs the policy's
//! due actions, emitting `TapeEvent`s to the sink in order from that one thread. The adapter only
//! reports: live/stored and repeats are the tape service's (MC-MT4).
//!
//! `ReekonTape::manual` (tests) is stepped by the caller on its own thread. `ReekonTape::new` /
//! `started` run a worker thread with a current-thread tokio runtime that steps every `POLL_MS`
//! and sleeps *inside* the runtime, so btleplug's spawned tasks (its event forwarding) run
//! between steps.
use super::{
    advert::{candidate_of, firmware_at_least},
    decode::{Decoded, REQUEST_UNSYNCED, decode},
    link::{BleLink, LinkError, LinkEvent, LinkState, PeerId},
    uuids::*,
};
use crate::measuring::reconnect::{CONNECT_TIMEOUT_MS, PolicyAction, ReconnectPolicy};
use psm_core::{
    domain::tape::{
        DisconnectedReason, NeedsActionReason, TapeCapabilities, TapeEvent, TapeItem, TapeStatus,
    },
    ports::{
        clock::Clock,
        tape::{TapePort, TapeSink},
    },
};
use std::{
    collections::{HashSet, VecDeque},
    future::Future,
    pin::Pin,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

/// Makes the Bluetooth link. Production: `btleplug_factory` (creating btleplug's adapter is what
/// shows the macOS Bluetooth prompt, and where `PermissionDenied` arises).
pub type LinkFactory = Arc<
    dyn Fn() -> Pin<Box<dyn Future<Output = Result<Box<dyn BleLink>, LinkError>> + Send>>
        + Send
        + Sync,
>;
pub fn btleplug_factory() -> LinkFactory {
    Arc::new(|| {
        Box::pin(async {
            super::link::BtleplugLink::new()
                .await
                .map(|l| Box::new(l) as Box<dyn BleLink>)
        })
    })
}

/// How often the production worker steps.
pub const POLL_MS: u64 = 50;
/// The lowest MTU at which a T1M item fits (S10, S29); below it is logged as a warning.
pub const MIN_MTU: u16 = 45;
/// UCg (AT.5): every Bluetooth call of a connect and every disconnect ends within this; an
/// elapsed bound is a failed attempt (`LinkError::TimedOut`). The other link calls are bounded
/// by it too (L9), so no CoreBluetooth call can hold the engine.
pub const STEP_TIMEOUT_MS: u64 = 10_000;

/// `call`, ended after `ms` with `LinkError::TimedOut` (logged `tape.step_timeout step=<name>`).
async fn bounded<T>(
    ms: u64,
    step: &str,
    call: impl Future<Output = Result<T, LinkError>>,
) -> Result<T, LinkError> {
    match tokio::time::timeout(Duration::from_millis(ms), call).await {
        Ok(result) => result,
        Err(_) => {
            tracing::warn!("tape.step_timeout step={step}");
            Err(LinkError::TimedOut)
        }
    }
}

/// What the connect sequence read, for the hardware check's `tape …` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionInfo {
    pub device_id: String,
    pub name: String,
    /// The Serial Number as the tape sent it (lossy UTF-8, untrimmed).
    pub serial_raw: String,
    pub firmware: String,
    pub protocol: u32,
    pub mtu: u16,
    pub battery: Option<u8>,
}

enum Command {
    Use(Option<String>),
    Scan(bool),
    Reconnect,
    /// UCg: a measuring run is open (`true`) or the last one closed (`false`).
    Attend(bool),
}

enum Outcome {
    Connected(ConnectionInfo),
    Fault(NeedsActionReason),
    Mismatch,
    Failed(LinkError),
}

#[derive(Default)]
struct Engine {
    link: Option<Box<dyn BleLink>>,
    /// The factory failed since the last command; it is tried again on the next command.
    link_failed: bool,
    chosen: Option<String>,
    /// The connected tape's peer.
    peer: Option<PeerId>,
    /// The peer of the chosen tape's last sighting (the one to connect to).
    target: Option<PeerId>,
    name: Option<String>,
    settings_scan: bool,
    scanning: bool,
    power: Option<LinkState>,
    denied: bool,
    /// `update_needed` / `protocol`: no scan or connect until Reconnect tape or a new choice.
    stopped: bool,
    ignored: HashSet<PeerId>,
    policy: ReconnectPolicy,
    /// `Connecting` for a fresh choice, `Reconnecting` otherwise; shown again at an attempt that
    /// follows another status.
    phase_status: Option<TapeStatus>,
    last_status: Option<TapeStatus>,
    last_battery: Option<u8>,
}

pub struct ReekonTape {
    /// Held for a whole step, across the link's awaits (only `step` takes it).
    engine: tokio::sync::Mutex<Engine>,
    commands: Mutex<VecDeque<Command>>,
    sink: Mutex<Option<TapeSink>>,
    info: Mutex<Option<ConnectionInfo>>,
    factory: LinkFactory,
    clock: Arc<dyn Clock>,
    /// Whether the connect sequence writes Request Unsynced (the tape's saved readings). Off in
    /// production since the hardware check (owner 2026-12-12, D45): live presses arrive without it.
    request_memory: bool,
    /// Only for `manual` (the caller steps); the worker owns its runtime.
    runtime: Option<tokio::runtime::Runtime>,
    /// `STEP_TIMEOUT_MS`; tests shorten it (`set_step_timeout_ms`).
    step_timeout_ms: AtomicU64,
}

fn current_thread_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tape runtime")
}

/// Text of a Device Information string (S21): UTF-8, trailing `0x00` and whitespace trimmed.
fn text_of(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .trim_end_matches(|c: char| c == '\0' || c.is_whitespace())
        .to_string()
}

impl ReekonTape {
    /// Tests: no thread; `step()` applies the commands, the link's events and due deadlines. Writes
    /// Request Unsynced (the MT5 rows script it); [`ReekonTape::manual_without_memory`] is production's shape.
    pub fn manual(factory: LinkFactory, clock: Arc<dyn Clock>) -> Arc<Self> {
        Arc::new(Self::build(
            factory,
            clock,
            true,
            Some(current_thread_runtime()),
        ))
    }
    /// Tests: as [`ReekonTape::manual`], without the Request Unsynced write (production, D45).
    pub fn manual_without_memory(factory: LinkFactory, clock: Arc<dyn Clock>) -> Arc<Self> {
        Arc::new(Self::build(
            factory,
            clock,
            false,
            Some(current_thread_runtime()),
        ))
    }
    /// Production with the btleplug link (lazy: nothing is made until a tape is chosen or
    /// Settings › Tape scans).
    pub fn new(clock: Arc<dyn Clock>) -> Arc<Self> {
        Self::started(btleplug_factory(), clock)
    }
    /// Production with a given factory (`measuring::bind_port`).
    pub fn started(factory: LinkFactory, clock: Arc<dyn Clock>) -> Arc<Self> {
        let tape = Arc::new(Self::build(factory, clock, false, None));
        Self::worker(&tape);
        tape
    }
    /// The hardware check's `--request-memory`: production, plus the Request Unsynced write (the
    /// tape's saved readings arrive, all `stored`).
    pub fn with_memory_request(clock: Arc<dyn Clock>) -> Arc<Self> {
        let tape = Arc::new(Self::build(btleplug_factory(), clock, true, None));
        Self::worker(&tape);
        tape
    }
    fn build(
        factory: LinkFactory,
        clock: Arc<dyn Clock>,
        request_memory: bool,
        runtime: Option<tokio::runtime::Runtime>,
    ) -> Self {
        Self {
            engine: tokio::sync::Mutex::new(Engine::default()),
            commands: Mutex::new(VecDeque::new()),
            sink: Mutex::new(None),
            info: Mutex::new(None),
            factory,
            clock,
            request_memory,
            runtime,
            step_timeout_ms: AtomicU64::new(STEP_TIMEOUT_MS),
        }
    }
    /// Test seam (UCg): the bound of every Bluetooth step, in real milliseconds.
    pub fn set_step_timeout_ms(&self, ms: u64) {
        self.step_timeout_ms.store(ms, Ordering::Relaxed);
    }
    fn step_ms(&self) -> u64 {
        self.step_timeout_ms.load(Ordering::Relaxed)
    }
    fn worker(tape: &Arc<Self>) {
        let weak = Arc::downgrade(tape);
        std::thread::Builder::new()
            .name("psm-reekon".into())
            .spawn(move || {
                current_thread_runtime().block_on(async move {
                    while let Some(tape) = weak.upgrade() {
                        tape.step_async().await;
                        drop(tape);
                        tokio::time::sleep(Duration::from_millis(POLL_MS)).await;
                    }
                });
            })
            .expect("reekon worker");
    }
    /// Tests (`manual` only): apply queued commands, then the link's events, then due policy
    /// actions, on the calling thread.
    pub fn step(&self) {
        self.runtime
            .as_ref()
            .expect("step() is for ReekonTape::manual")
            .block_on(self.step_async());
    }
    /// What the last successful connect sequence read (`None` while not connected).
    pub fn connection_info(&self) -> Option<ConnectionInfo> {
        self.info.lock().unwrap().clone()
    }

    fn emit(&self, event: TapeEvent) {
        let sink = self.sink.lock().unwrap().clone();
        if let Some(sink) = sink {
            sink(event);
        }
    }
    fn status(&self, e: &mut Engine, status: TapeStatus) {
        if e.last_status != Some(status) {
            e.last_status = Some(status);
            self.emit(TapeEvent::Status(status));
        }
    }
    fn battery(&self, e: &mut Engine, percent: u8) {
        if e.last_battery != Some(percent) {
            e.last_battery = Some(percent);
            self.emit(TapeEvent::Battery(percent));
        }
    }
    fn set_info(&self, info: Option<ConnectionInfo>) {
        *self.info.lock().unwrap() = info;
    }

    async fn ensure_link(&self, e: &mut Engine) -> bool {
        if e.link.is_some() {
            return true;
        }
        if e.link_failed {
            return false;
        }
        match (self.factory)().await {
            Ok(link) => {
                e.link = Some(link);
                true
            }
            Err(error) => {
                e.link_failed = true;
                tracing::warn!("tape.link error={error:?}");
                if error == LinkError::PermissionDenied {
                    e.denied = true;
                    e.policy.stop();
                    if e.chosen.is_some() {
                        self.status(
                            e,
                            TapeStatus::NeedsAction {
                                reason: NeedsActionReason::BluetoothDenied,
                            },
                        );
                    }
                }
                false
            }
        }
    }
    /// The link scans while Settings › Tape scans or the policy wants a scan (MT5 L8), never
    /// while Bluetooth is off or denied.
    async fn reconcile_scan(&self, e: &mut Engine) {
        let want = (e.settings_scan || e.policy.wants_scan())
            && e.power != Some(LinkState::PoweredOff)
            && !e.denied;
        if want == e.scanning {
            return;
        }
        if want && !self.ensure_link(e).await {
            return;
        }
        let Some(link) = e.link.as_mut() else {
            return;
        };
        let ms = self.step_ms();
        let result = if want {
            bounded(ms, "start_scan", link.start_scan(vec![BATTERY_SERVICE])).await
        } else {
            bounded(ms, "stop_scan", link.stop_scan()).await
        };
        match result {
            Ok(()) => e.scanning = want,
            Err(error) => tracing::warn!("tape.scan on={want} error={error:?}"),
        }
    }
    /// Disconnects the connected peer; an elapsed bound drops the handle all the same (AT.5).
    async fn drop_peer(&self, e: &mut Engine) {
        let ms = self.step_ms();
        if let Some(peer) = e.peer.take()
            && let Some(link) = e.link.as_mut()
        {
            let _ = bounded(ms, "disconnect", link.disconnect(&peer)).await;
        }
        self.set_info(None);
    }
    /// Bluetooth went off (an event, or `power()` said so): nothing to look for, `bluetooth_off`.
    fn powered_off(&self, e: &mut Engine) {
        e.peer = None;
        self.set_info(None);
        e.policy.stop();
        if e.chosen.is_some() {
            self.status(
                e,
                TapeStatus::NeedsAction {
                    reason: NeedsActionReason::BluetoothOff,
                },
            );
        }
    }
    /// AT.6: the system's power state now, used instead of the last event. `false`: Bluetooth is
    /// off (`bluetooth_off` shown, nothing else). Without an answer the last event stands.
    async fn reread_power(&self, e: &mut Engine) -> bool {
        let ms = self.step_ms();
        let Some(link) = e.link.as_mut() else {
            return e.power != Some(LinkState::PoweredOff);
        };
        match bounded(ms, "power", link.power()).await {
            Ok(state) => {
                tracing::info!("tape.power {state:?}");
                let before = e.power.replace(state);
                if state == LinkState::PoweredOff {
                    self.powered_off(e);
                    return false;
                }
                if before == Some(LinkState::PoweredOff) {
                    // The platform dropped any scan while Bluetooth was off.
                    e.scanning = false;
                }
                true
            }
            Err(error) => {
                tracing::warn!("tape.power error={error:?}");
                e.power != Some(LinkState::PoweredOff)
            }
        }
    }
    /// AT.6: forget stale peripheral handles, never while a peer is connected (CoreBluetooth
    /// would disconnect it silently); the target goes with them (P1).
    async fn forget(&self, e: &mut Engine) {
        if e.peer.is_some() {
            return;
        }
        e.target = None;
        let ms = self.step_ms();
        if let Some(link) = e.link.as_mut()
            && let Err(error) = bounded(ms, "forget", link.forget()).await
        {
            tracing::warn!("tape.forget error={error:?}");
        }
    }
    /// AT.1: ask the system for a chosen tape it still holds connected; the first returned peer
    /// not ignored becomes the target, as a sighting (one peer per retrieve, L12).
    async fn retrieve(&self, e: &mut Engine, now: Instant) {
        if !Self::looking(e) {
            return;
        }
        let ms = self.step_ms();
        let Some(link) = e.link.as_mut() else {
            return;
        };
        match bounded(ms, "retrieve", link.retrieve_connected(vec![SYNC])).await {
            Ok(peers) => {
                tracing::info!("tape.retrieve found={}", peers.len());
                if let Some(peer) = peers.into_iter().find(|p| !e.ignored.contains(p)) {
                    e.target = Some(peer);
                    e.policy.on_seen(now);
                }
            }
            Err(error) => tracing::warn!("tape.retrieve error={error:?}"),
        }
    }

    async fn command(&self, e: &mut Engine, command: Command) {
        let now = self.clock.mono();
        e.link_failed = false;
        match command {
            Command::Use(id) => {
                self.drop_peer(e).await;
                e.chosen = id;
                e.ignored.clear();
                e.stopped = false;
                e.denied = false;
                e.target = None;
                e.name = None;
                e.last_battery = None;
                e.policy.stop();
                if e.chosen.is_none() {
                    e.phase_status = None;
                    self.status(
                        e,
                        TapeStatus::Disconnected {
                            reason: DisconnectedReason::NotChosen,
                        },
                    );
                    return;
                }
                // Without a link the policy still runs (its scans do nothing), so the phase ends
                // in `not_found`; a denied Bluetooth stops here with `bluetooth_denied`.
                if !self.ensure_link(e).await && e.denied {
                    return;
                }
                if e.power == Some(LinkState::PoweredOff) {
                    self.status(
                        e,
                        TapeStatus::NeedsAction {
                            reason: NeedsActionReason::BluetoothOff,
                        },
                    );
                    return;
                }
                e.policy.on_reconnect(now);
                e.phase_status = Some(TapeStatus::Connecting);
                self.status(e, TapeStatus::Connecting);
            }
            Command::Scan(on) => {
                e.settings_scan = on;
                if on {
                    self.ensure_link(e).await;
                }
            }
            Command::Reconnect => {
                if e.chosen.is_none() {
                    return;
                }
                e.denied = false;
                if !self.ensure_link(e).await && e.denied {
                    return;
                }
                // AT.6: re-read the power instead of trusting the last event; forget stale
                // handles unless a peer is connected (tested before the peer is dropped, L6).
                let connected = e.peer.is_some();
                if !self.reread_power(e).await {
                    return;
                }
                if !connected {
                    self.forget(e).await;
                }
                self.drop_peer(e).await;
                e.stopped = false;
                e.ignored.clear();
                e.target = None;
                e.policy.on_reconnect(now);
                e.phase_status = Some(TapeStatus::Reconnecting);
                self.status(e, TapeStatus::Reconnecting);
            }
            Command::Attend(on) => {
                tracing::info!("tape.attend on={on}");
                // AT.1 (v3, P1): a chosen tape, not connected, not stopped, not already
                // attending and not in a fast phase still searching: first what Retry does.
                let reread = on
                    && e.chosen.is_some()
                    && e.peer.is_none()
                    && !e.stopped
                    && !e.policy.attending()
                    && !e.policy.fast_searching();
                if !reread {
                    e.policy.set_attending(on, now);
                    return;
                }
                e.denied = false;
                if !self.ensure_link(e).await && e.denied {
                    e.policy.set_attending(on, now);
                    return;
                }
                let was_off = e.power == Some(LinkState::PoweredOff);
                if !self.reread_power(e).await {
                    // Bluetooth off: shown; the policy only remembers the flag.
                    e.policy.set_attending(on, now);
                    return;
                }
                self.forget(e).await;
                e.policy.set_attending(on, now);
                if was_off {
                    // The last event said off, the system says on: look for the tape now.
                    e.policy.on_reconnect(now);
                    e.phase_status = Some(TapeStatus::Reconnecting);
                }
            }
        }
    }

    fn looking(e: &Engine) -> bool {
        e.chosen.is_some()
            && e.peer.is_none()
            && !e.stopped
            && !e.denied
            && e.power != Some(LinkState::PoweredOff)
    }

    async fn event(&self, e: &mut Engine, event: LinkEvent) {
        let now = self.clock.mono();
        match event {
            LinkEvent::Advert(advert) => {
                let Some(candidate) = candidate_of(&advert) else {
                    return;
                };
                if e.settings_scan {
                    self.emit(TapeEvent::Candidate(candidate.clone()));
                }
                if candidate.keyboard_mode {
                    if Self::looking(e) {
                        e.policy.on_keyboard_seen(now);
                    }
                    return;
                }
                if e.chosen.is_none() || candidate.device_id != e.chosen || e.peer.is_some() {
                    return;
                }
                if let Some(percent) = candidate.battery {
                    self.battery(e, percent);
                }
                if Self::looking(e) && !e.ignored.contains(&advert.peer) {
                    e.name = Some(candidate.name);
                    e.target = Some(advert.peer);
                    e.policy.on_seen(now);
                }
            }
            LinkEvent::State(state) => {
                let before = e.power.replace(state);
                match state {
                    LinkState::PoweredOff => self.powered_off(e),
                    LinkState::PoweredOn => {
                        if before.is_some() && before != Some(LinkState::PoweredOn) {
                            // The platform dropped any scan while Bluetooth was not on.
                            e.scanning = false;
                            if Self::looking(e) {
                                // AT.6: back on after off: re-read the power, forget stale
                                // handles (nothing is connected while looking).
                                if before == Some(LinkState::PoweredOff) {
                                    if !self.reread_power(e).await {
                                        return;
                                    }
                                    self.forget(e).await;
                                }
                                e.policy.on_reconnect(now);
                                if before == Some(LinkState::PoweredOff) {
                                    e.phase_status = Some(TapeStatus::Reconnecting);
                                    self.status(e, TapeStatus::Reconnecting);
                                }
                            }
                        }
                    }
                    LinkState::Unknown => {}
                }
            }
            LinkEvent::Disconnected(peer) => {
                if e.peer.as_ref() != Some(&peer) {
                    return;
                }
                e.peer = None;
                self.set_info(None);
                tracing::info!("tape.disconnected");
                if e.power != Some(LinkState::PoweredOff) {
                    e.policy.on_disconnect(now);
                    e.phase_status = Some(TapeStatus::Reconnecting);
                    // While attending the policy shows `searching` at once (L13).
                    if !e.policy.attending() {
                        self.status(e, TapeStatus::Reconnecting);
                    }
                }
            }
            LinkEvent::Notification {
                peer,
                characteristic,
                value,
            } => {
                if e.peer.as_ref() != Some(&peer) {
                    return;
                }
                if characteristic == BATTERY_LEVEL {
                    if let Some(percent) = value.first() {
                        self.battery(e, *percent);
                    }
                } else if characteristic == COMM {
                    match decode(&value) {
                        Decoded::Item(item) => self.emit(TapeEvent::Item(TapeItem {
                            device_id: e.chosen.clone().unwrap_or_default(),
                            tape_uuid: item.tape_uuid,
                            length_um: item.length_um,
                            flags: item.flags,
                        })),
                        Decoded::Malformed(detail) => self.emit(TapeEvent::Malformed { detail }),
                        Decoded::Ignored => tracing::debug!(
                            "tape.opcode {} ignored",
                            value
                                .get(..4)
                                .map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()))
                        ),
                    }
                }
            }
        }
    }

    /// The connect sequence of MC-MT13, exactly, on one peer.
    /// Every link call is bounded by the step timeout (AT.5).
    async fn sequence(&self, link: &mut dyn BleLink, peer: &str, chosen: &str) -> Outcome {
        fn step<T>(name: &str, result: Result<T, LinkError>) -> Result<T, LinkError> {
            tracing::info!("tape.connect step={name} ok={}", result.is_ok());
            result
        }
        let ms = self.step_ms();
        macro_rules! try_step {
            ($name:expr, $call:expr) => {
                match step($name, bounded(ms, $name, $call).await) {
                    Ok(value) => value,
                    Err(error) => return Outcome::Failed(error),
                }
            };
        }
        try_step!("connect", link.connect(peer, CONNECT_TIMEOUT_MS));
        let services = try_step!("discover", link.discover(peer));
        if !services.contains(&SYNC) {
            tracing::warn!("tape.connect step=sync_service ok=false");
            return Outcome::Fault(NeedsActionReason::UpdateNeeded);
        }
        let serial_raw = try_step!("serial", link.read(peer, SERIAL_NUMBER));
        if !text_of(&serial_raw).eq_ignore_ascii_case(chosen) {
            tracing::warn!("tape.connect step=serial_match ok=false");
            return Outcome::Mismatch;
        }
        let firmware = text_of(&try_step!("firmware", link.read(peer, FIRMWARE_REVISION)));
        match firmware_at_least(&firmware, min_firmware()) {
            Some(true) => tracing::info!("tape.firmware {firmware}"),
            Some(false) => {
                tracing::warn!("tape.firmware {firmware}");
                return Outcome::Fault(NeedsActionReason::UpdateNeeded);
            }
            None => tracing::warn!("tape.firmware {firmware}"),
        }
        let protocol = try_step!("protocol", link.read(peer, PROTOCOL_VERSION));
        let Some(protocol) = protocol
            .get(..4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        else {
            return Outcome::Failed(LinkError::Other(format!(
                "protocol version of {} bytes",
                protocol.len()
            )));
        };
        tracing::info!("tape.protocol {protocol}");
        if protocol != 3 {
            return Outcome::Fault(NeedsActionReason::Protocol);
        }
        let mtu = try_step!("mtu", link.mtu(peer));
        if mtu < MIN_MTU {
            tracing::warn!("tape.mtu {mtu}");
        } else {
            tracing::info!("tape.mtu {mtu}");
        }
        try_step!("battery", link.subscribe(peer, BATTERY_LEVEL));
        let battery = try_step!("battery_read", link.read(peer, BATTERY_LEVEL));
        try_step!("comm", link.subscribe(peer, COMM));
        if self.request_memory {
            try_step!(
                "request",
                link.write_with_response(peer, COMM, &REQUEST_UNSYNCED)
            );
        }
        Outcome::Connected(ConnectionInfo {
            device_id: chosen.into(),
            name: String::new(),
            serial_raw: String::from_utf8_lossy(&serial_raw).into_owned(),
            firmware,
            protocol,
            mtu,
            battery: battery.first().copied(),
        })
    }

    async fn connect(&self, e: &mut Engine, started: Instant) {
        let (Some(peer), Some(chosen)) = (e.target.clone(), e.chosen.clone()) else {
            return;
        };
        if let Some(phase) = e.phase_status {
            self.status(e, phase);
        }
        let ms = self.step_ms();
        let Some(link) = e.link.as_mut() else {
            return;
        };
        // Notifications are read only by `events()`, after this sequence: an item the tape
        // sends during it is emitted after `SyncRequested`, inside the sync window (MT5 L9).
        let outcome = self.sequence(link.as_mut(), &peer, &chosen).await;
        match outcome {
            Outcome::Connected(mut info) => {
                info.name = e.name.clone().unwrap_or_else(|| "REEKON T1M".into());
                e.peer = Some(peer);
                e.target = None;
                e.policy.on_connected();
                if let Some(percent) = info.battery {
                    self.battery(e, percent);
                }
                self.set_info(Some(info));
                if self.request_memory {
                    e.last_status = Some(TapeStatus::Syncing);
                    self.emit(TapeEvent::SyncRequested);
                } else {
                    self.status(e, TapeStatus::Connected);
                }
            }
            Outcome::Fault(reason) => {
                let _ = bounded(ms, "disconnect", link.disconnect(&peer)).await;
                e.stopped = true;
                e.target = None;
                e.policy.stop();
                self.status(e, TapeStatus::NeedsAction { reason });
            }
            Outcome::Mismatch => {
                let _ = bounded(ms, "disconnect", link.disconnect(&peer)).await;
                e.ignored.insert(peer);
                e.target = None;
                e.policy.on_serial_mismatch(started);
            }
            Outcome::Failed(error) => {
                tracing::warn!("tape.connect failed error={error:?}");
                let _ = bounded(ms, "disconnect", link.disconnect(&peer)).await;
                e.policy.on_connect_failed(started);
            }
        }
    }

    async fn step_async(&self) {
        let commands: Vec<Command> = self.commands.lock().unwrap().drain(..).collect();
        let mut guard = self.engine.lock().await;
        let e = &mut *guard;
        for command in commands {
            self.command(e, command).await;
        }
        if let Some(link) = e.link.as_mut() {
            for event in link.events().await {
                self.event(e, event).await;
            }
        }
        for _ in 0..64 {
            let now = self.clock.mono();
            match e.policy.next(now) {
                PolicyAction::Wait => break,
                PolicyAction::Retrieve => self.retrieve(e, now).await,
                PolicyAction::StartScan | PolicyAction::StopScan => {}
                PolicyAction::Connect => {
                    self.reconcile_scan(e).await;
                    self.connect(e, now).await;
                }
                PolicyAction::Status(status) => self.status(e, status),
            }
            self.reconcile_scan(e).await;
        }
        self.reconcile_scan(e).await;
    }
}

impl TapePort for ReekonTape {
    fn start(&self, sink: TapeSink) {
        *self.sink.lock().unwrap() = Some(sink);
    }
    fn use_device(&self, device_id: Option<String>) {
        self.commands
            .lock()
            .unwrap()
            .push_back(Command::Use(device_id));
    }
    fn scan(&self, on: bool) {
        self.commands.lock().unwrap().push_back(Command::Scan(on));
    }
    fn reconnect(&self) {
        self.commands.lock().unwrap().push_back(Command::Reconnect);
    }
    fn attend(&self, on: bool) {
        self.commands.lock().unwrap().push_back(Command::Attend(on));
    }
    fn capabilities(&self) -> TapeCapabilities {
        TapeCapabilities {
            marks_origin: false,
        }
    }
}

/// The lowest firmware the adapter accepts: V1.4.11, the owner's T1M, proven by the hardware check
/// (2026-12-12, D45: protocol 3, live presses, sleep and reconnect as the SDK Rev 1.5 describes for V1.5.0).
/// `PSM_TAPE_MIN_FIRMWARE=<x.y.z>` overrides it for a diagnostic run.
fn min_firmware() -> (u32, u32, u32) {
    std::env::var("PSM_TAPE_MIN_FIRMWARE")
        .ok()
        .and_then(|v| {
            let mut parts = v
                .trim()
                .trim_start_matches(['V', 'v'])
                .split('.')
                .map(|p| p.parse::<u32>().ok());
            Some((
                parts.next()??,
                parts.next()??,
                parts.next().flatten().unwrap_or(0),
            ))
        })
        .unwrap_or((1, 4, 11))
}
