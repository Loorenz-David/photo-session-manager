//! SC1 (book `10L` §Domain model, SR17; `10M` MC-SR7; master plan §4.3): the studio's sets, the
//! set's wide plate and the arm that turns the next exposure into it. A plate is an app-owned copy
//! of a RAW; it is never a photo (R-N8). `PlateKind::Shot` is reserved for the anticipated per-shot
//! plate and never written (N14).
use serde::{Deserialize, Serialize};

pub type PlateId = i64;

/// A plate-to-photo alignment. The homography maps plate analysis pixels to photo pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum RegistrationOutcome {
    Registered { h: [[f64; 3]; 3], rms: f64 },
    Stale,
    Unregistrable,
}

/// MC-SR8 §2. These values are also included in each registration's content key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RegistrationThresholds {
    pub min_features: usize,
    pub min_inliers: usize,
    pub min_inlier_ratio: f64,
    pub max_rms_px: f64,
    pub reproj_px: f64,
    pub iterations: usize,
}

impl Default for RegistrationThresholds {
    fn default() -> Self {
        Self {
            min_features: 40,
            min_inliers: 40,
            min_inlier_ratio: 0.5,
            max_rms_px: 1.0,
            reproj_px: 2.0,
            iterations: 2000,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StudioSettings {
    pub registration: RegistrationThresholds,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlateRegistration {
    pub photo_id: i64,
    pub plate_id: PlateId,
    pub key: String,
    pub outcome: RegistrationOutcome,
    pub inliers: usize,
    pub matches: usize,
    pub at: i64,
}

/// The name of the set made the first time one is needed (master plan §6).
pub const DEFAULT_SET_NAME: &str = "Studio";

/// A physical set-up (`studio_sets`). Exactly one set is active.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudioSet {
    pub id: i64,
    pub name: String,
    pub active: bool,
    pub rev: i64,
    pub created_at: i64,
}

/// `plates.kind`: `wide` (the set's wide plate) or `shot` (reserved, never written: N14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlateKind {
    Wide,
    Shot,
}

impl PlateKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wide => "wide",
            Self::Shot => "shot",
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "wide" => Some(Self::Wide),
            "shot" => Some(Self::Shot),
            _ => None,
        }
    }
}

/// A `plates` row: the app's copy `file` (relative to the data folder:
/// `plates/<set_id>/<plate_id>.<ext>`) of the RAW whose SHA-256 is `raw_hash`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plate {
    pub id: PlateId,
    pub set_id: i64,
    /// Reserved with `kind = shot` (N14): always `None` in the first build.
    pub shot_key: Option<String>,
    pub kind: PlateKind,
    pub file: String,
    pub raw_hash: String,
    /// From the engine's `raw_info`, filled after the copy (best effort: `None` when it failed).
    pub camera_key: Option<String>,
    pub focal_mm: Option<f64>,
    /// MC-2 rule 0: the exposure's time, else the delivery's completion, else the file's mtime.
    pub captured_at: i64,
    pub superseded_by: Option<PlateId>,
}

/// Why an arm ended (`plate_arms.ended_by`; MC-SR7 §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmEnd {
    /// An exposure (or, with the Capture One tether, a RAW) consumed it.
    Exposure,
    /// 10 minutes passed.
    Expired,
    /// Cancel, or a new arm replaced it.
    Cancel,
    /// The active session changed.
    Session,
}

impl ArmEnd {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exposure => "exposure",
            Self::Expired => "expired",
            Self::Cancel => "cancel",
            Self::Session => "session",
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "exposure" => Some(Self::Exposure),
            "expired" => Some(Self::Expired),
            "cancel" => Some(Self::Cancel),
            "session" => Some(Self::Session),
            _ => None,
        }
    }
}

/// A `plate_arms` row: Retake wide plate for the set `set_id`, pressed in `session_id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlateArm {
    pub id: i64,
    pub set_id: i64,
    pub session_id: i64,
    pub armed_at: i64,
    pub ended_at: Option<i64>,
    pub ended_by: Option<ArmEnd>,
}

/// The set's wide plate as the session's ⋯ menu and Settings › Studio set show it (MC-SR8 §4, N14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidePlateState {
    Missing,
    Present,
}

/// The current wide plate of a set: `missing`, or `present` with its id and capture time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidePlate {
    pub state: WidePlateState,
    pub plate_id: Option<PlateId>,
    pub taken_at: Option<i64>,
}

impl WidePlate {
    pub fn of(plate: Option<&Plate>) -> Self {
        match plate {
            Some(plate) => Self {
                state: WidePlateState::Present,
                plate_id: Some(plate.id),
                taken_at: Some(plate.captured_at),
            },
            None => Self {
                state: WidePlateState::Missing,
                plate_id: None,
                taken_at: None,
            },
        }
    }
}

/// `studio_get`: the active set, every set, its wide plate and the open arm (N14: no per-shot read).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudioView {
    pub set: StudioSet,
    pub sets: Vec<StudioSet>,
    pub wide_plate: WidePlate,
    /// An arm is open now (MC-SR7 §1: not consumed, not 10 minutes old, its session still active).
    pub armed: bool,
    /// The session the open arm was pressed in (`None` when not armed).
    pub armed_session_id: Option<i64>,
}
