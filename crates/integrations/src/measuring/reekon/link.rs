pub use super::advert::Advert;
use async_trait::async_trait;
use btleplug::{
    api::{
        Central, CentralEvent, CentralState, Manager as _, Peripheral as _,
        RetrievePeripheralsOptions, ScanFilter, ValueNotification, WriteType,
    },
    platform::{Adapter, Manager, Peripheral},
};
use futures_util::{FutureExt, Stream, StreamExt};
use std::{
    collections::{HashMap, VecDeque},
    pin::Pin,
    time::Duration,
};
use uuid::Uuid;

/// A peripheral: btleplug's `PeripheralId` as text (`ScriptedLink`: any string).
pub type PeerId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkState {
    Unknown,
    PoweredOn,
    PoweredOff,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    PermissionDenied,
    NotConnected,
    TimedOut,
    DeviceNotFound,
    Other(String),
}

#[derive(Debug, Clone)]
pub enum LinkEvent {
    Advert(Advert),
    State(LinkState),
    Disconnected(PeerId),
    Notification {
        peer: PeerId,
        characteristic: Uuid,
        value: Vec<u8>,
    },
}

/// Our seam over btleplug 0.13.5 (master plan §7.4): only shapes btleplug produces. `events()`
/// returns, without waiting, what arrived since the last call (adverts, state, disconnects,
/// notifications of subscribed characteristics).
#[async_trait]
pub trait BleLink: Send {
    async fn events(&mut self) -> Vec<LinkEvent>;
    async fn start_scan(&mut self, services: Vec<Uuid>) -> Result<(), LinkError>;
    async fn stop_scan(&mut self) -> Result<(), LinkError>;
    async fn connect(&mut self, peer: &str, timeout_ms: u64) -> Result<(), LinkError>;
    async fn discover(&mut self, peer: &str) -> Result<Vec<Uuid>, LinkError>;
    async fn read(&mut self, peer: &str, characteristic: Uuid) -> Result<Vec<u8>, LinkError>;
    async fn write_with_response(
        &mut self,
        peer: &str,
        characteristic: Uuid,
        bytes: &[u8],
    ) -> Result<(), LinkError>;
    async fn subscribe(&mut self, peer: &str, characteristic: Uuid) -> Result<(), LinkError>;
    async fn mtu(&mut self, peer: &str) -> Result<u16, LinkError>;
    async fn disconnect(&mut self, peer: &str) -> Result<(), LinkError>;
    /// UCg (AT.1): the peripherals the system holds connected that offer one of `services`
    /// (CoreBluetooth's retrieve-connected). They carry no advert; each id is usable like a
    /// scanned one.
    async fn retrieve_connected(&mut self, services: Vec<Uuid>) -> Result<Vec<PeerId>, LinkError>;
    /// UCg (AT.6): the adapter's power state as the system reports it now.
    async fn power(&mut self) -> Result<LinkState, LinkError>;
    /// UCg (AT.6): forget every known peripheral handle (never called while a peer is
    /// connected: CoreBluetooth would disconnect it silently).
    async fn forget(&mut self) -> Result<(), LinkError>;
}

