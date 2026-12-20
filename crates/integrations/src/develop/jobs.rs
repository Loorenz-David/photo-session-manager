//! The native job kinds (master plan §4.6): durable rows (H4) claimed only by the develop
//! runtime; the App's general runner excludes every one of them.
use psm_core::{
    Result,
    domain::develop::{Finished, LanePurpose, RenderSpec},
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
}

/// `develop_native`: the photo's current render spec, read when the row starts.
pub type DevelopSourceFn = Arc<dyn Fn(i64) -> Result<RenderSpec> + Send + Sync>;
/// `develop_native`: receives the finished pixels of the photo (NE4 writes the files).
pub type DevelopSinkFn = Arc<dyn Fn(i64, Finished) -> Result<()> + Send + Sync>;

/// The `develop_native` handler's two ends.
#[derive(Clone)]
pub struct DevelopJobHooks {
    pub source: DevelopSourceFn,
    pub sink: DevelopSinkFn,
}
