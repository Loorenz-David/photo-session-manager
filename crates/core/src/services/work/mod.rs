//! The work tracker's service (book 09D §4; master plan §4.1): settings, the key, Test connection,
//! the worker and pause-reason lists, and the photographer choice; the activity tracker
//! (`tracker.rs`, MG3); the wake flow (`wake.rs`, MG4); the item supplier's search, pick and
//! images (`supplier.rs`, MG6); the correction (`correction.rs`, MG6); the completion outbox
//! (`outbox.rs`, MG7). A command never waits on anything but its own call.
pub mod correction;
pub mod outbox;
pub mod supplier;
pub mod tracker;
pub mod wake;

pub use correction::{CorrectionState, WorkItemView};
pub use supplier::{ImageKind, SupplierHitView, SupplierSearch};
pub use tracker::{Cause, Tracker, WorkView};

use crate::{
    Error, Result,
    domain::work::*,
    events::AppEvent,
    ports::{
        clock::Clock,
        events::EventSink,
        secrets::SecretStore,
        store::Store,
        work::{ItemSupplier, WorkSettingsSlot, WorkTracker},
    },
    services::{health::HealthService, remote::RemoteItems},
};
use serde::{Deserialize, Deserializer, Serialize};
use std::sync::{Arc, Mutex};

/// 09D §4 (exact texts, master plan §4.9).
pub const TEXT_IDLE_RANGE: &str = "Idle pause after must be 1 to 120 minutes";
pub const TEXT_ADDRESS: &str = "Use an https address (http only for this Mac)";
pub const TEXT_UNKNOWN_PHOTOGRAPHER: &str = "Unknown photographer";
pub const TEXT_SWITCH_NEEDS: &str = "Needs a key, a photographer and a pause reason";
pub const TEXT_NOT_CONNECTED: &str = "Not connected";
pub const TEXT_ASLEEP: &str = "Manager is asleep · Test connection wakes it";
pub const TEXT_NO_ANSWER: &str = "Manager did not answer";
pub const TEXT_KEY_EMPTY: &str = "Paste the API key";

/// `Some(None)` for an explicit `null`, `None` when the key is absent.
fn explicit<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> std::result::Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

/// A save of Settings → Manager: only the fields present change. `current` and `pause_reason`
/// are cleared by an explicit `null`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct WorkSettingsPatch {
    pub enabled: Option<bool>,
    pub server: Option<String>,
    pub wake_server: Option<String>,
    pub photographers: Option<Vec<Photographer>>,
    #[serde(default, deserialize_with = "explicit")]
    pub current: Option<Option<String>>,
    #[serde(default, deserialize_with = "explicit")]
    pub pause_reason: Option<Option<PauseReasonChoice>>,
    pub idle_minutes: Option<u32>,
}

/// The connection's state shown in Settings (master plan §4.6 `WorkConnectionDto.connection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Connection {
    /// No key stored.
    NotConnected,
    /// A key is stored; no Test connection answered since.
    Configured,
    Connected,
    KeyRefused,
    NotReady,
    /// MG4.
    Waking,
    Network,
}

/// Test connection's answer (master plan §4.6 `WorkTestDto.result`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestResult {
    Connected,
    KeyRefused,
    NotReady,
    /// MG4.
    Waking,
    Network,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkConnection {
    pub connection: Connection,
    pub detail: Option<String>,
    /// Why tracking is off (MG3).
    pub off: Option<OffReason>,
    /// The wake address was refused (MG4).
    pub wake_refused: bool,
}

/// A completion held for the owner (MG7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldRow {
    pub sku: String,
    pub reason: String,
}

/// What Settings → Manager shows. Never the key: only whether one is stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkSettingsView {
    pub enabled: bool,
    pub server: String,
    pub wake_server: String,
    pub photographers: Vec<Photographer>,
    pub current: Option<String>,
    pub pause_reason: Option<PauseReasonChoice>,
    pub idle_minutes: u32,
    pub key_stored: bool,
    pub status: WorkConnection,
    pub held: Vec<HeldRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkTest {
    pub result: TestResult,
    pub detail: Option<String>,
}

