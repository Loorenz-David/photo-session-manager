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
    /// SC3 (MC-SR9 §6): `studio.surround.max_texture`.
    pub surround: SurroundSettings,
    /// SC3 (MC-SR9 §8, owner N16): `studio.mask.*`, when a Subject mask is untrusted.
    pub mask: MaskTrust,
}

/// MC-SR9 §6 (master plan §4.7): the surrounding-floor method is available when the floor's
/// texture around a region is at most `max_texture` (of full scale; a first value, tuned on the
/// studio's first day).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SurroundSettings {
    pub max_texture: f64,
}

impl Default for SurroundSettings {
    fn default() -> Self {
        Self { max_texture: 0.015 }
    }
}

/// MC-SR9 §8 (owner N16, plan SC3 orchestrator note): a Subject mask is untrusted when it touches
/// at least `untrusted_sides` sides of the frame, or covers less than `min_coverage` of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaskTrust {
    pub untrusted_sides: u32,
    pub min_coverage: f64,
}

impl Default for MaskTrust {
    fn default() -> Self {
        Self {
            untrusted_sides: 2,
            min_coverage: 0.02,
        }
    }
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
    #[serde(default)]
    pub extents: Option<RegistrationExtents>,
}

/// Sizes of the plate and photo analysis renditions on which `h` was fitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistrationExtents {
    pub plate_w: u32,
    pub plate_h: u32,
    pub photo_w: u32,
    pub photo_h: u32,
}

/// The name of the set made the first time one is needed (master plan §6).
pub const DEFAULT_SET_NAME: &str = "Studio";

/// A physical set-up (`studio_sets`). Exactly one set is active.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioSet {
    pub id: i64,
    pub name: String,
    pub active: bool,
    pub rev: i64,
    pub created_at: i64,
    /// SC3 (MC-SR9 §6, N14): the methods tried per region, in order (default `["surround"]`).
    pub methods: Vec<String>,
    pub set_region: Option<Vec<[f64; 2]>>,
    pub reference_white: [f64; 3],
    pub even_background: bool,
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidePlate {
    pub state: WidePlateState,
    pub plate_id: Option<PlateId>,
    pub taken_at: Option<i64>,
    /// SC8 (orchestrator note 2): the absolute path of the plate's analysis rendition already on
    /// disk, the picture Settings › Studio set draws the outline over; `None` when absent.
    #[serde(default)]
    pub preview_path: Option<String>,
}

impl WidePlate {
    pub fn of(plate: Option<&Plate>) -> Self {
        match plate {
            Some(plate) => Self {
                state: WidePlateState::Present,
                plate_id: Some(plate.id),
                taken_at: Some(plate.captured_at),
                preview_path: None,
            },
            None => Self {
                state: WidePlateState::Missing,
                plate_id: None,
                taken_at: None,
                preview_path: None,
            },
        }
    }
}

/// `studio_get`: the active set, every set, its wide plate and the open arm (N14: no per-shot read).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioView {
    pub set: StudioSet,
    pub sets: Vec<StudioSet>,
    pub wide_plate: WidePlate,
    /// An arm is open now (MC-SR7 §1: not consumed, not 10 minutes old, its session still active).
    pub armed: bool,
    /// The session the open arm was pressed in (`None` when not armed).
    pub armed_session_id: Option<i64>,
    /// SC3: the active set's roller kinds, by id.
    pub roller_kinds: Vec<RollerKind>,
    /// SC8 (orchestrator note 3): the active set's newest contact-shadow calibration; `None` when
    /// it has none.
    #[serde(default)]
    pub contact_shadow: Option<ContactShadowSummary>,
}

/// SC8: what Settings › Studio set shows of the newest `studio_calibration` revision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContactShadowSummary {
    /// The shadow's radius at analysis size.
    pub radius_px: f64,
    /// Its strength at contact (0…1).
    pub density: f64,
    pub rev: i64,
}

// ---- SC3 (book `10M` MC-SR9; `10L` SR8, SR11, SR16–SR18, §Domain model): kinds, candidates,
// regions, the per-shot clean-up preset and the person's marks.

