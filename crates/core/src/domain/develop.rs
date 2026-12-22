use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const RECIPE_SCHEMA: u32 = 1;
pub type ControlId = String;
pub type LookId = i64;
pub type EngineIdentity = Value;

/// A durable observation of one native render or a terminal failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevelopMeasure {
    pub kind: String,
    pub ms: i64,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Readiness {
    pub ready: bool,
    pub nd1: DevelopCoverage,
    pub nd2: CalibrationReadiness,
    pub nd3: LookApproval,
    pub nd4: TimingReadiness,
    /// SC6 (projection L21): the p95 of the last 200 `studio_cleanup` decision runs (ms);
    /// `None` before the first run. Informational, not part of `ready`.
    #[serde(default)]
    pub cleanup_p95_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevelopCoverage {
    pub developed: usize,
    pub failed: usize,
    pub days_covered: usize,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibrationReadiness {
    pub camera_key: Option<String>,
    pub delta_e_mean: Option<f64>,
    pub delta_e_max: Option<f64>,
    pub passed: bool,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookApproval {
    pub approved: bool,
    pub approved_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimingReadiness {
    pub arrival_p95_ms: Option<i64>,
    pub interactive_p95_ms: Option<i64>,
    pub output_p95_ms: Option<i64>,
    pub samples: [usize; 3],
    pub passed: bool,
}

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
    /// When the revision was saved (ms since the epoch); `None` before it is stored (NE19: the
    /// card's "Calibrated <date>"). Never part of a recipe.
    #[serde(default)]
    pub created_at: Option<i64>,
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
    /// The one stored Subject mask for this analysis key, when a layer needs it.
    pub mask: Option<MaskInput>,
    /// NE16 (MC-ND13 §5): an output's perspective, applied to the image and the mask before the
    /// tonal stack; `None` for previews (they stay in the source frame, §1) and outputs without
    /// one.
    pub warp: Option<Warp>,
}

/// NE16: the perspective warp of one output (MC-ND13 §4): `h` maps full-size source pixels
/// (top-left origin, `y` down) to perspective-frame pixels; `width × height` is that frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Warp {
    pub h: [[f64; 3]; 3],
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaskInput {
    pub analysis_key: String,
    pub mask: Mask,
}

/// What the engine reports about a RAW without developing it (MC-ND13 §1, MC-ND8 §7). NE4
/// caches it on the photo's develop row (`photo_develop.raw_info`, JSON).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

impl RawInfo {
    /// The one size of a preview render and of the analysis rendition (MC-ND11 §3, MC-ND12 §1):
    /// [`PREVIEW_LONG_EDGE`] on the long edge, each side rounded to the nearest pixel. The lane's
    /// memory admission and `analysis_key`'s `size` both read it (NE4 projection L6).
    pub fn preview_size(&self) -> (u32, u32) {
        let long = u64::from(self.width.max(self.height).max(1));
        let scale =
            |side: u32| ((u64::from(side) * u64::from(PREVIEW_LONG_EDGE) + long / 2) / long) as u32;
        (scale(self.width), scale(self.height))
    }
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
    /// Effective global white balance in Kelvin and tenths of tint; used as the neutral for
    /// masked white-balance shifts. A missing RAW value uses the adapter's 5500 K / zero.
    pub white_balance: (i64, i64),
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
    /// NE16: an output's perspective warp, handed to `finish` (never part of the render key).
    pub warp: Option<Warp>,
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
            warp: None,
            completion,
        }
    }

    pub fn at_display_index(mut self, index: usize) -> Self {
        self.display_index = Some(index);
        self
    }
}

// --- NE4: the photo's develop row and the development settings (master plan §4.3, §4.4, §4.7) ---

/// Where a photo's pixels come from (MC-ND14). Stored and serialized `capture_one` / `native`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DevelopSource {
    #[default]
    CaptureOne,
    Native,
}

impl DevelopSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CaptureOne => "capture_one",
            Self::Native => "native",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "capture_one" => Some(Self::CaptureOne),
            "native" => Some(Self::Native),
            _ => None,
        }
    }
}

