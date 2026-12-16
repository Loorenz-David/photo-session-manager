//! `ScriptedLink` (MT5): the `BleLink` seam answered from a script, with every call recorded in
//! order. A test pushes `LinkEvent`s (only shapes btleplug 0.13.5 produces, master plan §7.4) and
//! steps `ReekonTape::manual`. No Bluetooth.
use async_trait::async_trait;
use psm_integrations::measuring::reekon::{
    adapter::LinkFactory,
    advert::Advert,
    fixtures::tape_advert,
    link::{BleLink, LinkError, LinkEvent, LinkState, PeerId},
    uuids::*,
};
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};
use uuid::Uuid;

/// The scripted tape's device id (S4: 16 lowercase hex digits, most significant byte first).
pub const DEVICE: &str = "a1b2c3d4e5f60708";
/// The same id as the advert carries it, least significant byte first (S2, S31).
pub const DEVICE_LE: [u8; 8] = [0x08, 0x07, 0xf6, 0xe5, 0xd4, 0xc3, 0xb2, 0xa1];
pub const PEER: &str = "peer-1";

/// The chosen tape's scan result in APP mode, without battery service data (MT5 L7).
pub fn advert() -> Advert {
    tape_advert(PEER, 2, DEVICE_LE, None)
}

#[derive(Default)]
pub struct Script {
    /// Every call, in order: `start_scan:<uuids>`, `stop_scan`, `connect:<peer>`,
    /// `discover:<peer>`, `read:<peer>:<uuid>`, `mtu:<peer>`, `subscribe:<peer>:<uuid>`,
    /// `write:<peer>:<uuid>:<hex>`, `disconnect:<peer>`, `retrieve:<uuids>`, `power`, `forget`.
    pub calls: Vec<String>,
    /// Handed out by the next `events()`.
    pub events: VecDeque<LinkEvent>,
    pub reads: HashMap<Uuid, Vec<u8>>,
    pub services: Vec<Uuid>,
    pub mtu: u16,
    /// A call whose recorded text starts with this fails with `TimedOut`.
    pub fail: Option<String>,
    /// Pushed to `events` when the Request Unsynced write is answered.
    pub on_write: Option<LinkEvent>,
    /// UCg: the peers `retrieve_connected` answers (the system holds them connected).
    pub retrieved: Vec<String>,
    /// UCg: what `power()` answers (`None` = `PoweredOn`).
    pub power: Option<LinkState>,
    /// UCg: a call whose recorded text starts with this never completes (a CoreBluetooth call
    /// without its own timeout); the adapter's step bound must end it.
    pub hang: Option<String>,
}

impl Script {
    /// A T1M that answers every step well (MT5·C5(a)): Sync service present, Serial Number the
    /// device id in upper case with a trailing NUL (MT5 L12), firmware `V1.5.0`, protocol 3, MTU
    /// 185, battery 82 %.
    pub fn good() -> Self {
        let mut s = Self {
            services: vec![BATTERY_SERVICE, SYNC],
            mtu: 185,
            ..Self::default()
        };
        s.reads
            .insert(SERIAL_NUMBER, b"A1B2C3D4E5F60708\0".to_vec());
        s.reads.insert(FIRMWARE_REVISION, b"V1.5.0".to_vec());
        s.reads
            .insert(PROTOCOL_VERSION, 3u32.to_le_bytes().to_vec());
        s.reads.insert(BATTERY_LEVEL, vec![0x52]);
        s
    }
    fn call(&mut self, name: String) -> Result<(), LinkError> {
        let fails = self.fail.as_deref().is_some_and(|f| name.starts_with(f));
        self.calls.push(name);
        if fails {
            Err(LinkError::TimedOut)
        } else {
            Ok(())
        }
    }
}

pub struct ScriptedLink(pub Arc<Mutex<Script>>);