/// The finder ids a kind may list (MC-SR9 §1): `location` is the gate, never a finder.
pub const FINDER_COLOUR: &str = "colour";
pub const FINDER_SHAPE: &str = "shape";
pub const FINDER_LOCATION: &str = "location";
/// A candidate the person drew (Mark roller, MC-SR9 §5).
pub const FINDER_MARK: &str = "mark";
/// The finder ids a kind may list, in no particular order.
pub const KIND_FINDERS: [&str; 3] = [FINDER_COLOUR, FINDER_SHAPE, FINDER_LOCATION];

/// The surrounding-floor method (MC-SR9 §6).
pub const METHOD_SURROUND: &str = "surround";
/// Reserved for the per-shot plate method, anticipated, never built in the first build (N14,
/// 10L SR17): an order naming it is refused.
pub const METHOD_PLATE: &str = "plate";
/// The methods this build provides (a set's order may name only these).
pub const STUDIO_METHODS: [&str; 1] = [METHOD_SURROUND];
/// A new set's order (`studio_sets.methods` default).
pub const DEFAULT_METHODS: [&str; 1] = [METHOD_SURROUND];

/// A kind's threshold when none is given (MC-SR9 §4).
pub const DEFAULT_THRESHOLD: f64 = 0.8;

/// MC-SR9 §7: what a removable kind is for. The first build stores one role, `roller`;
/// `SetMark` is reserved and never stored (10L SR16; SC4 projection L8): a mark has no gap, so it
/// never causes the shift or a contact shadow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemovableRole {
    Roller,
    SetMark,
}

impl RemovableRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Roller => "roller",
            Self::SetMark => "set_mark",
        }
    }
    /// The stored role (`roller`); `set_mark` is never stored.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "roller" => Some(Self::Roller),
            _ => None,
        }
    }
    /// MC-SR9 §7: the shift and the contact shadow are requested only for a roller (a set mark
    /// has no gap). SC4 uses this branch.
    pub fn shifts_and_shadows(self) -> bool {
        matches!(self, Self::Roller)
    }
}

/// The colour finder's parameters: the hue band `hue_from…hue_to` in degrees (wrapping through 0
/// when `hue_from > hue_to`) and the least HSV saturation (0…1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColourParams {
    pub hue_from: f64,
    pub hue_to: f64,
    pub min_saturation: f64,
}

/// The shape finder's parameter: the kind's outline at analysis size, as polygon points relative
/// to the bottom-centre of the roller (x to the right, y downwards, so the outline lies at y ≤ 0).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShapeParams {
    pub outline: Vec<[f64; 2]>,
}

/// The location gate's parameter (MC-SR9 §3): the greatest distance, in analysis pixels, from a
/// foot point to a contact point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocationParams {
    pub radius_px: f64,
}

/// `roller_kinds.params`: one entry per finder (absent until given).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RollerParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<ColourParams>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<ShapeParams>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationParams>,
}

/// A `roller_kinds` row: each kind of thing the studio removes (10L §Domain model).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RollerKind {
    pub id: i64,
    pub set_id: i64,
    pub name: String,
    pub role: RemovableRole,
    pub height_mm: f64,
    /// Ordered finder ids (`colour`, `shape`, `location`).
    pub finders: Vec<String>,
    pub params: RollerParams,
    /// A candidate is accepted at a confidence of at least this (MC-SR9 §4).
    pub threshold: f64,
    /// + 1 on every save.
    pub rev: i64,
}

impl RollerKind {
    pub fn lists(&self, finder: &str) -> bool {
        self.finders.iter().any(|f| f == finder)
    }
}

/// What `roller_kind_create` and `roller_kind_save` write (`threshold` `None`: 0.8 for a new kind,
/// the kind's own on a save).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RollerKindDraft {
    pub name: String,
    pub height_mm: f64,
    pub finders: Vec<String>,
    #[serde(default)]
    pub params: RollerParams,
    #[serde(default)]
    pub threshold: Option<f64>,
}

fn refuse(message: &str) -> crate::Error {
    crate::Error::InvalidData(message.to_owned())
}