/// MC-ND9 §2's pin states. Stored `following` / `look_pinned` / `pinned`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinState {
    #[default]
    Following,
    LookPinned,
    Pinned,
}

impl PinState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Following => "following",
            Self::LookPinned => "look_pinned",
            Self::Pinned => "pinned",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "following" => Some(Self::Following),
            "look_pinned" => Some(Self::LookPinned),
            "pinned" => Some(Self::Pinned),
            _ => None,
        }
    }
}

/// A photo's `photo_develop` row (PC-1; MC-ND9). Every photo has one from NE4 on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhotoDevelop {
    pub photo_id: i64,
    pub source: DevelopSource,
    pub look_id: Option<LookId>,
    /// The photo's own layer (MC-ND8 §1; written by the person's actions from NE6 on).
    pub overrides: RecipeLayers,
    pub by_hand: bool,
    pub pin_state: PinState,
    pub baseline_rev: Option<i64>,
    pub look_rev: Option<i64>,
    pub session_rev: Option<i64>,
    /// The engine identity the photo was last resolved with (canonical JSON).
    pub engine: Option<String>,
    /// The resolved recipe's canonical bytes (MC-ND8 §5), the authority for a pinned photo.
    pub resolved_json: Option<String>,
    pub resolved_hash: Option<String>,
    pub analysis_key: Option<String>,
    pub adjusted_gen: i64,
    pub rendered_gen: i64,
    pub retouch_gen: i64,
    pub render_key: Option<String>,
    pub preview_path: Option<String>,
    pub thumbnail_path: Option<String>,
    /// What the engine reported about the RAW (camera key and frame size), cached at the first
    /// resolve so later resolves make no engine call for it.
    pub raw_info: Option<RawInfo>,
    pub updated_at: i64,
}

/// One resolve's outcome, stored on the row in one transaction (MC-ND9 §4).
#[derive(Debug, Clone, PartialEq)]
pub struct DevelopResolve {
    pub baseline_rev: Option<i64>,
    pub session_rev: Option<i64>,
    pub engine: String,
    pub resolved_json: String,
    pub resolved_hash: String,
    pub analysis_key: String,
    pub render_key: String,
}

/// What the window shows of a photo's development (master plan §4.3, §4.8 `develop_get`; NE5:
/// book `10K` §Design 3, MC-ND10 §4): its own source and the asset paths of both Adjusted
/// renderings when they exist. The native preview is offered only while it is current
/// (`rendered_gen = adjusted_gen`, MC-ND10 §2, MC-ND9 §4): a stale one is never shown as current.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevelopView {
    pub photo_id: i64,
    pub source: DevelopSource,
    /// The native preview file, present only when current and recorded.
    pub native_preview: Option<String>,
    /// Capture One's Adjusted preview of the photo, when it has one.
    pub capture_one_preview: Option<String>,
    /// The first 12 characters of the native file's render key (its name carries them).
    pub render12: Option<String>,
    /// `adjusted_gen > rendered_gen`: a newer native rendering is on its way.
    pub stale: bool,
    /// NE8 (book `10K` §Design 2): the photo's look and where it came from; `None` without a look
    /// (or without a develop row).
    pub look: Option<DevelopLookView>,
    /// MC-ND9: the person changed this photo (the Look header's dot).
    pub by_hand: bool,
    pub pin_state: PinState,
    /// Per layer, each registered control's resolved value and whether the photo layer holds it.
    /// Empty while the photo has no resolved recipe.
    pub controls: DevelopControlsView,
}

/// NE8 Task 1: where the photo's look came from (MC-ND9 §1). Derived when read: the look its
/// template shot names, Settings' main or condition look, else the person's pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookOrigin {
    TemplateShot,
    SettingsMain,
    SettingsCondition,
    Picked,
}

