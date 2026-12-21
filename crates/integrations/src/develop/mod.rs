//! The process's one engine lane (book `10M` MC-ND15; master plan §4.6 "Lane threading
//! contract"). `DevelopRuntime` is created once per process in `open_with_adapter_bind` and
//! carried in `Lanes`, so a settings rebuild never loses the bound (and warm) engine; each build
//! hands it its store and Health through `bind`.
pub mod interactive;
pub mod jobs;
pub mod render;

use jobs::{DevelopJobHooks, Payload};
use psm_core::{
    Error, Result,
    domain::develop::{
        DevelopCompletion, DevelopRequest, EngineIdentity, FinishRequest, Finished, LanePurpose,
        LaneRequest, LinearFrame, MaskInput, RawInfo, RenderPurpose, RenderSpec, ResolvedRecipe,
    },
    mechanisms::{
        develop::{engine_requests, hash12, needs_mask, spec_render_key},
        engine_lane::{LaneQueue, admits, estimate_peak_bytes},
    },
    ports::{
        clock::Clock,
        develop::{Analysis, DerivedStore, DevelopEngine, DevelopLane, DevelopStore, NoEngine},
        store::Store,
        studio::{StudioMethod, StudioStore},
    },
    services::readiness::ReadinessService,
    services::{
        develop::{CLEANUP_OFF, ShadowStart},
        health::HealthService,
    },
};
use psm_infra::{
    imaging::studio::pixels::{Continuation, Padding, apply_decisions, fill_outside},
    jobs::backoff,
    paths::AppPaths,
    sqlite::store::SqliteStore,
};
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
    paths: AppPaths,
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
    derived: Mutex<Option<Arc<dyn DerivedStore>>>,
    mask_repair_done: AtomicBool,
    /// The open `develop_native` step, read by that row's completion.
    job_step: Arc<Mutex<Option<JobStep>>>,
    started: AtomicBool,
    lane_thread: Mutex<Option<ThreadId>>,
    stop: AtomicBool,
    /// NE8: the in-memory interactive images behind `psm-img://` (one per process, as the lane).
    image_cache: Arc<interactive::ImageCache>,
    readiness: Mutex<Option<Arc<ReadinessService>>>,
    /// SC4 (projection L12): the build's studio methods (`crate::studio::methods()`); a test may
    /// replace the list.
    studio_methods: Mutex<Vec<Arc<dyn StudioMethod>>>,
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
fn render(
    engine: &dyn DevelopEngine,
    spec: &RenderSpec,
    mask: Option<MaskInput>,
    warp: Option<psm_core::domain::develop::Warp>,
) -> Result<Finished> {
    let info = engine.raw_info(&spec.raw)?;
    let (width, height) = render_size(&info, spec.purpose);
    if !admits(0, estimate_peak_bytes(width, height)) {
        return Err(Error::InvalidData(format!(
            "a {width} × {height} render exceeds the engine's memory budget"
        )));
    }
    let (develop, mut finish) = engine_requests(spec);
    finish.mask = mask;
    finish.warp = warp;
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
            derived: Mutex::new(None),
            mask_repair_done: AtomicBool::new(false),
            job_step: Arc::new(Mutex::new(None)),
            started: AtomicBool::new(false),
            lane_thread: Mutex::new(None),
            stop: AtomicBool::new(false),
            image_cache: Arc::new(interactive::ImageCache::default()),
            readiness: Mutex::new(None),
            studio_methods: Mutex::new(
                crate::studio::methods()
                    .into_iter()
                    .map(Arc::from)
                    .collect(),
            ),
        })
    }

    /// SC4 (projection L12): the studio methods the lane's decisions and renders use.
    pub fn studio_methods(&self) -> Vec<Arc<dyn StudioMethod>> {
        lock(&self.studio_methods).clone()
    }

    /// Replaces the build's studio methods (tests: a method that writes outside its region).
    pub fn set_studio_methods(&self, methods: Vec<Arc<dyn StudioMethod>>) {
        *lock(&self.studio_methods) = methods;
    }

    /// NE8: the interactive images the `psm-img` scheme answers from.
    pub fn image_cache(&self) -> Arc<interactive::ImageCache> {
        self.image_cache.clone()
    }

    pub fn set_readiness(&self, readiness: Arc<ReadinessService>) {
        *lock(&self.readiness) = Some(readiness);
    }

    /// Each App build's store, Health and clock (the `camera_runtime.bind` precedent); the
    /// engine identity is checked against the store and Health `engine` recomputed.
    pub fn bind(
        &self,
        store: Arc<SqliteStore>,
        health: Arc<HealthService>,
        clock: Arc<dyn Clock>,
        paths: AppPaths,
    ) -> Result<()> {
        *lock(&self.binding) = Some(Binding {
            store,
            health,
            clock,
            paths,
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

    pub fn set_derived_store(&self, store: Arc<dyn DerivedStore>) {
        *lock(&self.derived) = Some(store);
        self.check_files();
    }

    /// Reads the stored pixels or computes them before the render, without changing its key.
    fn ensure_mask(&self, spec: &RenderSpec) -> Result<MaskInput> {
        let derived = lock(&self.derived)
            .clone()
            .ok_or(Error::EngineUnavailable)?;
        let raw = spec.raw.to_string_lossy();
        let key = &spec.recipe.analysis_key;
        if key.len() < 12 {
            return Err(Error::InvalidData("analysis key is missing".into()));
        }
        let mask = match derived.mask(&raw, hash12(key))? {
            Some(mask) => mask,
            None => {
                let analysis = self.analysis();
                let rendition = analysis.rendition(&spec.raw)?;
                let mask = analysis.subject_mask(&rendition)?;
                derived.write_mask(&raw, hash12(key), &mask)?;
                mask
            }
        };
        Ok(MaskInput {
            analysis_key: key.clone(),
            mask,
        })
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
        if lock(&self.derived).is_some() && !self.mask_repair_done.swap(true, Ordering::SeqCst) {
            let Some(binding) = lock(&self.binding).clone() else {
                return;
            };
            let Some(derived) = lock(&self.derived).clone() else {
                return;
            };
            let rebuilt = (|| -> Result<usize> {
                let mut count = 0;
                for (_, raw, key, json) in binding.store.pinned_mask_rows()? {
                    let recipe: ResolvedRecipe = serde_json::from_str(&json)
                        .map_err(|error| Error::InvalidData(error.to_string()))?;
                    if !needs_mask(&recipe)
                        || key.len() < 12
                        || derived.mask(&raw, hash12(&key))?.is_some()
                    {
                        continue;
                    }
                    self.ensure_mask(&RenderSpec {
                        raw: raw.into(),
                        recipe,
                        studio_cleanup: "off".into(),
                        purpose: RenderPurpose::Preview,
                    })?;
                    count += 1;
                }
                Ok(count)
            })();
            match rebuilt {
                Ok(count) if count > 0 => binding.health.set_ok(
                    "derived",
                    format!("{count} file{} rebuilt", if count == 1 { "" } else { "s" }),
                ),
                Ok(_) => {}
                Err(error) => tracing::warn!(%error, "derived mask repair failed"),
            }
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
        // Analysis rows are durable prefetches on this same lane. They finish before the
        // render requests are pushed, and an existing file makes each retry a no-op.
        loop {
            let now = binding.clock.now_ms();
            let Some(job) = binding
                .store
                .job_due(now, Some(jobs::ANALYSE_NATIVE), &[])?
            else {
                break;
            };
            let result = (|| -> Result<()> {
                let payload: Payload = serde_json::from_str(&job.payload)
                    .map_err(|error| Error::InvalidData(error.to_string()))?;
                match (hooks.source)(payload.photo_id)? {
                    ShadowStart::Render { spec, .. } => self.ensure_mask(&spec).map(|_| ()),
                    ShadowStart::Nothing => Ok(()),
                    ShadowStart::Wait(code) => Err(Error::InvalidData(code.into())),
                }
            })();
            match result {
                Ok(()) => binding.store.job_done(job.id, now)?,
                Err(error) => {
                    let wait = backoff(job.attempts + 1).as_millis() as i64;
                    binding
                        .store
                        .job_retry(job.id, error.code(), now + wait, now)?;
                }
            }
        }
        // The studio step waits until the neutral analysis exists and then records one
        // outcome for the current wide plate. It is durable like the other lane jobs.
        loop {
            let now = binding.clock.now_ms();
            let Some(job) = binding
                .store
                .job_due(now, Some(jobs::STUDIO_CLEANUP), &[])?
            else {
                break;
            };
            let mut photo = None;
            let result = (|| -> Result<()> {
                let payload: Payload = serde_json::from_str(&job.payload)
                    .map_err(|error| Error::InvalidData(error.to_string()))?;
                photo = Some(payload.photo_id);
                let cause = payload.cause.as_deref().unwrap_or("unknown");
                // SC6 (MC-SR11 §1, §6; L20): the job's gate.
                if let Some(why) =
                    crate::studio::skip_reason(&binding.store, payload.photo_id, cause)?
                {
                    tracing::info!(
                        target: "psm::studio",
                        "cleanup.skipped photo={} why={why}",
                        payload.photo_id
                    );
                    return Ok(());
                }
                let engine = lock(&self.engines).develop.clone();
                let analysis = self.analysis();
                crate::studio::register_photo(
                    &binding.store,
                    &binding.paths,
                    engine.clone(),
                    analysis.clone(),
                    payload.photo_id,
                    now,
                )?;
                let spec = match (hooks.source)(payload.photo_id)? {
                    ShadowStart::Render { spec, .. } => spec,
                    ShadowStart::Nothing => return Ok(()),
                    ShadowStart::Wait(code) => return Err(Error::InvalidData(code.into())),
                };
                let methods = self.studio_methods();
                let started = std::time::Instant::now();
                let outcome = crate::studio::decide_photo(
                    &binding.store,
                    &crate::studio::DecideInputs {
                        paths: &binding.paths,
                        engine: engine.as_ref(),
                        analysis: analysis.as_ref(),
                        methods: &methods,
                    },
                    &spec,
                    payload.photo_id,
                    cause,
                    now,
                )?;
                // SC6 (L21): only a decision that ran is measured.
                if outcome.ran
                    && let Some(readiness) = lock(&self.readiness).clone()
                    && let Err(error) =
                        readiness.record("studio_cleanup", started.elapsed().as_millis() as i64)
                {
                    tracing::warn!(%error, "studio_cleanup measure not recorded");
                }
                if outcome.changed {
                    (hooks.refresh)(payload.photo_id)?;
                }
                Ok(())
            })();
            match result {
                Ok(()) => binding.store.job_done(job.id, now)?,
                Err(error) => {
                    tracing::warn!(
                        target: "psm::studio",
                        "cleanup.failed photo={} error={error}",
                        photo.map_or_else(|| "unknown".to_owned(), |id| id.to_string())
                    );
                    let wait = backoff(job.attempts + 1).as_millis() as i64;
                    binding
                        .store
                        .job_retry(job.id, error.code(), now + wait, now)?;
                }
            }
        }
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
            let readiness = lock(&self.readiness).clone();
            let health = binding.health.clone();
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
                let end = match end {
                    JobEnd::Retry(code) if attempts >= 8 && code != "hash_pending" => {
                        JobEnd::Fail(code)
                    }
                    other => other,
                };
                if matches!(end, JobEnd::Done) {
                    health.clear(&format!("develop_failed.{photo_id}"));
                }
                if matches!(end, JobEnd::Fail(_)) {
                    if let Some(readiness) = &readiness
                        && let Err(error) = readiness.record("develop_failed", 0)
                    {
                        tracing::warn!(%error, "native failure measure not stored");
                    }
                    if let Ok(photo) = store.photo(photo_id) {
                        health.set(
                            &format!("develop_failed.{photo_id}"),
                            format!("Native development failed: {}", photo.raw_path),
                        );
                    }
                }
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
                warp: None,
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
        let started = lock(&self.binding).as_ref().map(|b| b.clock.now_ms());
        let result = self.render_with_cleanup(
            engine.as_ref(),
            request.photo_id,
            &spec,
            &request.render_key,
            request.warp.clone(),
        );
        if result.is_ok()
            && request.purpose == LanePurpose::Interactive
            && let (Some(started), Some(binding), Some(readiness)) = (
                started,
                lock(&self.binding).clone(),
                lock(&self.readiness).clone(),
            )
            && let Err(error) = readiness.record(
                "interactive",
                binding.clock.now_ms().saturating_sub(started),
            )
        {
            tracing::warn!(%error, "render timing not stored");
        }
        let deliver = request.durable
            || lock(&self.queue).is_current(request.photo_id, request.purpose, &request.render_key);
        if deliver {
            (request.completion)(result);
        } else {
            tracing::debug!(photo = request.photo_id, "superseded render discarded");
        }
        Ok(true)
    }

    /// One render with the studio clean-up between the engine's two calls (SC4, PC-5; book `10M`
    /// MC-SR10 §2, §6). A spec whose clean-up is `"off"`, or whose decisions write no pixel,
    /// renders as before (PC-3: the same engine calls and buffers). Otherwise the photo's
    /// decision file (L7) is applied to the developed frame at its size; an output render is
    /// audited (L15: the uncleaned copy lives only until `finish`), and a failed audit drops the
    /// clean-up: the photo becomes `check` + `outside_zone`, it is re-resolved (its key's
    /// `cleanup` becomes `"off"`) and this render finishes the uncleaned frame (L6). Decisions
    /// that say the Subject mask is untrusted withhold the mask input (L19).
    fn render_with_cleanup(
        &self,
        engine: &dyn DevelopEngine,
        photo_id: i64,
        spec: &RenderSpec,
        render_key: &str,
        warp: Option<psm_core::domain::develop::Warp>,
    ) -> Result<Finished> {
        let binding = lock(&self.binding).clone();
        let cleanup = match &binding {
            Some(binding) => crate::studio::cleanup_render(
                &binding.store,
                &binding.paths,
                self.analysis().as_ref(),
                photo_id,
                spec,
            )?,
            None if spec.studio_cleanup != CLEANUP_OFF => {
                return Err(Error::InvalidData(
                    "a cleaned render needs a bound store".into(),
                ));
            }
            None => None,
        };
        let untrusted = cleanup.as_ref().is_some_and(|c| c.decisions.mask_untrusted);
        let mask = if needs_mask(&spec.recipe) && !untrusted {
            Some(self.ensure_mask(spec)?)
        } else {
            None
        };
        // A photo without a stored composition has no framing beyond its edge: zero allowance.
        let allowance = if spec.purpose == RenderPurpose::Output {
            match binding.as_ref().map(|b| b.store.composition(photo_id)) {
                Some(Ok(c)) => c.allowance,
                None | Some(Err(Error::NotFound(_))) => Default::default(),
                Some(Err(e)) => return Err(e),
            }
        } else {
            Default::default()
        };
        let writes_pixels = cleanup
            .as_ref()
            .is_some_and(|c| c.decisions.writes_pixels());
        if !writes_pixels && allowance == Default::default() {
            return render(engine, spec, mask, warp);
        }
        let binding = binding
            .ok_or_else(|| Error::InvalidData("an extended render needs a bound store".into()))?;
        let info = engine.raw_info(&spec.raw)?;
        let (width, height) = render_size(&info, spec.purpose);
        if !admits(0, estimate_peak_bytes(width, height)) {
            return Err(Error::InvalidData(format!(
                "a {width} × {height} render exceeds the engine's memory budget"
            )));
        }
        let (develop, mut finish) = engine_requests(spec);
        finish.mask = mask;
        finish.warp = warp;
        let mut frame = engine.develop(&develop)?;
        let methods = self.studio_methods();
        let seed = crate::studio::seed_of(render_key);
        if writes_pixels && spec.purpose == RenderPurpose::Output {
            let cleanup = cleanup.as_ref().expect("decisions write pixels");
            let passed = crate::studio::apply_and_audit(
                photo_id,
                &mut frame,
                &cleanup.decisions,
                &methods,
                &cleanup.image,
                &cleanup.subject,
                seed,
                cleanup.max_texture,
                &cleanup.shadow,
            )?;
            if !passed {
                binding
                    .store
                    .cleanup_audit_failed(photo_id, binding.clock.now_ms())?;
                if let Some(hooks) = lock(&self.hooks).clone() {
                    (hooks.refresh)(photo_id)?;
                }
            }
        } else if writes_pixels {
            let cleanup = cleanup.as_ref().expect("decisions write pixels");
            apply_decisions(
                &mut frame,
                &cleanup.decisions,
                &methods,
                &cleanup.image,
                &cleanup.subject,
                seed,
                cleanup.max_texture,
                &cleanup.shadow,
            )?;
        }
        if allowance != Default::default() {
            let composition = binding.store.composition(photo_id)?;
            let source = psm_core::mechanisms::composition::source_allowance(
                allowance,
                composition.quarter_turns,
                composition.flip,
            );
            let padding = Padding {
                left: (source.left * f64::from(frame.width)).round() as u32,
                right: (source.right * f64::from(frame.width)).round() as u32,
                top: (source.top * f64::from(frame.height)).round() as u32,
                bottom: (source.bottom * f64::from(frame.height)).round() as u32,
            };
            let plate_data =
                crate::studio::wide_plate_for_frame(&binding.store, &binding.paths, photo_id)?;
            let plate = plate_data.as_ref().and_then(|(path, registration)| {
                match (&registration.outcome, registration.extents) {
                    (
                        psm_core::domain::studio::RegistrationOutcome::Registered { h, .. },
                        Some(ext),
                    ) => Some((path, *h, ext)),
                    _ => None,
                }
            });
            let plate_frame = if let Some((path, _, _)) = plate.as_ref() {
                let mut request = develop.clone();
                request.raw = (*path).clone();
                Some(engine.develop(&request)?)
            } else {
                None
            };
            let plate_input = plate_frame
                .as_ref()
                .zip(plate.as_ref())
                .map(|(p, (_, h, ext))| (p, *h, *ext));
            let continuation = cleanup.as_ref().map(|clean| Continuation {
                shadow: &clean.shadow,
                analysis: [clean.image.width, clean.image.height],
                surface: (!clean.decisions.evening).then_some(&clean.decisions.surface),
                seed,
            });
            fill_outside(&mut frame, padding, plate_input, continuation);
            if let Some(mask) = finish.mask.as_mut() {
                let (mw, mh) = (mask.mask.width, mask.mask.height);
                let mp = Padding {
                    left: (source.left * f64::from(mw)).round() as u32,
                    right: (source.right * f64::from(mw)).round() as u32,
                    top: (source.top * f64::from(mh)).round() as u32,
                    bottom: (source.bottom * f64::from(mh)).round() as u32,
                };
                let nw = mw + mp.left + mp.right;
                let nh = mh + mp.top + mp.bottom;
                let mut pixels = vec![0u8; (nw * nh) as usize];
                for y in 0..mh {
                    let dst = ((y + mp.top) * nw + mp.left) as usize;
                    let src = (y * mw) as usize;
                    pixels[dst..dst + mw as usize]
                        .copy_from_slice(&mask.mask.pixels[src..src + mw as usize]);
                }
                mask.mask = psm_core::domain::develop::Mask {
                    width: nw,
                    height: nh,
                    pixels,
                };
            }
        }
        engine.finish(frame, &finish)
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
        self.render_now_inner(photo_id, purpose, spec, None)
    }
    fn render_now_warp(
        &self,
        photo_id: i64,
        purpose: LanePurpose,
        spec: RenderSpec,
        warp: psm_core::domain::develop::Warp,
    ) -> Result<Finished> {
        self.render_now_inner(photo_id, purpose, spec, Some(warp))
    }
    fn pump(&self) -> Result<bool> {
        if self.started.load(Ordering::SeqCst) {
            return Ok(false);
        }
        self.step()
    }
    /// NE18 (projection L2): served between two lane steps under the lane's serial lock, so
    /// nothing else is in flight while it runs (MC-ND15 §4), and admitted by the same estimate.
    fn develop_now(
        &self,
        photo_id: i64,
        purpose: LanePurpose,
        request: DevelopRequest,
    ) -> Result<LinearFrame> {
        if *lock(&self.lane_thread) == Some(thread::current().id()) {
            return Err(Error::InvalidData(
                "develop_now is never called from the develop lane".into(),
            ));
        }
        let _serving = lock(&self.serving);
        let engine = lock(&self.engines).develop.clone();
        let info = engine.raw_info(&request.raw)?;
        let (width, height) = render_size(&info, request.purpose);
        if !admits(0, estimate_peak_bytes(width, height)) {
            return Err(Error::InvalidData(format!(
                "a {width} × {height} develop exceeds the engine's memory budget"
            )));
        }
        tracing::debug!(photo_id, ?purpose, "linear develop on the lane");
        engine.develop(&request)
    }
}

impl DevelopRuntime {
    /// `render_now` with an optional NE16 warp carried on the durable request.
    fn render_now_inner(
        &self,
        photo_id: i64,
        purpose: LanePurpose,
        spec: RenderSpec,
        warp: Option<psm_core::domain::develop::Warp>,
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
        request.warp = warp;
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
}

/// NE4 (projection L8): the real `develop_native` hooks of one App build, over its
/// `DevelopService`: the shadow preview's source and sink, and the missing-file check.
pub fn shadow_hooks(service: Arc<psm_core::services::develop::DevelopService>) -> DevelopJobHooks {
    let (source, sink, check, refresh) =
        (service.clone(), service.clone(), service.clone(), service);
    DevelopJobHooks {
        source: Arc::new(move |photo_id| source.shadow_start(photo_id)),
        sink: Arc::new(move |photo_id, render_key, generation, finished| {
            sink.shadow_finished(photo_id, render_key, generation, finished)
        }),
        check: Arc::new(move || check.check_missing_previews()),
        refresh: Arc::new(move |photo_id| refresh.resolve(photo_id).map(|_| ())),
    }
}
