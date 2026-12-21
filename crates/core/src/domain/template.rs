use crate::domain::composition::Shape;
use crate::domain::property_rule::{Condition, ConditionState};
use serde::{Deserialize, Serialize};

/// 10G §3 "Frame position" (CR7 FP1): where the zoomed crop sits in the room the zoom leaves in the
/// default rect, as % from the left (`x`) and from the top (`y`), each 0–100. `CENTRE` is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FramePosition {
    pub x: u8,
    pub y: u8,
}

impl FramePosition {
    pub const CENTRE: Self = Self { x: 50, y: 50 };
}

impl Default for FramePosition {
    fn default() -> Self {
        Self::CENTRE
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presets {
    pub split: bool,
    pub shape: Option<Shape>,
    pub zoom: u8,
    #[serde(default)]
    pub frame_position: FramePosition,
    /// NE6 (MC-ND9 §1, R-N13): the look a photo placed in this shot is stamped with (`None` =
    /// Settings' main look). Changed only by `container_look_set` and the rule equivalents; a
    /// preset edit keeps it (projection L7). An added shot's look is `AddedShot.presets.look`.
    #[serde(default)]
    pub look: Option<crate::domain::develop::LookId>,
    /// SC3 (10L §Domain model, SR12): the shot's clean-up; `None` = all on, no margins. Changed
    /// only by `container_cleanup_set` and the rule equivalents; a preset edit keeps it (as the
    /// look). An added shot's is `AddedShot.presets.cleanup`.
    #[serde(default)]
    pub cleanup: Option<crate::domain::studio::CleanupPreset>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Container {
    pub id: i64,
    pub final_no: i64,
    pub shoot_no: i64,
    pub example_file: Option<String>,
    pub example_path: Option<String>,
    pub presets: Presets,
    /// The photographer's name for the shot angle ("Front, low"); `None` shows "Container n".
    pub name: Option<String>,
    /// How to take the shot, shown behind an info button. Display only.
    pub description: Option<String>,
}

/// CR11 CP1: a card of a template's editor: a shot (`container_id`, a type container or an added
/// shot) in a set (`rule_id`, `None` = the Original).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardRef {
    pub template_id: i64,
    pub rule_id: Option<i64>,
    pub container_id: i64,
}

/// CR11 CP2: a card's comparison: the compared shot of another item type's template as its set
/// has it (effective presets, `example_path` filled, `final_no` its number in that set, `0` when
/// left out).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonView {
    pub card: CardRef,
    pub other: CardRef,
    pub other_item_type: String,
    pub other_set_name: String,
    pub other_shot: Container,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    pub id: i64,
    pub item_type: String,
    pub containers: Vec<Container>,
    /// CR8 ET2: the property rule this effective template applies; `None` for a type template.
    #[serde(default)]
    pub rule: Option<RuleInUse>,
}

/// CR8 ET2: the rule an effective template applies (its display name: `name ?? auto_name`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleInUse {
    pub id: i64,
    pub name: String,
}

/// CR8 ET1: a rule's change of one type shot. `None` fields follow the type's current value;
/// `shape: Some(None)` = no shape preset.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShotChange {
    pub container_id: i64,
    pub left_out: bool,
    pub split: Option<bool>,
    pub shape: Option<Option<Shape>>,
    pub zoom: Option<u8>,
    pub frame_position: Option<FramePosition>,
    /// OP1 (CR20): the set's own example file of this type shot (in the template's folder).
    pub example_file: Option<String>,
    /// OP1 (CR20): the set's own name of this type shot.
    pub name: Option<String>,
    /// OP1 (CR20): the set's own description of this type shot.
    pub description: Option<String>,
    /// NE6 (MC-ND9 §1): the set's look of this type shot, as `shape`: `None` = the type shot's,
    /// `Some(None)` = no look.
    #[serde(default)]
    pub look: Option<Option<crate::domain::develop::LookId>>,
    /// SC3 (10L §Domain model): the set's clean-up of this type shot, as `look`: `None` = the
    /// type shot's (unchanged), `Some(None)` = all on, no margins.
    #[serde(default)]
    pub cleanup: Option<Option<crate::domain::studio::CleanupPreset>>,
}

/// CR8 ET1: a shot a rule adds, placed after a type container in each order (`None` = before
/// the first), ranked among the added shots of the same anchor. Its id is ≥ `RULE_SHOT_ID_BASE`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddedShot {
    pub id: i64,
    pub example_file: Option<String>,
    pub example_path: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub presets: Presets,
    pub final_after: Option<i64>,
    pub final_rank: i64,
    pub shoot_after: Option<i64>,
    pub shoot_rank: i64,
}