impl LookOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TemplateShot => "template_shot",
            Self::SettingsMain => "settings_main",
            Self::SettingsCondition => "settings_condition",
            Self::Picked => "picked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevelopLookView {
    pub id: LookId,
    pub name: String,
    pub origin: LookOrigin,
    /// With `TemplateShot`: the shot's name (`None` when the shot has no name).
    pub shot_name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DevelopControlsView {
    pub global: BTreeMap<ControlId, DevelopControlValue>,
    pub subject: BTreeMap<ControlId, DevelopControlValue>,
    pub background: BTreeMap<ControlId, DevelopControlValue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevelopControlValue {
    pub value: Value,
    pub held_by_photo: bool,
}

/// `settings.json` `development` (master plan §4.7). `source` is stored and read by nothing
/// before NE12; `shadow_previews` turns the background native previews of 10K step 1 on or off;
/// `main_look` and `condition_look` are the looks a photo is stamped with when no template shot
/// names one (MC-ND9 §1; NE6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DevelopSettings {
    pub source: DevelopSource,
    pub shadow_previews: bool,
    pub main_look: Option<LookId>,
    pub condition_look: Option<LookId>,
}

impl Default for DevelopSettings {
    /// N18 (owner 2026-12-21, NE20): native is the default source, also for a settings file
    /// without the key; a file that says `capture_one` keeps it until the person switches.
    fn default() -> Self {
        Self {
            source: DevelopSource::Native,
            shadow_previews: true,
            main_look: None,
            condition_look: None,
        }
    }
}

// --- NE6: following and pinning (book `10M` MC-ND9 §1–§4, §6) ---

/// The revisions a photo is resolved on (MC-ND9): its camera's baseline, its look and its
/// session's layer. Every resolve records the revisions it used in all three (NE6 projection L13).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pins {
    pub baseline_rev: Option<i64>,
    pub look_rev: Option<i64>,
    pub session_rev: Option<i64>,
}

/// Everything a develop step restores exactly (MC-ND9 §2's undo row; NE6 projection L4): the
/// person's fields, the pins, and the stored resolve, so undo and redo make no engine call. The
/// counters are not part of it: an undo or redo is a person's action and moves them (§4).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DevelopState {
    pub look_id: Option<LookId>,
    pub overrides: RecipeLayers,
    pub by_hand: bool,
    pub pin_state: PinState,
    pub pins: Pins,
    pub engine: Option<String>,
    pub resolved_json: Option<String>,
    pub resolved_hash: Option<String>,
    pub analysis_key: Option<String>,
    pub render_key: Option<String>,
}

impl DevelopState {
    /// The fields only a person's action changes (look, layer, mark, state): an undo applies
    /// only while these are as the step left them.
    pub fn person_fields(&self) -> (Option<LookId>, &RecipeLayers, bool, PinState) {
        (self.look_id, &self.overrides, self.by_hand, self.pin_state)
    }
}

impl PhotoDevelop {
    pub fn pins(&self) -> Pins {
        Pins {
            baseline_rev: self.baseline_rev,
            look_rev: self.look_rev,
            session_rev: self.session_rev,
        }
    }

    pub fn state(&self) -> DevelopState {
        DevelopState {
            look_id: self.look_id,
            overrides: self.overrides.clone(),
            by_hand: self.by_hand,
            pin_state: self.pin_state,
            pins: self.pins(),
            engine: self.engine.clone(),
            resolved_json: self.resolved_json.clone(),
            resolved_hash: self.resolved_hash.clone(),
            analysis_key: self.analysis_key.clone(),
            render_key: self.render_key.clone(),
        }
    }
}

/// NE18 (MC-ND16 §A.5): one chart measurement, held in memory under `token` until the person
/// confirms it (nothing is stored before): the photo's camera key, ΔE2000 mean and maximum after
/// calibration, and per patch (patch 1 first). NE19: per patch, the reference and the measured
/// colour after calibration, both in linear sRGB (D65), so the card can show them side by side.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartResult {
    pub token: String,
    pub camera_key: String,
    pub mean: f64,
    pub max: f64,
    pub per_patch: Vec<f64>,
    pub reference: Vec<[f64; 3]>,
    pub measured: Vec<[f64; 3]>,
}

/// Which part of the photo layer a write names (MC-ND8 §2: Subject and Background carry the
/// tonal controls only). Serialized `global` / `subject` / `background`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerName {
    Global,
    Subject,
    Background,
}
