//! `IllustratorApi`: what the app asks of the dimension illustrator (master plan illustrator
//! §4.3, §5 IS, KG). Implemented for `ResearchService` in `api_impl.rs`; the wiring hands it out
//! as `AppHandles::illustrator` (ID2·U5).

use std::path::PathBuf;

use psm_core::Result;
use serde::{Deserialize, Serialize};

use super::config::IllustratorSettings;

/// One card of the strip (IS1): one per guide view of the session's item type, guide order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IllustrationCard {
    /// `None`: the view has no illustration row yet (`waiting`).
    pub illustration_id: Option<i64>,
    pub view_id: i64,
    pub name: String,
    /// The container's shooting number (`None`: the view has no container).
    pub shot: Option<i64>,
    pub detail_of: Option<i64>,
    /// The stored state (snake_case), `waiting` when there is no row, or `drawing` while a run
    /// for its source photo is queued or running.
    pub state: String,
    pub approved: bool,
    pub reason: Option<String>,
    pub webp_path: Option<PathBuf>,
    /// "Use other attempt" is possible (the drawing kept a second attempt).
    pub other_attempt: bool,
    /// The names of the view's lines that could not be placed.
    pub unplaced: Vec<String>,
    pub corrections_today: u32,
    pub max_corrections: u32,
}

/// The strip of one session (IS1). No card: the strip is not shown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IllustrationsView {
    pub needs_approval: bool,
    pub cards: Vec<IllustrationCard>,
}

/// What "Keep as guide" did (KG.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum KeepResult {
    Kept {
        kept_at: i64,
    },
    /// The view already has a reference kept at `kept_at`; nothing changed.
    NeedsConfirm {
        kept_at: i64,
    },
}

pub trait IllustratorApi: Send + Sync {
    fn list(&self, session_id: i64) -> Result<IllustrationsView>;
    fn approve(&self, id: i64) -> Result<()>;
    fn unapprove(&self, id: i64) -> Result<()>;
    fn remove(&self, id: i64) -> Result<()>;
    fn draw(&self, session_id: i64, view_id: i64) -> Result<()>;
    fn redraw(&self, id: i64) -> Result<()>;
    fn cancel(&self, id: i64) -> Result<()>;
    fn use_other(&self, id: i64) -> Result<()>;
    fn points_set(&self, id: i64, line_id: i64, a: (f64, f64), b: (f64, f64)) -> Result<()>;
    fn points_reset(&self, id: i64, line_id: i64) -> Result<()>;
    fn send_back(&self, id: i64, note: &str) -> Result<()>;
    fn keep_as_guide(&self, id: i64, replace: bool) -> Result<KeepResult>;
    fn render(&self, id: i64, highlight: Option<i64>, numbers: bool) -> Result<PathBuf>;
    fn reference_render(&self, view_id: i64, highlight: Option<i64>) -> Result<PathBuf>;
    /// A session's photos, values or placement may have changed (the wiring's value events).
    fn noted(&self, session_id: i64);
    fn settings(&self) -> IllustratorSettings;
}