impl RollerKindDraft {
    /// The draft with its name trimmed, or `InvalidData` naming the first wrong field.
    pub fn checked(mut self) -> crate::Result<Self> {
        self.name = self.name.trim().to_owned();
        if self.name.is_empty() || self.name.chars().count() > 60 {
            return Err(refuse(
                "a roller kind needs a name of at most 60 characters",
            ));
        }
        if !self.height_mm.is_finite() || self.height_mm <= 0.0 {
            return Err(refuse("a roller kind's height is more than 0 mm"));
        }
        for (n, finder) in self.finders.iter().enumerate() {
            if !KIND_FINDERS.contains(&finder.as_str()) {
                return Err(refuse(&format!("unknown finder {finder}")));
            }
            if self.finders[..n].contains(finder) {
                return Err(refuse(&format!("finder {finder} is listed twice")));
            }
        }
        if let Some(threshold) = self.threshold
            && !(0.0..=1.0).contains(&threshold)
        {
            return Err(refuse("a threshold is between 0 and 1"));
        }
        if let Some(colour) = &self.params.colour
            && (!(0.0..360.0).contains(&colour.hue_from)
                || !(0.0..360.0).contains(&colour.hue_to)
                || !(0.0..=1.0).contains(&colour.min_saturation))
        {
            return Err(refuse("a hue is 0…359 and a saturation 0…1"));
        }
        if let Some(shape) = &self.params.shape
            && (shape.outline.len() < 3
                || shape
                    .outline
                    .iter()
                    .any(|p| !p[0].is_finite() || !p[1].is_finite()))
        {
            return Err(refuse("an outline has at least three points"));
        }
        if let Some(location) = &self.params.location
            && (!location.radius_px.is_finite() || location.radius_px <= 0.0)
        {
            return Err(refuse("a location radius is more than 0 px"));
        }
        Ok(self)
    }
}

/// A region at analysis size, stored as runs: each `[y, x0, x1]` covers the pixels `x0 ≤ x < x1`
/// of row `y`. Runs are ordered by row, then column, and never overlap or touch.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    pub width: u32,
    pub height: u32,
    pub runs: Vec<[u32; 3]>,
}

impl Region {
    /// The pixels of a `width` × `height` image where `inside(x, y)`.
    pub fn from_fn(width: u32, height: u32, inside: impl Fn(u32, u32) -> bool) -> Self {
        Self::from_rows(width, height, 0..height, 0..width, inside)
    }

    /// As [`Region::from_fn`], looking only inside `rows` × `columns`.
    pub fn from_rows(
        width: u32,
        height: u32,
        rows: std::ops::Range<u32>,
        columns: std::ops::Range<u32>,
        inside: impl Fn(u32, u32) -> bool,
    ) -> Self {
        let mut runs = Vec::new();
        for y in rows.start..rows.end.min(height) {
            let mut start = None;
            for x in columns.start..columns.end.min(width) {
                match (inside(x, y), start) {
                    (true, None) => start = Some(x),
                    (false, Some(x0)) => {
                        runs.push([y, x0, x]);
                        start = None;
                    }
                    _ => {}
                }
            }
            if let Some(x0) = start {
                runs.push([y, x0, columns.end.min(width)]);
            }
        }
        Self {
            width,
            height,
            runs,
        }
    }

