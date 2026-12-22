use crate::clock::ManualClock;
use crate::develop::TestDevelop;
use crate::fake_capture_one::FakeCaptureOneScripting;
use crate::fake_commerce::FakeCommerce;
use crate::fake_develop::{FakeAnalysis, FakeDevelopEngine};
use crate::fake_label_files::FakeLabelFiles;
use crate::fake_manager::FakeManager;
use crate::fake_pricing::FakePricing;
use crate::fake_processes::FakeProcessList;
use crate::fake_secrets::FakeSecrets;
use crate::fake_sleep::FakeSleepInhibitor;
use crate::fake_trash::FakeTrash;
use crate::ftp_client::FtpClient;
use psm_core::Result;
use psm_core::{
    domain::photo::{NewPhoto, Photo, PhotoSource},
    events::AppEvent,
    ports::{
        camera::CaptureSink, clock::Clock, develop::DevelopLane, events::EventSink, store::Store,
    },
    services::{
        attributes::AttributesService, history::HistoryService, items::ItemsService,
        review::ReviewService, sessions::SessionsService,
    },
};
use psm_infra::paths::AppPaths;
use psm_integrations::App;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};
use tempfile::TempDir;

/// `2026-11-06T10:00:00.000Z`, the day the sidecar scripts are stamped (P46 L1):
/// `with_camera_script` starts the clock here so script stamps and the clock share one day.
pub const SCRIPT_EPOCH_MS: i64 = 1_793_959_200_000;

pub struct TestApp {
    pub dir: TempDir,
    pub app: App,
    /// NE2 (master plan §4.9): the fake engine and analysis, bound to the lane unless the app
    /// was made by [`TestApp::without_engine`]; `develop` drives the lane.
    pub fake_engine: Arc<FakeDevelopEngine>,
    pub fake_analysis: Arc<FakeAnalysis>,
    pub develop: TestDevelop,
    engine_bound: bool,
    pub clock: Arc<ManualClock>,
    pub fake: Arc<FakeCaptureOneScripting>,
    pub events: Arc<CollectingEventSink>,
    pub commerce: Option<Arc<FakeCommerce>>,
    pub secrets: Arc<FakeSecrets>,
    /// The process names the ownership guard reads (P48; empty by default).
    pub fake_processes: Arc<FakeProcessList>,
    /// The idle-sleep assertion (P48).
    pub fake_sleep: Arc<FakeSleepInhibitor>,
    /// R7·U1: the research fakes the app's engine calls (`with_research…` only).
    pub research: Option<ResearchFakes>,
    /// A17: the Trash "Delete session" moves files to (a folder of the test's directory).
    pub trash: Arc<FakeTrash>,
    /// C1: the fake Pricing server behind the conversations adapter (`with_pricing…` only).
    pub pricing: Option<Arc<FakePricing>>,
    /// MG1: the fake Manager behind the Manager adapter (`with_manager` only).
    pub manager: Option<Arc<FakeManager>>,
    /// L3: the label files (previews and saved PDFs, under the test's own folder; never `sips`
    /// nor `open`), installed in every constructor.
    pub label_files: Arc<FakeLabelFiles>,
    next_hook: AtomicU64,
    /// MG7: whether [`TestApp::tick`] leaves the completion outbox alone (rows that must be
    /// looked at as their publish committed them).
    outbox_paused: std::sync::atomic::AtomicBool,
}

/// C1: the connected shop of [`TestApp::with_pricing`] (a fake domain).
pub const PRICING_SHOP: &str = "shop-a.myshopify.com";
/// C1: the key the fake Pricing server accepts by default (a made-up value).
pub const PRICING_KEY: &str = "k-secret-9";
/// C1: the name of the fake Pricing store whose domain matches [`PRICING_SHOP`].
pub const PRICING_STORE_NAME: &str = "Dev store";

/// The research crate's fakes, registered as the app's research providers (R7·U1).
#[derive(Clone, Default)]
pub struct ResearchFakes {
    pub model: Arc<psm_research::fakes::FakeModel>,
    pub search: Arc<psm_research::fakes::FakeVisualSearch>,
    pub reader: Arc<psm_research::fakes::FakePageReader>,
    /// ID2: the illustrator's image-edit provider.
    pub image: Arc<psm_research::fakes::FakeImageEdit>,
    /// ID2: the illustrator's subject cut-out (fails until a test sets one).
    pub cutout: Arc<TestCutout>,
}

/// ID2: a cut-out a test can change while the app runs (`ResearchTestSeams.cutout`).
pub struct TestCutout(std::sync::Mutex<Arc<dyn psm_research::illustrate::cutout::Cutout>>);

impl Default for TestCutout {
    fn default() -> Self {
        Self(std::sync::Mutex::new(Arc::new(
            psm_research::illustrate::cutout::FakeCutout::failing("no cut-out set by the test"),
        )))
    }
}

impl TestCutout {
    pub fn set(&self, cutout: impl psm_research::illustrate::cutout::Cutout + 'static) {
        if let Ok(mut current) = self.0.lock() {
            *current = Arc::new(cutout);
        }
    }
}

impl psm_research::illustrate::cutout::Cutout for TestCutout {
    fn cut(
        &self,
        photo: &std::path::Path,
        hint: &psm_research::illustrate::choose::CutHint,
    ) -> std::result::Result<
        psm_research::illustrate::cutout::Cut,
        psm_research::illustrate::error::IllustrateError,
    > {
        let cutout =
            self.0.lock().map(|c| c.clone()).map_err(|e| {
                psm_research::illustrate::error::IllustrateError::Cutout(e.to_string())
            })?;
        cutout.cut(photo, hint)
    }
}

/// Distinctive research key values (they appear in no expected text).
pub const RESEARCH_MODEL_KEY: &str = "sk-psm-APP-model+key/31c7";
pub const RESEARCH_SEARCH_KEY: &str = "srch-psm-APP-key-8d02";

/// Research settings under which every prerequisite passes with the fakes: their ids, model
/// `m1` for every stage, a price of 0.001 USD per call for each, auto on, a 1 s quiet period.
pub fn research_test_settings() -> serde_json::Value {
    use psm_research::{
        domain::Stage,
        fakes::{FakeModel, FakePageReader, FakeVisualSearch},
    };
    let stages: serde_json::Map<String, serde_json::Value> = Stage::ALL
        .into_iter()
        .map(|stage| {
            let edge = match stage {
                Stage::Labels | Stage::Condition => 2048,
                _ => 1024,
            };
            (
                stage.as_str().to_owned(),
                serde_json::json!({"model": "m1", "effort": "low", "image_long_edge": edge}),
            )
        })
        .collect();
    serde_json::json!({
        "source_wait_seconds": 120,
        "trusted_sites": [],
        "web_search": true,
        "max_pages": 10,
        "stages": stages,
        "fill_keys": crate::fixtures::definitions::shop_definitions().into_iter().map(|d| d.key).collect::<Vec<_>>(),
        "max_cost_per_run": "0.50",
        "max_cost_per_day": "15",
        "prices": [
            {"provider": FakeModel::ID, "model": "m1", "unit": "input_token",
             "usd_per_million": "1", "fallback_call_usd": "0.001"},
            {"provider": FakeVisualSearch::ID, "model": "", "fallback_call_usd": "0.001"},
            {"provider": FakePageReader::ID, "model": "", "fallback_call_usd": "0.001"},
        ],
        "language": "English",
        "record_days": 30,
        "providers": {"model": FakeModel::ID, "visual_search": FakeVisualSearch::ID,
                      "page_reader": FakePageReader::ID},
    })
}

#[derive(Default)]
pub struct CollectingEventSink(pub std::sync::Mutex<Vec<AppEvent>>);
impl EventSink for CollectingEventSink {
    fn emit(&self, event: AppEvent) {
        self.0.lock().unwrap().push(event);
    }
}

