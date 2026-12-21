//! The native job kinds (master plan §4.6): durable rows (H4) claimed only by the develop
//! runtime; the App's general runner excludes every one of them.
use psm_core::{
    Result,
    domain::develop::{Finished, LanePurpose},
    services::develop::ShadowStart,
};
use serde::Deserialize;
use std::sync::Arc;

pub const DEVELOP_NATIVE: &str = "develop_native";
pub const ANALYSE_NATIVE: &str = "analyse_native";
pub const STUDIO_CLEANUP: &str = "studio_cleanup";
/// Every kind the runtime owns (the general runner's `excluding_kinds`).
pub const KINDS: [&str; 3] = [DEVELOP_NATIVE, ANALYSE_NATIVE, STUDIO_CLEANUP];

/// A native job row's payload; `gen` is for logs only (MC-ND15 §3).
#[derive(Debug, Deserialize)]
pub struct Payload {
    pub photo_id: i64,
    pub lane_purpose: LanePurpose,
    #[serde(rename = "gen")]
    pub generation: i64,
    /// SC6 (projection L20): a `studio_cleanup` job's cause (older rows have none: `unknown`).
    #[serde(default)]
    pub cause: Option<String>,
}

/// `develop_native`: what the row does, read from the photo's state when it starts (MC-ND15 §3):
/// a render spec and the row's `adjusted_gen` then (NE4 projection L1), nothing, or a wait.
pub type DevelopSourceFn = Arc<dyn Fn(i64) -> Result<ShadowStart> + Send + Sync>;
/// `develop_native`: receives `(photo_id, render_key, generation, pixels)` of a finished render;
/// the render key is the one the pixels were made from (NE4 projection L1).
pub type DevelopSinkFn = Arc<dyn Fn(i64, &str, i64, Finished) -> Result<()> + Send + Sync>;
/// Run when an engine is bound (at `set_engine`, and when a build installs its hooks): queues
/// the rows whose files went missing (NE4 Task 4, projection L12). Returns how many it queued.
pub type DevelopCheckFn = Arc<dyn Fn() -> Result<usize> + Send + Sync>;
/// SC4 (projection L5): re-resolves a photo after its clean-up decisions were written or dropped
/// by an audit, so its stored render key carries the effective clean-up (a changed key moves
/// `adjusted_gen` and queues `develop_native`).
pub type DevelopRefreshFn = Arc<dyn Fn(i64) -> Result<()> + Send + Sync>;

/// The `develop_native` handler's ends. Each App build installs its own (projection L8).
#[derive(Clone)]
pub struct DevelopJobHooks {
    pub source: DevelopSourceFn,
    pub sink: DevelopSinkFn,
    pub check: DevelopCheckFn,
    pub refresh: DevelopRefreshFn,
}