pub struct WorkService {
    slot: Arc<dyn WorkSettingsSlot>,
    secrets: Arc<dyn SecretStore>,
    tracker_port: Arc<dyn WorkTracker>,
    supplier: Arc<dyn ItemSupplier>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventSink>,
    health: Arc<HealthService>,
    store: Arc<dyn Store>,
    remote: Arc<RemoteItems>,
    /// The process's tracker memory (survives a rebuild of the app).
    tracker: Arc<Tracker>,
    /// MG7: the completion outbox's memory for the process (survives a rebuild of the app).
    outbox: Arc<outbox::OutboxMemory>,
    /// MG7 (D9): this service has put the held rows on Health once.
    held_synced: std::sync::atomic::AtomicBool,
    /// The last Test connection's answer since the key changed (`None`: untested).
    tested: Mutex<Option<WorkTest>>,
    /// One save at a time (read, merge, write).
    saving: Mutex<()>,
}

/// What `WorkService` is built over.
pub struct WorkServiceParts {
    pub slot: Arc<dyn WorkSettingsSlot>,
    pub secrets: Arc<dyn SecretStore>,
    pub tracker: Arc<dyn WorkTracker>,
    pub supplier: Arc<dyn ItemSupplier>,
    pub clock: Arc<dyn Clock>,
    pub events: Arc<dyn EventSink>,
    pub health: Arc<HealthService>,
    pub store: Arc<dyn Store>,
    pub remote: Arc<RemoteItems>,
    /// The process's tracker memory (`WorkRuntime`).
    pub memory: Arc<Tracker>,
    /// MG7: the process's outbox memory (`WorkRuntime`).
    pub outbox: Arc<outbox::OutboxMemory>,
}

impl WorkService {
    pub fn new(parts: WorkServiceParts) -> Self {
        // The launch's 5 s (09D §6.5) count from the process's first service.
        parts.memory.opened_at(parts.clock.mono());
        // WJ.3: every Manager answer that is not "asleep" is noted for the outbox.
        let watch = Arc::new(wake::AwakeWatch {
            tracker: parts.tracker,
            supplier: parts.supplier,
            memory: parts.outbox.clone(),
            clock: parts.clock.clone(),
        });
        Self {
            slot: parts.slot,
            secrets: parts.secrets,
            tracker_port: watch.clone(),
            supplier: watch,
            clock: parts.clock,
            events: parts.events,
            health: parts.health,
            store: parts.store,
            remote: parts.remote,
            tracker: parts.memory,
            outbox: parts.outbox,
            held_synced: std::sync::atomic::AtomicBool::new(false),
            tested: Mutex::new(None),
            saving: Mutex::new(()),
        }
    }

    /// The stored settings (the slot fills every default).
    fn config(&self) -> Result<WorkSettings> {
        let value = self
            .slot
            .read()
            .ok_or_else(|| Error::InvalidData("work settings unreadable".into()))?;
        let mut settings: WorkSettings =
            serde_json::from_value(value).map_err(|e| Error::InvalidData(e.to_string()))?;
        settings.current = crate::mechanisms::work::shooting(&settings);
        Ok(settings)
    }

    fn key_stored(&self) -> Result<bool> {
        Ok(self
            .secrets
            .get(KEY_ACCOUNT)?
            .is_some_and(|k| !k.trim().is_empty()))
    }

    fn changed(&self) {
        self.events.emit(AppEvent::WorkChanged);
    }

    fn connection(&self, key_stored: bool) -> WorkConnection {
        let tested = self
            .tested
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let (connection, detail) = match (key_stored, tested) {
            (false, _) => (Connection::NotConnected, None),
            (true, None) => (Connection::Configured, None),
            (true, Some(test)) => (
                match test.result {
                    TestResult::Connected => Connection::Connected,
                    TestResult::KeyRefused => Connection::KeyRefused,
                    TestResult::NotReady => Connection::NotReady,
                    TestResult::Waking => Connection::Waking,
                    TestResult::Network => Connection::Network,
                },
                test.detail,
            ),
        };
        // MG4: a refused wake address is a settings error (09D §6.7, AD.5).
        let refused = self.inner().wake.refused();
        WorkConnection {
            connection,
            detail: refused.map(wake::refused_text).or(detail),
            off: None,
            wake_refused: refused.is_some(),
        }
    }

    /// Test connection's answer, kept for the settings status (the caller emits `work_changed`).
    fn set_tested(&self, test: WorkTest) {
        *self.tested.lock().unwrap_or_else(|e| e.into_inner()) = Some(test);
    }

