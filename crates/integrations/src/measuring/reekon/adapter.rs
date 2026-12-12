use std::{collections::{HashSet, VecDeque}, sync::{Arc, Mutex}};
use psm_core::{domain::tape::{DisconnectedReason, NeedsActionReason, TapeCapabilities, TapeEvent, TapeItem, TapeStatus}, ports::{clock::Clock, tape::{TapePort, TapeSink}}};
use crate::measuring::reconnect::{CONNECT_TIMEOUT_MS, PolicyAction, ReconnectPolicy};
use super::{advert::candidate_of, decode::{decode, Decoded, REQUEST_UNSYNCED}, link::{BleLink, LinkError, LinkEvent, LinkState, PeerId}, uuids::*};

pub type LinkFactory = Arc<dyn Fn() -> Result<Box<dyn BleLink>, LinkError> + Send + Sync>;

enum Command { Use(Option<String>), Scan(bool), Reconnect }
struct Engine {
    link: Option<Box<dyn BleLink>>, chosen: Option<String>, peer: Option<PeerId>, last_peer: Option<PeerId>,
    scanning: bool, scan_on: bool, powered_off: bool, stopped: bool,
    ignored: HashSet<PeerId>, policy: ReconnectPolicy,
    queue: VecDeque<Command>, sink: Option<TapeSink>,
}
impl Default for Engine {
    fn default() -> Self { Self { link: None, chosen: None, peer: None, last_peer: None, scanning: false, scan_on: false, powered_off: false, stopped: false, ignored: HashSet::new(), policy: ReconnectPolicy::default(), queue: VecDeque::new(), sink: None } }
}

