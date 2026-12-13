//! The work-tracking integration family (book 09D; master plan §4.2): the Manager adapter, the
//! `work_tracker` settings slot, the per-process runtime and the wiring `App::build` uses.
pub mod manager;

use manager::{
    ManagerAdapter, SettingsSource,
    address::{DEFAULT_SERVER, DEFAULT_WAKE_SERVER, checked_server},
    transport::{HttpCall, HttpReply, ManagerHttp, NetError, NoTransport, ReqwestManager},
};
use psm_core::{
    Error, Result,
    domain::work::{IDLE_MINUTES_DEFAULT, WorkSettings},
    ports::{
        clock::Clock, events::EventSink, secrets::SecretStore, store::Store, work::WorkSettingsSlot,
    },
    services::{
        health::HealthService,
        remote::RemoteItems,
        work::{TEXT_ADDRESS, Tracker, WorkService, WorkServiceParts, outbox::OutboxMemory},
    },
};
use psm_infra::{paths::AppPaths, settings_file::Settings};
use serde_json::Value as Json;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
};

/// One per process (master plan §5 TK.2, TK.4): created in `open_with_adapter_bind`, kept across
/// `App::build` rebuilds, with the tracker's memory (MG3).
pub struct WorkRuntime {
    /// `psm-<uuid v4>`, new on every launch (contract §6.2 `instanceId`).
    pub instance_id: String,
    /// The activity tracker's memory: every `WorkService` the app builds shares it.
    pub tracker: Arc<Tracker>,
    /// MG7: the completion outbox's memory (its lane, the asleep wait).
    pub outbox: Arc<OutboxMemory>,
}

impl WorkRuntime {
    pub fn new() -> Self {
        let instance_id = format!("psm-{}", uuid::Uuid::new_v4());
        Self {
            tracker: Arc::new(Tracker::new(instance_id.clone())),
            outbox: Arc::new(OutboxMemory::new()),
            instance_id,
        }
    }
}

impl Default for WorkRuntime {
    fn default() -> Self {
        Self::new()
    }
}

/// The settings with every default (09D §4: the prefilled addresses, idle 10 minutes).
pub fn default_settings() -> WorkSettings {
    WorkSettings {
        enabled: false,
        server: DEFAULT_SERVER.into(),
        wake_server: DEFAULT_WAKE_SERVER.into(),
        photographers: vec![],
        current: None,
        pause_reason: None,
        idle_minutes: IDLE_MINUTES_DEFAULT,
    }
}

/// A stored slot over the defaults: each known key present and well-typed wins.
fn normalised(slot: Option<&Json>) -> WorkSettings {
    let mut merged = serde_json::to_value(default_settings()).unwrap_or(Json::Null);
    if let (Some(Json::Object(stored)), Some(target)) = (slot, merged.as_object_mut()) {
        for (key, value) in stored {
            if !target.contains_key(key) {
                continue;
            }
            let mut candidate = target.clone();
            candidate.insert(key.clone(), value.clone());
            if serde_json::from_value::<WorkSettings>(Json::Object(candidate)).is_ok() {
                target.insert(key.clone(), value.clone());
            }
        }
    }
    serde_json::from_value(merged).unwrap_or_else(|_| default_settings())
}

/// `WorkSettingsSlot` over the `work_tracker` slot of `settings.json` (never the key).
pub struct SettingsFileSlot {
    paths: AppPaths,
    write: Mutex<()>,
}

impl SettingsFileSlot {
    pub fn new(paths: AppPaths) -> Self {
        Self {
            paths,
            write: Mutex::new(()),
        }
    }

    /// The stored settings over the defaults.
    pub fn settings(&self) -> WorkSettings {
        let stored = Settings::open(&self.paths)
            .ok()
            .and_then(|s| s.work_tracker);
        normalised(stored.as_ref())
    }
}

impl WorkSettingsSlot for SettingsFileSlot {
    fn read(&self) -> Option<Json> {
        serde_json::to_value(self.settings()).ok()
    }

    /// Both addresses pass `checked_server` (AD.1) or nothing is written.
    fn write(&self, settings: &WorkSettings) -> Result<()> {
        let address = |text: &str| {
            checked_server(text).ok_or_else(|| Error::InvalidValue(TEXT_ADDRESS.into()))
        };
        let checked = WorkSettings {
            server: address(&settings.server)?,
            wake_server: address(&settings.wake_server)?,
            ..settings.clone()
        };
        let value = serde_json::to_value(checked).map_err(|e| Error::InvalidData(e.to_string()))?;
        let _write = self.write.lock().unwrap_or_else(|e| e.into_inner());
        let mut file = Settings::open(&self.paths)?;
        file.work_tracker = Some(value);
        Settings::set(&self.paths, &file)
    }
}

/// The live transport, started at its first call (an app that never calls Manager starts no
/// HTTP worker).
struct LazyTransport(OnceLock<Arc<dyn ManagerHttp>>);

impl ManagerHttp for LazyTransport {
    fn send(&self, req: HttpCall) -> std::result::Result<HttpReply, NetError> {
        self.0
            .get_or_init(|| match ReqwestManager::new() {
                Ok(transport) => Arc::new(transport),
                Err(error) => {
                    tracing::warn!(?error, "manager transport not available");
                    Arc::new(NoTransport)
                }
            })
            .send(req)
    }
}

