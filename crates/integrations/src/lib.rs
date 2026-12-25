pub mod arranged;
pub mod camera;
pub mod commerce;
pub mod conversations;
pub mod develop;
pub mod editing;
pub mod housekeeping;
pub mod instant;
pub mod item_pick;
pub mod kept;
pub mod labels;
pub mod measuring;
pub mod phone;
pub mod photo_files;
pub mod quit;
pub mod render_output;
pub mod session_actions;
pub mod session_delete;
pub mod session_switch;
pub mod studio;
pub mod trust;
pub mod views;
pub mod work;

use psm_research::{api::ResearchApi, illustrator::api::IllustratorApi, writer::api::WriterApi};

use camera::direct::StartOrder;
use camera::runtime::{AppBinding, CameraRuntime};
use camera::via_capture_one::CameraViaCaptureOne;
use commerce::shopify::{
    adapter::{PollConfig, ShopifyAdapter, ShopifyConfig},
    transport::ReqwestTransport,
};
use editing::capture_one::{
    adapter::CaptureOneAdapter,
    follow::{CaptureOneFollow, DeferredFollow},
    jxa::JxaScripting,
    launch_gate::LaunchGate,
    mirror::MirrorTag,
    scripting::CaptureOneScripting,
};
use psm_core::{
    Result,
    domain::{
        composition::{EditorGeometry, Fingerprint, FrameSource},
        editing::{Job, ProvisionInputs},
        session::PublishStep,
    },
    events::AppEvent,
    mechanisms::{arrival::path_key, hash::sha256_file},
    ports::{
        camera::CameraProvider,
        clock::{Clock, SystemClock},
        commerce::CommerceAdapter,
        editing::EditingProvider,
        events::EventSink,
        raw_previews::RawPreviews,
        secrets::SecretStore,
        store::Store,
        studio::StudioStore,
    },
    services::{
        arrival::ArrivalService,
        attributes::AttributesService,
        camera::CameraService,
        composition::CompositionService,
        conversations::{ConversationsLane, ConversationsService},
        editing_events::{EditingEventsDispatcher, EditingNeeded},
        editing_startup::EditingStartup,
        export::{ExportRender, ExportService},
        health::HealthService,
        history::{History, HistoryStore},
        labels::LabelsService,
        prepare_masters::PrepareMastersService,
        previews::PreviewService,
        publish::PublishService,
        remote::{Pending, RemoteItems},
        settings::SettingsService,
        storage::{
            CopiedExports, PREVIEW_EXPORT_FOLDER, RetentionConfig, StorageLocations, StorageService,
        },
    },
};
use psm_infra::{
    backup,
    export_fs::ExportFs,
    imaging::ImageOpsImpl,
    jobs::{JobHandler, JobRunner},
    keychain::KeychainSecrets,
    media_store::{MasterFiles, OutputFiles},
    nudge::NudgeServer,
    paths::AppPaths,
    previews_store::PreviewStore,
    rawpreview::{EmbeddedJpeg, JpegSource},
    settings_file::Settings,
    spool::Spool,
    sqlite::store::SqliteStore,
    storage_fs::LocalStorageFs,
    watcher::FsWatcher,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

pub const EDITOR_WAIT: Duration = Duration::from_secs(45);
/// How often the research runner looks for work (R7·U1).
const RESEARCH_WAKE: Duration = Duration::from_millis(250);
/// How often the conversations pull looks for work (C1, MC-C1.7).
const CONVERSATIONS_WAKE: Duration = Duration::from_millis(250);
/// How long shutdown waits for the spool/arrival thread (P63).
const BACKGROUND_JOIN_BOUND: Duration = Duration::from_secs(1);

pub struct App {
    pub paths: AppPaths,
    pub settings: Settings,
    pub provision: ProvisionInputs,
    pub store: Arc<SqliteStore>,
    pub spool: Arc<Spool>,
    pub nudge: NudgeServer,
    pub hooks_compiled: bool,
    pub health: Arc<HealthService>,
    pub editing: Arc<dyn EditingProvider>,
    pub camera: Arc<dyn CameraProvider>,
    pub camera_runtime: Arc<CameraRuntime>,
    pub develop: Arc<develop::DevelopRuntime>,
    /// NE4 (master plan §4.3): the photos' develop rows and the shadow native previews.
    pub develop_service: Arc<psm_core::services::develop::DevelopService>,
    pub readiness: Arc<psm_core::services::readiness::ReadinessService>,
    pub commerce: Option<Arc<dyn CommerceAdapter>>,
    pub research: Option<Arc<dyn ResearchApi>>,
    /// W1: the writer's surface, the same engine as `research` (`None` exactly when it is).
    pub writer: Option<Arc<dyn WriterApi>>,
    /// ID2: the illustrator's surface, the same engine as `research` (`None` exactly when it is).
    pub illustrator: Option<Arc<dyn IllustratorApi>>,
    /// R7·U1: the research runner (its own jobs, its own thread).
    pub research_runner: Option<Arc<ResearchWiring>>,
    pub jobs: Arc<JobRunner>,
    pub publish_jobs: Arc<JobRunner>,
    /// The `render_output` runner (10D MC-28: one output render at a time, on its own thread).
    pub render_jobs: Arc<JobRunner>,
    pub arrival: Arc<ArrivalService>,
    pub previews: Arc<PreviewService>,
    pub follow: Arc<CaptureOneFollow>,
    pub compositions: Arc<CompositionService>,
    pub export: Arc<ExportService>,
    pub publish: Option<Arc<PublishService>>,
    pub events: Arc<EventHub>,
    pub history: Arc<History>,
    pub clock: Arc<dyn Clock>,
    /// 10F part 1: duplicates, preview exports and masters cleared in the background (P61).
    pub storage: Arc<StorageService>,
    /// Changelog 47 (2), P69: masters of Ready sessions prepared in the background.
    pub prepare_masters: Arc<PrepareMastersService>,
    /// C1 (09B): conversations with Pricing; always present (H6: silent without a key or shop).
    pub conversations: Arc<ConversationsService>,
    /// MG1 (09D): the work tracker (Manager); always present (silent without a key).
    pub work: Arc<psm_core::services::work::WorkService>,
    /// L1 (09C): price labels from the labels provider; always present (H6: without a ready
    /// connection it answers `Off` and makes no request).
    pub labels: Arc<LabelsService>,
    /// H1 (10H): remote items' records and their background reads; always present (H6: without a
    /// commerce integration every item is local and nothing is read).
    pub remote: Arc<RemoteItems>,
    /// NE20 (MC-ND14 §5, plan Task 4): whether Capture One was in the app's path when this build
    /// opened (`DevelopService::editing_needed`); the editing start-up runs only then (A12: a flip
    /// while the app runs takes effect at the next launch).
    pub editing_needed: bool,
    scripting: Arc<dyn CaptureOneScripting>,
    lanes: Lanes,
    run_startup: bool,
    commerce_override: Option<Arc<dyn CommerceAdapter>>,
    stop: Arc<AtomicBool>,
    background: Option<thread::JoinHandle<()>>,
    /// A10: the capture folder watcher and arrival ticks, apart from Capture One work.
    arrival_background: Option<thread::JoinHandle<()>>,
    camera_background: Option<thread::JoinHandle<()>>,
    publish_background: Option<thread::JoinHandle<()>>,
    render_background: Option<thread::JoinHandle<()>>,
    storage_background: Option<thread::JoinHandle<()>>,
    prepare_background: Option<thread::JoinHandle<()>>,
    research_background: Option<thread::JoinHandle<()>>,
    /// C1: the conversations pull (`ConversationsService::tick` every 250 ms).
    conversations_background: Option<thread::JoinHandle<()>>,
    /// H1: `RemoteItems::run_pending`, sleeping 250 ms when idle or waiting for the call budget.
    remote_background: Option<thread::JoinHandle<()>>,
    /// MG3 (master plan §5 TK.2): the work tracker's activity lane (`WorkService::tick` every
    /// 250 ms).
    work_background: Option<thread::JoinHandle<()>>,
    /// MG7 (TK.2): the completion outbox's lane (`WorkService::outbox_tick` every 1 s).
    outbox_background: Option<thread::JoinHandle<()>>,
    /// KV1 (CR28): the views of every unpublished session, kept ready.
    pub kept: Arc<kept::KeptViews>,
    /// DB4 (CR32): `db-housekeeping`, started after the kept views when `run_startup`.
    housekeeping_background: Option<thread::JoinHandle<()>>,
}

#[derive(Clone)]
pub struct AppHandles {
    pub paths: AppPaths,
    pub settings: Settings,
    pub provision: ProvisionInputs,
    pub store: Arc<SqliteStore>,
    pub health: Arc<HealthService>,
    pub clock: Arc<dyn Clock>,
    pub editing: Arc<dyn EditingProvider>,
    pub camera: Arc<dyn CameraProvider>,
    pub camera_runtime: Arc<CameraRuntime>,
    pub commerce: Option<Arc<dyn CommerceAdapter>>,
    pub research: Option<Arc<dyn ResearchApi>>,
    /// W1: the writer's surface (the same engine as `research`).
    pub writer: Option<Arc<dyn WriterApi>>,
    /// ID2: the dimension illustrator's surface (the same engine as `research`).
    pub illustrator: Option<Arc<dyn IllustratorApi>>,
    pub arrival: Arc<ArrivalService>,
    pub previews: Arc<PreviewService>,
    pub follow: Arc<CaptureOneFollow>,
    pub compositions: Arc<CompositionService>,
    pub export: Arc<ExportService>,
    pub publish: Option<Arc<PublishService>>,
    pub events: Arc<EventHub>,
    pub history: Arc<History>,
    pub storage: Arc<StorageService>,
    /// C1: conversations with Pricing.
    pub conversations: Arc<ConversationsService>,
    /// MG1: the work tracker.
    pub work: Arc<psm_core::services::work::WorkService>,
    /// L1: price labels.
    pub labels: Arc<LabelsService>,
    /// H1: remote items.
    pub remote: Arc<RemoteItems>,
    pub hooks_compiled: bool,
    pub nudge_running: bool,
    /// KV1 (CR28): the kept views (read only by the serve points of KV4).
    pub kept: Arc<kept::KeptViews>,
    /// NE20: the develop service (sources, `editing_needed`).
    pub develop_service: Arc<psm_core::services::develop::DevelopService>,
    /// NE20: see [`App::editing_needed`].
    pub editing_needed: bool,
}

/// The Capture One scripting lanes and what guards them, created once per app process in
/// `open_with_adapter_bind` and carried through every rebuild (P48 L14): a settings save never
/// produces a lane without the editor-launch gate or a second start order.
#[derive(Clone)]
pub struct Lanes {
    pub user: Arc<dyn CaptureOneScripting>,
    pub background: Arc<dyn CaptureOneScripting>,
    pub gate: Arc<LaunchGate>,
    pub start_order: Arc<StartOrder>,
    /// The master-render disk guard's free-space source (P56 C3(d)).
    pub disk: Arc<editing::capture_one::adapter::DiskSpace>,
    /// C1 (MC-C1 "lane"): one provider request and its apply at a time, across rebuilds.
    pub conversations: Arc<ConversationsLane>,
    /// MG1 (master plan §5 TK.4): the process's work runtime (its `instanceId`), across rebuilds.
    pub work: Arc<work::WorkRuntime>,
    /// NE2 (MC-ND15 §5): the process's one develop lane and its bound engine, across rebuilds.
    pub develop: Arc<develop::DevelopRuntime>,
}

pub struct SettingsSetContext {
    paths: AppPaths,
    settings: Settings,
    health: Arc<HealthService>,
    camera_runtime: Arc<CameraRuntime>,
    scripting: Arc<dyn CaptureOneScripting>,
    lanes: Lanes,
    clock: Arc<dyn Clock>,
    run_startup: bool,
    commerce_override: Option<Arc<dyn CommerceAdapter>>,
    history_store: HistoryStore,
    research: Option<Arc<dyn ResearchApi>>,
}

pub enum PreparedSettings {
    Simple(Box<Settings>),
    Runtime(Box<App>),
}

impl SettingsSetContext {
    pub fn prepare(self, patch: &serde_json::Value) -> Result<PreparedSettings> {
        let blocks = patch
            .as_object()
            .map(|object| {
                let mut keys: Vec<_> = object.keys().map(String::as_str).collect();
                keys.sort_unstable();
                keys.join(",")
            })
            .unwrap_or_default();
        let result = self.prepare_inner(patch);
        match &result {
            Ok(_) => {
                tracing::info!(target: "psm::settings", "settings.saved blocks={blocks} outcome=saved")
            }
            Err(error) => {
                let (code, _) = error.code_and_data();
                tracing::info!(target: "psm::settings", "settings.saved blocks={blocks} outcome=refused code={code}");
            }
        }
        result
    }

    fn prepare_inner(self, patch: &serde_json::Value) -> Result<PreparedSettings> {
        // P65: the stock default is written by the publish (after a create) and by its own
        // command; the file holds its current value.
        let mut current = self.settings.clone();
        if let Ok(on_disk) = Settings::open(&self.paths) {
            current.commerce = on_disk.commerce;
            // R7·U1: the engine reads the `research` slot live from the file; it is the current.
            current.research = on_disk.research;
            // W3: so does the writer's.
            current.writer = on_disk.writer;
            current.illustrator = on_disk.illustrator;
            // C1: and the conversations slot (written by its own commands).
            current.conversations = on_disk.conversations;
            // MG1: and the work tracker's slot (written by its own commands).
            current.work_tracker = on_disk.work_tracker;
        }
        let previous = settings_value(&current)?;
        // R7·U1: a `research` patch passes the engine's validation first; its text is the refusal.
        if let Some(research) = patch.get("research") {
            match &self.research {
                Some(api) => api.validate_settings(research)?,
                None => psm_research::config::validate(research)
                    .map_err(psm_core::Error::InvalidData)?,
            }
        }
        // W3: a `writer` patch passes the writer's validation first; its text is the refusal.
        if let Some(writer) = patch.get("writer") {
            psm_research::writer::config::WriterSettings::validate(writer)
                .map_err(psm_core::Error::InvalidData)?;
        }
        if let Some(illustrator) = patch.get("illustrator") {
            psm_research::illustrator::config::IllustratorSettings::validate(illustrator)
                .map_err(psm_core::Error::InvalidValue)?;
        }
        // C1: a `conversations` patch is validated first (an invalid server names `server`).
        if let Some(conversations) = patch.get("conversations") {
            conversations::validate_patch(conversations)?;
        }
        // NE20 (plan A11, PC-8): the capture folder is refused inside the data directory or when
        // Session Manager cannot write to it; nothing is saved then.
        if let Some(root) = patch
            .get("capture")
            .and_then(|capture| capture.get("root"))
            .and_then(|root| root.as_str())
        {
            check_capture_root(&self.paths, std::path::Path::new(root))?;
        }
        let mut migrated_patch = patch.clone();
        if let Some(illustrator) = patch.get("illustrator") {
            migrated_patch["illustrator"] = psm_research::illustrator::config::migrate_patch(
                previous.get("illustrator"),
                illustrator,
            );
        }
        let mut next = SettingsService::set(&previous, &migrated_patch)?;
        // DS8: the drawings' Exported shape ended with the sheet; no save keeps it.
        if let Some(illustrator) = next.get_mut("illustrator") {
            psm_research::illustrator::config::drop_retired(illustrator);
        }
        if patch.get("conversations").is_some() {
            next["conversations"] = conversations::normalised_slot(next.get("conversations"));
        }
        if patch.get("research").is_some() {
            next["research"] = serde_json::to_value(
                psm_research::config::ResearchSettings::from_slot(next.get("research")),
            )
            .map_err(|e| psm_core::Error::InvalidValue(e.to_string()))?;
        }
        // P68: the shop domain and keys as the photographer meant them.
        if patch.get("integration").is_some_and(|v| v.is_object())
            && let Some(integration) = next.get_mut("integration").and_then(|v| v.as_object_mut())
        {
            if let Some(domain) = integration.get("shop_domain").and_then(|v| v.as_str()) {
                let domain = commerce::shopify::adapter::normalise_shop_domain(domain);
                integration.insert("shop_domain".into(), domain.into());
            }
            for key in ["client_id", "client_secret"] {
                if let Some(value) = integration.get(key).and_then(|v| v.as_str()) {
                    let value = value.trim().to_owned();
                    integration.insert(key.into(), value.into());
                }
            }
        }
        let settings: Settings = serde_json::from_value(next.clone())
            .map_err(|e| psm_core::Error::InvalidValue(e.to_string()))?;
        if let Some(integration) = settings.integration_settings()? {
            if !integration.dimension_illustrations_key.is_empty()
                && integration.dimension_illustrations_key == integration.condition_photos_key
            {
                return Err(psm_core::Error::InvalidValue(
                    "dimension_illustrations_key".into(),
                ));
            }
            psm_infra::logging::add_secret(&integration.client_secret);
        }
        Settings::set(&self.paths, &settings)?;
        let mut a = previous;
        let mut b = next;
        // W3: the writer's slot is read live by the engine, like `theme` it never rebuilds.
        // C1: so is the conversations slot (read live through its slot port).
        // LV2 (§4.5): the phone server reads `phone` itself (a port change rebinds it).
        for key in [
            "theme",
            "phone",
            "output_format",
            "storage",
            "export",
            "writer",
            "illustrator",
            "conversations",
            "tape",
            "work_tracker",
            // NE4 (MC-ND15 §5): the develop service reads the switch; the lane stays warm.
            "development",
            "studio",
            // NE20 (plan A11): the capture folder takes effect at the next launch.
            "capture",
        ] {
            a[key] = serde_json::Value::Null;
            b[key] = serde_json::Value::Null;
        }
        a["camera"]["auto_take_back"] = serde_json::Value::Null;
        b["camera"]["auto_take_back"] = serde_json::Value::Null;
        // R7·U1: research settings are read live by the engine; only a change of the chosen
        // adapters needs the runtime rebuilt (they are built with it).
        for value in [&mut a, &mut b] {
            let providers = value
                .get("research")
                .and_then(|r| r.get("providers"))
                .cloned();
            value["research"] = providers.unwrap_or(serde_json::Value::Null);
        }
        if a == b {
            return Ok(PreparedSettings::Simple(Box::new(settings)));
        }
        match App::build(
            self.paths.clone(),
            self.scripting,
            self.lanes,
            self.clock,
            self.run_startup,
            self.commerce_override,
            false,
            Some(self.history_store),
            self.camera_runtime,
            Some(self.health.clone()),
        ) {
            Ok(app) => {
                if let Some(failure) = self
                    .health
                    .report("", false, false)
                    .items
                    .into_iter()
                    .find(|item| item.code == "backup_failed" && !item.ok)
                {
                    app.health.set("backup_failed", failure.detail);
                }
                Ok(PreparedSettings::Runtime(Box::new(app)))
            }
            Err(error) => {
                let _ = Settings::set(&self.paths, &self.settings);
                Err(error)
            }
        }
    }
}

impl AppHandles {
    /// The view examples and their placed lines for one measuring run. This read is shared by
    /// the Mac and phone; no per-step image is rendered.
    pub fn measuring_drawings(
        &self,
        session_id: i64,
    ) -> Result<psm_core::domain::measuring::MeasuringDrawings> {
        use psm_core::{
            domain::measuring::*,
            services::{dimension_guide::DimensionGuideService, template_placement},
        };
        let guide = DimensionGuideService::new(self.store.as_ref()).for_session(session_id)?;
        let set_id = template_placement::session_view(self.store.as_ref(), session_id)?.rule_id;
        if guide.views.is_empty() {
            return Ok(MeasuringDrawings { views: Vec::new() });
        }
        let Some(api) = self.illustrator.as_ref() else {
            return Err(psm_core::Error::InvalidData(
                "drawing service unavailable".into(),
            ));
        };
        let cards = api.list(session_id)?.cards;
        // DS6: a card may say what its view waits for (MC-DI12), so a removed or failed drawing is
        // known by its stored state.
        let undrawn: Vec<i64> = self
            .store
            .publish_illustrations(session_id)?
            .into_iter()
            .filter(|r| {
                use psm_core::domain::illustration::IllustrationState::{Failed, Removed};
                matches!(r.state, Removed | Failed)
            })
            .map(|r| r.illustration_id)
            .collect();
        let mut views = guide.views;
        views.sort_by_key(|v| v.position);
        let mut answer = Vec::with_capacity(views.len());
        for view in views {
            if let Some(card) = cards.iter().find(|c| c.view_id == view.id)
                && let Some(id) = card.illustration_id
                && !undrawn.contains(&id)
                && let Ok(place) = api.drawing_get(id)
            {
                let sha = place
                    .drawing_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default()
                    .to_owned();
                let mut lines = Vec::new();
                for guide_line in guide.lines.iter().filter(|l| l.view_id == view.id) {
                    let parts: Vec<_> = place
                        .lines
                        .iter()
                        .filter(|l| l.line_id == guide_line.id)
                        .collect();
                    let (a, b) = if parts.len() > 1 {
                        let first = parts.iter().find(|p| p.part == Some(1));
                        let last = parts.iter().max_by_key(|p| p.part);
                        if parts.iter().all(|p| p.a.is_some() && p.b.is_some()) {
                            (first.and_then(|p| p.a), last.and_then(|p| p.b))
                        } else {
                            (None, None)
                        }
                    } else {
                        parts.first().map_or((None, None), |p| (p.a, p.b))
                    };
                    let end = |point: Option<(f64, f64)>| {
                        point.map(|(x, y)| psm_core::domain::dimension_guide::SetupEnd {
                            x,
                            y,
                            words: None,
                        })
                    };
                    lines.push(MeasuringPlacedLine {
                        line_id: guide_line.id,
                        dimension_id: guide_line.dimension_id,
                        a: end(a),
                        b: end(b),
                    });
                }
                answer.push(MeasuringViewDrawing {
                    view_id: view.id,
                    view_name: view.name,
                    drawing: Some(MeasuringDrawingFile {
                        path: place.drawing_path,
                        sha,
                        width: place.width,
                        height: place.height,
                    }),
                    lines,
                });
                continue;
            }
            let mut drawing = if let Some(shot) = view.container_id {
                match (
                    api.example_get(view.id, shot)?,
                    api.example_path(view.id, shot)?,
                ) {
                    (Some(row), Some(path))
                        if row.state == psm_core::domain::dimension_guide::ExampleState::Ready =>
                    {
                        // A missing or damaged file leaves only its own view without a drawing (MTC1 N3).
                        match (row.drawing_sha, png_size(&path)) {
                            (Some(sha), Some((width, height))) => Some(MeasuringDrawingFile {
                                path,
                                sha,
                                width,
                                height,
                            }),
                            (Some(_), None) => {
                                tracing::warn!(
                                    "measuring.drawing unreadable view={} path={}",
                                    view.id,
                                    path.display()
                                );
                                None
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                }
            } else {
                None
            };
            // Placing the lines reads the example file; when it cannot, the view's lines are listed unplaced
            // and the view shows no drawing (MTC1 N3), instead of the whole read failing.
            let lines: Vec<MeasuringPlacedLine> = match api.lines_on_example(view.id, set_id) {
                Ok(placed) => placed
                    .into_iter()
                    .map(|line| {
                        let (a, b) = line
                            .ends
                            .map_or((None, None), |ends| (Some(ends.a), Some(ends.b)));
                        MeasuringPlacedLine {
                            line_id: line.line_id,
                            dimension_id: line.dimension_id,
                            a,
                            b,
                        }
                    })
                    .collect(),
                Err(error) => {
                    tracing::warn!("measuring.lines unplaced view={} error={error}", view.id);
                    drawing = None;
                    guide
                        .lines
                        .iter()
                        .filter(|line| line.view_id == view.id)
                        .map(|line| MeasuringPlacedLine {
                            line_id: line.id,
                            dimension_id: line.dimension_id,
                            a: None,
                            b: None,
                        })
                        .collect()
                }
            };
            answer.push(MeasuringViewDrawing {
                view_id: view.id,
                view_name: view.name,
                drawing,
                lines,
            });
        }
        Ok(MeasuringDrawings { views: answer })
    }
    /// IA4 (CR21): the session revisions (carried by the event hub).
    pub fn revisions(&self) -> Arc<psm_core::services::revisions::Revisions> {
        self.events.revisions()
    }
    /// IA3 (CR21): the memory of request outcomes (carried by the event hub).
    pub fn requests(&self) -> Arc<psm_core::services::requests::RequestMemory> {
        self.events.requests()
    }
    pub fn health_check(&self) -> Result<psm_core::domain::HealthReport> {
        // NE20 (plan A3): Health re-runs the editing start-up only while Capture One is in the
        // app's path for this build.
        if self.editing_needed {
            // A20: the Health page checks recipes and hooks in full, even when this Capture One
            // run already verified them (switches skip that).
            self.editing.recheck_next();
            let remember = remember_capture_one_root(&self.paths);
            if let Err(error) = (EditingStartup {
                provider: self.editing.as_ref(),
                store: self.store.as_ref(),
                health: self.health.as_ref(),
                provision: &self.provision,
                camera: Some(self.camera.as_ref()),
                follow: Some(self.follow.as_ref()),
                remember_root: Some(&remember),
            })
            .run()
            {
                tracing::warn!(%error, "health: editing checks failed");
            }
        }
        {
            if let Err(error) =
                CameraService::new(self.camera.as_ref(), self.health.as_ref()).status()
            {
                tracing::warn!(%error, "health: camera status failed");
            }
        }
        self.health.check_integration(
            self.store.as_ref(),
            self.clock.as_ref(),
            self.commerce.as_deref(),
        )?;
        Ok(self.health.report(
            &self.paths.root.to_string_lossy(),
            self.hooks_compiled,
            self.nudge_running,
        ))
    }
    pub fn settings_get(&self) -> Result<serde_json::Value> {
        let mut value = settings_value(&self.settings)?;
        if let Ok(Some(integration)) = self.settings.integration_settings() {
            value["integration"] = serde_json::to_value(integration)
                .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        } else {
            value["integration"] = serde_json::Value::Null;
        }
        let mut shown = SettingsService::get(&value);
        shown["effective_document_id"] = serde_json::Value::String(
            self.settings
                .effective_document_id(&self.paths)
                .to_string_lossy()
                .into_owned(),
        );
        shown["default_document_id"] = serde_json::Value::String(
            self.settings
                .default_document_id(&self.paths)
                .to_string_lossy()
                .into_owned(),
        );
        // NE20 (PC-8): the app-owned capture folder as saved (else the default); a change takes
        // effect at the next launch (plan A11).
        shown["effective_capture_root"] = serde_json::Value::String(
            self.settings
                .effective_capture_root(&self.paths)
                .to_string_lossy()
                .into_owned(),
        );
        Ok(shown)
    }
    pub fn on_window_focus(&self) {
        let previews = self.previews.clone();
        thread::spawn(move || {
            if let Err(error) = previews.on_focus() {
                tracing::warn!(%error, "window focus preview check failed");
            }
        });
    }
}

impl App {
    pub fn settings_set_context(&self) -> SettingsSetContext {
        SettingsSetContext {
            paths: self.paths.clone(),
            settings: self.settings.clone(),
            health: self.health.clone(),
            camera_runtime: self.camera_runtime.clone(),
            scripting: self.scripting.clone(),
            lanes: self.lanes.clone(),
            clock: self.clock.clone(),
            run_startup: self.run_startup,
            commerce_override: self.commerce_override.clone(),
            history_store: self.history.store(),
            research: self.research.clone(),
        }
    }
    pub fn apply_settings(
        &mut self,
        prepared: PreparedSettings,
    ) -> Result<(serde_json::Value, Option<App>)> {
        let old = match prepared {
            PreparedSettings::Simple(settings) => {
                if self.settings.studio.registration != settings.studio.registration {
                    let set = self.store.studio_active_set(self.clock.now_ms())?;
                    let plates = self.store.plates(set.id)?;
                    if let Some(plate_id) =
                        psm_core::mechanisms::studio_cleanup::current_plate(&plates)
                    {
                        self.store
                            .queue_following_registrations(plate_id, self.clock.now_ms())?;
                    }
                }
                let min_free = settings.storage.min_free_bytes();
                if min_free != self.storage.min_free_bytes() {
                    self.storage.set_min_free_bytes(min_free);
                }
                let days = settings.storage.retention_days_after_publish;
                if days != self.storage.retention_days() {
                    self.storage.set_retention_days(days);
                }
                self.prepare_masters
                    .set_enabled(settings.export.prepare_masters);
                // NE4 (projection L9): later arrivals and rows read the saved switch; NE6
                // (projection L5): and the saved main and condition looks.
                self.develop_service.set_settings(&settings.development);
                self.settings = *settings;
                self.export.set_format(self.settings.output_format);
                self.camera_runtime
                    .set_auto_take_back(self.settings.camera.auto_take_back);
                self.health.clear("settings_invalid");
                None
            }
            PreparedSettings::Runtime(next) => {
                self.events.transfer_target_to(&next.events);
                let old = std::mem::replace(self, *next);
                self.events.emit(AppEvent::HealthChanged);
                Some(old)
            }
        };
        // R7·U1: a saved research setting is evaluated by the engine (`auto` off cancels queued
        // automatic runs, R-IA25).
        if let Some(research) = &self.research {
            research.settings_changed();
        }
        Ok((self.settings_get()?, old))
    }
    pub fn handles(&self) -> AppHandles {
        AppHandles {
            paths: self.paths.clone(),
            settings: self.settings.clone(),
            provision: self.provision.clone(),
            store: self.store.clone(),
            health: self.health.clone(),
            clock: self.clock.clone(),
            editing: self.editing.clone(),
            camera: self.camera.clone(),
            camera_runtime: self.camera_runtime.clone(),
            commerce: self.commerce.clone(),
            research: self.research.clone(),
            writer: self.writer.clone(),
            illustrator: self.illustrator.clone(),
            arrival: self.arrival.clone(),
            previews: self.previews.clone(),
            follow: self.follow.clone(),
            compositions: self.compositions.clone(),
            export: self.export.clone(),
            publish: self.publish.clone(),
            events: self.events.clone(),
            history: self.history.clone(),
            storage: self.storage.clone(),
            conversations: self.conversations.clone(),
            work: self.work.clone(),
            labels: self.labels.clone(),
            remote: self.remote.clone(),
            hooks_compiled: self.hooks_compiled,
            nudge_running: self.nudge_port() != 0,
            kept: self.kept.clone(),
            develop_service: self.develop_service.clone(),
            editing_needed: self.editing_needed,
        }
    }
    pub fn open(paths: AppPaths) -> Result<Self> {
        paths.create()?;
        let scripting = Arc::new(JxaScripting::new(&paths)?);
        Self::open_with(paths, scripting, Arc::new(SystemClock), true)
    }

    pub fn open_with(
        paths: AppPaths,
        scripting: Arc<dyn CaptureOneScripting>,
        clock: Arc<dyn Clock>,
        run_startup: bool,
    ) -> Result<Self> {
        Self::open_with_adapter_bind(
            paths,
            scripting,
            clock,
            run_startup,
            None,
            Arc::new(KeychainSecrets::default()),
            std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED),
        )
    }

    pub fn open_with_adapter(
        paths: AppPaths,
        scripting: Arc<dyn CaptureOneScripting>,
        clock: Arc<dyn Clock>,
        run_startup: bool,
        commerce_override: Option<Arc<dyn CommerceAdapter>>,
        secrets: Arc<dyn SecretStore>,
    ) -> Result<Self> {
        Self::open_with_adapter_bind(
            paths,
            scripting,
            clock,
            run_startup,
            commerce_override,
            secrets,
            std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn open_with_adapter_bind(
        paths: AppPaths,
        scripting: Arc<dyn CaptureOneScripting>,
        clock: Arc<dyn Clock>,
        run_startup: bool,
        commerce_override: Option<Arc<dyn CommerceAdapter>>,
        secrets: Arc<dyn SecretStore>,
        receiver_bind: std::net::IpAddr,
    ) -> Result<Self> {
        // One launch gate and one start order per process (P48 L14), beside the lanes.
        let gate = LaunchGate::new();
        let start_order = StartOrder::new(camera::support::installed(&paths).is_some());
        let (user, background) = editing::capture_one::gate::GatedScripting::pair(
            scripting.clone(),
            gate.clone(),
            start_order.clone(),
            clock.clone(),
        );
        let camera_runtime = CameraRuntime::new_with_receiver_bind(
            secrets,
            clock.clone(),
            paths.clone(),
            receiver_bind,
            start_order.clone(),
        );
        Self::build(
            paths,
            scripting,
            Lanes {
                user,
                background,
                gate,
                start_order,
                disk: Arc::new(editing::capture_one::adapter::DiskSpace::default()),
                conversations: Arc::new(ConversationsLane::new()),
                work: Arc::new(work::WorkRuntime::new()),
                develop: develop::DevelopRuntime::new(),
            },
            clock,
            run_startup,
            commerce_override,
            true,
            None,
            camera_runtime,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        paths: AppPaths,
        scripting: Arc<dyn CaptureOneScripting>,
        lanes: Lanes,
        clock: Arc<dyn Clock>,
        run_startup: bool,
        commerce_override: Option<Arc<dyn CommerceAdapter>>,
        start_backup: bool,
        history_store: Option<HistoryStore>,
        camera_runtime: Arc<CameraRuntime>,
        previous_health: Option<Arc<HealthService>>,
    ) -> Result<Self> {
        let user_scripting = lanes.user.clone();
        let background_scripting = lanes.background.clone();
        paths.create()?;
        tracing::info!(data_dir = %paths.root.display(), start = start_backup, "app open");
        let (settings, settings_problem) = Settings::open_lenient(&paths)?;
        let integration_result = settings.integration_settings();
        let integration_invalid = integration_result.is_err();
        let integration = match integration_result {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(%error, "integration settings invalid; using Export mode");
                None
            }
        };
        if let Some(integration) = &integration {
            psm_infra::logging::add_secret(&integration.client_secret);
        }
        let commerce = match commerce_override.clone() {
            Some(adapter) if !integration_invalid => Some(adapter),
            None if integration.is_some() => commerce_from_settings(&settings, clock.clone())?,
            _ => None,
        };
        let store = Arc::new(
            SqliteStore::open_with_default_shape(&paths, &settings.default_shape)
                .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?,
        );
        store.backfill_compositions(&settings.default_shape, clock.now_ms())?;
        // FR4 (CR20): framings stored failing `validate` on their frame are fitted (rect only).
        let repaired = store.repair_compositions()?;
        if repaired > 0 {
            tracing::info!(target: "psm::composition", "composition.repaired count={repaired}");
        }
        // ch12 §Backup: a copy at every start (a settings reopen is not a start).
        let backup_problem = if start_backup {
            backup::create(&paths).err().map(|e| e.to_string())
        } else {
            None
        };
        if start_backup {
            store.mark_previews_stale_once("rerender_after_composition", clock.now_ms())?;
            store.requeue_running_jobs()?;
            if commerce.is_some() {
                for id in store.active_publish_items()? {
                    store.enqueue_publish_item(id, clock.now_ms())?;
                }
            }
        }
        let spool = Arc::new(Spool::new(paths.clone()));
        let health = Arc::new(HealthService::new());
        // NE2 (MC-ND11 §2, projection L6): a settings rebuild keeps "macOS was updated" until the
        // next launch, as `backup_failed` is kept; `bind` recomputes Health `engine`.
        if let Some(item) = previous_health.as_ref().and_then(|previous| {
            previous
                .report("", false, false)
                .items
                .into_iter()
                .find(|item| item.code == "macos_update" && !item.ok)
        }) {
            health.set("macos_update", item.detail);
        }
        lanes
            .develop
            .bind(store.clone(), health.clone(), clock.clone(), paths.clone())?;
        if run_startup {
            lanes.develop.start_lane();
        }
        if let Some(problem) = settings_problem {
            health.set("settings_invalid", format!("settings.json: {problem}"));
        } else if let Err(error) = settings.integration_settings() {
            health.set("settings_invalid", format!("integration: {error}"));
        }
        if let Some(problem) = backup_problem {
            tracing::warn!(problem, "startup backup failed");
            health.set("backup_failed", problem);
        }
        let document_id = settings
            .effective_document_id(&paths)
            .to_string_lossy()
            .into_owned();
        let provision = ProvisionInputs {
            style_name: settings.style_name.clone(),
            wait: EDITOR_WAIT,
        };
        let editing: Arc<dyn EditingProvider> = Arc::new(
            CaptureOneAdapter::new(
                (user_scripting.clone(), background_scripting.clone()),
                store.clone(),
                health.clone(),
                document_id.clone(),
                settings.preview_recipe.clone(),
                settings.master_recipe.clone(),
                paths.clone(),
            )
            .with_disk(lanes.disk.clone())
            .with_configured_document(
                settings
                    .document_id
                    .as_deref()
                    .is_some_and(|id| !id.is_empty()),
            ),
        );
        // 10E §Camera support packages (P46 L18): the direct adapter whenever a camera support
        // package is installed, the Capture One camera adapter otherwise; decided up front.
        let direct_camera = camera::support::installed(&paths).is_some();
        let camera: Arc<dyn CameraProvider> = if direct_camera {
            camera_runtime.direct_adapter()
        } else {
            Arc::new(CameraViaCaptureOne {
                scripting: user_scripting.clone(),
                document_id: document_id.clone(),
            })
        };
        let events = Arc::new(EventHub::with_seed(
            psm_core::services::revisions::Revisions::seed_at(clock.now_ms()),
        ));
        events.observe(Arc::new(CurrentShotObserver(
            camera_runtime.current_shots(),
        )));
        // KV3 (CR28): the kept views hear every change (after CS7 forgot the current shot).
        let kept = Arc::new(kept::KeptViews::default());
        kept.observe(&events);
        let history = Arc::new(match history_store {
            Some(store) => History::with_store(store, events.clone()),
            None => History::new(events.clone()),
        });
        let compositions = Arc::new(CompositionService {
            store: store.clone(),
            clock: clock.clone(),
            events: events.clone(),
            history: history.clone(),
            default_shape: psm_core::domain::composition::Shape::parse(&settings.default_shape)
                .unwrap_or(psm_core::domain::composition::Shape::Square),
        });
        let imaging: Arc<dyn psm_core::ports::images::Imaging> = Arc::new(ImageOpsImpl);
        let masters: Arc<dyn psm_core::ports::images::MasterStore> =
            Arc::new(MasterFiles(paths.clone()));
        let outputs: Arc<dyn psm_core::ports::images::OutputStore> =
            Arc::new(OutputFiles(paths.clone()));
        let export = Arc::new(ExportService::new(
            store.clone(),
            editing.clone(),
            events.clone(),
            clock.clone(),
            Arc::new(ExportFs::new(&settings.export_folder)),
            ExportRender {
                imaging: imaging.clone(),
                masters: masters.clone(),
                outputs: outputs.clone(),
                format: settings.output_format,
            },
        ));
        // ID4 (PB.1, PB.4): the illustrator's WebP files; UCo CP.6: its cards, once research is
        // built (below).
        let publish_drawings = Arc::new(IllustratorPublishDrawings {
            paths: paths.clone(),
            illustrator: std::sync::OnceLock::new(),
        });
        let publish = commerce.as_ref().map(|adapter| {
            let service = Arc::new(PublishService::new(
                store.clone(),
                adapter.clone(),
                export.clone(),
                clock.clone(),
                events.clone(),
            ));
            // Changelog 45 (P65): `commerce.inventory_default` in settings.json.
            service.set_stock_defaults(Arc::new(SettingsStockDefaults::new(paths.clone())));
            // ID4 (PB.1, PB.4): the illustrator's approval setting and WebP files.
            service.set_drawings(publish_drawings.clone());
            // UCi (PT): the owner's trusted fields and texts, read live at each publish.
            service.set_trust(Arc::new(trust::SettingsTrust {
                paths: paths.clone(),
            }));
            service
        });
        let mut previews = PreviewService::new(
            store.clone(),
            editing.clone(),
            events.clone(),
            clock.clone(),
            Arc::new(PreviewStore(paths.clone())),
            Some(&settings.preview_delay_s.to_string()),
        );
        previews.imaging = imaging.clone();
        previews.export_staging = Some(export.clone());
        previews.health = Some(health.clone());
        previews.quick = Some(Arc::new(
            psm_core::services::quick_pictures::QuickPictures::new(store.clone(), paths.quick()),
        ));
        let copied_exports = Arc::new(CopiedExports::default());
        previews.copied_exports = Some(copied_exports.clone());
        let previews = Arc::new(previews);
        // P60 #22: while "Take the camera back" holds Capture One no render request leaves.
        let render_gate = lanes.gate.clone();
        previews.set_render_hold(Arc::new(move || render_gate.is_held()));
        let follow = Arc::new(CaptureOneFollow::new(
            user_scripting.clone(),
            editing.clone(),
            store.clone(),
            previews.clone(),
            health.clone(),
            clock.clone(),
            settings.style_name.clone(),
        ));
        let weak_follow = Arc::downgrade(&follow);
        previews.set_before_render(Arc::new(move |raw| {
            weak_follow
                .upgrade()
                .map_or(Ok(()), |follow| follow.prepare_render(raw))
        }));
        // NE4 (PC-1, PC-2): the develop rows and the background native previews, over the
        // process's engine (whatever `set_engine` bound last).
        let develop_service = Arc::new(psm_core::services::develop::DevelopService::new(
            store.clone(),
            store.clone(),
            lanes.develop.engine(),
            Arc::new(psm_infra::media_store::NativePreviewFiles(paths.clone())),
            events.clone(),
            clock.clone(),
            settings.development,
            history.clone(),
        ));
        let readiness = Arc::new(psm_core::services::readiness::ReadinessService::new(
            store.clone(),
            events.clone(),
            clock.clone(),
        ));
        develop_service.set_readiness(readiness.clone());
        lanes.develop.set_readiness(readiness.clone());
        lanes
            .develop
            .set_derived_store(Arc::new(psm_infra::media_store::DerivedFiles(
                paths.clone(),
            )));
        // NE13 (PC-4): the export reads generations and native output keys through it.
        export.set_develop(develop_service.clone());
        // NE6 (projection L4): undo / redo of develop steps and Back to template's re-stamp.
        let develop_hook: std::sync::Weak<dyn psm_core::services::history::DevelopHook> =
            Arc::downgrade(&develop_service) as _;
        history.set_develop_hook(develop_hook);
        // NE20 (MC-ND14 §5, plan Task 1, A12): read once at open; the editing start-up, Take the
        // camera back and Health's re-run follow this build's answer (a flip while the app runs
        // takes effect at the next launch). Arrivals, colour tags, events and switches ask live.
        let editing_needed = develop_service.editing_needed();
        if editing_needed {
            tracing::info!(
                target: "psm::develop",
                "editing.needed source={} unpinned_capture_one={}",
                develop_service.source().as_str(),
                develop_service.unpinned_capture_one()
            );
        } else {
            tracing::info!(target: "psm::develop", "editing.skipped reason=not_needed");
        }
        let needed_now: EditingNeeded = {
            let develop = Arc::downgrade(&develop_service);
            Arc::new(move || {
                develop
                    .upgrade()
                    .is_none_or(|develop| develop.editing_needed())
            })
        };
        // NE20 (MC-ND14 §6, plan A2, A6): the app-owned capture root (created on first use) and
        // the Capture One root as last inspected (else the document formula), never asked of
        // Capture One here.
        let app_capture_root = settings.effective_capture_root(&paths);
        let capture_one_root = remembered_capture_one_root(&paths, &settings);
        let capture_roots_list: psm_core::services::arrival::CaptureRootsFn = {
            let app_root = app_capture_root.clone();
            let capture_one_root = capture_one_root.clone();
            let store = store.clone();
            Arc::new(move || {
                // Not created here: the first file filed or imported creates it.
                let existing = std::fs::canonicalize(&app_root).ok();
                if editing_needed {
                    // Capture One in the path: its root is listed (as remembered, else the
                    // document formula); the app-owned root once it exists. The filing root of
                    // before NE20 is added by the arrival service.
                    let capture_one_root = capture_one_root
                        .as_ref()
                        .map(|root| std::fs::canonicalize(root).unwrap_or_else(|_| root.clone()));
                    return Ok(match (existing, capture_one_root) {
                        (Some(app_root), c1) => psm_core::services::arrival::capture_roots(
                            &app_root,
                            c1.as_deref(),
                            true,
                        ),
                        (None, c1) => c1.into_iter().collect(),
                    });
                }
                let app_root = existing.unwrap_or_else(|| app_root.clone());
                let kept = kept_capture_one_root(store.as_ref(), capture_one_root.as_deref())?;
                Ok(psm_core::services::arrival::capture_roots(
                    &app_root,
                    kept.as_deref(),
                    kept.is_some(),
                ))
            })
        };
        // NE12 (MC-ND14 §5): Health hides the Capture One entries while no photo needs it.
        let shown = Arc::downgrade(&develop_service);
        health.set_capture_one_shown(Arc::new(move || {
            shown
                .upgrade()
                .is_none_or(|develop| develop.capture_one_shown())
        }));
        let arrival = ArrivalService::new(
            store.clone(),
            editing.clone(),
            camera.clone(),
            events.clone(),
            clock.clone(),
        )
        .with_current_shots(camera_runtime.current_shots())
        .with_develop(develop_service.clone());
        // A10: the arrival thread queues Capture One's work for a new photo; the background loop
        // runs it (`DeferredFollow::flush`), so a busy Capture One never holds arrivals up.
        // Without the background loop (`run_startup` off: tests, tools) nothing would flush the
        // queue, so the follow work stays inline there.
        let deferred_follow = Arc::new(DeferredFollow::new(follow.clone()));
        let arrival = if run_startup {
            arrival.with_follow(deferred_follow.clone(), direct_camera)
        } else {
            arrival.with_follow(follow.clone(), direct_camera)
        };
        // R-I28: the direct adapter's capture root is the receiver's document formula.
        // NE20 (MC-ND14 §6, plan A2): while Capture One is not in the app's path, new files are
        // filed under the app-owned root and every root of the list is scanned and watched.
        let arrival = Arc::new(if !editing_needed {
            let app_root = app_capture_root.clone();
            arrival
                .with_capture_root(Arc::new(move || create_capture_root(&app_root)))
                .with_capture_roots(capture_roots_list.clone(), false)
        } else if direct_camera {
            let document = settings.effective_document_id(&paths);
            arrival
                .with_capture_root(Arc::new(move || {
                    Ok(std::fs::canonicalize(document.join("Capture"))?)
                }))
                .with_capture_roots(capture_roots_list.clone(), true)
        } else {
            arrival.with_capture_roots(capture_roots_list.clone(), true)
        });
        spool.set_dispatcher(Arc::new(EditingEventsDispatcher {
            arrival: arrival.clone(),
            handler: previews.clone(),
            needed: Some(needed_now.clone()),
        }))?;
        let nudge = NudgeServer::start(spool.clone(), store.clone())?;
        let hooks_compiled = editing::capture_one::hooks::compile_all(&paths, nudge.port()).is_ok();
        if let Err(error) = spool.drain(store.as_ref(), clock.as_ref()) {
            tracing::warn!(%error, "startup spool drain deferred");
        }
        if let Err(error) = arrival.scan() {
            tracing::warn!(%error, "startup capture scan deferred");
        }
        if let Err(error) = previews.on_startup() {
            tracing::warn!(%error, "startup sidecar check deferred");
        }
        // NE4 (projection L8, Task 4): this build's `develop_native` hooks; with an engine bound
        // the missing native previews are queued again now (else when `set_engine` binds one).
        lanes
            .develop
            .set_develop_job_hooks(develop::shadow_hooks(develop_service.clone()));
        let mut runner = JobRunner::new(store.clone()).excluding_kinds(&[
            "publish_step",
            "render_output",
            psm_research::job::KIND,
            "develop_native",
            "analyse_native",
            "studio_cleanup",
        ]);
        let mut publish_runner = JobRunner::new(store.clone()).only_kind("publish_step");
        let mut render_runner = JobRunner::new(store.clone()).only_kind("render_output");
        render_runner.register(
            "render_output",
            Arc::new(render_output::RenderOutputJob {
                store: store.clone(),
                imaging: imaging.clone(),
                masters: masters.clone(),
                outputs: outputs.clone(),
                export: export.clone(),
                // NE13: natively developed photos render from the RAW through the lane.
                native: Some(Arc::new(develop::render::NativeOutputs {
                    store: store.clone(),
                    develop: develop_service.clone(),
                    lane: lanes.develop.clone(),
                    outputs: outputs.clone(),
                    export: export.clone(),
                    readiness: readiness.clone(),
                    clock: clock.clone(),
                })),
            }),
        );
        runner.register(
            "mirror_tag",
            Arc::new(MirrorTag {
                editing: editing.clone(),
                store: store.clone(),
                health: health.clone(),
                needed: Some(needed_now.clone()),
            }),
        );
        runner.register(
            "hash",
            Arc::new(HashJob {
                store: store.clone(),
            }),
        );
        runner.register(
            "original_preview",
            Arc::new(OriginalPreviewJob {
                store: store.clone(),
                paths: paths.clone(),
                events: events.clone(),
            }),
        );
        runner.register(
            "render_preview",
            Arc::new(RenderPreviewJob {
                previews: previews.clone(),
            }),
        );
        // SC1 (MC-SR7 §4, projection L4): a plate's copy into app storage, durable (H4).
        runner.register(
            psm_core::services::studio::PLATE_COPY_JOB,
            Arc::new(studio::PlateCopyJob {
                studio: store.clone(),
                files: psm_infra::media_store::PlateFiles(paths.clone()),
                engine: lanes.develop.engine(),
                develop: lanes.develop.clone(),
            }),
        );
        runner.register("render_export", Arc::new(InterruptedExport));
        runner.register("render_master", Arc::new(InterruptedExport));
        if let Some(service) = publish.clone() {
            publish_runner.register(
                "publish_step",
                Arc::new(PublishJob {
                    service,
                    store: store.clone(),
                    paths: paths.clone(),
                    health: health.clone(),
                }),
            );
        }
        let jobs = Arc::new(runner);
        let publish_jobs = Arc::new(publish_runner);
        let render_jobs = Arc::new(render_runner);
        let stop = Arc::new(AtomicBool::new(false));
        // R7·U1: the research engine. A failure leaves the app without research, never without
        // its core workflow (HA4).
        let research_wiring = match build_research(ResearchParts {
            paths: &paths,
            settings: &settings,
            store: &store,
            clock: &clock,
            imaging: &imaging,
            secrets: camera_runtime.secret_store(),
            commerce: &commerce,
            client_secret: integration.as_ref().map(|i| i.client_secret.clone()),
            events: &events,
        }) {
            Ok(wiring) => Some(wiring),
            Err(error) => {
                tracing::warn!(%error, "research not available");
                None
            }
        };
        if let Some(wiring) = &research_wiring {
            let _ = publish_drawings
                .illustrator
                .set(wiring.service.clone() as Arc<dyn IllustratorApi>);
        }
        let research_background = match (&research_wiring, run_startup) {
            (Some(wiring), true) => {
                let worker_stop = stop.clone();
                let worker = wiring.clone();
                let worker_clock = clock.clone();
                Some(thread::spawn(move || {
                    while !worker_stop.load(Ordering::Relaxed) {
                        if let Err(error) = worker.tick(worker_clock.now_ms()) {
                            tracing::warn!(%error, "research turn deferred");
                        }
                        thread::sleep(RESEARCH_WAKE);
                    }
                }))
            }
            _ => None,
        };
        if run_startup {
            let startup_editing = editing.clone();
            let startup_store = store.clone();
            let startup_health = health.clone();
            let startup_camera = camera.clone();
            let startup_provision = provision.clone();
            let startup_follow = follow.clone();
            let startup_paths = paths.clone();
            thread::spawn(move || {
                // NE20 (plan Task 4, A3): no launch, provisioning, hook install or document check
                // while Capture One is not in the app's path.
                if editing_needed {
                    let remember = remember_capture_one_root(&startup_paths);
                    let _ = (EditingStartup {
                        provider: startup_editing.as_ref(),
                        store: startup_store.as_ref(),
                        health: startup_health.as_ref(),
                        provision: &startup_provision,
                        camera: Some(startup_camera.as_ref()),
                        follow: Some(startup_follow.as_ref()),
                        remember_root: Some(&remember),
                    })
                    .run();
                }
                let _ =
                    CameraService::new(startup_camera.as_ref(), startup_health.as_ref()).status();
            });
        }
        if run_startup && let Some(adapter) = commerce.clone() {
            let schema_store = store.clone();
            let schema_clock = clock.clone();
            thread::spawn(move || {
                if let Err(error) = AttributesService::new(
                    schema_store.as_ref(),
                    schema_clock.as_ref(),
                    Some("shopify"),
                )
                .refresh_schema(adapter.as_ref())
                {
                    tracing::warn!(%error,"schema refresh deferred");
                }
            });
        }
        let bg_stop = stop.clone();
        let bg_spool = spool.clone();
        let bg_store = store.clone();
        let bg_jobs = jobs.clone();
        let bg_clock = clock.clone();
        let bg_arrival = arrival.clone();
        let bg_previews = previews.clone();
        let bg_follow = follow.clone();
        let camera_stop = stop.clone();
        let bg_camera_runtime = camera_runtime.clone();
        let camera_clock = clock.clone();
        let camera_background = run_startup.then(|| {
            thread::spawn(move || {
                while !camera_stop.load(Ordering::Relaxed) {
                    bg_camera_runtime.tick(camera_clock.mono());
                    thread::sleep(Duration::from_millis(20));
                }
            })
        });
        let spool_dir = paths.spool();
        // Owner correction A10 (2026-11-18): new files become photos on a thread of their own.
        // They used to wait behind Capture One work (variant polls, syncs, renders) on the shared
        // loop below; a 2–3 minute wait there made the 120 s stability limit drop filed photos.
        let arrival_stop = stop.clone();
        let arrival_thread = bg_arrival.clone();
        let arrival_document = document_id.clone();
        let arrival_background = run_startup.then(|| {
            thread::spawn(move || {
                // NE20 (MC-ND14 §6): a watcher per capture root of the list.
                let watch_roots = |arrival: &ArrivalService| -> Vec<_> {
                    arrival
                        .capture_roots()
                        .map(|roots| {
                            roots
                                .iter()
                                .filter_map(|root| FsWatcher::watch(root).ok())
                                .collect()
                        })
                        .unwrap_or_default()
                };
                let mut capture_watchers = watch_roots(&arrival_thread);
                let mut last_capture_retry = std::time::Instant::now() - Duration::from_secs(5);
                while !arrival_stop.load(Ordering::Relaxed) {
                    if (!arrival_document.is_empty() || !editing_needed)
                        && capture_watchers.is_empty()
                        && last_capture_retry.elapsed() >= Duration::from_secs(5)
                    {
                        last_capture_retry = std::time::Instant::now();
                        capture_watchers = watch_roots(&arrival_thread);
                        if !capture_watchers.is_empty() {
                            let _ = arrival_thread.scan();
                        }
                    }
                    let mut rescan = false;
                    for (_, rx) in capture_watchers.iter_mut() {
                        while let Ok(event) = rx.try_recv() {
                            if event.rescan {
                                rescan = true;
                            } else {
                                let _ = arrival_thread.watcher_event(&event.path);
                            }
                        }
                    }
                    if rescan {
                        // The system dropped events: look at the folders instead (A10).
                        tracing::info!(target: "psm::arrival", "arrival.rescan reason=watcher_dropped_events");
                        let _ = arrival_thread.scan();
                    }
                    let _ = arrival_thread.tick();
                    thread::sleep(Duration::from_millis(50));
                }
            })
        });
        let bg_deferred_follow = deferred_follow.clone();
        let background = thread::spawn(move || {
            let mut watcher = FsWatcher::watch(&spool_dir).ok();
            let mut last_drain = std::time::Instant::now();
            while !bg_stop.load(Ordering::Relaxed) {
                if watcher
                    .as_mut()
                    .is_some_and(|(_, rx)| rx.try_recv().is_ok())
                    || last_drain.elapsed() >= Duration::from_secs(5)
                {
                    let _ = bg_spool.drain(bg_store.as_ref(), bg_clock.as_ref());
                    last_drain = std::time::Instant::now();
                }
                if run_startup {
                    bg_deferred_follow.flush();
                    let _ = bg_follow.tick();
                    let _ = bg_jobs.tick(bg_clock.now_ms());
                    let _ = bg_previews.tick();
                }
                thread::sleep(Duration::from_millis(50));
            }
        });
        let publish_background = if run_startup {
            let worker_stop = stop.clone();
            let worker_jobs = publish_jobs.clone();
            let worker_clock = clock.clone();
            Some(thread::spawn(move || {
                while !worker_stop.load(Ordering::Relaxed) {
                    let _ = worker_jobs.tick(worker_clock.now_ms());
                    thread::sleep(Duration::from_millis(50));
                }
            }))
        } else {
            None
        };
        let render_background = if run_startup {
            let worker_stop = stop.clone();
            let worker_jobs = render_jobs.clone();
            let worker_clock = clock.clone();
            Some(thread::spawn(move || {
                while !worker_stop.load(Ordering::Relaxed) {
                    let _ = worker_jobs.tick(worker_clock.now_ms());
                    thread::sleep(Duration::from_millis(50));
                }
            }))
        } else {
            None
        };
        // NE20 (plan A2): `.duplicates`, the free-space check and new folders use the app-owned
        // root while Capture One is not in the app's path; the other roots of the list keep the
        // folders and RAWs already there.
        let (storage_root, other_capture_roots) = if editing_needed {
            (
                settings.effective_document_id(&paths).join("Capture"),
                Vec::new(),
            )
        } else {
            let kept = kept_capture_one_root(store.as_ref(), capture_one_root.as_deref())
                .unwrap_or_else(|error| {
                    tracing::warn!(%error, "capture one root not checked");
                    None
                });
            (app_capture_root.clone(), kept.into_iter().collect())
        };
        let storage = {
            let document = settings.effective_document_id(&paths);
            let disk = lanes.disk.clone();
            let editing = editing.clone();
            let gate = lanes.gate.clone();
            let runtime = camera_runtime.clone();
            let running_export = export.clone();
            let publish_store = store.clone();
            Arc::new(
                StorageService::new(
                    store.clone(),
                    Arc::new(LocalStorageFs::new(Arc::new(
                        move |path: &std::path::Path| disk.query(path),
                    ))),
                    clock.clone(),
                    health.clone(),
                    events.clone(),
                    export.clone(),
                    StorageLocations {
                        capture_root: storage_root,
                        other_capture_roots,
                        preview_exports: document.join("Output").join(PREVIEW_EXPORT_FOLDER),
                        preview_cache: paths.root.join("previews"),
                        masters: paths.root.join("masters"),
                        outputs: paths.root.join("outputs"),
                        illustrations: paths.root.join("illustrations"),
                        derived: paths.root.join("derived"),
                    },
                    // 10F §6: never while a capture, an upload, a render, a take-back, an export
                    // or a publish is running.
                    Arc::new(move || {
                        let reason = if runtime.capture_in_progress() {
                            "capture"
                        } else if runtime.uploads_in_progress() > 0 {
                            "upload"
                        } else if editing.renders_in_flight() > 0 {
                            "render"
                        } else if gate.is_held() {
                            "take-back"
                        } else if running_export.running() {
                            "export"
                        } else if publish_store
                            .active_publish_items()
                            .map_or(true, |items| !items.is_empty())
                        {
                            "publish"
                        } else {
                            return None;
                        };
                        Some(reason.to_owned())
                    }),
                    copied_exports,
                    settings.storage.min_free_bytes(),
                )
                // P62 (H6): retention only with a commerce integration to verify against.
                .with_retention(
                    commerce
                        .clone()
                        .map(|commerce| RetentionConfig { commerce }),
                    settings.storage.retention_days_after_publish,
                )
                // P66: a denied photo's undo steps are dropped when its files go.
                .with_history(history.clone())
                // A17: "Delete session" moves the session's files to the macOS Trash.
                .with_trash(trash_for(&paths))
                // NE13 (MC-ND12 §5): derived files a pinned photo references are kept.
                .with_develop(store.clone()),
            )
        };
        // Changelog 47 (2), P69: masters prepared once a session is Ready, one at a time, only
        // while Capture One is idle; never during a capture, a take-back, or below the minimum
        // free space (the budget would clear them again).
        let prepare_masters = {
            let runtime = camera_runtime.clone();
            let gate = lanes.gate.clone();
            let disk = lanes.disk.clone();
            let budget = storage.clone();
            let document = settings.effective_document_id(&paths);
            Arc::new(PrepareMastersService::new(
                store.clone(),
                editing.clone(),
                export.clone(),
                previews.clone(),
                clock.clone(),
                Arc::new(move || {
                    let reason =
                        if runtime.capture_in_progress() || runtime.uploads_in_progress() > 0 {
                            "capture"
                        } else if gate.is_held() {
                            "take-back"
                        } else if disk
                            .query(&document)
                            .is_ok_and(|space| space.available_bytes < budget.min_free_bytes())
                        {
                            "disk"
                        } else {
                            return None;
                        };
                    Some(reason.to_owned())
                }),
                settings.export.prepare_masters,
            ))
        };
        let prepare_background = if run_startup {
            let worker_stop = stop.clone();
            let worker = prepare_masters.clone();
            Some(thread::spawn(move || {
                let mut last = std::time::Instant::now() - Duration::from_secs(2);
                while !worker_stop.load(Ordering::Relaxed) {
                    if last.elapsed() >= Duration::from_secs(1) {
                        last = std::time::Instant::now();
                        if let Err(error) = worker.tick() {
                            tracing::warn!(%error, "master preparation deferred");
                        }
                    }
                    thread::sleep(Duration::from_millis(250));
                }
            }))
        } else {
            None
        };
        let storage_background = if run_startup {
            let worker_stop = stop.clone();
            let worker = storage.clone();
            Some(thread::spawn(move || {
                while !worker_stop.load(Ordering::Relaxed) {
                    if let Err(error) = worker.tick() {
                        tracing::warn!(%error, "storage clean-up deferred");
                    }
                    thread::sleep(Duration::from_millis(250));
                }
            }))
        } else {
            None
        };
        // H1 (10H §6, §8): remote items; the background step runs only with the startup work, like
        // the storage clean-up.
        // H3 (MC-H4.1, projection r0 L4): bring back asks the editor's document for the capture
        // root each time (a press; never the arrival service's cached answer).
        // NE20 (plan A5): while Capture One is not in the app's path, the app-owned root (a new
        // item's folder); an item's existing folder stays in the root that holds it.
        let capture_root: psm_core::services::remote::CaptureRootSource = if editing_needed {
            let editing = editing.clone();
            Arc::new(move || {
                Ok(std::fs::canonicalize(
                    editing.inspect_document()?.capture_root,
                )?)
            })
        } else {
            let app_root = app_capture_root.clone();
            Arc::new(move || create_capture_root(&app_root))
        };
        let remote = Arc::new(RemoteItems::new(
            store.clone(),
            commerce.clone(),
            editing.clone(),
            paths.root.join("previews"),
            capture_root,
            clock.clone(),
            events.clone(),
            health.clone(),
            history.clone(),
            psm_core::mechanisms::remote::SEARCH_CACHE_LIMIT_BYTES,
        ));
        // NE20 (plan A5): the roots a brought-back item's folder may already be in, and the
        // folder sync only for a Capture One-sourced session while Capture One is needed.
        if !editing_needed {
            let roots = arrival.clone();
            let develop = Arc::downgrade(&develop_service);
            remote.set_bring_back_roots(psm_core::services::remote::BringBackRoots {
                roots: Arc::new(move || roots.capture_roots().unwrap_or_default()),
                sync_folder: Arc::new(move |session_id| {
                    develop.upgrade().is_some_and(|develop| {
                        develop.editing_needed()
                            && develop.session_source(session_id)
                                == psm_core::domain::develop::DevelopSource::CaptureOne
                    })
                }),
            });
        } else {
            let develop = Arc::downgrade(&develop_service);
            remote.set_bring_back_roots(psm_core::services::remote::BringBackRoots {
                roots: Arc::new(Vec::new),
                sync_folder: Arc::new(move |session_id| {
                    develop.upgrade().is_none_or(|develop| {
                        develop.session_source(session_id)
                            == psm_core::domain::develop::DevelopSource::CaptureOne
                    })
                }),
            });
        }
        // H4 (MC-H3.6): a publish preview reads an `Unknown` item's pictures first.
        if let Some(publish) = &publish {
            publish.set_remote(remote.clone());
        }
        let remote_background = run_startup.then(|| {
            let worker_stop = stop.clone();
            let worker = remote.clone();
            thread::spawn(move || {
                while !worker_stop.load(Ordering::Relaxed) {
                    match worker.run_pending() {
                        Ok(Pending::Worked) => continue,
                        Ok(Pending::Idle | Pending::Waiting) => {}
                        Err(error) => tracing::warn!(%error, "remote items deferred"),
                    }
                    thread::sleep(Duration::from_millis(250));
                }
            })
        });
        // C1: the conversations service (no request and no Keychain read here: the key is read at
        // the first `tick` or `connection()`, on a worker thread).
        let (conversations, labels_provider) =
            conversations::build_service(conversations::ServiceParts {
                paths: paths.clone(),
                store: store.clone(),
                secrets: camera_runtime.secret_store(),
                shop: integration.as_ref().map(|i| i.shop_domain.clone()),
                integration: integration.as_ref().map(|i| i.kind.clone()),
                clock: clock.clone(),
                events: events.clone(),
                lane: lanes.conversations.clone(),
            });
        // MG1 (09D §4): the work tracker's settings service over the Manager adapter (no call here).
        let work = work::build_work(work::WorkParts {
            paths: paths.clone(),
            secrets: camera_runtime.secret_store(),
            clock: clock.clone(),
            events: events.clone(),
            health: health.clone(),
            store: store.clone(),
            remote: remote.clone(),
            runtime: lanes.work.clone(),
        });
        // MG7 (MC-MG12): a publish freezes the photographer and commits its completion row.
        if let Some(publish) = &publish {
            publish.set_work(work.clone());
        }
        // MG3 (MC-MG9 §1 (c)): a new photo of the tracked item is an activity signal.
        events.observe(Arc::new(work::PhotoSignal(work.clone())));
        // MT1A (MC-MG9 §1 (d)): every photographer step, undo and redo is an activity signal.
        history.set_activity(work.clone());
        // MG3 (TK.2): the activity lane, only with the startup work.
        let work_background =
            run_startup.then(|| work::start_activity_lane(stop.clone(), work.clone()));
        // MG7 (TK.2): the outbox lane, only with the startup work.
        let outbox_background = if run_startup {
            match work::start_outbox_lane(stop.clone(), work.clone()) {
                Ok(handle) => Some(handle),
                Err(error) => {
                    tracing::warn!(target: "psm::work", %error, "work.outbox lane not started");
                    None
                }
            }
        } else {
            None
        };
        // L1: the labels service over the same adapter, told by the conversations service.
        let labels = labels::build_service(labels::ServiceParts {
            conversations: conversations.clone(),
            provider: labels_provider,
            store: store.clone(),
            remote: remote.clone(),
            commerce: commerce.clone(),
            files: labels::files_for(&paths),
            clock: clock.clone(),
            events: events.clone(),
        });
        // C1 (MC-C1.7): the pull, every 250 ms and again at once while a check has more pages;
        // only with the startup work, like the storage clean-up.
        let conversations_background = run_startup.then(|| {
            let worker_stop = stop.clone();
            let worker = conversations.clone();
            let worker_clock = clock.clone();
            thread::spawn(move || {
                while !worker_stop.load(Ordering::Relaxed) {
                    match worker.tick(worker_clock.now_ms()) {
                        Ok(tick) if tick.more => continue,
                        Ok(_) => {}
                        Err(error) => tracing::warn!(%error, "conversations check deferred"),
                    }
                    thread::sleep(CONVERSATIONS_WAKE);
                }
            })
        });
        camera_runtime.bind(AppBinding {
            store: store.clone(),
            events: events.clone(),
            health: health.clone(),
            previous_health,
            provider: camera.clone(),
            paths: paths.clone(),
            camera_settings: settings.camera,
            capture_root: settings.effective_document_id(&paths),
            editing: editing.clone(),
            scripting: scripting.clone(),
            provision: provision.clone(),
            document_id: settings
                .effective_document_id(&paths)
                .to_string_lossy()
                .into_owned(),
            gate: lanes.gate.clone(),
            document_configured: settings
                .document_id
                .as_deref()
                .is_some_and(|id| !id.is_empty()),
            app_capture_root: (!editing_needed).then(|| app_capture_root.clone()),
            editing_needed,
        });
        let mut app = Self {
            paths,
            settings,
            provision,
            store,
            spool,
            nudge,
            hooks_compiled,
            health,
            editing,
            camera,
            camera_runtime,
            develop: lanes.develop.clone(),
            develop_service,
            readiness,
            commerce,
            research: research_wiring
                .as_ref()
                .map(|wiring| wiring.service.clone() as Arc<dyn ResearchApi>),
            writer: research_wiring
                .as_ref()
                .map(|wiring| wiring.service.clone() as Arc<dyn WriterApi>),
            illustrator: research_wiring
                .as_ref()
                .map(|wiring| wiring.service.clone() as Arc<dyn IllustratorApi>),
            research_runner: research_wiring,
            jobs,
            publish_jobs,
            render_jobs,
            arrival,
            previews,
            follow,
            compositions,
            export,
            publish,
            events,
            history,
            clock,
            storage,
            prepare_masters,
            conversations,
            work,
            labels,
            remote,
            editing_needed,
            scripting,
            lanes,
            run_startup,
            commerce_override,
            stop,
            background: Some(background),
            arrival_background,
            camera_background,
            publish_background,
            render_background,
            storage_background,
            prepare_background,
            research_background,
            conversations_background,
            remote_background,
            work_background,
            outbox_background,
            kept,
            housekeeping_background: None,
        };
        // KV2 (CR28): production start-up and the App rebuilt after a settings save fill the kept
        // views on their own thread, after the background loops; tests start them themselves.
        if run_startup {
            kept::start(&app.handles());
            // DB4 (b): the database's housekeeping, its first pass once the kept views are ready.
            let kept = app.kept.clone();
            match housekeeping::start(
                app.store.clone(),
                app.clock.clone(),
                app.stop.clone(),
                Box::new(move || kept.is_ready()),
            ) {
                Ok(handle) => app.housekeeping_background = Some(handle),
                Err(error) => {
                    tracing::warn!(target: "psm::store", "db.housekeeping_failed error={error}")
                }
            }
        }
        Ok(app)
    }
    /// One turn of the research runner (what its thread does; `false` while a turn is running).
    pub fn research_tick(&self, now_ms: i64) -> Result<bool> {
        match &self.research_runner {
            Some(runner) => runner.tick(now_ms),
            None => Ok(false),
        }
    }
    pub fn nudge_port(&self) -> u16 {
        self.nudge.port()
    }
    pub fn nudge_addr(&self) -> std::net::SocketAddr {
        self.nudge.addr()
    }
    /// The editing start-up (launch, provisioning, hooks, document, capture folder); NE20 (plan
    /// Task 4, A3): nothing while Capture One is not in the app's path for this build.
    pub fn startup(&self) -> Result<()> {
        if !self.editing_needed {
            tracing::info!(target: "psm::develop", "editing.skipped reason=not_needed");
            return Ok(());
        }
        let remember = remember_capture_one_root(&self.paths);
        (EditingStartup {
            provider: self.editing.as_ref(),
            store: self.store.as_ref(),
            health: self.health.as_ref(),
            provision: &self.provision,
            camera: Some(self.camera.as_ref()),
            follow: Some(self.follow.as_ref()),
            remember_root: Some(&remember),
        })
        .run()
    }

    /// The user-lane scripting (gated; R-I32's check applies to it).
    pub fn user_lane(&self) -> Arc<dyn CaptureOneScripting> {
        self.lanes.user.clone()
    }
    /// The process-wide editor-launch gate (R-I32).
    pub fn launch_gate(&self) -> Arc<LaunchGate> {
        self.lanes.gate.clone()
    }
    /// The process-wide start order (R-I31).
    pub fn start_order(&self) -> Arc<StartOrder> {
        self.lanes.start_order.clone()
    }
    /// The master-render disk guard's free-space source (P56 C3(d); a test stands in for the disk).
    pub fn disk_space(&self) -> Arc<editing::capture_one::adapter::DiskSpace> {
        self.lanes.disk.clone()
    }

    /// ch12 §Health: re-runs the editing startup checks (document, hooks, recipes, capture
    /// folder), the camera status and the integration checks (09A MC-23/MC-24), then reports.
    pub fn health_check(&self) -> Result<psm_core::domain::HealthReport> {
        self.handles().health_check()
    }

    /// The settings as shown (client secret masked, effective preview delay; ch12 §Settings).
    pub fn settings_get(&self) -> Result<serde_json::Value> {
        self.handles().settings_get()
    }

    /// Applies a settings patch: validated, written atomically with mode 0600, then the runtime
    /// is reopened over the new settings so providers, export folder and preview delay take
    /// effect, and `health_changed` is emitted. A theme-only change does not reopen.
    pub fn settings_set(&mut self, patch: &serde_json::Value) -> Result<serde_json::Value> {
        let prepared = self.settings_set_context().prepare(patch)?;
        let (value, old) = self.apply_settings(prepared)?;
        if let Some(mut old) = old {
            old.shutdown();
        }
        Ok(value)
    }

    /// Stops the background workers (idempotent; also run on drop).
    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.kept.stop();
        if let Some(bg) = self.background.take() {
            // P63 (backlog P62 r3): starting a macOS folder watcher can take tens of seconds; a
            // thread still inside it leaves on its own (it checks `stop` first), so shutdown does
            // not wait for it longer than `BACKGROUND_JOIN_BOUND`.
            let end = std::time::Instant::now() + BACKGROUND_JOIN_BOUND;
            while !bg.is_finished() && std::time::Instant::now() < end {
                thread::sleep(Duration::from_millis(5));
            }
            if bg.is_finished() {
                let _ = bg.join();
            } else {
                tracing::info!(
                    "background thread still starting its folder watcher; not waited for"
                );
            }
        }
        if let Some(bg) = self.arrival_background.take() {
            // Like the loop above: starting the capture folder watcher can take a while.
            let end = std::time::Instant::now() + BACKGROUND_JOIN_BOUND;
            while !bg.is_finished() && std::time::Instant::now() < end {
                thread::sleep(Duration::from_millis(5));
            }
            if bg.is_finished() {
                let _ = bg.join();
            }
        }
        if let Some(bg) = self.camera_background.take() {
            let _ = bg.join();
        }
        // DB4 (b): it looks at `stop` every `HOUSEKEEPING_POLL` and between clearing batches.
        if let Some(bg) = self.housekeeping_background.take() {
            let _ = bg.join();
        }
        if let Some(bg) = self.publish_background.take() {
            let _ = bg.join();
        }
        if let Some(bg) = self.render_background.take() {
            let _ = bg.join();
        }
        if let Some(bg) = self.storage_background.take() {
            let _ = bg.join();
        }
        if let Some(bg) = self.prepare_background.take() {
            let _ = bg.join();
        }
        if let Some(bg) = self.conversations_background.take() {
            // C1 (master plan §4 Service): a thread inside a request (up to 20 s) is not waited
            // for; it leaves after its apply, and the lane keeps it from interleaving with the
            // next App's thread.
            let end = std::time::Instant::now() + BACKGROUND_JOIN_BOUND;
            while !bg.is_finished() && std::time::Instant::now() < end {
                thread::sleep(Duration::from_millis(5));
            }
            if bg.is_finished() {
                let _ = bg.join();
            }
        }
        if let Some(bg) = self.work_background.take() {
            // MG3: a thread inside an activity call (up to 15 s) is not waited for longer than
            // the bound; it leaves after the call (it checks `stop` first).
            let end = std::time::Instant::now() + BACKGROUND_JOIN_BOUND;
            while !bg.is_finished() && std::time::Instant::now() < end {
                thread::sleep(Duration::from_millis(5));
            }
            if bg.is_finished() {
                let _ = bg.join();
            }
        }
        if let Some(bg) = self.outbox_background.take() {
            // MG7: a thread inside a delivery (up to two 15 s calls) is not waited for longer
            // than the bound; it leaves after the call (it checks `stop` first).
            let end = std::time::Instant::now() + BACKGROUND_JOIN_BOUND;
            while !bg.is_finished() && std::time::Instant::now() < end {
                thread::sleep(Duration::from_millis(5));
            }
            if bg.is_finished() {
                let _ = bg.join();
            }
        }
        if let Some(bg) = self.remote_background.take() {
            // H1: a thread inside a shop read is not waited for longer than the bound; it leaves
            // after the read (it checks `stop` first).
            let end = std::time::Instant::now() + BACKGROUND_JOIN_BOUND;
            while !bg.is_finished() && std::time::Instant::now() < end {
                thread::sleep(Duration::from_millis(5));
            }
            if bg.is_finished() {
                let _ = bg.join();
            }
        }
        if let Some(bg) = self.research_background.take() {
            // MC-A6 Quit: a run inside a provider call is not waited for; it stays `running` and
            // the next launch re-queues its job.
            let end = std::time::Instant::now() + BACKGROUND_JOIN_BOUND;
            while !bg.is_finished() && std::time::Instant::now() < end {
                thread::sleep(Duration::from_millis(5));
            }
            if bg.is_finished() {
                let _ = bg.join();
            }
        }
    }

    /// Rebuilds the runtime over the current `settings.json`, keeping the event target.
    pub fn reopen(&mut self) -> Result<()> {
        let next = Self::build(
            self.paths.clone(),
            self.scripting.clone(),
            self.lanes.clone(),
            self.clock.clone(),
            self.run_startup,
            self.commerce_override.clone(),
            false,
            Some(self.history.store()),
            self.camera_runtime.clone(),
            Some(self.health.clone()),
        )?;
        self.shutdown();
        self.events.transfer_target_to(&next.events);
        let old = std::mem::replace(self, next);
        drop(old);
        Ok(())
    }
}

fn settings_value(settings: &Settings) -> Result<serde_json::Value> {
    serde_json::to_value(settings).map_err(|e| psm_core::Error::InvalidData(e.to_string()))
}

pub fn commerce_from_settings(
    settings: &Settings,
    clock: Arc<dyn Clock>,
) -> Result<Option<Arc<dyn CommerceAdapter>>> {
    let Some(integration) = settings.integration_settings()? else {
        return Ok(None);
    };
    if integration.kind != "shopify" {
        return Ok(None);
    }
    let transport = Arc::new(ReqwestTransport::new()?);
    Ok(Some(Arc::new(
        ShopifyAdapter::new(
            ShopifyConfig::from(&integration),
            transport,
            clock,
            PollConfig::default(),
        )
        .with_dimension_illustrations_key(&integration.dimension_illustrations_key),
    )))
}

pub struct EventHub {
    state: std::sync::Mutex<EventHubState>,
    /// IA4 (CR21): the one session revision counter, bumped before the observers hear a change;
    /// carried to the next App's hub on a rebuild (so it never goes back).
    revisions: std::sync::Mutex<Arc<psm_core::services::revisions::Revisions>>,
    /// IA3 (CR21): the one memory of request outcomes (the Mac's and the phones'), carried too.
    requests: std::sync::Mutex<Arc<psm_core::services::requests::RequestMemory>>,
}
impl Default for EventHub {
    /// A hub whose revisions start at the system clock's seed (SY1).
    fn default() -> Self {
        Self::with_seed(psm_core::services::revisions::Revisions::seed_at(
            SystemClock.now_ms(),
        ))
    }
}
/// CS7 (`master_plan_live.md` §5): a session switch forgets the held current shot. The holder
/// lives with the camera runtime (one per process); each App's hub observes for it.
struct CurrentShotObserver(Arc<psm_core::services::current_shot::CurrentShots>);
impl EventSink for CurrentShotObserver {
    fn emit(&self, event: AppEvent) {
        if matches!(event, AppEvent::ActiveSessionChanged { .. }) {
            self.0.clear();
        }
    }
}
#[derive(Default)]
struct EventHubState {
    target: Option<Arc<dyn EventSink>>,
    queued: Vec<AppEvent>,
    /// Sinks inside the app that hear every event as it is emitted (R7·U1: research).
    observers: Vec<Arc<dyn EventSink>>,
    /// Observers that outlive an App (LV3·C28: the phone server): a settings save that rebuilds
    /// the App hands them to the new App's hub with the target.
    carried: Vec<Arc<dyn EventSink>>,
}
fn same_sink(a: &Arc<dyn EventSink>, b: &Arc<dyn EventSink>) -> bool {
    std::ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b))
}
impl EventHub {
    /// A hub whose revisions start at `seed` (IA4: `max(1, now_ms) × 1000` at the App's build).
    pub fn with_seed(seed: u64) -> Self {
        Self {
            state: std::sync::Mutex::default(),
            revisions: std::sync::Mutex::new(Arc::new(
                psm_core::services::revisions::Revisions::new(seed),
            )),
            requests: std::sync::Mutex::default(),
        }
    }
    /// IA4: the session revisions (one counter for the Mac and the phone).
    pub fn revisions(&self) -> Arc<psm_core::services::revisions::Revisions> {
        self.revisions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    /// IA3: the memory of request outcomes.
    pub fn requests(&self) -> Arc<psm_core::services::requests::RequestMemory> {
        self.requests
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
    /// A rebuild (`apply_settings`): the new App's hub takes this hub's target, its carried
    /// observers, its revisions and its request memory.
    pub fn transfer_target_to(&self, other: &EventHub) {
        *other.revisions.lock().unwrap_or_else(|e| e.into_inner()) = self.revisions();
        *other.requests.lock().unwrap_or_else(|e| e.into_inner()) = self.requests();
        let (target, carried) = match self.state.lock() {
            Ok(state) => (state.target.clone(), state.carried.clone()),
            Err(_) => return,
        };
        for observer in carried {
            other.observe_carried(observer);
        }
        if let Some(target) = target {
            other.set_target(target);
        }
    }
    /// Registers a process-lifetime observer: it hears every event like [`Self::observe`]'s, and
    /// follows the target to the next App's hub on a rebuild. Registering the same observer
    /// again does nothing.
    pub fn observe_carried(&self, observer: Arc<dyn EventSink>) {
        if let Ok(mut state) = self.state.lock()
            && !state.carried.iter().any(|o| same_sink(o, &observer))
        {
            state.carried.push(observer);
        }
    }
    /// Registers a sink that hears every event when it is emitted (before the target).
    pub fn observe(&self, observer: Arc<dyn EventSink>) {
        if let Ok(mut state) = self.state.lock() {
            state.observers.push(observer);
        }
    }
    pub fn set_target(&self, target: Arc<dyn EventSink>) {
        if let Ok(mut state) = self.state.lock() {
            let queued = std::mem::take(&mut state.queued);
            state.target = Some(target.clone());
            drop(state);
            for event in queued {
                target.emit(event);
            }
        }
    }
}
impl EventSink for EventHub {
    fn emit(&self, event: AppEvent) {
        // IA4: an announced change of a session takes the next revision before anyone hears it.
        let revisions = self.revisions();
        let bumped = match &event {
            AppEvent::SessionChanged { session_id }
            | AppEvent::PhotoAdded { session_id, .. }
            | AppEvent::PhotoChanged { session_id, .. }
            | AppEvent::ActiveSessionChanged {
                session_id: Some(session_id),
            } => Some((*session_id, revisions.bump(*session_id))),
            AppEvent::ActiveSessionChanged { session_id: None } => {
                revisions.advance();
                None
            }
            _ => None,
        };
        let observers: Vec<Arc<dyn EventSink>> = self
            .state
            .lock()
            .map(|state| {
                state
                    .observers
                    .iter()
                    .chain(state.carried.iter())
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        for observer in observers {
            observer.emit(event.clone());
        }
        if let Ok(mut state) = self.state.lock() {
            if let Some(target) = state.target.clone() {
                drop(state);
                target.emit(event);
                // IA8: the target (the window) hears the revision the change took.
                if let Some((session_id, rev)) = bumped {
                    target.revision(session_id, rev);
                }
            } else {
                state.queued.push(event);
            }
        }
    }
}

struct HashJob {
    store: Arc<dyn Store>,
}
impl JobHandler for HashJob {
    fn run(&self, job: &Job, _: i64) -> Result<()> {
        self.store.set_raw_hash(
            &job.target,
            &sha256_file(std::path::Path::new(&job.target))?,
        )
    }
}
struct OriginalPreviewJob {
    store: Arc<dyn Store>,
    paths: AppPaths,
    events: Arc<dyn EventSink>,
}
impl JobHandler for OriginalPreviewJob {
    fn run(&self, job: &Job, _: i64) -> Result<()> {
        let key = path_key(&job.target);
        let dest = self
            .paths
            .root
            .join("previews")
            .join(&key[..2])
            .join(&key)
            .join("original.jpg");
        let source = std::path::Path::new(&job.target);
        // MC-H4.6: a JPEG photo (a brought-back picture) is its own preview; every other
        // extension keeps the embedded-JPEG path.
        let is_jpeg = source
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .is_some_and(|e| e == "jpg" || e == "jpeg");
        let extracted = if is_jpeg {
            JpegSource.extract(source, &dest)?
        } else {
            EmbeddedJpeg.extract(source, &dest)?
        };
        self.store.set_original_preview(
            &job.target,
            extracted
                .map(|_| dest.to_string_lossy().into_owned())
                .as_deref(),
            extracted.and_then(|e| e.orientation).map(i64::from),
        )?;
        if let Some(frame) = extracted.and_then(|e| e.compose_frame) {
            self.store.adopt_frame(
                &job.target,
                Fingerprint {
                    frame,
                    source: FrameSource::Camera,
                    geometry: EditorGeometry::default(),
                    native: None,
                },
            )?;
        }
        for photo in self.store.photos_for_raw(&job.target)? {
            self.events.emit(AppEvent::PhotoChanged {
                photo_id: photo.id,
                session_id: photo.session_id,
            });
        }
        Ok(())
    }
}
struct RenderPreviewJob {
    previews: Arc<PreviewService>,
}
impl JobHandler for RenderPreviewJob {
    fn run(&self, job: &Job, _: i64) -> Result<()> {
        self.previews.request_initial(&job.target)
    }
}

/// An export interrupted by a restart: its renders and staging folder belonged to the previous
/// process, so the run (and its `render_master` tracking rows) is abandoned (the user exports
/// again); its rows must not block the queue.
struct InterruptedExport;
impl JobHandler for InterruptedExport {
    fn run(&self, job: &Job, _: i64) -> Result<()> {
        tracing::info!(job = job.id, "export interrupted by a restart; abandoned");
        Ok(())
    }
}
struct PublishJob {
    service: Arc<PublishService>,
    store: Arc<dyn Store>,
    paths: AppPaths,
    health: Arc<HealthService>,
}

/// Changelog 45 (P65): the stock default for new items, `commerce.inventory_default` in
/// settings.json (read from the file each time; written in place, other keys unchanged).
/// The illustrator's delivered files under `<data>/illustrations/` (WebP or PNG, the row's format,
/// MC-DI13), and (UCo CP.6) its cards: the
/// illustrator is set once research is built; without it `lines_missing` is an error the preview
/// turns into no count (D20), and `waiting` and `bring_up_to_date` ones that stop it (DS6, DS9).
struct IllustratorPublishDrawings {
    paths: AppPaths,
    illustrator: std::sync::OnceLock<Arc<dyn IllustratorApi>>,
}
impl psm_core::services::publish::PublishDrawings for IllustratorPublishDrawings {
    fn delivered_path(
        &self,
        webp_sha: &str,
        format: psm_core::domain::illustration::DeliveredFormat,
    ) -> std::path::PathBuf {
        psm_research::illustrator::files::IllustrationFiles::new(&self.paths.root)
            .delivered_path(webp_sha, format)
    }
    fn lines_missing(&self, session_id: i64) -> Result<std::collections::HashSet<i64>> {
        let illustrator = self
            .illustrator
            .get()
            .ok_or_else(|| psm_core::Error::InvalidData("no illustrator".into()))?;
        Ok(illustrator
            .list(session_id)?
            .cards
            .into_iter()
            .filter(|card| !card.unplaced.is_empty())
            .filter_map(|card| card.illustration_id)
            .collect())
    }
    fn bring_up_to_date(&self, session_id: i64) -> Result<std::collections::HashSet<i64>> {
        self.illustrator
            .get()
            .ok_or_else(|| psm_core::Error::InvalidData("no illustrator".into()))?
            .bring_up_to_date(session_id)
    }
    /// DS6: the cards already say which views wait (MC-DI12, its exception applied). DS7: also one
    /// whose lines do not fit the sheet (MC-DI10).
    fn waiting(&self, session_id: i64) -> Result<std::collections::HashSet<i64>> {
        let illustrator = self
            .illustrator
            .get()
            .ok_or_else(|| psm_core::Error::InvalidData("no illustrator".into()))?;
        Ok(illustrator
            .list(session_id)?
            .cards
            .into_iter()
            .filter(|card| {
                matches!(
                    card.state.as_str(),
                    "not_set_up" | "waiting_values" | "too_many_lines"
                )
            })
            .filter_map(|card| card.illustration_id)
            .collect())
    }
}

pub struct SettingsStockDefaults {
    paths: AppPaths,
    write: std::sync::Mutex<()>,
}
impl SettingsStockDefaults {
    pub fn new(paths: AppPaths) -> Self {
        Self {
            paths,
            write: std::sync::Mutex::new(()),
        }
    }
}
impl psm_core::ports::commerce::StockDefaults for SettingsStockDefaults {
    fn get(&self) -> Result<Option<psm_core::domain::publish::StockChoice>> {
        Ok(Settings::open(&self.paths)?
            .commerce
            .inventory_default
            .map(|d| psm_core::domain::publish::StockChoice {
                location_id: d.location_id,
                location_name: d.location_name,
                quantity: d.quantity,
            }))
    }
    fn remember(&self, choice: &psm_core::domain::publish::StockChoice) -> Result<()> {
        let _write = self
            .write
            .lock()
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        let mut settings = Settings::open(&self.paths)?;
        settings.commerce.inventory_default = Some(psm_infra::settings_file::InventoryDefault {
            location_id: choice.location_id.clone(),
            location_name: choice.location_name.clone(),
            quantity: choice.quantity,
        });
        Settings::set(&self.paths, &settings)
    }
}
impl JobHandler for PublishJob {
    /// Changelog 45 (P65): a publish waiting for its export (or for Capture One) is looked at
    /// again at least every 15 s.
    fn max_backoff_ms(&self) -> Option<i64> {
        Some(15_000)
    }
    fn run(&self, job: &Job, _: i64) -> Result<()> {
        let id = job
            .target
            .parse::<i64>()
            .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
        let was_done = self.store.publish_item(id)?.step == PublishStep::Done;
        self.service.run_item(id)?;
        if !was_done && self.store.publish_item(id)?.step == PublishStep::Done {
            match backup::create(&self.paths) {
                Ok(()) => self.health.clear("backup_failed"),
                Err(error) => {
                    tracing::warn!(%error, "post-publish backup failed");
                    self.health.set("backup_failed", error.to_string());
                }
            }
        }
        Ok(())
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// R7·U1: the research engine joined to the app. H8: this only constructs and connects; every
/// research rule is in `psm_research`. One runner turn at a time (`busy`), so the engine's
/// `tick` is called from exactly one place (MC-A6: one running run app-wide; R4 review).
pub struct ResearchWiring {
    service: Arc<psm_research::service::ResearchService>,
    jobs: JobRunner,
    store: Arc<SqliteStore>,
    /// Sessions whose photos may have changed since the last turn: `true` = a photo event
    /// (created, changed, a source arrived), `false` = an undo step only (counted when it moved
    /// the session's `change_seq`, MC-6; an attribute edit does not).
    changed: std::sync::Mutex<std::collections::BTreeMap<i64, bool>>,
    /// The last `change_seq` seen per session.
    seen: std::sync::Mutex<std::collections::HashMap<i64, i64>>,
    busy: std::sync::Mutex<()>,
    /// ID2 (DI5.7): sessions whose photos, values or research answers may have changed; told to the
    /// illustrator at the start of the next turn (never from inside an event: the engine may be
    /// the one emitting it).
    /// Session → when the first such change since the last turn was heard (ms).
    illustrator_noted: std::sync::Mutex<std::collections::BTreeMap<i64, i64>>,
    clock: Arc<dyn Clock>,
    /// When call records were last purged (MC-A11: at launch, then hourly; UTC ms).
    last_purge: std::sync::Mutex<i64>,
}

/// MC-A11: call records are purged at launch and then every hour.
const RESEARCH_PURGE_EVERY_MS: i64 = 3_600_000;

impl ResearchWiring {
    /// MC-A11 retention, at launch and when an hour has passed since the last purge.
    fn purge_if_due(&self, now_ms: i64, at_launch: bool) {
        let Ok(mut last) = self.last_purge.lock() else {
            return;
        };
        if !at_launch && now_ms.saturating_sub(*last) < RESEARCH_PURGE_EVERY_MS {
            return;
        }
        *last = now_ms;
        if let Err(error) = self.service.purge_expired(now_ms) {
            tracing::warn!(%error, "research call records not purged");
        }
    }

    /// One turn of the research runner: the engine hears of the sessions that changed (outside
    /// every other service's transaction), starts what may start, then runs the due research
    /// jobs. `Ok(false)` when another turn is in progress (a wake-up never runs a second one).
    pub fn tick(&self, now_ms: i64) -> Result<bool> {
        let _turn = match self.busy.try_lock() {
            Ok(guard) => guard,
            Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => return Ok(false),
        };
        let changed = std::mem::take(
            &mut *self
                .changed
                .lock()
                .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?,
        );
        for (session_id, photo_event) in changed {
            let seq = self
                .store
                .session(session_id)
                .map(|s| s.session.change_seq)
                .ok();
            let moved = {
                let mut seen = self
                    .seen
                    .lock()
                    .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?;
                match seq {
                    Some(seq) => seen.insert(session_id, seq) != Some(seq),
                    None => false,
                }
            };
            if photo_event || moved {
                self.service.session_changed(session_id);
            }
        }
        let noted = std::mem::take(
            &mut *self
                .illustrator_noted
                .lock()
                .map_err(|e| psm_core::Error::InvalidData(e.to_string()))?,
        );
        for (session_id, at_ms) in noted {
            self.service.illustrator_noted_at(session_id, at_ms);
        }
        self.purge_if_due(now_ms, false);
        self.service.tick()?;
        self.jobs.tick(now_ms)?;
        Ok(true)
    }

    fn note_illustrator(&self, session_id: i64) {
        let now = self.clock.now_ms();
        if let Ok(mut noted) = self.illustrator_noted.lock() {
            noted.entry(session_id).or_insert(now);
        }
    }

    fn note(&self, session_id: i64, photo_event: bool) {
        if let Ok(mut changed) = self.changed.lock() {
            let entry = changed.entry(session_id).or_insert(false);
            *entry |= photo_event;
        }
    }
}

/// Hears the app's events and notes the sessions whose photos may have changed (MC-A6 "a
/// change"); the research runner's next turn tells the engine.
struct ResearchObserver(std::sync::Weak<ResearchWiring>);

impl EventSink for ResearchObserver {
    fn emit(&self, event: AppEvent) {
        // ID2 (DI5.7): a value, a photo or the research's answers may change what a drawing shows;
        // the illustrator looks at the session on the runner's next turn (no call is made). DS7
        // (MC-DI11): a session whose publish ended is asked again; until then it was left alone.
        if let (
            AppEvent::PhotoAdded { session_id, .. }
            | AppEvent::PhotoChanged { session_id, .. }
            | AppEvent::SessionChanged { session_id }
            | AppEvent::HistoryChanged { session_id, .. }
            | AppEvent::ResearchChanged { session_id, .. }
            | AppEvent::PublishProgress {
                session_id,
                step: PublishStep::Done | PublishStep::Failed | PublishStep::Cancelled,
                ..
            },
            Some(wiring),
        ) = (&event, self.0.upgrade())
        {
            wiring.note_illustrator(*session_id);
        }
        let (session_id, photo_event) = match event {
            AppEvent::PhotoAdded { session_id, .. }
            | AppEvent::PhotoChanged { session_id, .. }
            | AppEvent::SessionChanged { session_id } => (session_id, true),
            AppEvent::HistoryChanged { session_id, .. } => (session_id, false),
            _ => return,
        };
        if let Some(wiring) = self.0.upgrade() {
            wiring.note(session_id, photo_event);
        }
    }
}

/// What a test puts in place of the research adapters and the real-time wait between attempts
/// (as `camera::support::with_test_manifest`, keyed by the data folder; survives a reopen).
#[derive(Clone)]
pub struct ResearchTestSeams {
    pub providers: psm_research::ports::Providers,
    pub wait: psm_research::gateway::Waiter,
    /// ID2: the illustrator's subject cut-out (`None`: the real one, `VisionCutout`).
    pub cutout: Option<Arc<dyn psm_illustrate::cutout::Cutout>>,
}

static RESEARCH_TEST_SEAMS: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashMap<std::path::PathBuf, ResearchTestSeams>>,
> = std::sync::OnceLock::new();

pub fn with_test_research(paths: &AppPaths, seams: ResearchTestSeams) {
    if let Ok(mut all) = RESEARCH_TEST_SEAMS.get_or_init(Default::default).lock() {
        all.insert(paths.root.clone(), seams);
    }
}

static TRASH_TEST_SEAMS: std::sync::OnceLock<
    std::sync::Mutex<
        std::collections::HashMap<std::path::PathBuf, Arc<dyn psm_core::ports::trash::Trash>>,
    >,
> = std::sync::OnceLock::new();

/// A17: the suite's stand-in for the macOS Trash for the app at `paths` (no test ever moves a
/// file to the real Trash).
pub fn with_test_trash(paths: &AppPaths, trash: Arc<dyn psm_core::ports::trash::Trash>) {
    if let Ok(mut all) = TRASH_TEST_SEAMS.get_or_init(Default::default).lock() {
        all.insert(paths.root.clone(), trash);
    }
}

fn trash_for(paths: &AppPaths) -> Arc<dyn psm_core::ports::trash::Trash> {
    TRASH_TEST_SEAMS
        .get()
        .and_then(|all| all.lock().ok()?.get(&paths.root).cloned())
        .unwrap_or_else(|| Arc::new(psm_infra::trash::MacTrash))
}

fn research_test_seams(paths: &AppPaths) -> Option<ResearchTestSeams> {
    RESEARCH_TEST_SEAMS
        .get()
        .and_then(|all| all.lock().ok()?.get(&paths.root).cloned())
}

/// The secrets research can ever hold: the three research keys and the integration's client secret
/// (the Shopify token is fetched with it inside the commerce adapter and never reaches a research
/// record). This is what the redaction scan and the export check look for (MC-A9, MC-A11). The
/// camera's user name and passwords never reach research code, so they are not looked for: the
/// generated FTP password is a short code of digits, which turned up by chance in page text,
/// search results and image bytes, mangling records and stopping real exports (owner corrections
/// A7 2026-11-17, A9 2026-11-18).
fn research_secret_values(
    secrets: Arc<dyn SecretStore>,
    client_secret: Option<String>,
) -> psm_research::gateway::SecretValues {
    use psm_research::service::{MODEL_ACCOUNT, READER_ACCOUNT, SEARCH_ACCOUNT};
    Arc::new(move || {
        [MODEL_ACCOUNT, SEARCH_ACCOUNT, READER_ACCOUNT]
            .into_iter()
            .filter_map(|account| secrets.get(account).ok().flatten())
            .chain(client_secret.clone())
            .filter(|value| !value.trim().is_empty())
            .collect()
    })
}

/// The pieces `build_research` needs from `App::build`.
struct ResearchParts<'a> {
    paths: &'a AppPaths,
    settings: &'a Settings,
    store: &'a Arc<SqliteStore>,
    clock: &'a Arc<dyn Clock>,
    imaging: &'a Arc<dyn psm_core::ports::images::Imaging>,
    secrets: Arc<dyn SecretStore>,
    commerce: &'a Option<Arc<dyn CommerceAdapter>>,
    client_secret: Option<String>,
    events: &'a Arc<EventHub>,
}

/// R7·U1 task 1: the engine's tables, the service over the app's store, clock, imaging, secrets,
/// shop and events, its dedicated runner, and the observer on the app's events.
fn build_research(parts: ResearchParts<'_>) -> Result<Arc<ResearchWiring>> {
    use psm_research::{
        config::ResearchSettings,
        service::{ResearchDeps, ResearchService},
        shop::CommerceShopFacts,
    };
    psm_research::schema::ensure(parts.store)?;
    let seams = research_test_seams(parts.paths);
    let wait: psm_research::gateway::Waiter = match &seams {
        Some(seams) => seams.wait.clone(),
        None => Arc::new(|ms| thread::sleep(Duration::from_millis(ms))),
    };
    let mut providers = match &seams {
        Some(seams) => seams.providers.clone(),
        None => psm_research::adapters::build(
            &ResearchSettings::from_slot(parts.settings.research.as_ref()),
            parts.secrets.clone(),
            psm_research::files::ResearchFiles::new(&parts.paths.root),
            wait.clone(),
        ),
    };
    // A9: the connected shop's own product pages are read through its API, not its storefront.
    if let Some(shop) = parts.commerce.clone() {
        providers.reader = providers.reader.map(|reader| {
            Arc::new(psm_research::adapters::page_reader::ShopPageReader::new(
                reader, shop,
            )) as Arc<dyn psm_research::ports::PageReader>
        });
    }
    let settings_paths = parts.paths.clone();
    let service = Arc::new(ResearchService::new(ResearchDeps {
        store: parts.store.clone(),
        clock: parts.clock.clone(),
        imaging: parts.imaging.clone(),
        data_dir: parts.paths.root.clone(),
        providers,
        secret_values: research_secret_values(parts.secrets.clone(), parts.client_secret),
        secrets: parts.secrets,
        shop: parts
            .commerce
            .clone()
            .map(|adapter| Arc::new(CommerceShopFacts::new(adapter))),
        // The only commerce adapter is Shopify's; its definitions are the form's.
        integration: parts
            .commerce
            .is_some()
            .then(|| commerce::shopify::adapter::INTEGRATION.to_owned()),
        settings: Arc::new(move || {
            Settings::open(&settings_paths)
                .ok()
                .and_then(|settings| settings.research)
        }),
        // W3: the writer reads its slot live, as research reads its own.
        writer_settings: {
            let paths = parts.paths.clone();
            Arc::new(move || {
                Settings::open(&paths)
                    .ok()
                    .and_then(|settings| settings.writer)
            })
        },
        illustrator_settings: {
            let paths = parts.paths.clone();
            Arc::new(move || {
                Settings::open(&paths)
                    .ok()
                    .and_then(|settings| settings.illustrator)
            })
        },
        // ID2 (§4.4): Apple's Vision cut-out; a test puts its own in `ResearchTestSeams`.
        cutout: seams
            .as_ref()
            .and_then(|seams| seams.cutout.clone())
            .unwrap_or_else(|| Arc::new(psm_illustrate::vision::VisionCutout)),
        events: parts.events.clone(),
        wait,
    }));
    let mut jobs = JobRunner::new(parts.store.clone()).only_kind(psm_research::job::KIND);
    jobs.register(
        psm_research::job::KIND,
        Arc::new(psm_research::job::ResearchJob::new(service.clone())),
    );
    let wiring = Arc::new(ResearchWiring {
        service,
        jobs,
        store: parts.store.clone(),
        changed: Default::default(),
        seen: Default::default(),
        busy: std::sync::Mutex::new(()),
        illustrator_noted: Default::default(),
        clock: parts.clock.clone(),
        last_purge: std::sync::Mutex::new(parts.clock.now_ms()),
    });
    wiring.purge_if_due(parts.clock.now_ms(), true);
    parts
        .events
        .observe(Arc::new(ResearchObserver(Arc::downgrade(&wiring))));
    Ok(wiring)
}

/// The pixel size of a PNG from its header (the first 24 bytes), or `None` when the file is missing or not a PNG.
fn png_size(path: &std::path::Path) -> Option<(u32, u32)> {
    use std::io::Read;
    let mut head = [0u8; 24];
    std::fs::File::open(path).ok()?.read_exact(&mut head).ok()?;
    if &head[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let width = u32::from_be_bytes(head[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(head[20..24].try_into().ok()?);
    Some((width, height))
}

/// NE20 (MC-ND14 §6, plan A2): the app-owned capture root, created on first use, canonical.
fn create_capture_root(root: &std::path::Path) -> Result<std::path::PathBuf> {
    std::fs::create_dir_all(root)?;
    Ok(std::fs::canonicalize(root)?)
}

/// NE20 (plan A11, A14): refuses a capture folder inside the app's data directory
/// (`CAPTURE_ROOT_IN_DATA`) or one Session Manager cannot write a file into
/// (`CAPTURE_ROOT_NOT_WRITABLE`). Nothing is created or left behind.
fn check_capture_root(paths: &AppPaths, root: &std::path::Path) -> Result<()> {
    use psm_core::error::{CAPTURE_ROOT_IN_DATA, CAPTURE_ROOT_NOT_WRITABLE};
    let canonical =
        |path: &std::path::Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let root = canonical(root);
    if root.starts_with(canonical(&paths.root)) {
        return Err(psm_core::Error::CaptureRootRefused(
            CAPTURE_ROOT_IN_DATA.into(),
        ));
    }
    let probe = root.join(format!(".psm-write-check-{}", std::process::id()));
    let writable = root.is_dir() && std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    if !writable {
        return Err(psm_core::Error::CaptureRootRefused(
            CAPTURE_ROOT_NOT_WRITABLE.into(),
        ));
    }
    Ok(())
}

/// NE20 (MC-ND14 §6): the Capture One root (canonical) while a photo that is not cleared has
/// its RAW there, else none.
fn kept_capture_one_root(
    store: &dyn psm_core::ports::store::Store,
    root: Option<&std::path::Path>,
) -> Result<Option<std::path::PathBuf>> {
    let Some(root) = root.and_then(|root| std::fs::canonicalize(root).ok()) else {
        return Ok(None);
    };
    Ok(psm_core::services::arrival::raws_kept_under(store, &root)?.then_some(root))
}

/// NE20 (plan A6): writes the Capture One capture root of a successful inspection to
/// `<data>/capture_one_root` (only when it changed).
fn remember_capture_one_root(paths: &AppPaths) -> impl Fn(&str) + use<> {
    let file = paths.capture_one_root_file();
    move |root: &str| {
        if std::fs::read_to_string(&file).is_ok_and(|kept| kept.trim() == root) {
            return;
        }
        if let Err(error) = std::fs::write(&file, root) {
            tracing::warn!(%error, "capture one root not remembered");
        }
    }
}

/// NE20 (plan A6): the Capture One capture root as last inspected, else the document formula
/// `<document>/Capture`; never asked of Capture One.
fn remembered_capture_one_root(
    paths: &AppPaths,
    settings: &Settings,
) -> Option<std::path::PathBuf> {
    std::fs::read_to_string(paths.capture_one_root_file())
        .ok()
        .map(|kept| kept.trim().to_owned())
        .filter(|kept| !kept.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| Some(settings.effective_document_id(paths).join("Capture")))
}

#[cfg(test)]
mod research_secret_tests {
    use super::*;
    use psm_core::domain::camera::secrets as camera;
    use std::{collections::HashMap, sync::Mutex};

    #[derive(Default)]
    struct Store(Mutex<HashMap<String, String>>);
    impl SecretStore for Store {
        fn get(&self, account: &str) -> psm_core::Result<Option<String>> {
            Ok(self.0.lock().unwrap().get(account).cloned())
        }
        fn set(&self, account: &str, value: &str) -> psm_core::Result<()> {
            self.0
                .lock()
                .unwrap()
                .insert(account.to_owned(), value.to_owned());
            Ok(())
        }
        fn delete(&self, account: &str) -> psm_core::Result<()> {
            self.0.lock().unwrap().remove(account);
            Ok(())
        }
    }

    #[test]
    fn a9_research_looks_only_for_the_secrets_research_can_hold() {
        let store = Arc::new(Store::default());
        store.set(camera::ACCESS_AUTH_USER, "admin").unwrap();
        store
            .set(camera::ACCESS_AUTH_PASSWORD, "pw-access-1")
            .unwrap();
        store.set(camera::FTP_PASSWORD, "4821").unwrap();
        store
            .set(psm_research::service::MODEL_ACCOUNT, "sk-model-3")
            .unwrap();
        store
            .set(psm_research::service::SEARCH_ACCOUNT, "serp-search-5")
            .unwrap();
        let values = research_secret_values(store, Some("client-4".into()))();
        for camera_value in ["admin", "pw-access-1", "4821"] {
            assert!(!values.contains(&camera_value.to_owned()), "{values:?}");
        }
        for expected in ["sk-model-3", "serp-search-5", "client-4"] {
            assert!(values.contains(&expected.to_owned()), "{values:?}");
        }
    }
}
