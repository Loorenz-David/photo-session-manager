use crate::{
    Error, Result,
    domain::develop::{
        AnalysisRendition, CameraBaseline, DevelopMeasure, DevelopRequest, DevelopResolve,
        EngineIdentity, FinishRequest, Finished, LanePurpose, LaneRequest, LinearFrame, Look,
        LookRevision, Mask, PhotoDevelop, RawInfo, RecipeLayers, RenderSpec, SessionDevelop,
    },
};
use std::path::{Path, PathBuf};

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
    /// NE16 (MC-ND13 §5): [`Self::render_now`] for an output with a perspective: the engine's
    /// `finish` warps the image and mask by `warp` before its tonal stack.
    fn render_now_warp(
        &self,
        photo_id: i64,
        purpose: LanePurpose,
        spec: RenderSpec,
        warp: crate::domain::develop::Warp,
    ) -> Result<Finished>;
    /// Tests: serves one request (`false` when nothing was waiting). A no-op once the lane
    /// thread runs.
    fn pump(&self) -> Result<bool>;
    /// NE18 (MC-ND16 §A.2, projection L2): the engine's `develop` alone, returning the linear
    /// frame (no `finish`), under the same serial lock and memory admission as
    /// [`Self::render_now`]. Never called from the lane's own thread.
    fn develop_now(
        &self,
        photo_id: i64,
        purpose: LanePurpose,
        request: DevelopRequest,
    ) -> Result<LinearFrame>;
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
    fn record_develop_measure(&self, measure: &DevelopMeasure) -> Result<()>;
    fn develop_measures(&self) -> Result<Vec<DevelopMeasure>>;
    fn look_approval(&self) -> Result<Option<i64>>;
    fn set_look_approval(&self, at: Option<i64>) -> Result<()>;
    /// Camera key from the most recently created photo with native RAW information.
    fn newest_native_camera(&self) -> Result<Option<String>>;
    /// MC-ND13 §7's decoder-change row, only when Re-develop explicitly chose this photo.
    fn redevelop_frame(&self, photo_id: i64, raw_decoder: &str, at: i64) -> Result<bool>;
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

    // --- NE4: the photo's develop row (PC-1; MC-ND9 §4, MC-ND10 §2) ---

    /// The photo's develop row, `None` when it has none.
    fn photo_develop(&self, photo_id: i64) -> Result<Option<PhotoDevelop>>;
    /// PC-1 (R-N2): the row, created on first read for a photo made before NE4: `capture_one`,
    /// `pinned` when a confirmed publish run's frozen main or condition list holds the photo,
    /// else `following`. An existing row is returned unchanged.
    fn photo_develop_or_create(&self, photo_id: i64, at: i64) -> Result<PhotoDevelop>;
    /// Caches what the engine reported about the photo's RAW on its row.
    fn set_develop_raw_info(&self, photo_id: i64, info: &RawInfo, at: i64) -> Result<()>;
    /// MC-ND9 §4, PC-2: stores a resolve whose render key differs from the row's, in one
    /// transaction: the recipe, its hash, keys, pins and engine, `adjusted_gen += 1`, and, when
    /// `queue`, one `develop_native` row at `background` (NE4 projection L3). Returns the stored
    /// row. A resolve with the row's render key stores nothing.
    fn store_develop_resolve(
        &self,
        photo_id: i64,
        resolve: &DevelopResolve,
        queue: bool,
        at: i64,
    ) -> Result<PhotoDevelop>;
    /// MC-ND10 §2, MC-ND15 §2 (NE4 projection L1, L2): commits a native preview rendered from
    /// `render_key` only while that key is still the row's: the two paths and
    /// `rendered_gen = max(rendered_gen, generation)`. Returns the row's previous paths, or
    /// `None` (nothing written) when the key is no longer current.
    fn commit_native_preview(
        &self,
        photo_id: i64,
        render_key: &str,
        generation: i64,
        preview: &str,
        thumbnail: &str,
        at: i64,
    ) -> Result<Option<(Option<String>, Option<String>)>>;
    /// NE4 projection L14: `(photo_id, preview_path, thumbnail_path)` of every row with a native
    /// preview whose photo is not `raw_missing`, whose session is not cleared, that is not
    /// pinned and that has no `develop_native` row waiting or running.
    fn native_preview_rows(&self) -> Result<Vec<(i64, String, Option<String>)>>;

    // --- NE6: stamping and propagation (MC-ND9 §1, §3) ---

    /// Settings' main look (MC-ND9 §1, projection L6): every photo row created from now on that
    /// is not a copy is stamped with it in the transaction that creates it.
    fn set_new_photo_look(&self, look: Option<crate::domain::develop::LookId>);
    /// MC-ND9 §3: `(photo_id, raw_info)` of every develop row in `scope` whose pin state is one
    /// of `states`, by photo id. Rows of other states are not read.
    fn develop_rows_in(
        &self,
        scope: DevelopScope,
        states: &[crate::domain::develop::PinState],
    ) -> Result<Vec<(i64, Option<RawInfo>)>>;
    /// Pinned recipes with a stored analysis key, for the launch repair of missing masks.
    fn pinned_mask_rows(&self) -> Result<Vec<(i64, String, String, String)>>;

    // --- NE10: Settings › Looks (master plan §4.8; book `10M` MC-ND8 §1, MC-ND17) ---

    /// A new look whose first revision also records how its `matched` was fitted.
    fn create_look_fitted(
        &self,
        name: &str,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        fit: Option<&MatchFit>,
        at: i64,
    ) -> Result<Look>;
    /// A new revision that also records how its `matched` was fitted (MC-ND17 §2).
    fn save_look_fitted(
        &self,
        id: i64,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        fit: Option<&MatchFit>,
        at: i64,
    ) -> Result<LookRevision>;
    /// How the revision's `matched` was fitted (`None`: no fit recorded).
    fn look_fit(&self, id: i64, rev: i64) -> Result<Option<MatchFit>>;
    /// Every look not removed, by id, each with its newest revision.
    fn looks_listed(&self) -> Result<Vec<LookRecord>>;
    /// One look with its newest revision, removed or not.
    fn look_record(&self, id: i64) -> Result<Option<LookRecord>>;
    fn set_look_reference(&self, id: i64, photo_id: Option<i64>) -> Result<()>;
    /// Sets `removed_at`; the revisions stay (pinned photos may name them).
    fn remove_look(&self, id: i64, at: i64) -> Result<()>;
    /// The template shots and rules naming the look, and how many photos name it.
    fn look_usage(&self, id: i64) -> Result<LookUsage>;
    /// The newest baseline of every camera, by camera key.
    fn baselines_newest(&self) -> Result<Vec<CameraBaseline>>;

    // --- NE12: the development source (book `10M` MC-ND14) ---

    /// MC-ND14 §1: `development.source`, stamped on every session created from now on and taken
    /// by each arrival into Unassigned.
    fn set_new_session_source(&self, source: crate::domain::develop::DevelopSource);
    /// The session's stored source (`capture_one` for a session made before NE12).
    fn session_source(&self, session_id: i64) -> Result<crate::domain::develop::DevelopSource>;
    /// Projection L2: Capture One's own preview file of the photo (`photos.adjusted_preview_path`),
    /// whatever its source.
    fn capture_one_preview(&self, photo_id: i64) -> Result<Option<String>>;
    /// MC-ND14 §5: whether some photo that is not `pinned` is Capture One-sourced (a photo
    /// without a develop row counts as Capture One's).
    fn unpinned_capture_one_exists(&self) -> Result<bool>;
}