    /// The rectangle `x0 ≤ x < x1`, `y0 ≤ y < y1` (clipped to the image).
    pub fn rect(width: u32, height: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> Self {
        let (x1, y1) = (x1.min(width), y1.min(height));
        let runs = if x0 < x1 {
            (y0..y1).map(|y| [y, x0, x1]).collect()
        } else {
            Vec::new()
        };
        Self {
            width,
            height,
            runs,
        }
    }

    pub fn area(&self) -> u64 {
        self.runs.iter().map(|r| u64::from(r[2] - r[1])).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    pub fn contains(&self, x: u32, y: u32) -> bool {
        let start = self.runs.partition_point(|r| r[0] < y);
        self.runs[start..]
            .iter()
            .take_while(|r| r[0] == y)
            .any(|r| r[1] <= x && x < r[2])
    }

    /// `(x0, y0, x1, y1)`, ends exclusive; `None` when empty.
    pub fn bounds(&self) -> Option<(u32, u32, u32, u32)> {
        let first = self.runs.first()?;
        let last = self.runs.last()?;
        let x0 = self.runs.iter().map(|r| r[1]).min()?;
        let x1 = self.runs.iter().map(|r| r[2]).max()?;
        Some((x0, first[0], x1, last[0] + 1))
    }

    /// The region's base: its lowest row, at the mean column of that row's pixels.
    pub fn foot_point(&self) -> Option<[f64; 2]> {
        let y = self.runs.last()?[0];
        let (mut sum, mut count) = (0.0, 0.0);
        for run in self.runs.iter().filter(|r| r[0] == y) {
            for x in run[1]..run[2] {
                sum += f64::from(x);
                count += 1.0;
            }
        }
        Some([sum / count, f64::from(y)])
    }

    fn row_runs(&self) -> std::collections::BTreeMap<u32, Vec<(u32, u32)>> {
        let mut rows = std::collections::BTreeMap::<u32, Vec<(u32, u32)>>::new();
        for r in &self.runs {
            rows.entry(r[0]).or_default().push((r[1], r[2]));
        }
        rows
    }

    /// Every pixel of either region.
    pub fn union(&self, other: &Self) -> Self {
        let mut rows = self.row_runs();
        for (y, spans) in other.row_runs() {
            rows.entry(y).or_default().extend(spans);
        }
        let mut runs = Vec::new();
        for (y, mut spans) in rows {
            spans.sort_unstable();
            let mut current: Option<(u32, u32)> = None;
            for (a, b) in spans {
                current = match current {
                    Some((c0, c1)) if a <= c1 => Some((c0, c1.max(b))),
                    Some((c0, c1)) => {
                        runs.push([y, c0, c1]);
                        Some((a, b))
                    }
                    None => Some((a, b)),
                };
            }
            if let Some((c0, c1)) = current {
                runs.push([y, c0, c1]);
            }
        }
        Self {
            width: self.width.max(other.width),
            height: self.height.max(other.height),
            runs,
        }
    }

    /// The number of pixels in both regions.
    pub fn intersection_area(&self, other: &Self) -> u64 {
        let theirs = other.row_runs();
        let mut total = 0;
        for (y, spans) in self.row_runs() {
            let Some(others) = theirs.get(&y) else {
                continue;
            };
            for &(a0, a1) in &spans {
                for &(b0, b1) in others {
                    let (lo, hi) = (a0.max(b0), a1.min(b1));
                    if lo < hi {
                        total += u64::from(hi - lo);
                    }
                }
            }
        }
        total
    }

    /// Intersection over union (0 when both are empty).
    pub fn iou(&self, other: &Self) -> f64 {
        let both = self.intersection_area(other);
        let either = self.area() + other.area() - both;
        if either == 0 {
            0.0
        } else {
            both as f64 / either as f64
        }
    }
}

/// One thing a finder found (MC-SR9 §1), or a mark: its region at analysis size, its foot point
/// (analysis pixels, `[x, y]`), a confidence 0…1 and the finders that found it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioCandidate {
    pub kind_id: i64,
    pub region: Region,
    pub foot_point: [f64; 2],
    pub confidence: f64,
    pub finders: Vec<String>,
}

/// MC-SR13 §1: how far the framing may reach past each side, as a fraction of the turned frame
/// (a side not named has none). At most 0.5.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Margins {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<f64>,
}

/// Every stored margin is a checked, finite number ([`CleanupPreset::checked`]), so equality is
/// reflexive.
impl Eq for Margins {}

/// The most a margin may name (MC-SR13 §1).
pub const MAX_MARGIN: f64 = 0.5;

/// A template shot's clean-up (10L §Domain model, SR12): which parts run. Absent = all on, no
/// margins (`CleanupPreset::default()`); evening is per set, not per shot (SR14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupPreset {
    pub rollers: bool,
    pub set_extension: bool,
    #[serde(default)]
    pub margins: Option<Margins>,
}

impl Default for CleanupPreset {
    fn default() -> Self {
        Self {
            rollers: true,
            set_extension: true,
            margins: None,
        }
    }
}

impl CleanupPreset {
    /// The preset a shot holds, absent = all on, no margins.
    pub fn effective(stored: Option<&Self>) -> Self {
        stored.cloned().unwrap_or_default()
    }