type TestTransports = Mutex<HashMap<PathBuf, Arc<dyn ManagerHttp>>>;
static TEST_TRANSPORTS: OnceLock<TestTransports> = OnceLock::new();

/// The suite's stand-in for Manager for the app at `paths` (keyed by the data folder, survives a
/// reopen): no test ever reaches the network.
pub fn with_test_manager(paths: &AppPaths, transport: Arc<dyn ManagerHttp>) {
    if let Ok(mut all) = TEST_TRANSPORTS.get_or_init(Default::default).lock() {
        all.insert(paths.root.clone(), transport);
    }
}

fn transport_for(paths: &AppPaths) -> Arc<dyn ManagerHttp> {
    if let Some(transport) = TEST_TRANSPORTS
        .get()
        .and_then(|all| all.lock().ok()?.get(&paths.root).cloned())
    {
        return transport;
    }
    Arc::new(LazyTransport(OnceLock::new()))
}

/// The pieces `App::build` hands the work wiring.
pub struct WorkParts {
    pub paths: AppPaths,
    pub secrets: Arc<dyn SecretStore>,
    pub clock: Arc<dyn Clock>,
    pub events: Arc<dyn EventSink>,
    pub health: Arc<HealthService>,
    pub store: Arc<dyn Store>,
    pub remote: Arc<RemoteItems>,
    pub runtime: Arc<WorkRuntime>,
}

/// Builds `WorkService` over the Manager adapter. The adapter reads the live settings at each
/// call; the key goes through a redacting secret store (registered for log redaction on set and
/// on its first read, MC-MG16). Nothing is called here.
pub fn build_work(parts: WorkParts) -> Arc<WorkService> {
    let slot = Arc::new(SettingsFileSlot::new(parts.paths.clone()));
    let secrets: Arc<dyn SecretStore> =
        Arc::new(crate::conversations::RedactingSecrets::new(parts.secrets));
    let live = slot.clone();
    let settings: SettingsSource = Arc::new(move || live.settings());
    let adapter = Arc::new(ManagerAdapter::new(
        transport_for(&parts.paths),
        secrets.clone(),
        settings,
    ));
    Arc::new(WorkService::new(WorkServiceParts {
        slot,
        secrets,
        tracker: adapter.clone(),
        supplier: adapter,
        clock: parts.clock,
        events: parts.events,
        health: parts.health,
        store: parts.store,
        remote: parts.remote,
        memory: parts.runtime.tracker.clone(),
        outbox: parts.runtime.outbox.clone(),
    }))
}

/// Master plan §5 TK.2: the activity lane's turn.
pub const ACTIVITY_TICK: std::time::Duration = std::time::Duration::from_millis(250);

/// TK.2: the activity lane, one thread per App started only with the startup work; it ticks the
/// tracker every [`ACTIVITY_TICK`] until `stop` (the tracker's own lane keeps two Apps' threads
/// from interleaving across a rebuild).
pub fn start_activity_lane(
    stop: Arc<std::sync::atomic::AtomicBool>,
    work: Arc<WorkService>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        while !stop.load(std::sync::atomic::Ordering::Relaxed) {
            if let Err(error) = work.tick() {
                tracing::warn!(target: "psm::work", %error, "work.tick deferred");
            }
            std::thread::sleep(ACTIVITY_TICK);
        }
    })
}

/// Master plan §5 TK.2: the outbox lane's turn.
pub const OUTBOX_TICK: std::time::Duration = std::time::Duration::from_secs(1);

/// TK.2 (D12): the outbox lane, a thread of its own so a delivery's 15 s time-out never delays a
/// `set`; started only with the startup work. Its first turn prunes the old final rows and
/// delivers what is pending (MC-MG12 §9); then one turn every [`OUTBOX_TICK`] until `stop`.
pub fn start_outbox_lane(
    stop: Arc<std::sync::atomic::AtomicBool>,
    work: Arc<WorkService>,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .name("psm-work-outbox".into())
        .spawn(move || {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                if let Err(error) = work.outbox_tick() {
                    tracing::warn!(target: "psm::work", %error, "work.outbox deferred");
                }
                // Sleep in short steps so a quit is not kept waiting a whole turn.
                let until = std::time::Instant::now() + OUTBOX_TICK;
                while std::time::Instant::now() < until
                    && !stop.load(std::sync::atomic::Ordering::Relaxed)
                {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        })
}

/// MC-MG9 §1 (c): a photo row committed to the tracked session's item is an activity signal
/// (an observer on the app's event hub; it only records the signal).
pub struct PhotoSignal(pub Arc<WorkService>);

impl psm_core::ports::events::EventSink for PhotoSignal {
    fn emit(&self, event: psm_core::events::AppEvent) {
        use psm_core::ports::activity::{ActivitySignal, ActivitySource};
        if let psm_core::events::AppEvent::PhotoAdded { session_id, .. } = event {
            // MT1A: through the one activity signal.
            self.0.signal(ActivitySource::PhotoCommitted { session_id });
        }
    }
}