/// MC-ND17 §2: how a look revision's `matched` was fitted.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MatchFit {
    /// The look revision `X` was rendered with.
    pub fitted_on_look_rev: i64,
    /// The reference photo's RAW hash.
    pub raw_hash: String,
    /// SHA-256 of the approved picture's file (`Y`).
    pub approved_sha256: String,
}

/// A look as Settings › Looks reads it: its newest revision and its own fields.
#[derive(Debug, Clone, PartialEq)]
pub struct LookRecord {
    pub look: Look,
    pub reference_photo_id: Option<i64>,
    pub removed_at: Option<i64>,
}

/// Where a look is used (NE10 Task 1): template shots (`"<template> · <shot>"`) and rules
/// (`"<template> · <rule> · <shot>"`) in that order, and how many photos name it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LookUsage {
    pub template_shots: Vec<String>,
    pub rule_shots: Vec<String>,
    pub photos: i64,
}

/// Which develop rows a new revision can reach (MC-ND9 §3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DevelopScope {
    /// The photos stamped with this look.
    Look(crate::domain::develop::LookId),
    /// The photos of this session.
    Session(i64),
    /// Every photo (a baseline revision: the caller keeps those of its camera).
    All,
}

/// The native preview files (MC-ND10 §2; PC-6: `psm-infra` writes them, never the engine):
/// `previews/<pk2>/<pk>/native-<uid12>-<render12>.jpg` and its `-thumb.jpg`.
pub trait NativePreviewStore: Send + Sync {
    /// Encodes the preview and its thumbnail under their final names (temp + rename) and
    /// returns `(preview, thumbnail)`.
    fn write(
        &self,
        raw: &str,
        uid12: &str,
        render12: &str,
        finished: &Finished,
    ) -> Result<(PathBuf, PathBuf)>;
    /// Removes one file (a missing file is not an error).
    fn remove(&self, path: &Path) -> Result<()>;
}

/// Content-addressed analysis files. A write is atomic; a read returns the stored pixels.
pub trait DerivedStore: Send + Sync {
    fn mask(&self, raw: &str, key12: &str) -> Result<Option<Mask>>;
    fn write_mask(&self, raw: &str, key12: &str, mask: &Mask) -> Result<PathBuf>;
    fn mask_path(&self, raw: &str, key12: &str) -> PathBuf;
}