    /// The preset, or `InvalidData` when a margin is not a number 0…0.5 (MC-SR13 §1).
    pub fn checked(self) -> crate::Result<Self> {
        if let Some(margins) = &self.margins {
            for value in [margins.left, margins.top, margins.right, margins.bottom]
                .into_iter()
                .flatten()
            {
                if !value.is_finite() || !(0.0..=MAX_MARGIN).contains(&value) {
                    return Err(refuse("margins are at most 0.5"));
                }
            }
        }
        Ok(self)
    }
}

/// A box the person drew on a photo (Mark roller), as fractions 0…1 of the photo's frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MarkBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl MarkBox {
    /// The box, or `InvalidData` when it is empty or leaves the frame.
    pub fn checked(self) -> crate::Result<Self> {
        let ok = [self.x, self.y, self.w, self.h]
            .iter()
            .all(|v| v.is_finite())
            && self.x >= 0.0
            && self.y >= 0.0
            && self.w > 0.0
            && self.h > 0.0
            && self.x + self.w <= 1.0 + 1e-9
            && self.y + self.h <= 1.0 + 1e-9;
        if ok {
            Ok(self)
        } else {
            Err(refuse("a mark is a box inside the photo"))
        }
    }
}

/// One entry of `photo_cleanup.marks` (MC-SR9 §5): the kind chosen and the box.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CleanupMark {
    pub kind_id: i64,
    pub bounds: MarkBox,
}

// ---- SC4 (book `10M` MC-SR10, MC-SR12 §1–§2; `10L` SRS2–SRS4, SRS6): decisions, status and the
// photo's clean-up row.

/// MC-SR12 §1: a photo's clean-up status (stored `none_found` / `applied` / `check`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupStatus {
    NoneFound,
    Applied,
    Check,
}

impl CleanupStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoneFound => "none_found",
            Self::Applied => "applied",
            Self::Check => "check",
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "none_found" => Some(Self::NoneFound),
            "applied" => Some(Self::Applied),
            "check" => Some(Self::Check),
            _ => None,
        }
    }
}

/// MC-SR12 §2's closed list of reasons for "Check clean-up". `CameraMoved` is reserved and never
/// recorded (N14); `MaskUntrusted` is MC-SR9 §8 (owner N16).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckReason {
    CameraMoved,
    SimilarColour,
    OutsideZone,
    NoMethod,
    SetRegionUnknown,
    MaskUntrusted,
}

/// One accepted region of the decisions (MC-SR10 §1), at analysis size: its kind and role, the
/// finders that found it (or `mark`), its confidence, its foot point and the method chosen for it
/// (`name@version`; `None` = no method, the region stays).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecidedRegion {
    pub kind_id: i64,
    pub role: RemovableRole,
    pub region: Region,
    pub foot_point: [f64; 2],
    pub confidence: f64,
    pub finders: Vec<String>,
    pub method: Option<String>,
}

/// One foot (MC-SR10 §1, 10L SRS3): the roller under it is its own ruler. `x`, `y` and `gap` are
/// analysis pixels (`gap` = the roller region's height at the foot's column); `contact` is the
/// contact point of the contact shadow.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Foot {
    pub x: f64,
    pub y: f64,
    pub gap: u32,
}

/// MC-SR10 §5: the contact shadow's parameters (from the set's calibration; none stored yet →
/// density 0, no pixel operation). In a decision file `radius_px` is in full-resolution pixels and
/// the points at analysis size; in a `studio_calibration` revision (SC7) `radius_px` is at
/// analysis size, there are no points and `fit` says how well the fit went.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContactShadow {
    pub density: f64,
    pub radius_px: f64,
    pub points: Vec<[f64; 2]>,
    /// SC7: how the calibration's fit went (absent in a decision file).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<ShadowFit>,
}

/// SC7 (book `10L` MC-SR5, `10M` MC-SR10 §5): the residual of the contact-shadow fit — the
/// contact points used, the RMS of `1 − density · g(d)` against the floor overall and per photo
/// (so one odd photo shows).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShadowFit {
    pub contacts: u32,
    pub rms: f64,
    pub per_photo_rms: Vec<f64>,
}

/// SC7: one `studio_calibration` revision of a set (book `10L` §Domain model, MC-SR5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioCalibration {
    pub set_id: i64,
    pub rev: i64,
    pub contact_shadow: ContactShadow,
}

