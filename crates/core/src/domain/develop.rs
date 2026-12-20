use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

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

// --- NE2: the engine's requests and results, and the lane's requests (master plan §4.3) ---

/// A preview's long edge in pixels (MC-ND11 §3: previews and interactive renders are the whole
/// image at `scaleFactor = PREVIEW_LONG_EDGE / long edge`).
pub const PREVIEW_LONG_EDGE: u32 = 2560;

/// What a render is for; it fixes the render's one geometry (MC-ND11 §3) and its pixel depth:
/// `Preview` = the whole image scaled to [`PREVIEW_LONG_EDGE`] on the long edge, finished as
/// 8-bit; `Output` = the whole image at full size, never in bands, finished as 16-bit.
/// Serialized `preview` / `output`, the literals of MC-ND10 §1's render key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderPurpose {
    Preview,
    Output,
}

/// The lane's purposes, in MC-ND15 §1's strict order (first = served first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanePurpose {
    Interactive,
    VisiblePreview,
    ArrivalDevelop,
    StudioCleanup,
    Output,
    Background,
}

/// Everything that decides a render's pixels, and nothing else (MC-ND11 invariant: the engine's
/// request is a pure function of the render key). The photo id is lane bookkeeping and is not
/// here.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderSpec {
    /// The RAW file's location.
    pub raw: PathBuf,
    pub recipe: ResolvedRecipe,
    /// The effective studio clean-up result hash, or `"off"` (MC-ND10 §1, MC-SR11 §1).
    pub studio_cleanup: String,
    pub purpose: RenderPurpose,
}

/// The engine's first call (PC-5): RAW decode, lens correction, camera baseline, exposure and
/// white balance, at the purpose's geometry. Built from a [`RenderSpec`] only.
#[derive(Debug, Clone, PartialEq)]
pub struct DevelopRequest {
    pub raw: PathBuf,
    pub recipe: ResolvedRecipe,
    pub purpose: RenderPurpose,
}

/// The engine's second call (PC-5): the adjustment stack through the masks, then the pixels at
/// the purpose's depth. The clean-up reference names the decisions the frame was changed with
/// (ignored by the engine until the studio phases).
#[derive(Debug, Clone, PartialEq)]
pub struct FinishRequest {
    pub recipe: ResolvedRecipe,
    pub studio_cleanup: String,
    pub purpose: RenderPurpose,
}

/// What the engine reports about a RAW without developing it (MC-ND13 §1, MC-ND8 §7).
#[derive(Debug, Clone, PartialEq)]
pub struct RawInfo {
    /// The oriented native size (lens correction keeps it, IP5).
    pub width: u32,
    pub height: u32,
    /// EXIF orientation, 1…8.
    pub orientation: u32,
    pub make: Option<String>,
    pub model: Option<String>,
    /// EXIF `FocalLengthIn35mmFormat`.
    pub f35: Option<f64>,
    pub as_shot_temperature: Option<f64>,
    pub as_shot_tint: Option<f64>,
}

/// Linear-light RGBA, 16 bits per channel, row-major; the engine chooses integer or half float.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinearPixels {
    Rgba16Unorm(Vec<u16>),
    Rgba16Float(Vec<u16>),
}

/// The developed, lens-corrected frame in linear light, held in memory between the engine's two
/// calls (PC-5: studio clean-up changes it there).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinearFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: LinearPixels,
}

/// sRGB-encoded RGBA, row-major: 8-bit for a preview, 16-bit for an output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishedPixels {
    Rgba8(Vec<u8>),
    Rgba16(Vec<u16>),
}

/// The engine's finished pixels; `psm-infra` frames, encodes and writes them (PC-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub width: u32,
    pub height: u32,
    pub pixels: FinishedPixels,
}

/// The analysis rendition (MC-ND12 §1): sRGB RGBA8, 2560 px on the long edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisRendition {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// An 8-bit single-channel mask at the analysis rendition's size (MC-ND12 §3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Receives a request's result. A superseded result is discarded and never reaches it
/// (MC-ND15 §2); a request dropped from the queue by a newer one drops it uncalled.
pub type DevelopCompletion = Box<dyn FnOnce(crate::Result<Finished>) + Send>;

/// One request on the engine lane (MC-ND15).
pub struct LaneRequest {
    pub photo_id: i64,
    pub purpose: LanePurpose,
    /// For `visible_preview`: the photo's place in the active session's display order (0 first).
    pub display_index: Option<usize>,
    /// The render. `None` for a durable job row: its spec is read from the photo's state when it
    /// starts (MC-ND15 §3).
    pub spec: Option<RenderSpec>,
    /// Set by the lane from the spec (`render_key`); empty until a job's spec is read.
    pub render_key: String,
    /// Durable work (job rows, `render_now`) is never dropped and its result always delivered.
    pub durable: bool,
    pub completion: DevelopCompletion,
}

impl LaneRequest {
    /// A request that is not durable: latest wins for `interactive` and `visible_preview`.
    pub fn new(
        photo_id: i64,
        purpose: LanePurpose,
        spec: RenderSpec,
        completion: DevelopCompletion,
    ) -> Self {
        Self {
            photo_id,
            purpose,
            display_index: None,
            spec: Some(spec),
            render_key: String::new(),
            durable: false,
            completion,
        }
    }

    pub fn at_display_index(mut self, index: usize) -> Self {
        self.display_index = Some(index);
        self
    }
}