pub struct ReekonTape {
    engine: Mutex<Engine>, factory: LinkFactory, clock: Arc<dyn Clock>,
    runtime: tokio::runtime::Runtime,
    no_request: bool,
}
impl ReekonTape {
    pub fn manual(factory: LinkFactory, clock: Arc<dyn Clock>) -> Arc<Self> { Self::build(factory, clock, false) }
    pub fn new(clock: Arc<dyn Clock>) -> Arc<Self> {
        Self::build(Arc::new(|| super::link::BtleplugLink::new().map(|l| Box::new(l) as Box<dyn BleLink>)), clock, false)
    }
    pub fn with_no_request(clock: Arc<dyn Clock>) -> Arc<Self> {
        Self::build(Arc::new(|| super::link::BtleplugLink::new().map(|l| Box::new(l) as Box<dyn BleLink>)), clock, true)
    }
    fn build(factory: LinkFactory, clock: Arc<dyn Clock>, no_request: bool) -> Arc<Self> {
        Arc::new(Self { engine: Mutex::new(Engine::default()), factory, clock, runtime: tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tape runtime"), no_request })
    }
    fn emit(e: &Engine, event: TapeEvent) { if let Some(sink) = &e.sink { sink(event); } }
    fn status(e: &Engine, status: TapeStatus) { Self::emit(e, TapeEvent::Status(status)); }
    fn error_status(e: &Engine, error: &LinkError) {
        if *error == LinkError::PermissionDenied { Self::status(e, TapeStatus::NeedsAction { reason: NeedsActionReason::BluetoothDenied }); }
    }
    fn ensure_link(&self, e: &mut Engine) -> bool {
        if e.link.is_none() {
            match (self.factory)() { Ok(link) => e.link = Some(link), Err(err) => { Self::error_status(e, &err); return false; } }
        }
        true
    }
    fn scan(&self, e: &mut Engine, on: bool) {
        if e.scanning == on { return; }
        if on && (!self.ensure_link(e) || e.powered_off) { return; }
        if let Some(link) = &mut e.link {
            let result = if on { self.runtime.block_on(link.start_scan(vec![BATTERY_SERVICE])) } else { self.runtime.block_on(link.stop_scan()) };
            if let Err(err) = result { Self::error_status(e, &err); }
            else { e.scanning = on; }
        }
    }
    fn handle_command(&self, e: &mut Engine, command: Command) {
        let now = self.clock.mono();
        match command {
            Command::Use(id) => {
                if let Some(peer) = e.peer.take() { if let Some(link) = &mut e.link { let _ = self.runtime.block_on(link.disconnect(&peer)); } }
                e.chosen = id; e.ignored.clear(); e.stopped = false; e.last_peer = None;
                if e.chosen.is_some() {
                    e.policy.on_reconnect(now);
                    Self::status(e, TapeStatus::Connecting);
                } else {
                    if !e.scan_on { self.scan(e, false); }
                    Self::status(e, TapeStatus::Disconnected { reason: DisconnectedReason::NotChosen });
                }
            }
            Command::Scan(on) => { e.scan_on = on; if on { self.scan(e, true); } else if e.chosen.is_none() || e.stopped { self.scan(e, false); } }
            Command::Reconnect => { if e.chosen.is_some() && !e.powered_off { e.stopped = false; e.ignored.clear(); e.policy.on_reconnect(now); Self::status(e, TapeStatus::Reconnecting); } }
        }
    }
    fn connect(&self, e: &mut Engine, peer: PeerId) {
        let now = self.clock.mono();
        let Some(link) = &mut e.link else { return };
        let result = self.runtime.block_on(async {
            link.connect(&peer, CONNECT_TIMEOUT_MS).await?;
            let services = link.discover(&peer).await?;
            if !services.contains(&SYNC) { return Err(LinkError::Other("update_needed".into())); }
            let serial = String::from_utf8_lossy(&link.read(&peer, SERIAL_NUMBER).await?).trim_end_matches(['\0', ' ', '\t', '\r', '\n']).to_string();
            if !serial.eq_ignore_ascii_case(e.chosen.as_deref().unwrap_or("")) { return Err(LinkError::Other("serial_mismatch".into())); }
            let firmware = String::from_utf8_lossy(&link.read(&peer, FIRMWARE_REVISION).await?).trim_end_matches(['\0', ' ', '\t', '\r', '\n']).to_string();
            match super::advert::firmware_at_least(&firmware, (1,5,0)) { Some(false) => return Err(LinkError::Other("update_needed".into())), None => tracing::warn!("tape.firmware {}", firmware), _ => {} }
            let protocol = link.read(&peer, PROTOCOL_VERSION).await?;
            if protocol.get(..4).map(|p| u32::from_le_bytes(p.try_into().unwrap())) != Some(3) { return Err(LinkError::Other("protocol".into())); }
            let mtu = link.mtu(&peer).await?;
            if mtu < 45 { tracing::warn!("tape.mtu {}", mtu); } else { tracing::info!("tape.mtu {}", mtu); }
            link.subscribe(&peer, BATTERY_LEVEL).await?;
            let battery = link.read(&peer, BATTERY_LEVEL).await?;
            link.subscribe(&peer, COMM).await?;
            if !self.no_request { link.write_with_response(&peer, COMM, &REQUEST_UNSYNCED).await?; }
            Ok::<_, LinkError>((battery, serial, firmware, protocol, mtu))
        });
        match result {
            Ok((battery, _serial, _firmware, _protocol, _mtu)) => {
                e.peer = Some(peer);
                e.policy.on_connected();
                if let Some(n) = battery.first() { Self::emit(e, TapeEvent::Battery(*n)); }
                if !self.no_request { Self::emit(e, TapeEvent::SyncRequested); }
            }
            Err(error) => {
                if let Some(link) = &mut e.link { let _ = self.runtime.block_on(link.disconnect(&peer)); }
                match &error {
                    LinkError::Other(s) if s == "serial_mismatch" => { e.ignored.insert(peer); }
                    LinkError::Other(s) if s == "update_needed" || s == "protocol" => {
                        e.stopped = true;
                        let reason = if s == "protocol" { NeedsActionReason::Protocol } else { NeedsActionReason::UpdateNeeded };
                        Self::status(e, TapeStatus::NeedsAction { reason });
                    }
                    _ => { Self::error_status(e, &error); e.policy.on_connect_failed(now); }
                }
            }
        }
    }
    fn handle_event(&self, e: &mut Engine, event: LinkEvent) {
        match event {
            LinkEvent::Advert(advert) => {
                if let Some(candidate) = candidate_of(&advert) {
                    if e.scan_on { Self::emit(e, TapeEvent::Candidate(candidate.clone())); }
                    if candidate.keyboard_mode && e.chosen.is_some() { e.policy.on_keyboard_seen(self.clock.mono()); }
                    if candidate.device_id.as_deref() == e.chosen.as_deref() && e.chosen.is_some() && !e.ignored.contains(&advert.peer) && !e.stopped && e.peer.is_none() {
                        e.last_peer = Some(advert.peer);
                        e.policy.on_seen(self.clock.mono());
                    } else if e.chosen.as_deref() == candidate.device_id.as_deref() && e.chosen.is_some() {
                        if let Some(battery) = candidate.battery { Self::emit(e, TapeEvent::Battery(battery)); }
                    }
                }
            }
            LinkEvent::State(LinkState::PoweredOff) => { e.powered_off = true; self.scan(e, false); Self::status(e, TapeStatus::NeedsAction { reason: NeedsActionReason::BluetoothOff }); }
            LinkEvent::State(LinkState::PoweredOn) => { if e.powered_off { e.powered_off = false; if e.chosen.is_some() && e.peer.is_none() { e.policy.on_reconnect(self.clock.mono()); Self::status(e, TapeStatus::Reconnecting); } } }
            LinkEvent::State(LinkState::Unknown) => {}
            LinkEvent::Disconnected(peer) => { if e.peer.as_ref() == Some(&peer) { e.peer = None; if !e.powered_off { e.policy.on_disconnect(self.clock.mono()); Self::status(e, TapeStatus::Reconnecting); } } }
            LinkEvent::Notification { peer, characteristic, value } => {
                if e.peer.as_ref() != Some(&peer) { return; }
                if characteristic == BATTERY_LEVEL { if let Some(n) = value.first() { Self::emit(e, TapeEvent::Battery(*n)); } }
                if characteristic == COMM { match decode(&value) {
                    Decoded::Item(item) => Self::emit(e, TapeEvent::Item(TapeItem { device_id: e.chosen.clone().unwrap_or_default(), tape_uuid: item.tape_uuid, length_um: item.length_um, flags: item.flags })),
                    Decoded::Malformed(detail) => Self::emit(e, TapeEvent::Malformed { detail }),
                    Decoded::Ignored => {},
                } }
            }
        }
    }
    pub fn step(&self) {
        let mut e = self.engine.lock().unwrap();
        while let Some(command) = e.queue.pop_front() { self.handle_command(&mut e, command); }
        if let Some(link) = &mut e.link { let events = self.runtime.block_on(link.events()); for event in events { self.handle_event(&mut e, event); } }
        if e.chosen.is_none() || e.powered_off || e.stopped || e.peer.is_some() { return; }
        for _ in 0..8 {
            match e.policy.next(self.clock.mono()) {
                PolicyAction::ScanStart => self.scan(&mut e, true),
                PolicyAction::ScanStop => { if !e.scan_on { self.scan(&mut e, false); } },
                PolicyAction::Connect => { if let Some(peer) = e.last_peer.clone() { self.connect(&mut e, peer); } },
                PolicyAction::Status(status) => Self::status(&e, status),
                PolicyAction::None => break,
            }
        }
    }
}
impl TapePort for ReekonTape {
    fn start(&self, sink: TapeSink) { self.engine.lock().unwrap().sink = Some(sink); }
    fn use_device(&self, id: Option<String>) { self.engine.lock().unwrap().queue.push_back(Command::Use(id)); }
    fn scan(&self, on: bool) { self.engine.lock().unwrap().queue.push_back(Command::Scan(on)); }
    fn reconnect(&self) { self.engine.lock().unwrap().queue.push_back(Command::Reconnect); }
    fn capabilities(&self) -> TapeCapabilities { TapeCapabilities { marks_origin: false } }
}