/// SC7 (book `10L` MC-SR5, SRS3): what `measure_roller` reads off a shot of a roller alone, its
/// Subject mask being the roller. `colour` is `None` for a neutral roller (no hue to find it by:
/// its shape finds it); `outline` is the mask's contour at analysis size relative to its
/// bottom-centre (y up is negative, as `ShapeParams` holds it); `height_px` the mask's height at
/// analysis size; `mask_px` its pixel count; `touches_edge` the first frame side the mask touches
/// (`top`, `bottom`, `left`, `right`). The service refuses an empty mask or one that touches an
/// edge.
#[derive(Debug, Clone, PartialEq)]
pub struct RollerMeasure {
    pub hue_centre: f64,
    pub colour: Option<ColourParams>,
    pub outline: Vec<[f64; 2]>,
    pub height_px: u32,
    pub mask_px: u64,
    pub touches_edge: Option<&'static str>,
}

/// The wide plate's registration as the decisions used it (MC-SR10 §1 "registrations").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecidedRegistration {
    pub plate_id: PlateId,
    pub outcome: Option<RegistrationOutcome>,
}

/// The decision file `derived/<pk2>/<pk>/cleanup-<key12>.json` (MC-SR10 §1): everything a render
/// needs to make the clean-up's pixels without a finder, registration or analysis. Regions are at
/// analysis size (`analysis_size`); `shift` holds `s(c)` per full-resolution column (empty = no
/// shift). `piece` = the Subject mask minus the roller regions; `band` = the near shadow that
/// moves with it (MC-SR10 §4); `zone` = MC-SR10 §3.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decisions {
    pub decision_key: String,
    pub analysis_size: [u32; 2],
    pub full_size: [u32; 2],
    pub mask_untrusted: bool,
    pub regions: Vec<DecidedRegion>,
    pub wide_plate: Option<DecidedRegistration>,
    pub feet: Vec<Foot>,
    pub shift: Vec<u32>,
    pub strip_method: Option<String>,
    pub contact_shadow: ContactShadow,
    pub piece: Region,
    pub band: Region,
    pub zone: Region,
    pub background_zone: Region,
    pub set_region: Option<Region>,
    pub evening: bool,
    pub reference_white: [f64; 3],
    pub shadow_hash: String,
    pub surface: [f64; 6],
    pub status: CleanupStatus,
    pub reasons: Vec<CheckReason>,
}

impl Decisions {
    /// Whether a render with these decisions changes any pixel (PC-3: none → the clean-up-off
    /// path, the same engine calls and buffers).
    pub fn writes_pixels(&self) -> bool {
        self.regions.iter().any(|r| r.method.is_some())
            || !self.shift.is_empty()
            || self.evening
            || self.set_region.is_some()
    }
}

/// One accepted region as `cleanup_get` shows it (F3): its bounding box in fractions of the
/// source frame, the finders, the confidence and the method (`None` = unresolved).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CleanupFound {
    pub kind_id: i64,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub finders: Vec<String>,
    pub confidence: f64,
    pub method: Option<String>,
}

/// A `photo_cleanup` row (master plan §4.4): the photo's set, switch and marks (SC3) and its
/// decisions (SC4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhotoCleanup {
    pub photo_id: i64,
    pub set_id: Option<i64>,
    pub enabled: bool,
    pub even_override: Option<bool>,
    pub marks: Vec<CleanupMark>,
    pub decision_key: Option<String>,
    /// SHA-256 of the decision file's bytes (the render key's `cleanup`, MC-ND10 §1).
    pub result_hash: Option<String>,
    pub status: Option<CleanupStatus>,
    pub reasons: Vec<CheckReason>,
    pub found: Vec<CleanupFound>,
    /// Per accepted region, the method chosen (`name@version`) or `None`.
    pub methods: Vec<Option<String>>,
    pub plate_id: Option<PlateId>,
    pub wide_plate_id: Option<PlateId>,
    pub calibration_rev: Option<i64>,
    pub engine: Option<String>,
    pub rev: i64,
    pub updated_at: Option<i64>,
    /// SC6 (MC-SR11 §6): pinned at a publish confirmation; nothing automatic reaches the row.
    #[serde(default)]
    pub pinned: bool,
    /// SC6 (MC-SR11 §5): the effective evening pinned at confirmation.
    #[serde(default)]
    pub pinned_evening: Option<bool>,
}

