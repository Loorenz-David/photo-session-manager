use std::{collections::{HashMap, VecDeque}, sync::{Arc, Mutex}};
use psm_integrations::measuring::reekon::{adapter::LinkFactory, link::{BleLink, LinkError, LinkEvent}};
use psm_integrations::measuring::reekon::uuids::*;
use async_trait::async_trait;
use uuid::Uuid;

pub const DEVICE: &str = "a1b2c3d4e5f60708";
pub const PEER: &str = "peer-1";

#[derive(Default)] pub struct Script {
    pub calls: Vec<String>, pub events: VecDeque<LinkEvent>, pub reads: HashMap<Uuid, Vec<u8>>,
    pub services: Vec<Uuid>, pub mtu: u16, pub fail: Option<String>, pub on_write: Option<LinkEvent>,
}
impl Script {
    pub fn good() -> Self {
        let mut s = Self { services: vec![SYNC], mtu: 185, ..Self::default() };
        s.reads.insert(SERIAL_NUMBER, b"A1B2C3D4E5F60708\0".to_vec());
        s.reads.insert(FIRMWARE_REVISION, b"V1.5.0\0".to_vec());
        s.reads.insert(PROTOCOL_VERSION, 3u32.to_le_bytes().to_vec());
        s.reads.insert(BATTERY_LEVEL, vec![82]); s
    }
    fn call(&mut self, name: String) -> Result<(), LinkError> {
        self.calls.push(name.clone());
        if self.fail.as_deref() == Some(&name) { Err(LinkError::TimedOut) } else { Ok(()) }
    }
}
pub struct ScriptedLink(pub Arc<Mutex<Script>>);
pub fn factory(script: Arc<Mutex<Script>>) -> LinkFactory { Arc::new(move || Ok(Box::new(ScriptedLink(script.clone())))) }

#[async_trait] impl BleLink for ScriptedLink {
    async fn events(&mut self) -> Vec<LinkEvent> { self.0.lock().unwrap().events.drain(..).collect() }
    async fn start_scan(&mut self, services: Vec<Uuid>) -> Result<(), LinkError> { self.0.lock().unwrap().call(format!("start_scan:{}", services.iter().map(Uuid::to_string).collect::<Vec<_>>().join(","))) }
    async fn stop_scan(&mut self) -> Result<(), LinkError> { self.0.lock().unwrap().call("stop_scan".into()) }
    async fn connect(&mut self, peer: &str, _timeout_ms: u64) -> Result<(), LinkError> { self.0.lock().unwrap().call(format!("connect:{peer}")) }
    async fn discover(&mut self, peer: &str) -> Result<Vec<Uuid>, LinkError> { let mut s=self.0.lock().unwrap(); s.call(format!("discover:{peer}"))?; Ok(s.services.clone()) }
    async fn read(&mut self, peer: &str, characteristic: Uuid) -> Result<Vec<u8>, LinkError> { let mut s=self.0.lock().unwrap(); s.call(format!("read:{peer}:{characteristic}"))?; Ok(s.reads.get(&characteristic).cloned().unwrap_or_default()) }
    async fn write_with_response(&mut self, peer: &str, characteristic: Uuid, bytes: &[u8]) -> Result<(), LinkError> { let mut s=self.0.lock().unwrap(); s.call(format!("write:{peer}:{characteristic}:{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()))?; if let Some(ev)=s.on_write.take() { s.events.push_back(ev); } Ok(()) }
    async fn subscribe(&mut self, peer: &str, characteristic: Uuid) -> Result<(), LinkError> { self.0.lock().unwrap().call(format!("subscribe:{peer}:{characteristic}")) }
    async fn mtu(&mut self, peer: &str) -> Result<u16, LinkError> { let mut s=self.0.lock().unwrap(); s.call(format!("mtu:{peer}"))?; Ok(s.mtu) }
    async fn disconnect(&mut self, peer: &str) -> Result<(), LinkError> { self.0.lock().unwrap().call(format!("disconnect:{peer}")) }
}