/// A factory that hands out a `ScriptedLink` over `script`.
pub fn factory(script: Arc<Mutex<Script>>) -> LinkFactory {
    counting_factory(script, Arc::new(AtomicUsize::new(0)))
}
/// The same, counting its calls (lazy Bluetooth rows).
pub fn counting_factory(script: Arc<Mutex<Script>>, calls: Arc<AtomicUsize>) -> LinkFactory {
    Arc::new(move || {
        calls.fetch_add(1, Ordering::SeqCst);
        let script = script.clone();
        Box::pin(async move { Ok(Box::new(ScriptedLink(script)) as Box<dyn BleLink>) })
    })
}
/// A factory whose link creation fails with `error` (for example `PermissionDenied`).
pub fn failing_factory(error: LinkError) -> LinkFactory {
    Arc::new(move || {
        let error = error.clone();
        Box::pin(async move { Err(error) })
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn list(uuids: &[Uuid]) -> String {
    uuids
        .iter()
        .map(Uuid::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

impl ScriptedLink {
    /// Records `name`; a scripted hang never completes (the script's lock is released first).
    async fn call(&self, name: String) -> Result<(), LinkError> {
        let (hangs, result) = {
            let mut s = self.0.lock().unwrap();
            let hangs = s.hang.as_deref().is_some_and(|h| name.starts_with(h));
            (hangs, s.call(name))
        };
        if hangs {
            std::future::pending::<()>().await;
        }
        result
    }
}

#[async_trait]
impl BleLink for ScriptedLink {
    async fn events(&mut self) -> Vec<LinkEvent> {
        self.0.lock().unwrap().events.drain(..).collect()
    }
    async fn start_scan(&mut self, services: Vec<Uuid>) -> Result<(), LinkError> {
        self.call(format!("start_scan:{}", list(&services))).await
    }
    async fn stop_scan(&mut self) -> Result<(), LinkError> {
        self.call("stop_scan".into()).await
    }
    async fn connect(&mut self, peer: &str, _timeout_ms: u64) -> Result<(), LinkError> {
        self.call(format!("connect:{peer}")).await
    }
    async fn discover(&mut self, peer: &str) -> Result<Vec<Uuid>, LinkError> {
        self.call(format!("discover:{peer}")).await?;
        Ok(self.0.lock().unwrap().services.clone())
    }
    async fn read(&mut self, peer: &str, characteristic: Uuid) -> Result<Vec<u8>, LinkError> {
        self.call(format!("read:{peer}:{characteristic}")).await?;
        Ok(self
            .0
            .lock()
            .unwrap()
            .reads
            .get(&characteristic)
            .cloned()
            .unwrap_or_default())
    }
    async fn write_with_response(
        &mut self,
        peer: &str,
        characteristic: Uuid,
        bytes: &[u8],
    ) -> Result<(), LinkError> {
        self.call(format!("write:{peer}:{characteristic}:{}", hex(bytes)))
            .await?;
        let mut s = self.0.lock().unwrap();
        if let Some(event) = s.on_write.take() {
            s.events.push_back(event);
        }
        Ok(())
    }
    async fn subscribe(&mut self, peer: &str, characteristic: Uuid) -> Result<(), LinkError> {
        self.call(format!("subscribe:{peer}:{characteristic}"))
            .await
    }
    async fn mtu(&mut self, peer: &str) -> Result<u16, LinkError> {
        self.call(format!("mtu:{peer}")).await?;
        Ok(self.0.lock().unwrap().mtu)
    }
    async fn disconnect(&mut self, peer: &str) -> Result<(), LinkError> {
        self.call(format!("disconnect:{peer}")).await
    }
    async fn retrieve_connected(&mut self, services: Vec<Uuid>) -> Result<Vec<PeerId>, LinkError> {
        self.call(format!("retrieve:{}", list(&services))).await?;
        Ok(self.0.lock().unwrap().retrieved.clone())
    }
    async fn power(&mut self) -> Result<LinkState, LinkError> {
        self.call("power".into()).await?;
        Ok(self.0.lock().unwrap().power.unwrap_or(LinkState::PoweredOn))
    }
    async fn forget(&mut self) -> Result<(), LinkError> {
        self.call("forget".into()).await
    }
}