    /// `work_settings_get`.
    pub fn settings(&self) -> Result<WorkSettingsView> {
        let s = self.config()?;
        let key_stored = self.key_stored()?;
        Ok(WorkSettingsView {
            enabled: s.enabled,
            server: s.server,
            wake_server: s.wake_server,
            photographers: s.photographers,
            current: s.current,
            pause_reason: s.pause_reason,
            idle_minutes: s.idle_minutes,
            key_stored,
            status: self.connection(key_stored),
            held: self.held_rows()?,
        })
    }

    fn write(&self, settings: &WorkSettings) -> Result<()> {
        self.slot.write(settings)?;
        tracing::info!(
            target: "psm::work",
            "work.settings saved enabled={} photographers={}",
            settings.enabled,
            settings.photographers.len()
        );
        self.changed();
        Ok(())
    }

    /// `work_settings_save`: validates the merged settings and writes them, or refuses and
    /// writes nothing. Tracking is on only with a key, a photographer and a pause reason; a save
    /// that leaves one of them out switches it off.
    pub fn save(&self, patch: WorkSettingsPatch) -> Result<WorkSettingsView> {
        self.save_with(patch, Cause::Settings)
    }

    /// A save whose tracker cause is `cause` (the photographer picker: `Photographer`).
    fn save_with(&self, patch: WorkSettingsPatch, cause: Cause) -> Result<WorkSettingsView> {
        {
            let _saving = self.saving.lock().unwrap_or_else(|e| e.into_inner());
            let mut s = self.config()?;
            if let Some(v) = patch.server {
                s.server = v;
            }
            if let Some(v) = patch.wake_server {
                s.wake_server = v;
            }
            if let Some(v) = patch.photographers {
                s.photographers = v;
                if s.current
                    .as_ref()
                    .is_some_and(|c| !s.photographers.iter().any(|p| &p.worker_id == c))
                {
                    s.current = None;
                }
            }
            if let Some(v) = patch.current {
                if v.as_ref()
                    .is_some_and(|c| !s.photographers.iter().any(|p| &p.worker_id == c))
                {
                    return Err(Error::InvalidValue(TEXT_UNKNOWN_PHOTOGRAPHER.into()));
                }
                s.current = v;
            }
            if let Some(v) = patch.pause_reason {
                s.pause_reason = v;
            }
            if let Some(v) = patch.idle_minutes {
                s.idle_minutes = v;
            }
            if !(IDLE_MINUTES_MIN..=IDLE_MINUTES_MAX).contains(&s.idle_minutes) {
                return Err(Error::InvalidValue(TEXT_IDLE_RANGE.into()));
            }
            s.current = crate::mechanisms::work::shooting(&s);
            let complete = self.key_stored()? && s.current.is_some() && s.pause_reason.is_some();
            match patch.enabled {
                Some(true) if !complete => {
                    return Err(Error::InvalidValue(TEXT_SWITCH_NEEDS.into()));
                }
                Some(v) => s.enabled = v,
                None => {}
            }
            if !complete {
                s.enabled = false;
            }
            self.write(&s)?;
        }
        self.settings_changed(cause)?;
        self.release_held()?;
        self.settings()
    }

    /// `work_key_set`: the key goes to the Keychain through the redacting secrets; never logged.
    pub fn key_set(&self, key: &str) -> Result<WorkSettingsView> {
        let key = key.trim();
        if key.is_empty() {
            return Err(Error::InvalidValue(TEXT_KEY_EMPTY.into()));
        }
        self.secrets.set(KEY_ACCOUNT, key)?;
        *self.tested.lock().unwrap_or_else(|e| e.into_inner()) = None;
        tracing::info!(target: "psm::work", "work.key set");
        self.changed();
        self.settings_changed(Cause::Settings)?;
        self.release_held()?;
        self.settings()
    }

    /// `work_key_clear`: the key is removed and tracking is switched off.
    pub fn key_clear(&self) -> Result<WorkSettingsView> {
        self.secrets.delete(KEY_ACCOUNT)?;
        *self.tested.lock().unwrap_or_else(|e| e.into_inner()) = None;
        tracing::info!(target: "psm::work", "work.key cleared");
        {
            let _saving = self.saving.lock().unwrap_or_else(|e| e.into_inner());
            let mut s = self.config()?;
            s.enabled = false;
            self.write(&s)?;
        }
        self.settings_changed(Cause::Settings)?;
        self.release_held()?;
        self.settings()
    }

