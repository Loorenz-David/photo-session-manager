use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const RECIPE_SCHEMA: u32 = 1;
pub type ControlId = String;
pub type LookId = i64;
pub type EngineIdentity = Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKind {
    Integer,
    OptionalInteger,
    Curve,
    Wheel,
    EditorRanges,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlDefault {
    Integer(i64),
    Null,
    EmptyList,
    ZeroWheel,
}

#[derive(Debug, Clone, Copy)]
pub struct ControlSpec {
    pub id: &'static str,
    pub unit: &'static str,
    pub min: i64,
    pub max: i64,
    pub default: ControlDefault,
    pub kind: ControlKind,
    pub tonal: bool,
}

/// A missing key is not held. A present key, including an explicit default, is held.
pub type Layer = BTreeMap<ControlId, Value>;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RecipeLayers {
    #[serde(default)]
    pub global: Layer,
    #[serde(default)]
    pub subject: Layer,
    #[serde(default)]
    pub background: Layer,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookRevision {
    pub look_id: LookId,
    pub rev: i64,
    pub layers: RecipeLayers,
    pub matched: Option<Vec<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub id: LookId,
    pub name: String,
    pub revision: LookRevision,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Calibration {
    pub matrix: [[f64; 3]; 3],
    pub lut_digest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraBaseline {
    pub camera_key: String,
    pub rev: i64,
    pub calibration: Calibration,
    pub tone_curve: Vec<CurvePoint>,
    pub chart_edition: String,
    pub delta_e_mean: Option<f64>,
    pub delta_e_max: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionDevelop {
    pub session_id: i64,
    pub rev: i64,
    pub overrides: RecipeLayers,
}

/// Only effective pixel inputs belong here; names and revision identifiers stay out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolvedRecipe {
    pub schema: u32,
    pub camera_key: String,
    pub baseline: Option<ResolvedBaseline>,
    pub develop: Layer,
    pub subject: Layer,
    pub background: Layer,
    pub matched: Option<Vec<f64>>,
    pub lens_correction: bool,
    pub engine: EngineIdentity,
    pub analysis_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolvedBaseline {
    pub matrix: [[f64; 3]; 3],
    pub lut_digest: Option<String>,
    pub tone_curve: Vec<CurvePoint>,
}
