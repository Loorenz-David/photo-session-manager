//! One delivered view and the drawing shared by views of a photo.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IllustrationState {
    Drawing,
    NeedsPoints,
    NeedsCheck,
    ToCheck,
    OutOfDate,
    Failed,
    Removed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DrawingSource {
    Styled,
    Code,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckOutcome {
    Passed,
    Findings,
    NotRun,
    Backstop,
    NotChecked,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointOrigin {
    Rule,
    Model,
    Human,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Illustration {
    pub id: i64,
    pub session_id: i64,
    pub item_id: i64,
    pub view_id: i64,
    pub drawing_id: Option<i64>,
    pub source_photo_id: Option<i64>,
    pub state: IllustrationState,
    pub approved: bool,
    pub reason: Option<String>,
    pub geometry: String,
    pub human_points: String,
    pub values_snapshot: String,
    pub webp_sha: Option<String>,
    pub changed_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IllustrationDrawing {
    pub id: i64,
    pub session_id: i64,
    pub item_id: i64,
    pub source_photo_id: i64,
    pub run_id: Option<i64>,
    pub drawing_sha: String,
    pub other_sha: Option<String>,
    pub source: DrawingSource,
    pub check: CheckOutcome,
    pub reason: Option<String>,
    pub findings: Vec<String>,
    pub iou: Option<f64>,
    pub created_at: i64,
}