impl PhotoCleanup {
    /// The person's inputs on the row (SC6 Task 6: what a clean-up action writes and its undo
    /// step restores).
    pub fn inputs(&self) -> CleanupInputs {
        CleanupInputs {
            set_id: self.set_id,
            enabled: self.enabled,
            marks: self.marks.clone(),
            even_override: self.even_override,
        }
    }

    /// The decisions' result when clean-up applies to the photo and the audit did not drop it
    /// (MC-ND10 §1, MC-SR10 §6; SC4 projection L4: the photo is native and its row enabled).
    /// SC6 (assumption, MC-ND10 §1 "effective"): decisions that found nothing (`none_found`)
    /// take no effect, so the key stays the 10K one (`"off"`) and an arrival with nothing to clean
    /// is not rendered twice.
    pub fn effective(&self) -> Option<&str> {
        if !self.enabled
            || self.reasons.contains(&CheckReason::OutsideZone)
            || self.status == Some(CleanupStatus::NoneFound)
        {
            return None;
        }
        self.result_hash.as_deref()
    }
}

/// SC6 (MC-SR11 §6, MC-ND9 §2; projection L7): the person's clean-up inputs on one photo — its
/// set, its switch, its marks and its evening override. A photo without a row reads as
/// `CleanupInputs::default()` (no set, on, no marks, no override).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CleanupInputs {
    pub set_id: Option<i64>,
    pub enabled: bool,
    pub marks: Vec<CleanupMark>,
    pub even_override: Option<bool>,
}

impl Default for CleanupInputs {
    fn default() -> Self {
        Self {
            set_id: None,
            enabled: true,
            marks: Vec::new(),
            even_override: None,
        }
    }
}

/// SC6 (MC-SR12 §3): one photo marked Check clean-up as the publish confirmation lists it: its
/// id, the RAW's file name and its reasons in stored order (projection L18).
pub type CleanupCheck = (i64, String, Vec<CheckReason>);

impl CheckReason {
    /// The stored name (`snake_case`, as serde writes it).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CameraMoved => "camera_moved",
            Self::SimilarColour => "similar_colour",
            Self::OutsideZone => "outside_zone",
            Self::NoMethod => "no_method",
            Self::SetRegionUnknown => "set_region_unknown",
            Self::MaskUntrusted => "mask_untrusted",
        }
    }
    /// SC6 (MC-SR12 §3, delegated wording): the reason as the confirmation line names it.
    pub fn wording(self) -> &'static str {
        match self {
            Self::CameraMoved => "camera moved",
            Self::SimilarColour => "roller near a part of similar colour",
            Self::OutsideZone => "change outside the zone",
            Self::NoMethod => "no method available",
            Self::SetRegionUnknown => "set outline unknown",
            Self::MaskUntrusted => "piece outline unsure",
        }
    }
}

/// What a job writes on the row after deciding (MC-SR10 §1).
#[derive(Debug, Clone, PartialEq)]
pub struct CleanupDecided {
    pub decision_key: String,
    pub result_hash: String,
    pub status: CleanupStatus,
    pub reasons: Vec<CheckReason>,
    pub found: Vec<CleanupFound>,
    pub methods: Vec<Option<String>>,
    pub plate_id: Option<PlateId>,
    pub wide_plate_id: Option<PlateId>,
    pub calibration_rev: Option<i64>,
    pub engine: String,
}

/// `cleanup_get`'s summary (F3): accepted roller regions, those rebuilt, those left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupSummary {
    pub rollers: u32,
    pub rebuilt: u32,
    pub unresolved: u32,
}

/// `cleanup_get(photo_id)` (10L §What the photographer gets 4): the photo's clean-up as decided.
/// `status` is `None` while nothing is decided (or clean-up does not apply).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CleanupView {
    pub photo_id: i64,
    pub enabled: bool,
    pub even_override: Option<bool>,
    pub evening: bool,
    pub status: Option<CleanupStatus>,
    pub reasons: Vec<CheckReason>,
    pub found: Vec<CleanupFound>,
    pub summary: CleanupSummary,
}