/// CR8 ET1 (10G §11 rules 1–2): a property rule on a template, stored as differences only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: i64,
    pub template_id: i64,
    pub position: i64,
    pub name: Option<String>,
    pub auto_name: String,
    pub conditions: Vec<Condition>,
    pub changes: Vec<ShotChange>,
    pub added: Vec<AddedShot>,
    /// CR10 ET6: the set's own final order (shot ids, type and added, left-out ones included);
    /// `None` = the set follows the Original's final order (ET2's anchors).
    #[serde(default)]
    pub final_order: Option<Vec<i64>>,
    /// CR10 ET6: the set's own shooting order, as `final_order`.
    #[serde(default)]
    pub shoot_order: Option<Vec<i64>>,
}

/// CR8 RU2: the rule in use for a session and the `(final_no, container_id)` pairs of the
/// effective template its slots were written with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRule {
    pub session_id: i64,
    pub rule_id: Option<i64>,
    pub slots: Vec<(i64, i64)>,
}

/// CR8 RE1: how a shot of a rule differs from the type's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShotMark {
    Template,
    Changed,
    Added,
    LeftOut,
}

/// CR8 RE1: one shot as the rule editor shows it (left-out shots included, numbered 0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleShotView {
    pub container: Container,
    pub mark: ShotMark,
    pub final_index: i64,
    pub shoot_index: i64,
    /// OP3 (CR20): the set gives this type shot its own example photo.
    pub own_example: bool,
    /// OP3 (CR20): the set's own name of this type shot (`None` = the Original's).
    pub own_name: Option<String>,
    /// OP3 (CR20): the set's own description of this type shot (`None` = the Original's).
    pub own_description: Option<String>,
}

/// CR8 RE1: one condition as the rule editor shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConditionView {
    pub condition: Condition,
    pub label: String,
    pub state: ConditionState,
    pub stale_values: Vec<String>,
}

/// CR8 RE1: a rule read back for the editor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleView {
    pub id: i64,
    pub position: i64,
    pub name: Option<String>,
    pub display_name: String,
    pub sentence: String,
    pub usable: bool,
    pub conditions: Vec<ConditionView>,
    pub shots: Vec<RuleShotView>,
    /// CR10 ET6: the set keeps its own final order.
    pub own_final: bool,
    /// CR10 ET6: the set keeps its own shooting order.
    pub own_shooting: bool,
}

/// CR8 RE1: which of a rule's two orders a list sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderKind {
    Final,
    Shooting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateSummary {
    pub id: i64,
    pub item_type: String,
    pub container_count: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRow {
    pub photo_id: i64,
    pub slot: Option<i64>,
    pub place_by_hand: bool,
    pub frame_by_hand: bool,
    pub released: bool,
    pub key_at: Option<i64>,
    pub key_name: Option<String>,
    pub pending_zoom: Option<u8>,
    /// CR7 FP3: the frame position stored with `pending_zoom`; `Some` only while `pending_zoom` is set.
    pub pending_frame_position: Option<FramePosition>,
    /// None means the photo predates current-shot binding.
    pub shot: Option<ShotBinding>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShotBinding {
    /// None means the exposure was deliberately aimed at Condition (Free).
    pub container_id: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct ShotKey {
    pub photo_id: i64,
    pub at: i64,
    pub name: Option<String>,
    pub released: bool,
    pub exposure_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplatePhotoView {
    pub photo_id: i64,
    pub slot: Option<i64>,
    pub by_hand: bool,
    pub differs: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateView {
    pub templated: bool,
    pub template_id: Option<i64>,
    pub containers: Vec<Container>,
    pub photos: Vec<TemplatePhotoView>,
    pub differs: i64,
    pub can_shift_back: bool,
    /// The shooting number (`shoot_no`) of the container the next shot goes to, or `None` when the
    /// next shot lands after the last container (Condition). Display only (10G §5 guidance).
    pub next_shot: Option<i64>,
    /// CR8 RU7: the display name of the property rule in use, `None` for the type's template.
    pub rule_name: Option<String>,
    /// IC2 GS.5: the id of that rule (the template set in use; `template_rules::settle` chose
    /// it), `None` for the type's template. The session's dimension guide follows it.
    #[serde(default)]
    pub rule_id: Option<i64>,
    /// CR8 RU7: the template's item type, `""` for an untemplated session.
    pub item_type: String,
    /// QP3 (CR14): the reported shutters on the way (CS4a) at the read, in shot order.
    pub incoming: Vec<IncomingShot>,
}

/// QP3 (CR14): a shutter on the way, as the Mac shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IncomingShot {
    pub exposure_id: i64,
    /// Its binding; `None` → Condition in a templated session, the end of Main in an untemplated
    /// one.
    pub container_id: Option<i64>,
    /// The quick picture's file, while it exists (`None`: the sweep alone).
    pub quick_preview_path: Option<String>,
    /// QF3 (CR16): the framing on the quick picture (given while the quick picture is).
    pub framing: Option<HeldFraming>,
}

/// QF2, QF3 (CR16): a framing held on an exposure's quick picture: the quick frame, its values (the
/// stored ones, else the start) and its revision (0 before any save).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeldFraming {
    pub frame: crate::domain::composition::Frame,
    pub values: crate::domain::composition::CompositionValues,
    pub revision: i64,
}