pub struct BtleplugLink {
    adapter: Adapter,
    central: Pin<Box<dyn Stream<Item = CentralEvent> + Send>>,
    notifications: HashMap<PeerId, Pin<Box<dyn Stream<Item = ValueNotification> + Send>>>,
    peers: HashMap<PeerId, Peripheral>,
    initial: VecDeque<LinkEvent>,
}
fn link_state(state: CentralState) -> LinkState {
    match state {
        CentralState::PoweredOn => LinkState::PoweredOn,
        CentralState::PoweredOff => LinkState::PoweredOff,
        _ => LinkState::Unknown,
    }
}
fn map_error(e: btleplug::Error) -> LinkError {
    match e {
        btleplug::Error::PermissionDenied => LinkError::PermissionDenied,
        btleplug::Error::NotConnected => LinkError::NotConnected,
        btleplug::Error::TimedOut(_) => LinkError::TimedOut,
        btleplug::Error::DeviceNotFound => LinkError::DeviceNotFound,
        other => LinkError::Other(other.to_string()),
    }
}
impl BtleplugLink {
    /// Creates the central. `manager.adapters()` is where macOS asks for Bluetooth and where a
    /// denied permission arises (`PermissionDenied`); the first power state, consumed by btleplug
    /// while creating the adapter, is read with `adapter_state()` and reported first (MT5 L23–L24).
    pub async fn new() -> Result<Self, LinkError> {
        let manager = Manager::new().await.map_err(map_error)?;
        let adapter = manager
            .adapters()
            .await
            .map_err(map_error)?
            .into_iter()
            .next()
            .ok_or(LinkError::DeviceNotFound)?;
        let state = link_state(adapter.adapter_state().await.map_err(map_error)?);
        let central = adapter.events().await.map_err(map_error)?;
        Ok(Self {
            adapter,
            central,
            notifications: HashMap::new(),
            peers: HashMap::new(),
            initial: VecDeque::from([LinkEvent::State(state)]),
        })
    }
    async fn peripheral(&mut self, peer: &str) -> Result<Peripheral, LinkError> {
        self.peers
            .get(peer)
            .cloned()
            .ok_or(LinkError::DeviceNotFound)
    }
    async fn report(&mut self, id: btleplug::platform::PeripheralId) -> Option<LinkEvent> {
        let peripheral = self.adapter.peripheral(&id).await.ok()?;
        let props = peripheral.properties().await.ok()??;
        let peer = id.to_string();
        self.peers.insert(peer.clone(), peripheral);
        Some(LinkEvent::Advert(Advert {
            peer,
            local_name: props.local_name,
            manufacturer: props.manufacturer_data,
            service_data: props.service_data,
            services: props.services,
        }))
    }
    async fn characteristic(
        &mut self,
        peer: &str,
        uuid: Uuid,
    ) -> Result<btleplug::api::Characteristic, LinkError> {
        self.peripheral(peer)
            .await?
            .characteristics()
            .into_iter()
            .find(|c| c.uuid == uuid)
            .ok_or(LinkError::Other(format!("missing characteristic {uuid}")))
    }
}
#[async_trait]
impl BleLink for BtleplugLink {
    async fn events(&mut self) -> Vec<LinkEvent> {
        let mut out: Vec<_> = self.initial.drain(..).collect();
        for _ in 0..128 {
            let Some(Some(event)) = self.central.next().now_or_never() else {
                break;
            };
            match event {
                CentralEvent::DeviceDiscovered(id)
                | CentralEvent::DeviceUpdated(id)
                | CentralEvent::ManufacturerDataAdvertisement { id, .. }
                | CentralEvent::ServiceDataAdvertisement { id, .. }
                | CentralEvent::ServicesAdvertisement { id, .. } => {
                    if let Some(advert) = self.report(id).await {
                        out.push(advert);
                    }
                }
                CentralEvent::DeviceDisconnected(id) => {
                    let peer = id.to_string();
                    self.notifications.remove(&peer);
                    out.push(LinkEvent::Disconnected(peer))
                }
                CentralEvent::StateUpdate(state) => out.push(LinkEvent::State(link_state(state))),
                _ => {}
            }
        }
        for (peer, stream) in &mut self.notifications {
            for _ in 0..128 {
                let Some(Some(n)) = stream.next().now_or_never() else {
                    break;
                };
                out.push(LinkEvent::Notification {
                    peer: peer.clone(),
                    characteristic: n.uuid,
                    value: n.value,
                });
            }
        }
        out
    }
    async fn start_scan(&mut self, services: Vec<Uuid>) -> Result<(), LinkError> {
        self.adapter
            .start_scan(ScanFilter { services })
            .await
            .map_err(map_error)
    }
    async fn stop_scan(&mut self) -> Result<(), LinkError> {
        self.adapter.stop_scan().await.map_err(map_error)
    }
    async fn connect(&mut self, peer: &str, timeout_ms: u64) -> Result<(), LinkError> {
        self.peripheral(peer)
            .await?
            .connect_with_timeout(Duration::from_millis(timeout_ms))
            .await
            .map_err(map_error)
    }
    async fn discover(&mut self, peer: &str) -> Result<Vec<Uuid>, LinkError> {
        let p = self.peripheral(peer).await?;
        p.discover_services().await.map_err(map_error)?;
        Ok(p.services().iter().map(|s| s.uuid).collect())
    }
    async fn read(&mut self, peer: &str, characteristic: Uuid) -> Result<Vec<u8>, LinkError> {
        let c = self.characteristic(peer, characteristic).await?;
        self.peripheral(peer)
            .await?
            .read(&c)
            .await
            .map_err(map_error)
    }
    async fn write_with_response(
        &mut self,
        peer: &str,
        characteristic: Uuid,
        bytes: &[u8],
    ) -> Result<(), LinkError> {
        let c = self.characteristic(peer, characteristic).await?;
        self.peripheral(peer)
            .await?
            .write(&c, bytes, WriteType::WithResponse)
            .await
            .map_err(map_error)
    }
    async fn subscribe(&mut self, peer: &str, characteristic: Uuid) -> Result<(), LinkError> {
        let c = self.characteristic(peer, characteristic).await?;
        let p = self.peripheral(peer).await?;
        if !self.notifications.contains_key(peer) {
            self.notifications
                .insert(peer.into(), p.notifications().await.map_err(map_error)?);
        }
        p.subscribe(&c).await.map_err(map_error)
    }
    async fn mtu(&mut self, peer: &str) -> Result<u16, LinkError> {
        Ok(self.peripheral(peer).await?.mtu())
    }
    async fn disconnect(&mut self, peer: &str) -> Result<(), LinkError> {
        self.notifications.remove(peer);
        self.peripheral(peer)
            .await?
            .disconnect()
            .await
            .map_err(map_error)
    }
    /// btleplug 0.13.5 `Central::retrieve_peripherals` with a services selector (master plan
    /// uc_review §7.3); each returned peripheral joins the peers map like a scanned one.
    async fn retrieve_connected(&mut self, services: Vec<Uuid>) -> Result<Vec<PeerId>, LinkError> {
        let found = self
            .adapter
            .retrieve_peripherals(RetrievePeripheralsOptions {
                identifiers: None,
                services: Some(services),
            })
            .await
            .map_err(map_error)?;
        let mut ids = Vec::with_capacity(found.len());
        for peripheral in found {
            let peer = peripheral.id().to_string();
            self.peers.insert(peer.clone(), peripheral);
            ids.push(peer);
        }
        Ok(ids)
    }
    async fn power(&mut self) -> Result<LinkState, LinkError> {
        Ok(link_state(
            self.adapter.adapter_state().await.map_err(map_error)?,
        ))
    }
    /// `Central::clear_peripherals`, then our own handles and notification streams.
    async fn forget(&mut self) -> Result<(), LinkError> {
        self.adapter.clear_peripherals().await.map_err(map_error)?;
        self.peers.clear();
        self.notifications.clear();
        Ok(())
    }
}