impl TestApp {
    pub fn with_test_manifest(
        &self,
        manifest: psm_integrations::camera::support::manifest::Manifest,
    ) {
        psm_integrations::camera::support::with_test_manifest(&self.app.paths, manifest);
    }
    pub fn bundled_sidecar_path(&self) -> PathBuf {
        let source = std::env::var_os("CARGO_BIN_EXE_fake_sidecar")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::current_exe()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join("fake_sidecar")
            });
        let target = self.dir.path().join("bundled/camera-sidecar");
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(source, &target).unwrap();
        std::fs::create_dir_all(target.parent().unwrap().join("rec")).unwrap();
        std::fs::write(
            target.parent().unwrap().join("rec/behaviour.json"),
            "{\"version_sdk\":\"2.02.00\"}",
        )
        .unwrap();
        let plist = self.dir.path().join("entitlements.plist");
        std::fs::write(&plist, "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>com.apple.security.cs.disable-library-validation</key><true/></dict></plist>").unwrap();
        assert!(
            std::process::Command::new("codesign")
                .args([
                    "-s",
                    "-",
                    "--force",
                    "--options",
                    "runtime",
                    "--entitlements"
                ])
                .arg(&plist)
                .arg(&target)
                .status()
                .unwrap()
                .success()
        );
        psm_integrations::camera::support::with_test_bundled(&self.app.paths, target.clone());
        target
    }
    pub fn support_archive(&self, entries: &[(&str, &[u8])]) -> PathBuf {
        use std::io::Write;
        let path = self.dir.path().join(format!(
            "support-{}.zip",
            self.next_hook.fetch_add(1, Ordering::SeqCst)
        ));
        let file = std::fs::File::create(&path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        for (name, bytes) in entries {
            zip.start_file(
                format!("CrSDK_v2.02.00_Mac/external/crsdk/{name}"),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        path
    }
    pub fn camera_support_install(
        &mut self,
        archive: &Path,
        bundled: &Path,
    ) -> Result<psm_integrations::camera::support::InstalledSupport> {
        let support =
            psm_integrations::camera::support::sony::install(&self.app.paths, archive, bundled)?;
        self.app
            .camera_runtime
            .set_bundled_sidecar_path(bundled.to_path_buf());
        self.app.camera_runtime.support_changed();
        self.app.reopen()?;
        Ok(support)
    }
    /// File a camera delivery without taking it into the session's photo list yet.
    pub fn file_photo(&self, name: &str) -> Result<String> {
        use sha2::{Digest, Sha256};
        let bytes = name.as_bytes();
        let staged = self
            .capture_root()
            .join(".incoming")
            .join(format!(".{name}.part"));
        std::fs::create_dir_all(staged.parent().unwrap())?;
        std::fs::write(&staged, bytes)?;
        let hash = Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        self.ledger().delivery(psm_core::domain::camera::Delivery {
            camera_filename: name.into(),
            written_path: staged,
            sha256: hash,
            size: bytes.len() as u64,
            via: psm_core::domain::camera::Link::Wireless,
            completed_at: self.clock.now_ms(),
        })?;
        let final_path = self
            .ledger()
            .deliveries()?
            .last()
            .expect("delivery recorded")
            .final_path
            .clone();
        Ok(final_path)
    }
    /// Take a previously filed delivery into the photo list.
    pub fn take_in_photo(&self, final_path: &str) -> Result<()> {
        self.app.arrival.watcher_event(Path::new(final_path))?;
        self.tick(1_000)?;
        Ok(())
    }
    /// Deliver a camera file to the ledger, then let the watcher accept its final name.
    pub fn arrival_photo(&self, _session_id: i64, name: &str) -> Result<String> {
        let path = self.file_photo(name)?;
        self.take_in_photo(&path)?;
        Ok(path)
    }
    pub fn settings_set(&mut self, patch: &serde_json::Value) -> Result<serde_json::Value> {
        self.app.settings_set(patch)
    }
    pub fn items(&self) -> ItemsService<'_> {
        ItemsService::new(self.app.store.as_ref(), self.clock.as_ref())
    }
    pub fn sessions(&self) -> SessionsService<'_> {
        SessionsService::new(self.app.store.as_ref(), self.clock.as_ref())
            .with_editing(
                self.app.editing.as_ref(),
                self.app.health.as_ref(),
                &self.app.provision,
            )
            .with_develop(self.app.develop_service.as_ref())
            .with_camera(self.app.camera.as_ref())
            .with_follow(self.app.follow.as_ref())
            .with_events(self.app.events.as_ref())
    }
    /// "Take the camera back" over the app's camera runtime (P48).
    pub fn take_back(&self) -> psm_integrations::camera::direct::TakeBackService {
        self.app
            .camera_runtime
            .take_back()
            .expect("camera runtime bound")
    }
    /// The process-wide editor-launch gate (P48).
    pub fn launch_gate(
        &self,
    ) -> Arc<psm_integrations::editing::capture_one::launch_gate::LaunchGate> {
        self.app.launch_gate()
    }
    /// The user-lane `GatedScripting` (P48).
    pub fn user_lane(
        &self,
    ) -> Arc<dyn psm_integrations::editing::capture_one::scripting::CaptureOneScripting> {
        self.app.user_lane()
    }
    pub fn review(&self) -> ReviewService<'_> {
        ReviewService::new(
            self.app.store.as_ref(),
            self.clock.as_ref(),
            self.app.history.as_ref(),
        )
    }
    pub fn history(&self) -> HistoryService<'_> {
        HistoryService::new(
            self.app.store.as_ref(),
            self.clock.as_ref(),
            self.app.history.as_ref(),
        )
    }
    pub fn attributes<'a>(&'a self, integration: Option<&'a str>) -> AttributesService<'a> {
        AttributesService::new(self.app.store.as_ref(), self.clock.as_ref(), integration)
            .with_history(self.app.history.as_ref())
    }
    pub fn add_photo(&self, session_id: i64, raw: &str) -> Result<Photo> {
        let path = self.dir.path().join(raw);
        std::fs::write(&path, raw.as_bytes())?;
        self.app.store.photo_insert_or_get(NewPhoto {
            session_id,
            raw_path: path.to_string_lossy().into_owned(),
            raw_hash: Some(format!("hash-{raw}")),
            captured_at: Some(self.clock.now_ms()),
            source: PhotoSource::Capture,
            created_at: self.clock.now_ms(),
        })
    }
    pub fn mark_published(&self, session_id: i64) -> Result<()> {
        let conn = rusqlite::Connection::open(self.app.paths.db())
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        conn.execute(
            "UPDATE sessions SET published_at=?1,published_seq=change_seq WHERE id=?2",
            rusqlite::params![self.clock.now_ms(), session_id],
        )
        .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        Ok(())
    }
    pub fn store(&self) -> &dyn Store {
        self.app.store.as_ref()
    }
    pub fn composition(&self, photo_id: i64) -> Result<psm_core::domain::composition::Composition> {
        self.app.store.composition(photo_id)
    }
    pub fn new() -> Result<Self> {
        Self::create(false, false, "custom.damage_report", None, 0)
    }
    /// NE2·C8(b) (10K NS1): the app with no develop engine bound (`NoEngine`), as on a Mac
    /// where the platform's engine is not available.
    pub fn without_engine() -> Result<Self> {
        let mut app = Self::new()?;
        app.engine_bound = false;
        app.app.develop.set_engine(
            Arc::new(psm_core::ports::develop::NoEngine),
            Arc::new(psm_core::ports::develop::NoEngine),
        )?;
        Ok(app)
    }
    /// Binds the fake engine and analysis to the lane (again).
    pub fn bind_fake_engine(&mut self) -> Result<()> {
        self.engine_bound = true;
        self.app
            .develop
            .set_engine(self.fake_engine.clone(), self.fake_analysis.clone())
    }
    /// R7·U1: the wired app with research ready to run: a fake shop, the research fakes as its
    /// providers, both keys in `FakeSecrets`, [`research_test_settings`] saved, and a Details
    /// text field `custom.designer` research may write.
    pub fn with_research() -> Result<Self> {
        let app = Self::create_with_research(true, ResearchFakes::default())?;
        use psm_core::ports::secrets::SecretStore;
        app.secrets
            .set(psm_research::service::MODEL_ACCOUNT, RESEARCH_MODEL_KEY)?;
        app.secrets
            .set(psm_research::service::SEARCH_ACCOUNT, RESEARCH_SEARCH_KEY)?;
        app.set_research_settings(research_test_settings())?;
        app.research_fields(&["custom.designer"])?;
        Ok(app)
    }
    /// R8·U3: what [`Self::with_research`] does, with `commerce` as the app's shop adapter (in
    /// place of `FakeCommerce`, so `commerce` is `None`) and `providers` in the research seam (in
    /// place of the research fakes, so `research` is `None`). A restart reopens without
    /// `commerce`.
    pub fn with_research_using(
        commerce: Arc<dyn psm_core::ports::commerce::CommerceAdapter>,
        providers: psm_research::ports::Providers,
    ) -> Result<Self> {
        let app = Self::create_inner(
            true,
            false,
            "custom.damage_report",
            None,
            0,
            None,
            Some((commerce, providers)),
            None,
            false,
        )?;
        use psm_core::ports::secrets::SecretStore;
        app.secrets
            .set(psm_research::service::MODEL_ACCOUNT, RESEARCH_MODEL_KEY)?;
        app.secrets
            .set(psm_research::service::SEARCH_ACCOUNT, RESEARCH_SEARCH_KEY)?;
        app.set_research_settings(research_test_settings())?;
        app.research_fields(&["custom.designer"])?;
        Ok(app)
    }
    /// R7·U1: the wired app with the research fakes registered but nothing else: no shop
    /// integration, no key, no research settings (the core workflow without research).
    pub fn with_research_fakes_only() -> Result<Self> {
        Self::create_with_research(false, ResearchFakes::default())
    }
    fn create_with_research(shop: bool, fakes: ResearchFakes) -> Result<Self> {
        Self::create_full(true, shop, "custom.damage_report", None, 0, Some(fakes))
    }
    /// Writes the `research` slot of the settings file (read live by the engine).
    pub fn set_research_settings(&self, value: serde_json::Value) -> Result<()> {
        let mut settings = psm_infra::settings_file::Settings::open(&self.app.paths)?;
        settings.research = Some(value);
        psm_infra::settings_file::Settings::set(&self.app.paths, &settings)
    }
    /// The research fakes (`with_research…` apps only).
    pub fn research_fakes(&self) -> &ResearchFakes {
        self.research.as_ref().expect("research fakes registered")
    }
    pub fn with_fake_document() -> Result<Self> {
        Self::create(true, false, "custom.damage_report", None, 0)
    }
    /// NE20 (plan A10, master plan §4.9): the app as a fresh native install sees it, with
    /// Capture One absent: the camera sidecar (direct camera), the fake shop, the scripting fake
    /// failing every call (`fail_all`; calls are recorded), no Capture One document folder, exports
    /// in the test's folder and camera ports 0, written to a settings file without a
    /// `development` key. It opens with `run_startup` (the start-up work runs, A3).
    pub fn without_editing() -> Result<Self> {
        Self::create_inner(
            true,
            true,
            "custom.damage_report",
            Some(serde_json::json!({ "run_startup": true })),
            0,
            None,
            None,
            None,
            true,
        )
    }
    pub fn with_fake_shop() -> Result<Self> {
        Self::create(true, true, "custom.damage_report", None, 0)
    }
    pub fn with_fake_shop_key(key: &str) -> Result<Self> {
        Self::create(true, true, key, None, 0)
    }
    pub fn with_camera() -> Result<Self> {
        Self::with_camera_behaviour(serde_json::json!({}))
    }
    /// H4 (projection r0, L2): the camera sidecar together with the fake shop (`with_camera()`
    /// has no commerce integration, so every item there is `Local`, H6).
    pub fn with_camera_and_shop() -> Result<Self> {
        Self::create(
            true,
            true,
            "custom.damage_report",
            Some(serde_json::json!({})),
            0,
        )
    }
    pub fn with_camera_behaviour(behaviour: serde_json::Value) -> Result<Self> {
        Self::create(true, false, "custom.damage_report", Some(behaviour), 0)
    }
    /// A camera app whose fake sidecar replays `script` (P45 §The fake sidecar): JSON lines are
    /// printed (with `{capture_id}`/`{cmd_id}` from the last `capture` command), plus `sleep <ms>`,
    /// `await <cmd>`, `exit <code>`, `stderr <text>`; no `fake.started` line. The clock starts at
    /// `SCRIPT_EPOCH_MS` (P46 L1); after the script the fake runs `inject` lines.
    pub fn with_camera_script(script: &str) -> Result<Self> {
        Self::with_camera_script_cache_mode(script, true)
    }
    pub fn with_camera_script_running(script: &str) -> Result<Self> {
        Self::with_camera_script_running_and_delays(script, 0, 0)
    }
    pub fn with_camera_script_running_and_delays(
        script: &str,
        call_delay_ms: u64,
        document_info_delay_ms: u64,
    ) -> Result<Self> {
        Self::create(
            true,
            false,
            "custom.damage_report",
            Some(serde_json::json!({
                "script_text": script,
                "run_startup": true,
                "fake_call_delay_ms": call_delay_ms,
                "fake_document_info_delay_ms": document_info_delay_ms
            })),
            SCRIPT_EPOCH_MS,
        )
    }
    pub fn with_camera_script_no_cache(script: &str) -> Result<Self> {
        Self::with_camera_script_cache_mode(script, false)
    }
    fn with_camera_script_cache_mode(script: &str, cache_enabled: bool) -> Result<Self> {
        Self::create(
            true,
            false,
            "custom.damage_report",
            Some(
                serde_json::json!({ "script_text": script, "secret_cache_enabled": cache_enabled }),
            ),
            SCRIPT_EPOCH_MS,
        )
    }
    fn create(
        configure_document: bool,
        configure_shop: bool,
        condition_key: &str,
        sidecar: Option<serde_json::Value>,
        clock_start: i64,
    ) -> Result<Self> {
        Self::create_full(
            configure_document,
            configure_shop,
            condition_key,
            sidecar,
            clock_start,
            None,
        )
    }
    fn create_full(
        configure_document: bool,
        configure_shop: bool,
        condition_key: &str,
        sidecar: Option<serde_json::Value>,
        clock_start: i64,
        research: Option<ResearchFakes>,
    ) -> Result<Self> {
        Self::create_inner(
            configure_document,
            configure_shop,
            condition_key,
            sidecar,
            clock_start,
            research,
            None,
            None,
            false,
        )
    }
    /// `custom` (R8·U3): a commerce adapter opened in place of `FakeCommerce` and the providers
    /// registered in the research seam in place of the research fakes.
    #[allow(clippy::too_many_arguments)]
    fn create_inner(
        configure_document: bool,
        configure_shop: bool,
        condition_key: &str,
        sidecar: Option<serde_json::Value>,
        clock_start: i64,
        research: Option<ResearchFakes>,
        custom: Option<(
            Arc<dyn psm_core::ports::commerce::CommerceAdapter>,
            psm_research::ports::Providers,
        )>,
        pricing: Option<Arc<FakePricing>>,
        without_editing: bool,
    ) -> Result<Self> {
        let dir = tempfile::tempdir()?;
        let mut paths = AppPaths::for_dir(dir.path());
        paths.home = dir.path().to_path_buf();
        paths.create()?;
        let with_camera = sidecar.is_some();
        let mut secret_cache_enabled = true;
        let mut run_startup = false;
        let mut fake_call_delay_ms = 0;
        let mut fake_document_info_delay_ms = 0;
        if let Some(mut behaviour) = sidecar {
            psm_integrations::camera::support::with_test_manifest(
                &paths,
                psm_integrations::camera::support::manifest::Manifest {
                    version: "test".into(),
                    files: vec![],
                },
            );
            let support = paths.root.join("camera/sony/test");
            let rec = support.join("rec");
            std::fs::create_dir_all(&rec)?;
            // `with_camera_script`: the script file sits beside behaviour.json, both written
            // before the first spawn.
            if let Some(text) = behaviour
                .as_object_mut()
                .and_then(|o| o.remove("script_text"))
            {
                let script = rec.join("script.txt");
                std::fs::write(&script, text.as_str().unwrap_or_default())?;
                behaviour["script"] = serde_json::Value::String(script.to_string_lossy().into());
            }
            if let Some(enabled) = behaviour
                .as_object_mut()
                .and_then(|o| o.remove("secret_cache_enabled"))
                .and_then(|value| value.as_bool())
            {
                secret_cache_enabled = enabled;
            }
            if let Some(enabled) = behaviour
                .as_object_mut()
                .and_then(|o| o.remove("run_startup"))
                .and_then(|v| v.as_bool())
            {
                run_startup = enabled;
            }
            if let Some(delay) = behaviour
                .as_object_mut()
                .and_then(|o| o.remove("fake_call_delay_ms"))
                .and_then(|value| value.as_u64())
            {
                fake_call_delay_ms = delay;
            }
            if let Some(delay) = behaviour
                .as_object_mut()
                .and_then(|o| o.remove("fake_document_info_delay_ms"))
                .and_then(|value| value.as_u64())
            {
                fake_document_info_delay_ms = delay;
            }
            std::fs::write(
                rec.join("behaviour.json"),
                serde_json::to_vec(&behaviour).unwrap(),
            )?;
            // P70: a link to one shared copy, not a copy per test. macOS checks every newly
            // written program at its first start; with every phase's tests in one process, dozens
            // of fresh copies starting at once queued behind that check for minutes. The fake
            // reads its recording folder from the path it was started by (the link), so each
            // test keeps its own `rec/`.
            std::os::unix::fs::symlink(shared_fake_sidecar()?, support.join("camera-sidecar"))?;
        }
        let document_id = dir
            .path()
            .join("Capture One Session")
            .to_string_lossy()
            .into_owned();
        let capture_root = dir
            .path()
            .join("Capture One Session")
            .join("Capture")
            .to_string_lossy()
            .into_owned();
        // NE20 (plan A10): `without_editing` makes no Capture One document folder at all.
        if !without_editing {
            std::fs::create_dir_all(&document_id)?;
            std::fs::create_dir_all(&capture_root)?;
            std::fs::write(
                Path::new(&document_id).join("Capture One Session.cosessiondb"),
                b"",
            )?;
        }
        let mut settings = psm_infra::settings_file::Settings::open(&paths)?;
        if with_camera {
            settings.camera.receiver_port = 0;
            settings.camera.passive_port_start = 0;
            settings.camera.passive_port_end = 0;
        }
        if without_editing {
            // NE20 (plan A10): exports in the test's folder, camera ports 0, no `development` key
            // (so the default, native, is what a fresh install reads).
            settings.export_folder = dir.path().join("Export").to_string_lossy().into_owned();
            let mut value = serde_json::to_value(&settings)
                .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
            if let Some(object) = value.as_object_mut() {
                object.remove("development");
            }
            std::fs::write(
                paths.settings(),
                serde_json::to_vec(&value)
                    .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?,
            )?;
        } else {
            // NE20 (plan A1): the suites written before N18 run with Capture One as the source.
            settings.development.source = psm_core::domain::develop::DevelopSource::CaptureOne;
            if !configure_document {
                std::fs::write(
                    paths.settings(),
                    serde_json::to_vec(&settings)
                        .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?,
                )?;
            }
        }
        if configure_document && !without_editing {
            settings.document_id = Some(document_id.clone());
            // Exports stay inside the test's temporary directory, never under ~/Pictures.
            settings.export_folder = dir.path().join("Export").to_string_lossy().into_owned();
            std::fs::write(
                paths.settings(),
                serde_json::to_vec(&settings)
                    .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?,
            )?;
        }
        if let Some(pricing) = &pricing {
            // C1: the conversations adapter talks to the fake; with a shop, the integration block
            // names the connected shop (`with_fake_shop` writes none, so the shop would be none).
            psm_integrations::conversations::with_test_conversations(&paths, pricing.clone());
            if configure_shop {
                let mut settings = psm_infra::settings_file::Settings::open(&paths)?;
                settings.integration = Some(serde_json::json!({
                    "kind": "shopify",
                    "shop_domain": PRICING_SHOP,
                    "client_id": "fake-client-id",
                    "client_secret": "fake-client-secret-c1",
                }));
                psm_infra::settings_file::Settings::set(&paths, &settings)?;
            }
        }
        let fake = Arc::new(FakeCaptureOneScripting::new(document_id, capture_root));
        {
            let mut state = fake.state.lock().unwrap();
            state.call_delay_ms = fake_call_delay_ms;
            state.delay_document_info_ms = fake_document_info_delay_ms;
        }
        if without_editing {
            // NE20 (master plan §4.9): every script fails (calls are still recorded).
            fake.state.lock().unwrap().fail_all = true;
        }
        let clock = Arc::new(ManualClock::new(clock_start));
        fake.set_clock(clock.clone());
        let seam_providers = match (&custom, &research) {
            (Some((_, providers)), _) => Some(providers.clone()),
            (None, Some(fakes)) => Some(psm_research::ports::Providers {
                image: Some(fakes.image.clone()),
                model: Some(fakes.model.clone()),
                search: Some(fakes.search.clone()),
                reader: Some(fakes.reader.clone()),
            }),
            (None, None) => None,
        };
        if let Some(providers) = seam_providers {
            // P70 hazard: the wait between attempts moves the manual clock, never real time.
            let wait_clock = clock.clone();
            psm_integrations::with_test_research(
                &paths,
                psm_integrations::ResearchTestSeams {
                    providers,
                    wait: Arc::new(move |ms| {
                        wait_clock.advance(i64::try_from(ms).unwrap_or(i64::MAX))
                    }),
                    cutout: research.as_ref().map(|fakes| {
                        fakes.cutout.clone() as Arc<dyn psm_research::illustrate::cutout::Cutout>
                    }),
                },
            );
        }
        let trash = Arc::new(FakeTrash::new(dir.path().join("Trash")));
        psm_integrations::with_test_trash(&paths, trash.clone());
        // L3: the label files live under the test's folder (its home is the temporary folder).
        let label_files = Arc::new(FakeLabelFiles::new(
            paths.root.join("previews"),
            paths.home.join(psm_integrations::labels::LABELS_FOLDER),
        ));
        psm_integrations::labels::with_test_label_files(&paths, label_files.clone());
        let secrets = Arc::new(FakeSecrets::default());
        if !secret_cache_enabled {
            secrets.disable_cache();
        }
        use psm_core::ports::secrets::SecretStore;
        secrets.set("access-auth-user", "u name")?;
        secrets.set("access-auth-password", "p/w")?;
        secrets.set("ftp-password", "ftp-pw-unique-1")?;
        let commerce = configure_shop.then(|| {
            Arc::new(FakeCommerce::with_condition_key(
                clock.clone(),
                condition_key,
            ))
        });
        let opened_commerce = match &custom {
            Some((adapter, _)) => Some(adapter.clone()),
            None => commerce
                .as_ref()
                .map(|c| c.clone() as Arc<dyn psm_core::ports::commerce::CommerceAdapter>),
        };
        let app = App::open_with_adapter(
            paths,
            fake.clone(),
            clock.clone(),
            run_startup,
            opened_commerce,
            secrets.clone(),
        )?;
        let fake_engine = Arc::new(FakeDevelopEngine::default());
        let fake_analysis = Arc::new(FakeAnalysis::default());
        app.develop
            .set_engine(fake_engine.clone(), fake_analysis.clone())?;
        let develop = TestDevelop::new(app.develop.clone());
        let events = Arc::new(CollectingEventSink::default());
        app.events.set_target(events.clone());
        let fake_processes = Arc::new(FakeProcessList::default());
        let fake_sleep = Arc::new(FakeSleepInhibitor::default());
        app.camera_runtime.set_process_list(fake_processes.clone());
        app.camera_runtime.set_sleep_inhibitor(fake_sleep.clone());
        roomy_disk(&app);
        Ok(Self {
            dir,
            app,
            fake_engine,
            fake_analysis,
            develop,
            engine_bound: true,
            clock,
            fake,
            events,
            commerce,
            secrets,
            fake_processes,
            fake_sleep,
            research,
            trash,
            pricing,
            manager: None,
            label_files,
            next_hook: AtomicU64::new(1),
            outbox_paused: std::sync::atomic::AtomicBool::new(false),
        })
    }
    /// C1: the wired app with a fake shop on [`PRICING_SHOP`] and the fake Pricing server, which
    /// accepts [`PRICING_KEY`] and has one store, [`PRICING_STORE_NAME`] on `Shop-A.myshopify.com`
    /// (≈ the shop). No key is saved.
    pub fn with_pricing() -> Result<Self> {
        Self::create_inner(
            true,
            true,
            "custom.damage_report",
            None,
            0,
            None,
            None,
            Some(Self::fake_pricing_server()),
            false,
        )
    }
    /// MG1 (master plan §4.8): the wired app with the fake shop (as [`Self::with_pricing`]) and
    /// the fake Manager behind the Manager adapter: it accepts
    /// [`crate::fake_manager::MANAGER_KEY`]; no key is saved and `settings.json` has no
    /// `work_tracker` slot. The app is reopened once so the fake is the transport from the start.
    pub fn with_manager() -> Result<Self> {
        let fake = Arc::new(FakeManager::default());
        Self::with_shared_manager(fake)
    }
    /// A separate Mac/database sharing one Manager's activity model.
    pub fn with_shared_manager(fake: Arc<FakeManager>) -> Result<Self> {
        let mut app = Self::with_fake_shop()?;
        psm_integrations::work::with_test_manager(&app.app.paths, fake.clone());
        app.manager = Some(fake);
        app.kill_and_restart()?;
        Ok(app)
    }
    /// MG9 (live check): [`Self::with_fake_shop`] with `transport` behind the Manager adapter
    /// (the live run passes the real `ReqwestManager` behind its host guard); capture and commerce
    /// stay fake. No key is saved; reopened once so the transport is used from the start.
    pub fn with_manager_transport(
        transport: Arc<dyn psm_integrations::work::manager::transport::ManagerHttp>,
    ) -> Result<Self> {
        let mut app = Self::with_fake_shop()?;
        psm_integrations::work::with_test_manager(&app.app.paths, transport);
        app.kill_and_restart()?;
        Ok(app)
    }
    /// MG7: [`TestApp::tick`] stops ticking the completion outbox (its rows stay as committed).
    pub fn pause_outbox(&self) {
        self.outbox_paused.store(true, Ordering::SeqCst);
    }
    /// MG7: [`TestApp::tick`] ticks the completion outbox again.
    pub fn resume_outbox(&self) {
        self.outbox_paused.store(false, Ordering::SeqCst);
    }
    /// MG1: the fake Manager (`with_manager` apps only).
    pub fn fake_manager(&self) -> &FakeManager {
        self.manager.as_deref().expect("fake Manager configured")
    }
    /// C1: [`Self::with_pricing`] without a commerce integration (the connected shop is none).
    pub fn with_pricing_no_shop() -> Result<Self> {
        Self::create_inner(
            true,
            false,
            "custom.damage_report",
            None,
            0,
            None,
            None,
            Some(Self::fake_pricing_server()),
            false,
        )
    }
    fn fake_pricing_server() -> Arc<FakePricing> {
        let pricing = Arc::new(FakePricing::new());
        pricing.accept_key(PRICING_KEY);
        pricing.add_store(PRICING_STORE_NAME, "Shop-A.myshopify.com");
        pricing
    }
    /// C1: the fake Pricing server (`with_pricing…` apps only).
    pub fn fake_pricing(&self) -> &FakePricing {
        self.pricing.as_deref().expect("fake Pricing configured")
    }
    /// L3: the fake label files of this app.
    pub fn label_files(&self) -> &FakeLabelFiles {
        &self.label_files
    }
    pub fn fake_shop(&self) -> &FakeCommerce {
        self.commerce.as_deref().expect("fake commerce configured")
    }
    /// H1: the app's remote items service (its background thread never runs in tests: they
    /// call `run_pending` themselves).
    pub fn remote(&self) -> &psm_core::services::remote::RemoteItems {
        self.app.remote.as_ref()
    }
    pub fn kill_and_restart(&mut self) -> Result<()> {
        self.restart(false)
    }
    pub fn restart_with_startup(&mut self) -> Result<()> {
        self.restart(true)
    }
    fn restart(&mut self, run_startup: bool) -> Result<()> {
        let paths = self.app.paths.clone();
        let next = App::open_with_adapter(
            paths,
            self.fake.clone(),
            self.clock.clone(),
            run_startup,
            self.commerce
                .as_ref()
                .map(|c| c.clone() as Arc<dyn psm_core::ports::commerce::CommerceAdapter>),
            self.secrets.clone(),
        )?;
        if self.engine_bound {
            next.develop
                .set_engine(self.fake_engine.clone(), self.fake_analysis.clone())?;
        }
        self.develop = self.develop.rebind(next.develop.clone());
        self.app_seams(&next);
        let old = std::mem::replace(&mut self.app, next);
        drop(old);
        self.app.events.set_target(self.events.clone());
        Ok(())
    }
    fn app_seams(&self, app: &App) {
        app.camera_runtime
            .set_process_list(self.fake_processes.clone());
        app.camera_runtime
            .set_sleep_inhibitor(self.fake_sleep.clone());
        roomy_disk(app);
    }
    pub fn deliver_hook(&self, json: &str) -> Result<()> {
        let id = self.next_hook.fetch_add(1, Ordering::Relaxed);
        self.app
            .spool
            .write_for_test(&format!("{id:016}-test.json"), json)?;
        self.app
            .spool
            .drain(self.app.store.as_ref(), self.clock.as_ref())
    }
    pub fn fake_c1(&self) -> &FakeCaptureOneScripting {
        &self.fake
    }
    pub fn tick(&self, ms: i64) -> Result<usize> {
        self.clock.advance(ms);
        self.app.arrival.tick()?;
        self.app.follow.tick()?;
        let count = self.app.jobs.tick(self.clock.now_ms())?;
        // Output renders before publish steps, so a publish sees its export done in the same tick.
        let count = count + self.app.render_jobs.tick(self.clock.now_ms())?;
        let count = count + self.app.publish_jobs.tick(self.clock.now_ms())?;
        // NE2: the develop lane serves what is waiting (its own thread does this in the app).
        while self.app.develop.pump()? {}
        self.app.previews.tick()?;
        // R7·U1: one turn of the research runner (skipped while another thread is in one).
        self.app.research_tick(self.clock.now_ms())?;
        self.app.camera_runtime.tick(self.clock.mono());
        // MG3 (master plan §4.8): the work service's activity lane…
        self.app.work.tick()?;
        // …and MG7's outbox lane (after it: a completion leaves after the `set` its commit
        // caused, as two lanes would usually order them).
        if !self.outbox_paused.load(Ordering::SeqCst) {
            self.app.work.outbox_tick()?;
        }
        Ok(count)
    }
    pub fn camera_runtime(&self) -> Arc<psm_integrations::camera::runtime::CameraRuntime> {
        self.app.camera_runtime.clone()
    }
    pub fn live_hub(&self) -> Arc<psm_core::services::live_view::LiveViewHub> {
        self.app.camera_runtime.live_hub()
    }
    pub fn inject_sidecar_directive(&self, directive: &str) -> Result<()> {
        self.inject_line(directive)
    }
    /// `CameraService::capture` over the app's camera provider.
    pub fn capture(&self) -> Result<psm_core::domain::camera::CaptureId> {
        psm_core::services::camera::CameraService::new(
            self.app.camera.as_ref(),
            self.app.health.as_ref(),
        )
        .capture()
    }
    /// `CameraService::status` over the app's camera provider.
    pub fn camera_status(&self) -> Result<psm_core::domain::camera::CameraStatus> {
        psm_core::services::camera::CameraService::new(
            self.app.camera.as_ref(),
            self.app.health.as_ref(),
        )
        .status()
    }
    fn inject_line(&self, line: &str) -> Result<()> {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.app.paths.root.join("camera/sony/test/rec/inject.txt"))?;
        file.write_all(format!("{line}\n").as_bytes())?;
        Ok(())
    }
    /// Has the fake sidecar print `{timestamp: <clock now>, source: "sdk", event, ..fields}`
    /// (after its script ended; P46 L14). The stamp is the test clock, never wall time.
    pub fn inject(&self, event: &str, fields: serde_json::Value) -> Result<()> {
        self.inject_line(&self.inject_text(event, fields))
    }
    /// Several injected lines in one write (the fake prints them back to back).
    pub fn inject_all(&self, lines: &[(&str, serde_json::Value)]) -> Result<()> {
        let text: Vec<String> = lines
            .iter()
            .map(|(event, fields)| self.inject_text(event, fields.clone()))
            .collect();
        self.inject_line(&text.join("\n"))
    }
    fn inject_text(&self, event: &str, fields: serde_json::Value) -> String {
        let stamp = chrono::DateTime::from_timestamp_millis(self.clock.now_ms())
            .expect("clock in range")
            .format("%Y-%m-%dT%H:%M:%S%.3fZ")
            .to_string();
        let mut line = serde_json::json!({ "timestamp": stamp, "source": "sdk", "event": event });
        if let (Some(line), Some(fields)) = (line.as_object_mut(), fields.as_object()) {
            for (k, v) in fields {
                line.insert(k.clone(), v.clone());
            }
        }
        line.to_string()
    }
    /// Has the fake sidecar exit with `code`.
    pub fn inject_exit(&self, code: i32) -> Result<()> {
        self.inject_line(&format!("exit {code}"))
    }
    /// The Save-to-PC staging folder (`--save-dir`): `<capture root>/.incoming/sdk-<run id>`.
    pub fn staging_dir(&self) -> PathBuf {
        self.capture_root()
            .join(".incoming")
            .join(format!("sdk-{}", self.app.camera_runtime.run_id()))
    }
    /// Writes `bytes` to `staging_dir()/<name>` and injects its `sdk.download.completed`.
    pub fn sdk_download(&self, name: &str, bytes: &[u8]) -> Result<PathBuf> {
        let path = self.staging_dir().join(name);
        std::fs::create_dir_all(self.staging_dir())?;
        std::fs::write(&path, bytes)?;
        self.inject(
            "sdk.download.completed",
            serde_json::json!({
                "filename": path.to_string_lossy(),
                "size_bytes": bytes.len(),
                "success": true,
                "transport": "usb",
            }),
        )?;
        Ok(path)
    }
    /// The events the sidecar client delivered (the runtime's ring buffer).
    pub fn sidecar_events(&self) -> Vec<psm_integrations::camera::sidecar::protocol::Stamped> {
        self.app.camera_runtime.sidecar_events()
    }
    pub fn receiver_port(&self) -> u16 {
        self.app
            .camera_runtime
            .receiver_port()
            .expect("receiver running")
    }
    pub fn ftp(&self) -> FtpClient {
        let mut c = FtpClient::connect(self.receiver_port()).unwrap();
        assert!(
            c.login("sessionmanager", "ftp-pw-unique-1")
                .unwrap()
                .starts_with("230")
        );
        c
    }
    /// The capture ledger of the current binding (re-fetch after a restart or a settings save).
    pub fn ledger(&self) -> Arc<psm_core::services::camera_ledger::LedgerService> {
        self.app.camera_runtime.ledger().expect("ledger bound")
    }
    /// The ledger's `pending` and `done` delivery rows, as the deliveries that produced them.
    pub fn deliveries(&self) -> Vec<psm_core::domain::camera::Delivery> {
        self.ledger()
            .deliveries()
            .unwrap()
            .into_iter()
            .map(|row| psm_core::domain::camera::Delivery {
                camera_filename: row.camera_filename,
                written_path: PathBuf::from(row.written_path),
                sha256: row.sha256,
                size: row.size,
                via: row.via,
                completed_at: row.completed_at,
            })
            .collect()
    }
    /// The next rename the ledger attempts fails with an I/O error (not `EEXIST`); later ones
    /// use the real `CameraFiles`.
    pub fn ledger_fs_fail_next_rename(&self) {
        self.app
            .camera_runtime
            .set_delivery_fs(Arc::new(FailNextRename::default()));
    }
    /// Fixture write (no input path sets it in 10E): the exposure's expected file count.
    pub fn set_expected_files(&self, exposure_id: i64, n: u32) -> Result<()> {
        let conn = rusqlite::Connection::open(self.app.paths.db())
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        conn.execute(
            "UPDATE camera_exposures SET expected_files=?2 WHERE id=?1",
            rusqlite::params![exposure_id, n],
        )
        .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        Ok(())
    }
    /// The root new files are filed under: the Capture One document's `Capture` folder, or (NE20)
    /// the app-owned capture root, created, while Capture One is not in the app's path.
    pub fn capture_root(&self) -> PathBuf {
        if !self.app.editing_needed {
            let root = self.app.settings.effective_capture_root(&self.app.paths);
            std::fs::create_dir_all(&root).unwrap();
            return std::fs::canonicalize(root).unwrap();
        }
        std::fs::canonicalize(
            self.app
                .settings
                .effective_document_id(&self.app.paths)
                .join("Capture"),
        )
        .unwrap()
    }
    pub fn set_fake_sidecar_behaviour(&self, behaviour: serde_json::Value) -> Result<()> {
        std::fs::write(
            self.app
                .paths
                .root
                .join("camera/sony/test/rec/behaviour.json"),
            serde_json::to_vec(&behaviour).unwrap(),
        )?;
        Ok(())
    }
    pub fn fake_sidecar_recording(&self) -> Recording {
        let rec = self.app.paths.root.join("camera/sony/test/rec");
        let lines = |name: &str| {
            std::fs::read_to_string(rec.join(name))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let pids: Vec<u32> = lines("pids")
            .iter()
            .filter_map(|s| s.parse().ok())
            .collect();
        Recording {
            argv: pids
                .iter()
                .map(|p| {
                    serde_json::from_slice(
                        &std::fs::read(rec.join(format!("argv.{p}.json"))).unwrap_or_default(),
                    )
                    .unwrap_or_default()
                })
                .collect(),
            env: pids
                .iter()
                .map(|p| {
                    serde_json::from_slice(
                        &std::fs::read(rec.join(format!("env.{p}.json"))).unwrap_or_default(),
                    )
                    .unwrap_or_default()
                })
                .collect(),
            stdin: lines("stdin.log")
                .iter()
                .filter_map(|s| {
                    s.split_once(' ')
                        .and_then(|(p, l)| Some((p.parse().ok()?, l.to_owned())))
                })
                .collect(),
            exits: lines("exits")
                .iter()
                .filter_map(|s| {
                    s.split_once(' ')
                        .and_then(|(p, c)| Some((p.parse().ok()?, c.parse().ok()?)))
                })
                .collect(),
            pids,
        }
    }
    pub fn focus(&self) -> Result<()> {
        self.app.previews.on_focus()
    }
    pub fn complete_render(&self, job_id: &str) -> Result<PathBuf> {
        self.complete_render_with(job_id, &FakeCaptureOneScripting::output_bytes(job_id))
    }
    pub fn complete_render_with(&self, job_id: &str, bytes: &[u8]) -> Result<PathBuf> {
        self.complete_render_as(job_id, bytes, "jpg")
    }
    /// Completes master render `job_id` with `master` written as Capture One's TIFF output.
    pub fn complete_master_render(
        &self,
        job_id: &str,
        master: &crate::fixtures::synthetic_master::SyntheticMaster,
    ) -> Result<PathBuf> {
        self.complete_render_as(job_id, &master.bytes(), "tif")
    }
    /// Completes master render `job_id` with `bytes` as Capture One's TIFF output (P69: the
    /// 8-bit master, `SyntheticMaster::bytes_8bit`).
    pub fn complete_master_render_bytes(&self, job_id: &str, bytes: &[u8]) -> Result<PathBuf> {
        self.complete_render_as(job_id, bytes, "tif")
    }
    /// Whether `job_id` was issued with the master recipe of this app's settings.
    pub fn is_master_job(&self, job_id: &str) -> bool {
        self.fake
            .state
            .lock()
            .unwrap()
            .issued
            .iter()
            .any(|(job, _, recipe)| job == job_id && *recipe == self.app.settings.master_recipe)
    }
    /// Completes preview render `job_id` as Capture One does with the app's `PSM Preview` recipe:
    /// the JPEG in `<document>/Output/_session_manager/` (10C; P61).
    pub fn complete_preview_export(&self, job_id: &str) -> Result<PathBuf> {
        let dir = self
            .app
            .settings
            .effective_document_id(&self.app.paths)
            .join("Output/_session_manager");
        self.complete_render_in(
            job_id,
            &FakeCaptureOneScripting::output_bytes(job_id),
            "jpg",
            &dir,
        )
    }
    fn complete_render_as(&self, job_id: &str, bytes: &[u8], extension: &str) -> Result<PathBuf> {
        self.complete_render_in(job_id, bytes, extension, &self.dir.path().join("Output"))
    }
    fn complete_render_in(
        &self,
        job_id: &str,
        bytes: &[u8],
        extension: &str,
        dir: &Path,
    ) -> Result<PathBuf> {
        let entry = self
            .app
            .editing
            .render_completion(job_id)
            .ok_or_else(|| psm_core::Error::NotFound(job_id.into()))?;
        // Named as the fake Capture One names it (P56: "add suffix" when configured); the hook
        // reports what Capture One reports.
        let (output, reported) = self.fake.write_output(
            &entry.raw,
            dir,
            extension,
            bytes,
            std::time::UNIX_EPOCH
                + std::time::Duration::from_millis(self.clock.now_ms().max(0) as u64),
        )?;
        self.deliver_hook(&serde_json::json!({"hook":"processing_done","job":job_id,"raw":entry.raw,"outputs":[reported]}).to_string())?;
        Ok(output)
    }
    /// Completes every render still in flight (in issue order), including renders the adapter
    /// queued behind a busy base name and issued as earlier ones finished: a master job gets a
    /// 600×400 solid synthetic master, a preview the stub JPEG. Returns the job ids.
    pub fn complete_all_renders(&self) -> Result<Vec<String>> {
        let mut completed = Vec::new();
        loop {
            let open: Vec<String> = self
                .fake
                .state
                .lock()
                .unwrap()
                .issued
                .iter()
                .map(|(job, _, _)| job.clone())
                .filter(|job| self.app.editing.render_completion(job).is_some())
                .collect();
            if open.is_empty() {
                return Ok(completed);
            }
            for job in open {
                if self.is_master_job(&job) {
                    self.complete_master_render(
                        &job,
                        &crate::fixtures::synthetic_master::SyntheticMaster::solid(
                            600,
                            400,
                            crate::fixtures::synthetic_master::PAPER,
                        ),
                    )?;
                } else {
                    self.complete_render(&job)?;
                }
                completed.push(job);
            }
        }
    }
    /// Decodes an image file (an exported output) to 8-bit RGB.
    pub fn decode(&self, path: &Path) -> Result<image::RgbImage> {
        image::open(path)
            .map(|img| img.to_rgb8())
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))
    }
    /// `outputs/<pk[0..2]>/<pk>/` of the RAW (the output cache).
    pub fn outputs_dir(&self, raw: &str) -> PathBuf {
        self.media_dir("outputs", raw)
    }
    /// `masters/<pk[0..2]>/<pk>/` of the RAW (the master cache).
    pub fn masters_dir(&self, raw: &str) -> PathBuf {
        self.media_dir("masters", raw)
    }
    fn media_dir(&self, kind: &str, raw: &str) -> PathBuf {
        let key = psm_core::mechanisms::arrival::path_key(raw);
        self.app.paths.root.join(kind).join(&key[..2]).join(key)
    }
    /// `<export folder>` from the settings of this app (inside the test's temporary directory).
    pub fn export_root(&self) -> PathBuf {
        PathBuf::from(&self.app.settings.export_folder)
    }
    pub fn write_sidecar(&self, raw: &str, mtime: SystemTime) -> Result<PathBuf> {
        let raw = Path::new(raw);
        let folder = raw.parent().unwrap().join("CaptureOne/Settings1680");
        std::fs::create_dir_all(&folder)?;
        let path = folder.join(format!(
            "{}.cos",
            raw.file_name().unwrap().to_string_lossy()
        ));
        std::fs::write(&path, b"settings")?;
        std::fs::File::options()
            .write(true)
            .open(&path)?
            .set_times(std::fs::FileTimes::new().set_modified(mtime))?;
        Ok(path)
    }
    pub fn watcher_event(&self, path: &std::path::Path) -> Result<()> {
        self.app.arrival.watcher_event(path)
    }
    pub fn scan(&self) -> Result<()> {
        self.app.arrival.scan()
    }
}

