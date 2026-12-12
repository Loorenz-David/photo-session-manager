use async_trait::async_trait;
use uuid::Uuid;
pub use super::advert::Advert;

pub type PeerId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkState { Unknown, PoweredOn, PoweredOff }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError { PermissionDenied, NotConnected, TimedOut, DeviceNotFound, Other(String) }

#[derive(Debug, Clone)]
pub enum LinkEvent {
    Advert(Advert), State(LinkState), Disconnected(PeerId),
    Notification { peer: PeerId, characteristic: Uuid, value: Vec<u8> },
}

#[async_trait]
pub trait BleLink: Send {
    async fn events(&mut self) -> Vec<LinkEvent>;
    async fn start_scan(&mut self, services: Vec<Uuid>) -> Result<(), LinkError>;
    async fn stop_scan(&mut self) -> Result<(), LinkError>;
    async fn connect(&mut self, peer: &str, timeout_ms: u64) -> Result<(), LinkError>;
    async fn discover(&mut self, peer: &str) -> Result<Vec<Uuid>, LinkError>;
    async fn read(&mut self, peer: &str, characteristic: Uuid) -> Result<Vec<u8>, LinkError>;
    async fn write_with_response(&mut self, peer: &str, characteristic: Uuid, bytes: &[u8]) -> Result<(), LinkError>;
    async fn subscribe(&mut self, peer: &str, characteristic: Uuid) -> Result<(), LinkError>;
    async fn mtu(&mut self, peer: &str) -> Result<u16, LinkError>;
    async fn disconnect(&mut self, peer: &str) -> Result<(), LinkError>;
}

pub struct BtleplugLink;
impl BtleplugLink {
    pub fn new() -> Result<Self, LinkError> { Err(LinkError::DeviceNotFound) }
}
#[async_trait]
impl BleLink for BtleplugLink {
    async fn events(&mut self) -> Vec<LinkEvent> { Vec::new() }
    async fn start_scan(&mut self, _services: Vec<Uuid>) -> Result<(), LinkError> { Err(LinkError::DeviceNotFound) }
    async fn stop_scan(&mut self) -> Result<(), LinkError> { Err(LinkError::DeviceNotFound) }
    async fn connect(&mut self, _peer: &str, _timeout_ms: u64) -> Result<(), LinkError> { Err(LinkError::DeviceNotFound) }
    async fn discover(&mut self, _peer: &str) -> Result<Vec<Uuid>, LinkError> { Err(LinkError::DeviceNotFound) }
    async fn read(&mut self, _peer: &str, _characteristic: Uuid) -> Result<Vec<u8>, LinkError> { Err(LinkError::DeviceNotFound) }
    async fn write_with_response(&mut self, _peer: &str, _characteristic: Uuid, _bytes: &[u8]) -> Result<(), LinkError> { Err(LinkError::DeviceNotFound) }
    async fn subscribe(&mut self, _peer: &str, _characteristic: Uuid) -> Result<(), LinkError> { Err(LinkError::DeviceNotFound) }
    async fn mtu(&mut self, _peer: &str) -> Result<u16, LinkError> { Err(LinkError::DeviceNotFound) }
    async fn disconnect(&mut self, _peer: &str) -> Result<(), LinkError> { Err(LinkError::DeviceNotFound) }
}
