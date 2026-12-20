//! The process's one engine lane (book `10M` MC-ND15; master plan §4.6 "Lane threading
//! contract"). `DevelopRuntime` is created once per process in `open_with_adapter_bind` and
//! carried in `Lanes`, so a settings rebuild never loses the bound (and warm) engine; each build
//! hands it its store and Health through `bind`.
pub mod jobs;

use jobs::{DevelopJobHooks, Payload};
use psm_core::{
    Error, Result,
    domain::develop::{
        DevelopCompletion, DevelopRequest, EngineIdentity, FinishRequest, Finished, LanePurpose,
        LaneRequest, LinearFrame, RawInfo, RenderPurpose, RenderSpec,
    },
    mechanisms::{
        develop::{engine_requests, spec_render_key},
        engine_lane::{LaneQueue, admits, estimate_peak_bytes},
    },
    ports::{
        clock::Clock,
        develop::{Analysis, DevelopEngine, DevelopLane, DevelopStore, NoEngine},
        store::Store,
    },
    services::{develop::ShadowStart, health::HealthService},
};
use psm_infra::{jobs::backoff, sqlite::store::SqliteStore};
use std::{
    sync::{
        Arc, Mutex, MutexGuard, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread::{self, ThreadId},
    time::Duration,
};

/// MC-ND11 §2: Health `macos_update` after a launch on a different macOS build.
pub const MACOS_UPDATED: &str = "macOS was updated. Published photos are unchanged on the shop; a photo you re-frame or re-develop may differ slightly.";
/// How long the lane thread rests when nothing is waiting (the app's job loops use 50 ms).
const IDLE: Duration = Duration::from_millis(50);

#[derive(Clone)]
struct Binding {
    store: Arc<SqliteStore>,
    health: Arc<HealthService>,
    clock: Arc<dyn Clock>,
}

/// What the `develop_native` row being served found when it started (NE4 projection L1): the
/// lane is serial, so at most one row's step is open between `step` and its completion.
enum JobStep {
    Rendered { render_key: String, generation: i64 },
    Nothing,
    Wait(&'static str),
}

/// How a `develop_native` row ends.
enum JobEnd {
    Done,
    Retry(&'static str),
    Fail(&'static str),
}

impl JobEnd {
    /// Projection L12: an engine that is not there is not retried; anything else is.
    fn of(error: &Error) -> Self {
        match error {
            Error::EngineUnavailable => Self::Fail(error.code()),
            _ => Self::Retry(error.code()),
        }
    }
}

#[derive(Clone)]
struct Engines {
    develop: Arc<dyn DevelopEngine>,
    analysis: Arc<dyn Analysis>,
}

pub struct DevelopRuntime {
    queue: Mutex<LaneQueue>,
    /// Held while one request is served: the lane is serial (MC-ND15 §1, §4).
    serving: Mutex<()>,
    engines: Mutex<Engines>,
    /// Moves at each `set_engine`, so the lane thread warms the new engine before serving.
    engine_generation: AtomicU64,
    binding: Mutex<Option<Binding>>,
    hooks: Mutex<Option<DevelopJobHooks>>,
    /// The open `develop_native` step, read by that row's completion.
    job_step: Arc<Mutex<Option<JobStep>>>,
    started: AtomicBool,
    lane_thread: Mutex<Option<ThreadId>>,
    stop: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The size a render of this purpose is made at (MC-ND11 §3: one geometry per purpose).
fn render_size(info: &RawInfo, purpose: RenderPurpose) -> (u32, u32) {
    match purpose {
        RenderPurpose::Output => (info.width, info.height),
        RenderPurpose::Preview => info.preview_size(),
    }
}

/// One render through the engine's two calls (PC-5), admitted by its estimated peak. The lane is
/// serial, so nothing else is in flight while it runs (MC-ND15 §4).
fn render(engine: &dyn DevelopEngine, spec: &RenderSpec) -> Result<Finished> {
    let info = engine.raw_info(&spec.raw)?;
    let (width, height) = render_size(&info, spec.purpose);
    if !admits(0, estimate_peak_bytes(width, height)) {
        return Err(Error::InvalidData(format!(
            "a {width} × {height} render exceeds the engine's memory budget"
        )));
    }
    let (develop, finish) = engine_requests(spec);
    let frame = engine.develop(&develop)?;
    engine.finish(frame, &finish)
}

impl DevelopRuntime {
    /// Unbound and without an engine (`NoEngine`) until `bind` and `set_engine`.
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            queue: Mutex::new(LaneQueue::default()),
            serving: Mutex::new(()),
            engines: Mutex::new(Engines {
                develop: Arc::new(NoEngine),
                analysis: Arc::new(NoEngine),
            }),
            engine_generation: AtomicU64::new(0),
            binding: Mutex::new(None),
            hooks: Mutex::new(None),
            job_step: Arc::new(Mutex::new(None)),
            started: AtomicBool::new(false),
            lane_thread: Mutex::new(None),
            stop: AtomicBool::new(false),
        })
    }

    /// Each App build's store, Health and clock (the `camera_runtime.bind` precedent); the
    /// engine identity is checked against the store and Health `engine` recomputed.
    pub fn bind(
        &self,
        store: Arc<SqliteStore>,
        health: Arc<HealthService>,
        clock: Arc<dyn Clock>,
    ) -> Result<()> {
        *lock(&self.binding) = Some(Binding {
            store,
            health,
            clock,
        });
        self.check_identity()
    }

    /// Production: the platform's engine (NE3); `TestApp`: the fakes; unset: `NoEngine`.
    pub fn set_engine(
        &self,
        engine: Arc<dyn DevelopEngine>,
        analysis: Arc<dyn Analysis>,
    ) -> Result<()> {
        *lock(&self.engines) = Engines {
            develop: engine,
            analysis,
        };
        self.engine_generation.fetch_add(1, Ordering::SeqCst);
        self.check_identity()?;
        self.check_files();
        Ok(())
    }

    /// The bound engine, as it is at each call (a later `set_engine` is seen); `NoEngine` once
    /// the runtime is gone. What `DevelopService` resolves and checks availability with.
    pub fn engine(self: &Arc<Self>) -> Arc<dyn DevelopEngine> {
        Arc::new(CurrentEngine(Arc::downgrade(self)))
    }

    /// The bound engine's identity (MC-ND11 §1); `EngineUnavailable` while none is bound.
    pub fn identity(&self) -> Result<EngineIdentity> {
        let engine = lock(&self.engines).develop.clone();
        engine.identity()
    }

    pub fn analysis(&self) -> Arc<dyn Analysis> {
        lock(&self.engines).analysis.clone()
    }

    /// The `develop_native` handler's ends: where a row's current spec comes from when it
    /// starts, where its pixels go, and the missing-file check (each App build installs its
    /// own, NE4 projection L8). The check runs now when an engine is bound.
    pub fn set_develop_job_hooks(&self, hooks: DevelopJobHooks) {
        *lock(&self.hooks) = Some(hooks);
        self.check_files();
    }

    /// NE4 Task 4 (projection L12): the hooks' missing-file check, once an engine is bound.
    fn check_files(&self) {
        let Some(hooks) = lock(&self.hooks).clone() else {
            return;
        };
        let engine = lock(&self.engines).develop.clone();
        if engine.identity().is_err() {
            return;
        }
        if let Err(error) = (hooks.check)() {
            tracing::warn!(%error, "native preview check failed");
        }
    }

    /// MC-ND11 §2 on the bound engine: Health `engine` while there is none; after a launch whose
    /// `os_build` differs from the stored one, Health `macos_update`, then the new build stored.
    /// Nothing is re-resolved, queued or rendered. With no engine the stored build is kept.
    fn check_identity(&self) -> Result<()> {
        let Some(binding) = lock(&self.binding).clone() else {
            return Ok(());
        };
        let engine = lock(&self.engines).develop.clone();
        match engine.identity() {
            Ok(identity) => {
                binding.health.clear("engine");
                if let Some(build) = identity.get("os_build").and_then(|v| v.as_str()) {
                    let stored = binding.store.engine_os_build()?;
                    if stored.as_deref().is_some_and(|stored| stored != build) {
                        binding.health.set("macos_update", MACOS_UPDATED);
                    }
                    if stored.as_deref() != Some(build) {
                        binding.store.set_engine_os_build(build)?;
                    }
                }
            }
            Err(error) => {
                if !matches!(error, Error::EngineUnavailable) {
                    tracing::warn!(%error, "develop engine identity unavailable");
                }
                binding
                    .health
                    .set("engine", Error::EngineUnavailable.to_string());
            }
        }
        Ok(())
    }

    /// L2: every due `develop_native` row becomes a durable request; its spec is read when it
    /// starts. Rows of the other native kinds wait for the phases that give them a handler.
    fn claim_jobs(&self) -> Result<()> {
        let Some(hooks) = lock(&self.hooks).clone() else {
            return Ok(());
        };
        let Some(binding) = lock(&self.binding).clone() else {
            return Ok(());
        };
        loop {
            let now = binding.clock.now_ms();
            let Some(job) = binding
                .store
                .job_due(now, Some(jobs::DEVELOP_NATIVE), &[])?
            else {
                return Ok(());
            };
            let payload: Payload = match serde_json::from_str(&job.payload) {
                Ok(payload) => payload,
                Err(error) => {
                    tracing::warn!(job = job.id, %error, "develop_native payload unreadable");
                    binding.store.job_fail(job.id, "invalid_data", now)?;
                    continue;
                }
            };
            tracing::debug!(
                job = job.id,
                photo = payload.photo_id,
                generation = payload.generation,
                "develop_native claimed"
            );
            let (store, clock, sink, step) = (
                binding.store.clone(),
                binding.clock.clone(),
                hooks.sink.clone(),
                self.job_step.clone(),
            );
            let (job_id, attempts, photo_id) = (job.id, job.attempts + 1, payload.photo_id);
            let completion: DevelopCompletion = Box::new(move |result| {
                let at = clock.now_ms();
                let found = lock(&step).take();
                let end = match (found, result) {
                    (Some(JobStep::Nothing), _) => JobEnd::Done,
                    (Some(JobStep::Wait(code)), _) => JobEnd::Retry(code),
                    (
                        Some(JobStep::Rendered {
                            render_key,
                            generation,
                        }),
                        Ok(finished),
                    ) => match sink(photo_id, &render_key, generation, finished) {
                        Ok(()) => JobEnd::Done,
                        Err(error) => {
                            tracing::warn!(job = job_id, %error, "develop_native not stored");
                            JobEnd::of(&error)
                        }
                    },
                    (_, Err(error)) => {
                        tracing::warn!(job = job_id, %error, "develop_native failed");
                        JobEnd::of(&error)
                    }
                    (None, Ok(_)) => JobEnd::Retry("invalid_data"),
                };
                let written = match end {
                    JobEnd::Done => store.job_done(job_id, at),
                    JobEnd::Retry(code) => {
                        let wait = backoff(attempts).as_millis() as i64;
                        store.job_retry(job_id, code, at + wait, at)
                    }
                    JobEnd::Fail(code) => store.job_fail(job_id, code, at),
                };
                if let Err(error) = written {
                    tracing::warn!(job = job_id, %error, "develop_native row not updated");
                }
            });
            lock(&self.queue).push(LaneRequest {
                photo_id,
                purpose: payload.lane_purpose,
                display_index: None,
                spec: None,
                render_key: String::new(),
                durable: true,
                completion,
            });
        }
    }

    /// One lane step: claim due rows, take the next request, render it, deliver the result
    /// unless a newer key superseded it (MC-ND15 §2). `false` when nothing was waiting.
    fn step(&self) -> Result<bool> {
        let _serving = lock(&self.serving);
        self.claim_jobs()?;
        let Some(mut request) = lock(&self.queue).take_next() else {
            return Ok(false);
        };
        // A job row's request reads the photo's state now (MC-ND15 §3).
        let mut job_generation = None;
        let spec = match request.spec.take() {
            Some(spec) => Ok(spec),
            None => match lock(&self.hooks).clone() {
                Some(hooks) => match (hooks.source)(request.photo_id) {
                    Ok(ShadowStart::Render { spec, generation }) => {
                        job_generation = Some(generation);
                        Ok(*spec)
                    }
                    Ok(ShadowStart::Nothing) => {
                        *lock(&self.job_step) = Some(JobStep::Nothing);
                        (request.completion)(Err(Error::InvalidData("nothing to render".into())));
                        return Ok(true);
                    }
                    Ok(ShadowStart::Wait(code)) => {
                        *lock(&self.job_step) = Some(JobStep::Wait(code));
                        (request.completion)(Err(Error::InvalidData(code.into())));
                        return Ok(true);
                    }
                    Err(error) => Err(error),
                },
                None => Err(Error::InvalidData("no develop_native handler".into())),
            },
        };
        let spec = match spec.and_then(|spec| spec_render_key(&spec).map(|key| (spec, key))) {
            Ok((spec, key)) => {
                if let Some(generation) = job_generation {
                    *lock(&self.job_step) = Some(JobStep::Rendered {
                        render_key: key.clone(),
                        generation,
                    });
                }
                request.render_key = key;
                spec
            }
            Err(error) => {
                (request.completion)(Err(error));
                return Ok(true);
            }
        };
        let engine = lock(&self.engines).develop.clone();
        let result = render(engine.as_ref(), &spec);
        let deliver = request.durable
            || lock(&self.queue).is_current(request.photo_id, request.purpose, &request.render_key);
        if deliver {
            (request.completion)(result);
        } else {
            tracing::debug!(photo = request.photo_id, "superseded render discarded");
        }
        Ok(true)
    }

    /// MC-ND15 §5: the lane's own thread, started once at launch; it warms the engine first
    /// (and again after `set_engine`) while launch and commands go on; requests made meanwhile
    /// queue. Returns at once.
    pub fn start_lane(self: &Arc<Self>) {
        if self.started.swap(true, Ordering::SeqCst) {
            return;
        }
        let weak = Arc::downgrade(self);
        let spawned = thread::Builder::new()
            .name("psm-develop-lane".into())
            .spawn(move || lane_loop(weak));
        if let Err(error) = spawned {
            tracing::warn!(%error, "develop lane thread not started");
            self.started.store(false, Ordering::SeqCst);
        }
    }

    /// Ends the lane thread after its current request.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// The runtime's engine as seen by core (`DevelopRuntime::engine`): every call goes to the
/// engine bound at that moment. Holds the runtime weakly (no cycle through the job hooks).
struct CurrentEngine(Weak<DevelopRuntime>);

impl CurrentEngine {
    fn current(&self) -> Arc<dyn DevelopEngine> {
        match self.0.upgrade() {
            Some(runtime) => lock(&runtime.engines).develop.clone(),
            None => Arc::new(NoEngine),
        }
    }
}

impl DevelopEngine for CurrentEngine {
    fn identity(&self) -> Result<EngineIdentity> {
        self.current().identity()
    }
    fn warm_up(&self) -> Result<()> {
        self.current().warm_up()
    }
    fn raw_info(&self, raw: &std::path::Path) -> Result<RawInfo> {
        self.current().raw_info(raw)
    }
    fn develop(&self, request: &DevelopRequest) -> Result<LinearFrame> {
        self.current().develop(request)
    }
    fn finish(&self, frame: LinearFrame, request: &FinishRequest) -> Result<Finished> {
        self.current().finish(frame, request)
    }
}

fn lane_loop(weak: Weak<DevelopRuntime>) {
    let mut warmed = None;
    loop {
        let Some(runtime) = weak.upgrade() else {
            return;
        };
        if runtime.stop.load(Ordering::SeqCst) {
            return;
        }
        *lock(&runtime.lane_thread) = Some(thread::current().id());
        let generation = runtime.engine_generation.load(Ordering::SeqCst);
        if warmed != Some(generation) {
            let engine = lock(&runtime.engines).develop.clone();
            match engine.warm_up() {
                Ok(()) | Err(Error::EngineUnavailable) => {}
                Err(error) => tracing::warn!(%error, "develop engine warm-up failed"),
            }
            warmed = Some(generation);
        }
        let served = runtime.step();
        drop(runtime);
        match served {
            Ok(true) => {}
            Ok(false) => thread::sleep(IDLE),
            Err(error) => {
                tracing::warn!(%error, "develop lane step failed");
                thread::sleep(IDLE);
            }
        }
    }
}

impl DevelopLane for DevelopRuntime {
    fn request(&self, mut request: LaneRequest) {
        if let Some(spec) = &request.spec {
            match spec_render_key(spec) {
                Ok(key) => request.render_key = key,
                Err(error) => {
                    (request.completion)(Err(error));
                    return;
                }
            }
        }
        lock(&self.queue).push(request);
    }

    fn render_now(
        &self,
        photo_id: i64,
        purpose: LanePurpose,
        spec: RenderSpec,
    ) -> Result<Finished> {
        if *lock(&self.lane_thread) == Some(thread::current().id()) {
            return Err(Error::InvalidData(
                "render_now is never called from the develop lane".into(),
            ));
        }
        let (sender, receiver) = mpsc::channel();
        let mut request = LaneRequest::new(
            photo_id,
            purpose,
            spec,
            Box::new(move |result| {
                let _ = sender.send(result);
            }),
        );
        request.durable = true;
        self.request(request);
        if !self.started.load(Ordering::SeqCst) {
            // No lane thread: serve the queue here, in order, up to and including this request.
            loop {
                if let Ok(result) = receiver.try_recv() {
                    return result;
                }
                if !self.step()? {
                    break;
                }
            }
        }
        receiver
            .recv()
            .unwrap_or_else(|_| Err(Error::InvalidData("render_now: no result".into())))
    }

    fn pump(&self) -> Result<bool> {
        if self.started.load(Ordering::SeqCst) {
            return Ok(false);
        }
        self.step()
    }
}

/// NE4 (projection L8): the real `develop_native` hooks of one App build, over its
/// `DevelopService`: the shadow preview's source and sink, and the missing-file check.
pub fn shadow_hooks(service: Arc<psm_core::services::develop::DevelopService>) -> DevelopJobHooks {
    let (source, sink, check) = (service.clone(), service.clone(), service);
    DevelopJobHooks {
        source: Arc::new(move |photo_id| source.shadow_start(photo_id)),
        sink: Arc::new(move |photo_id, render_key, generation, finished| {
            sink.shadow_finished(photo_id, render_key, generation, finished)
        }),
        check: Arc::new(move || check.check_missing_previews()),
    }
}
