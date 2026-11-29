use crate::domain::composition::Shape;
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    pub id: i64,
    pub item_type: String,
    pub containers: Vec<Container>,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
}
