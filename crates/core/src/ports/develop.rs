use crate::{
    Error, Result,
    domain::develop::{
        AnalysisRendition, CameraBaseline, DevelopRequest, EngineIdentity, FinishRequest, Finished,
        LanePurpose, LaneRequest, LinearFrame, Look, LookRevision, Mask, RawInfo, RecipeLayers,
        RenderSpec, SessionDevelop,
    },
};

/// The develop engine (10K NS1, MC-ND2; master plan §4.2). Every pixel of a native photo
/// crosses this port; the platform's frameworks stay in the adapter (H7).
pub trait DevelopEngine: Send + Sync {
    /// The canonical engine identity (MC-ND11 §1, `engine_identity_canonical`).
    fn identity(&self) -> Result<EngineIdentity>;
    /// Loads the RAW engine and the mask request once (MC-ND15 §5); called by the lane thread.
    fn warm_up(&self) -> Result<()>;
    fn raw_info(&self, raw: &std::path::Path) -> Result<RawInfo>;
    fn develop(&self, request: &DevelopRequest) -> Result<LinearFrame>;
    fn finish(&self, frame: LinearFrame, request: &FinishRequest) -> Result<Finished>;
}

/// The analysis rendition and its masks (MC-ND12).
pub trait Analysis: Send + Sync {
    fn rendition(&self, raw: &std::path::Path) -> Result<AnalysisRendition>;
    fn subject_mask(&self, rendition: &AnalysisRendition) -> Result<Mask>;
}

/// The process's one engine lane (MC-ND15).
pub trait DevelopLane: Send + Sync {
    /// Queues a request; its result reaches its completion (never a superseded one).
    fn request(&self, request: LaneRequest);
    /// Durable callers: queues a durable request and waits for its result. Never called from
    /// the lane's own thread; with no lane thread started it serves the queue on the caller's
    /// thread, in order, up to and including its own request.
    fn render_now(&self, photo_id: i64, purpose: LanePurpose, spec: RenderSpec)
    -> Result<Finished>;
    /// Tests: serves one request (`false` when nothing was waiting). A no-op once the lane
    /// thread runs.
    fn pump(&self) -> Result<bool>;
}

/// No engine on this Mac: every call fails with [`Error::EngineUnavailable`].
pub struct NoEngine;

impl DevelopEngine for NoEngine {
    fn identity(&self) -> Result<EngineIdentity> {
        Err(Error::EngineUnavailable)
    }
    fn warm_up(&self) -> Result<()> {
        Err(Error::EngineUnavailable)
    }
    fn raw_info(&self, _: &std::path::Path) -> Result<RawInfo> {
        Err(Error::EngineUnavailable)
    }
    fn develop(&self, _: &DevelopRequest) -> Result<LinearFrame> {
        Err(Error::EngineUnavailable)
    }
    fn finish(&self, _: LinearFrame, _: &FinishRequest) -> Result<Finished> {
        Err(Error::EngineUnavailable)
    }
}

impl Analysis for NoEngine {
    fn rendition(&self, _: &std::path::Path) -> Result<AnalysisRendition> {
        Err(Error::EngineUnavailable)
    }
    fn subject_mask(&self, _: &AnalysisRendition) -> Result<Mask> {
        Err(Error::EngineUnavailable)
    }
}

/// Recipe facts, the engine's stored build and native job rows. Per-photo rows join in later phases.
pub trait DevelopStore: Send + Sync {
    fn create_look(
        &self,
        name: &str,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<Look>;
    fn save_look(
        &self,
        id: i64,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<LookRevision>;
    fn rename_look(&self, id: i64, name: &str) -> Result<()>;
    fn look(&self, id: i64, rev: Option<i64>) -> Result<Option<Look>>;
    fn put_baseline(&self, baseline: &CameraBaseline, at: i64) -> Result<CameraBaseline>;
    fn baseline(&self, camera_key: &str, rev: Option<i64>) -> Result<Option<CameraBaseline>>;
    fn set_session_layer(
        &self,
        session_id: i64,
        layers: &RecipeLayers,
        at: i64,
    ) -> Result<SessionDevelop>;
    fn session_layer(&self, session_id: i64, rev: Option<i64>) -> Result<Option<SessionDevelop>>;
    /// The macOS build of the previous launch's engine (`settings` key `engine.os_build`,
    /// MC-ND11 §2); `None` before the first launch with an engine.
    fn engine_os_build(&self) -> Result<Option<String>>;
    fn set_engine_os_build(&self, value: &str) -> Result<()>;
    /// A durable native job row (`develop_native`, `analyse_native`, `studio_cleanup`) whose
    /// payload is `{photo_id, lane_purpose, gen}` (`gen` for logs only, MC-ND15 §3).
    fn enqueue_develop_job(
        &self,
        kind: &str,
        photo_id: i64,
        purpose: LanePurpose,
        generation: i64,
        at: i64,
    ) -> Result<i64>;
}
