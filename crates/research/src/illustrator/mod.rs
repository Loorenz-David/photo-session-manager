//! ID2 (book 08D, master plan illustrator §4.3): the dimension illustrator, the fourth assistant
//! in the research engine. Its runs share the research runner and the call gateway; it draws a
//! session's guide views from their source photos and keeps the drawings current when values
//! change.

pub mod actions;
pub mod advice;
pub mod api;
pub mod config;
pub mod example;
pub mod files;
pub mod images;
pub mod place;
pub mod redo;
pub mod run;
pub mod setup;
pub mod sheet_plan;
pub(crate) mod sizes;
pub mod trigger;

use serde::{Deserialize, Serialize};

/// The key of an `illustrate` run's snapshot in its `settings_snapshot` (DI5.1).
pub const SNAPSHOT_KEY: &str = "illustrator";

/// What an `illustrate` run does (DI5.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    /// Style, check, spots and result for the photo.
    Draw,
    /// Draw with the photographer's note in the style prompt (Send back).
    Correct,
    /// Spots and result on the photo's existing drawing.
    Place,
}

/// An `illustrate` run's own snapshot: `{photo_id, kind, note}` (DI5.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IllustratorJob {
    pub photo_id: i64,
    pub kind: RunKind,
    pub note: Option<String>,
}

/// The log target of every `illustrator.*` line (§4.8).
pub(crate) const LOG: &str = "psm::illustrator";