    /// `work_test`: one `background` read of the workers (09D §4). Asleep, it joins the wake flow
    /// and answers `waking` at once; its answer after `READY` lands in the settings status
    /// (MC-MG15 §1). After a flow ended `FAILED` it starts none (`Manager couldn't start`).
    pub fn test(&self) -> Result<WorkTest> {
        if !self.key_stored()? {
            return Err(Error::InvalidValue(TEXT_NOT_CONNECTED.into()));
        }
        // The photographer's call lifts a bar other than `FAILED` (MC-MG15 §4).
        self.inner().wake.lift();
        let answer = self.tracker_port.workers(CallKind::Background);
        let mut inner = self.inner();
        let test = match answer {
            Err(WorkError::Asleep) => {
                let mono = self.clock.mono();
                let may_start = inner.wake.may_start(true);
                if inner.wake.join(wake::Joiner::Test, may_start, mono) {
                    inner.test_wait = true;
                    inner.test_resend = None;
                    WorkTest {
                        result: TestResult::Waking,
                        detail: None,
                    }
                } else {
                    inner.wake.joiners.retain(|j| *j != wake::Joiner::Test);
                    WorkTest {
                        result: TestResult::Network,
                        detail: Some(wake::TEXT_COULD_NOT_START.into()),
                    }
                }
            }
            other => {
                inner.test_wait = false;
                inner.test_resend = None;
                test_answer(other)
            }
        };
        self.settle(inner);
        self.set_tested(test.clone());
        self.changed();
        Ok(test)
    }

    /// `work_workers`: Manager's photographers (`user`; never wakes).
    pub fn workers(&self) -> Result<Vec<Photographer>> {
        if !self.key_stored()? {
            return Err(Error::InvalidValue(TEXT_NOT_CONNECTED.into()));
        }
        self.tracker_port
            .workers(CallKind::User)
            .map_err(list_error)
    }

    /// `work_pause_reasons`: the reasons `worker` may use (`user`; never wakes).
    pub fn pause_reasons(&self, worker: &str) -> Result<Vec<PauseReasonChoice>> {
        if !self.key_stored()? {
            return Err(Error::InvalidValue(TEXT_NOT_CONNECTED.into()));
        }
        self.tracker_port
            .pause_reasons(worker, CallKind::User)
            .map_err(list_error)
    }

    /// `work_photographer_set`: who is shooting on this Mac (card 1): one of the photographers,
    /// or nobody.
    pub fn photographer(&self, worker: Option<String>) -> Result<WorkSettingsView> {
        self.save_with(
            WorkSettingsPatch {
                current: Some(worker),
                ..Default::default()
            },
            Cause::Photographer,
        )
    }
}

/// Test connection's answer to its workers read.
pub(super) fn test_answer(answer: std::result::Result<Vec<Photographer>, WorkError>) -> WorkTest {
    match answer {
        Ok(_) => WorkTest {
            result: TestResult::Connected,
            detail: None,
        },
        Err(WorkError::Refused) => WorkTest {
            result: TestResult::KeyRefused,
            detail: None,
        },
        Err(WorkError::NotDeployed) => WorkTest {
            result: TestResult::NotReady,
            detail: None,
        },
        Err(error) => WorkTest {
            result: TestResult::Network,
            detail: Some(network_detail(&error)),
        },
    }
}

/// Test connection's detail for an answer that is neither a key refusal nor "not ready".
fn network_detail(error: &WorkError) -> String {
    match error {
        WorkError::Asleep => TEXT_NO_ANSWER.into(),
        WorkError::Server(status) => format!("Manager answered {status}"),
        WorkError::NotConfigured => TEXT_NOT_CONNECTED.into(),
        _ => "Manager's answer could not be read".into(),
    }
}

/// A list read's failure as the text Settings shows (master plan §4.9).
fn list_error(error: WorkError) -> Error {
    Error::InvalidValue(
        match error {
            WorkError::Asleep => TEXT_ASLEEP,
            WorkError::Refused => "Manager refused the key",
            WorkError::NotDeployed => "Manager is not ready yet",
            WorkError::NotConfigured => TEXT_NOT_CONNECTED,
            WorkError::Rejected {
                refusal: Refusal::WorkerUnknown,
                ..
            } => "Manager does not know this photographer",
            _ => "Manager unavailable",
        }
        .into(),
    )
}
