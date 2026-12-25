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

/// The format of a view's delivered file (08D MC-DI13): the old composition delivers WebP, the
/// sheet PNG. Stored per row (`illustrations.file_format`, default `webp`); path, ending, media
/// type and upload ending follow it, never a constant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveredFormat {
    #[default]
    Webp,
    Png,
}

impl DeliveredFormat {
    /// Both formats, for a clean-up that looks at every ending a sha can have on disk.
    pub const ALL: [DeliveredFormat; 2] = [DeliveredFormat::Webp, DeliveredFormat::Png];

    /// The file name ending, without the dot (also the stored name).
    pub fn ending(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Png => "png",
        }
    }

    /// The media (MIME) type of the file.
    pub fn media_type(self) -> &'static str {
        match self {
            Self::Webp => "image/webp",
            Self::Png => "image/png",
        }
    }

    /// The stored name back to its format; `None` for a name no format has.
    pub fn from_ending(ending: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.ending() == ending)
    }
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
    /// SHA-256 of the delivered file (the name is kept, MC-DI13), whatever its format.
    pub webp_sha: Option<String>,
    /// The format of the delivered file `webp_sha` names (MC-DI13).
    #[serde(default)]
    pub file_format: DeliveredFormat,
    /// The sheet key the delivered file was composed for; `None` = not on the sheet (DS7).
    #[serde(default)]
    pub sheet_key: Option<String>,
    pub changed_at: i64,
}

#[cfg(test)]
mod tests {
    use super::DeliveredFormat;

    /// DS5 core mechanism: each format's ending and media type, and the stored name back.
    #[test]
    fn ds5_delivered_format_ending_and_media_type() {
        assert_eq!(
            (
                DeliveredFormat::Webp.ending(),
                DeliveredFormat::Webp.media_type()
            ),
            ("webp", "image/webp")
        );
        assert_eq!(
            (
                DeliveredFormat::Png.ending(),
                DeliveredFormat::Png.media_type()
            ),
            ("png", "image/png")
        );
        assert_eq!(DeliveredFormat::default(), DeliveredFormat::Webp);
        assert_eq!(
            DeliveredFormat::from_ending("png"),
            Some(DeliveredFormat::Png)
        );
        assert_eq!(DeliveredFormat::from_ending("jpg"), None);
    }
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