/// The master-render disk guard (P56 C3(d)) sees plenty of space unless a test says otherwise, so no
/// test depends on the free space of the machine it runs on.
fn roomy_disk(app: &App) {
    app.disk_space().set(Arc::new(|_: &Path| {
        Ok(psm_infra::disk::FreeSpace {
            available_bytes: 1 << 50,
            disk: "the test disk".into(),
        })
    }));
}

/// The fake sidecar program every camera test links to (P70): one executable copy of the built
/// `fake_sidecar`, beside it in the target folder and named by its content hash, so it is written
/// (and checked by macOS at its first start) once per build of the fake, not once per test. The
/// copy is written under a temporary name and renamed into place, so concurrent test processes
/// never see a half-written file.
fn shared_fake_sidecar() -> std::io::Result<PathBuf> {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::PermissionsExt;
    static SHARED: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    if let Some(path) = SHARED.get() {
        return Ok(path.clone());
    }
    let source = std::env::var_os("CARGO_BIN_EXE_fake_sidecar")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let exe = std::env::current_exe().expect("test exe");
            exe.parent().unwrap().parent().unwrap().join("fake_sidecar")
        });
    let bytes = std::fs::read(&source)?;
    let digest: String = Sha256::digest(&bytes)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let folder = source
        .parent()
        .expect("fake_sidecar folder")
        .join("psm-testkit");
    std::fs::create_dir_all(&folder)?;
    let shared = folder.join(format!("camera-sidecar-{digest}"));
    if !shared.is_file() {
        let temp = folder.join(format!(
            ".camera-sidecar-{digest}.{}.{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::write(&temp, &bytes)?;
        std::fs::set_permissions(&temp, std::fs::Permissions::from_mode(0o755))?;
        std::fs::rename(&temp, &shared)?;
    }
    Ok(SHARED.get_or_init(|| shared).clone())
}

/// `CameraFiles` whose first `rename_exclusive` fails like a non-APFS volume would (`ENOTSUP`).
#[derive(Default)]
pub struct FailNextRename {
    failed: std::sync::atomic::AtomicBool,
}
impl psm_core::ports::camera::DeliveryFs for FailNextRename {
    fn rename_exclusive(
        &self,
        from: &Path,
        to: &Path,
    ) -> Result<psm_core::ports::camera::RenameOutcome> {
        if !self.failed.swap(true, Ordering::SeqCst) {
            return Err(std::io::Error::from_raw_os_error(libc::ENOTSUP).into());
        }
        psm_infra::camera_files::CameraFiles.rename_exclusive(from, to)
    }
    fn create_dir_all(&self, dir: &Path) -> Result<()> {
        psm_infra::camera_files::CameraFiles.create_dir_all(dir)
    }
    fn file_size(&self, path: &Path) -> Result<u64> {
        psm_infra::camera_files::CameraFiles.file_size(path)
    }
}

pub struct Recording {
    pub pids: Vec<u32>,
    pub argv: Vec<Vec<String>>,
    pub env: Vec<std::collections::HashMap<String, String>>,
    pub stdin: Vec<(u32, String)>,
    pub exits: Vec<(u32, i32)>,
}

impl TestApp {
    pub fn insert_publish_item(
        &self,
        session_id: i64,
        step: &str,
        confirmed_at: i64,
        failed_step: Option<&str>,
    ) -> Result<()> {
        let conn = rusqlite::Connection::open(self.app.paths.db())
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        conn.execute("INSERT INTO publish_runs(integration,created_at,confirmed_at,confirmed_summary) VALUES ('test',?1,?1,'test')", [confirmed_at])
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        let run_id = conn.last_insert_rowid();
        conn.execute("INSERT INTO publish_items(run_id,session_id,create_item,step,failed_step) VALUES (?1,?2,0,?3,?4)", rusqlite::params![run_id,session_id,step,failed_step])
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        Ok(())
    }
}

impl TestApp {
    /// Inserts a `publish_runs` row committed with `confirmed_at` = now and returns the mutation
    /// token built from it by the one public constructor (07A MC-10).
    pub fn confirmed_run(&self) -> Result<psm_core::domain::publish::ConfirmedRun> {
        let conn = rusqlite::Connection::open(self.app.paths.db())
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        conn.execute(
            "INSERT INTO publish_runs(integration,created_at,confirmed_at,confirmed_summary) VALUES ('shopify',?1,?1,'test run')",
            [self.clock.now_ms()],
        )
        .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        psm_core::domain::publish::ConfirmedRun::from_persisted(
            self.store(),
            conn.last_insert_rowid(),
        )
    }
}

/// The integration name research fixtures use: the definitions `publish` reads (R5).
pub const RESEARCH_INTEGRATION: &str = "shopify";

impl TestApp {
    /// R5: text fields `keys` (Details step) of the integration [`RESEARCH_INTEGRATION`], added
    /// to its definitions. With a fake shop they are the shop's definitions, read by a schema
    /// refresh (so a publish writes them); without one they are imported directly.
    pub fn research_fields(&self, keys: &[&str]) -> Result<()> {
        use psm_core::domain::{
            attribute::{AttributeGroup, CoreType, Definition},
            publish::DefinitionLink,
        };
        let definition = |key: &str| Definition {
            integration: RESEARCH_INTEGRATION.into(),
            key: key.into(),
            label: key.into(),
            core_type: CoreType::Text,
            choices: Vec::new(),
            validations: serde_json::json!({}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        };
        let service = AttributesService::new(
            self.app.store.as_ref(),
            self.clock.as_ref(),
            Some(RESEARCH_INTEGRATION),
        );
        if let Some(shop) = &self.commerce {
            {
                let mut state = shop.state.lock().unwrap();
                for key in keys {
                    if !state.definitions.iter().any(|(d, _)| d.key == *key) {
                        state.definitions.push((
                            definition(key),
                            DefinitionLink {
                                platform_type: "single_line_text_field".into(),
                                platform_meta: serde_json::json!({}),
                            },
                        ));
                    }
                }
            }
            return service.refresh_schema(shop.as_ref());
        }
        let mut all = Vec::new();
        self.app.store.transaction(&mut |tx| {
            all = tx.attribute_definitions(RESEARCH_INTEGRATION)?;
            Ok(())
        })?;
        for key in keys {
            if !all.iter().any(|d| d.key == *key) {
                all.push(definition(key));
            }
        }
        service.import_definitions(RESEARCH_INTEGRATION, all)
    }

    /// R5: one research suggestion through the research write path
    /// (`psm_research::writes::suggest`, MC-A1), with a fixed reason and source.
    pub fn research_suggest(
        &self,
        item_id: i64,
        key: &str,
        value: &str,
        confidence: psm_core::domain::attribute::AiConfidence,
    ) -> Result<psm_research::writes::WriteOutcome> {
        psm_research::writes::suggest(
            self.app.store.as_ref(),
            self.clock.as_ref(),
            Some(RESEARCH_INTEGRATION),
            item_id,
            key,
            &serde_json::Value::String(value.into()),
            confidence,
            Some("fixture reason"),
            &["https://example.com/listing".to_owned()],
        )
    }

    /// R5: a conflict on `key` (MC-A1): a `default` row holding `prior` (written directly, no
    /// undo step), then research's suggestion `suggestion` over it, which keeps the default as
    /// the row's `ai_prior`.
    pub fn research_conflict(
        &self,
        item_id: i64,
        key: &str,
        prior: &str,
        suggestion: &str,
        confidence: psm_core::domain::attribute::AiConfidence,
    ) -> Result<()> {
        use psm_core::domain::attribute::{Provenance, Value};
        let now = self.clock.now_ms();
        self.app.store.transaction(&mut |tx| {
            tx.put_attribute_value(&Value {
                item_id,
                key: key.into(),
                value: serde_json::Value::String(prior.into()).to_string(),
                valid: true,
                provenance: Provenance::Default,
                ai_confidence: None,
                ai_status: None,
                ai_reason: None,
                ai_sources: None,
                ai_prior: None,
                ai_evidence: None,
                updated_at: now,
            })
        })?;
        match self.research_suggest(item_id, key, suggestion, confidence)? {
            psm_research::writes::WriteOutcome::Written(_) => Ok(()),
            other => Err(psm_core::Error::InvalidData(format!(
                "conflict fixture not written: {}",
                other.text()
            ))),
        }
    }
}

/// R5 (MC-A10): a confirmation that passes what a fresh preview showed (each session's withheld
/// count and conflict keys), as the publish popover does. A preview that fails is passed on as
/// an empty shown set, so `confirm` reports its own error as before.
pub trait ConfirmAsShown {
    fn confirm_as_shown(&self, session_ids: &[i64], summary: &str) -> Result<i64>;
}

impl ConfirmAsShown for psm_core::services::publish::PublishService {
    fn confirm_as_shown(&self, session_ids: &[i64], summary: &str) -> Result<i64> {
        let shown: Vec<_> = match self.preview(session_ids) {
            Ok(preview) => preview
                .items
                .into_iter()
                .map(|p| psm_core::domain::publish::ShownSuggestions {
                    session_id: p.session_id,
                    n_withheld: p.n_withheld,
                    conflict_keys: p.conflicts.into_iter().map(|c| c.key).collect(),
                })
                .collect(),
            Err(_) => Vec::new(),
        };
        self.confirm(session_ids, summary, &shown)
    }
}

impl TestApp {
    /// R5: [`ConfirmAsShown::confirm_as_shown`] on the app's publish service.
    pub fn confirm_as_shown(&self, session_ids: &[i64], summary: &str) -> Result<i64> {
        self.app
            .publish
            .as_ref()
            .ok_or(psm_core::Error::NoIntegration)?
            .confirm_as_shown(session_ids, summary)
    }
}
