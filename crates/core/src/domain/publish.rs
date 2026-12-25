//! Publish vocabulary shared by the publish service and commerce adapters (07A MC-10…MC-14).
//! Everything here is platform-neutral (H7): remote ids are opaque strings, and a definition's
//! platform data travels as an opaque `DefinitionLink`.

use crate::{Error, Result, domain::illustration::DeliveredFormat, ports::store::Store};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

/// The mutation token of 07A MC-10. Fields are private and there is exactly one constructor,
/// `from_persisted`, which only succeeds for a `publish_runs` row committed with `confirmed_at`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmedRun {
    run_id: i64,
    confirmed_at: i64,
}

impl ConfirmedRun {
    /// `Err(not_confirmed)` unless the run exists and has `confirmed_at`.
    pub fn from_persisted(store: &dyn Store, run_id: i64) -> Result<ConfirmedRun> {
        match store.confirmed_run(run_id)? {
            Some(confirmed_at) => Ok(ConfirmedRun {
                run_id,
                confirmed_at,
            }),
            None => Err(Error::NotConfirmed),
        }
    }

    pub fn run_id(&self) -> i64 {
        self.run_id
    }

    pub fn confirmed_at(&self) -> i64 {
        self.confirmed_at
    }
}

/// Processing state of one remote media or file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteMediaStatus {
    Uploaded,
    Processing,
    Ready,
    Failed,
}

/// One gallery media of a remote item. `position` is 1-based gallery order. `filename` is the
/// name the platform stores (it may carry a uniquifier); `None` while the platform has not
/// finished processing the media and does not expose it yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteMedia {
    pub id: String,
    pub filename: Option<String>,
    pub status: RemoteMediaStatus,
    pub position: i64,
}

/// One image read back from the platform: its id, where it can be downloaded (P62) and the size
/// of its original file in bytes when the platform tells it (H1, MC-H4.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaImage {
    pub id: String,
    pub url: Option<String>,
    pub bytes: Option<i64>,
}

/// What the platform holds for an item (10F Rules, M41): its gallery media and the files of its
/// condition-photos field, each with id and URL.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaReadback {
    pub gallery: Vec<MediaImage>,
    pub condition: Vec<MediaImage>,
}

/// A remote item (Shopify: a product with its default variant). `item_search` may leave `media`
/// empty; `item_get` fills it in gallery order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteItem {
    pub external_id: String,
    pub title: String,
    pub item_type: Option<String>,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub thumbnail_url: Option<String>,
    pub media: Vec<RemoteMedia>,
}

/// P67 (changelog 46 (3)): the values the item form shows, read from the linked product in one
/// request: title, type, tags, description (blank-line-separated paragraphs, the form's own
/// shape) and every attribute as raw core-shaped JSON (as `attributes_read`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RemoteValues {
    pub title: String,
    pub item_type: Option<String>,
    pub tags: Vec<String>,
    pub description: Option<String>,
    /// WC8.2: the product's search title and search description (blank → `None`).
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub attributes: Vec<(String, serde_json::Value)>,
}

/// WC8: a product's search texts (Shopify `seo {title, description}`); `None` = unset (the
/// platform's null or blank).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seo {
    pub title: Option<String>,
    pub description: Option<String>,
}

/// Identity of a remote item's default variant, as read back after a write (05B MC-22).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteIdentity {
    pub sku: String,
    pub barcode: Option<String>,
}

/// Adapter-owned data of one definition (table `attribute_definition_links`); opaque to core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefinitionLink {
    pub platform_type: String,
    pub platform_meta: Json,
}

/// One value to write: the core key, its link, and the canonical value (05A MC-9). For a
/// `media_list` key the value is the JSON array of remote file ids to set (07A MC-14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WriteValue {
    pub key: String,
    pub link: DefinitionLink,
    pub value: Json,
}

/// The image format of a staged upload (ID4, PB.4; 08D MC-DI13): photos are JPEG (`<stem>.jpg`,
/// `image/jpeg`), dimension drawings the format of their delivered file: lossless WebP
/// (`<stem>.webp`, `image/webp`; evidence SV-8) or the sheet's PNG (`<stem>.png`, `image/png`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UploadFormat {
    Jpeg,
    Webp,
    Png,
}

impl UploadFormat {
    /// Every format, for a lookup that accepts any of their endings.
    pub const ALL: [UploadFormat; 3] = [UploadFormat::Jpeg, UploadFormat::Webp, UploadFormat::Png];

    /// The file name extension, without the dot.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Webp => DeliveredFormat::Webp.ending(),
            Self::Png => DeliveredFormat::Png.ending(),
        }
    }
    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Webp => DeliveredFormat::Webp.media_type(),
            Self::Png => DeliveredFormat::Png.media_type(),
        }
    }
}

/// MC-DI13: a delivered drawing is uploaded in its own file's format.
impl From<DeliveredFormat> for UploadFormat {
    fn from(format: DeliveredFormat) -> Self {
        match format {
            DeliveredFormat::Webp => Self::Webp,
            DeliveredFormat::Png => Self::Png,
        }
    }
}

/// A staged-upload target returned by the platform: where to PUT the bytes (`url`, with the
/// `parameters` sent as request headers) and the `resource_url` to reference afterwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedTarget {
    pub filename: String,
    pub url: String,
    pub resource_url: String,
    pub parameters: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishPreviewItem {
    pub session_id: i64,
    pub name: String,
    pub sku: String,
    pub main: Vec<i64>,
    pub condition: Vec<i64>,
    pub main_thumbnails: Vec<Option<String>>,
    pub condition_thumbnails: Vec<Option<String>>,
    pub details_filled: usize,
    pub details_total: usize,
    pub unreviewed: usize,
    pub announced_removals: Vec<String>,
    pub create_item: bool,
    /// MC-A10: low-confidence suggestions without a prior, left out of the publish for good.
    pub n_withheld: usize,
    /// MC-A10: the item's conflicts, which wait for the photographer once confirmed.
    pub conflicts: Vec<PreviewConflict>,
    /// H4 (MC-H3.6): a remote item publishes its details only (no photos, no media change).
    pub details_only: bool,
    /// PA2: sent, newly approved, flagged newly approved, and not ready drawings.
    pub drawings_sent: usize,
    pub drawings_approved_now: usize,
    pub drawings_flagged_now: usize,
    pub drawings_not_ready: usize,
    /// UCo CP.6: drawings this publish sends whose card lists a line without a place (preview
    /// only; 0 elsewhere).
    pub drawings_lines_missing: usize,
    /// SC6 (MC-SR12 §3, projection L18): the photos this publish sends whose clean-up status is
    /// `check`, as `(photo_id, RAW file name, reasons in stored order)`. Never blocks.
    #[serde(default)]
    pub cleanup_check: Vec<crate::domain::studio::CleanupCheck>,
}

/// One dimension drawing frozen at confirmation (ID4, PB.3): the illustration and the version
/// of its delivered file (SHA-256) that is sent, with that file's format (MC-DI13). An item
/// frozen before the format existed has none, which means `webp`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrozenIllustration {
    pub illustration_id: i64,
    pub webp_sha: String,
    #[serde(default)]
    pub format: DeliveredFormat,
}

/// PA3: the exact drawings kept at confirmation and the approvals it committed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishApprovals {
    pub kept: Vec<FrozenIllustration>,
    pub approved_now: Vec<i64>,
    pub flagged_now: usize,
}

/// One illustration as publishing reads it (ID4, PB.1/PB.4): its state, approval, WebP and the
/// 0-based index of its view in the session's effective guide order (IC2 GS.6; the store gives
/// every illustration of the session with its view, the publish service keeps and orders them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishIllustration {
    pub illustration_id: i64,
    pub item_id: i64,
    pub view_id: i64,
    pub state: crate::domain::illustration::IllustrationState,
    pub approved: bool,
    pub webp_sha: Option<String>,
    /// MC-DI13: the format of the delivered file `webp_sha` names.
    pub file_format: DeliveredFormat,
    /// Whether the drawing has a sheet key: a session none of whose drawings has one is still on
    /// the old layout (08D MC-DI12 "Exception").
    pub on_sheet: bool,
    pub view_index: usize,
}

/// The upload record of one dimension drawing version (ID4, PB.4; table `illustration_links`),
/// as `PhotoLink` is for a photo output: `upload_state` `pending` → `staged` → `uploaded` →
/// `attached` → `ready`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IllustrationLink {
    pub illustration_id: i64,
    pub integration: String,
    pub item_id: i64,
    pub role: String,
    pub webp_sha: String,
    pub external_id: Option<String>,
    pub upload_state: String,
}

/// One conflict as the confirmation shows it (MC-A10): the field, the previous value and where it
/// came from, the suggestion and its confidence. Values are canonical JSON text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewConflict {
    pub key: String,
    pub label: String,
    pub prior_value: String,
    pub prior_valid: bool,
    pub prior_provenance: crate::domain::attribute::Provenance,
    pub suggestion: String,
    pub confidence: Option<crate::domain::attribute::AiConfidence>,
}

/// What the confirmation popover showed for one session (MC-A10, R-IA22): the confirming
/// transaction recomputes both and refuses the confirmation when either differs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShownSuggestions {
    pub session_id: i64,
    pub n_withheld: usize,
    pub conflict_keys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishPreview {
    pub items: Vec<PublishPreviewItem>,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishItem {
    pub id: i64,
    pub run_id: i64,
    pub session_id: i64,
    pub create_item: bool,
    pub title: String,
    pub frozen_item_type: String,
    pub frozen_main: Vec<i64>,
    pub frozen_condition: Vec<i64>,
    pub frozen_attributes: std::collections::BTreeMap<String, Json>,
    pub frozen_attribute_origin: std::collections::BTreeMap<String, Json>,
    pub pending_conflicts: std::collections::BTreeMap<String, Json>,
    pub resolved_attributes: std::collections::BTreeMap<String, Json>,
    pub released_at: Option<i64>,
    pub announced_removals: Vec<String>,
    pub confirmed_change_seq: i64,
    pub step: crate::domain::session::PublishStep,
    pub failed_step: Option<crate::domain::session::PublishStep>,
    pub uploaded: i64,
    pub total: i64,
    pub error: Option<String>,
    pub export_run_id: Option<i64>,
    /// H4 (MC-H3.6): decided at confirmation and never recomputed: the run touches no media.
    pub details_only: bool,
    /// ID4 (PB.3): the sendable dimension drawings at confirmation, in guide view order.
    #[serde(default)]
    pub frozen_illustrations: Vec<FrozenIllustration>,
    /// MG7 (09D §7, R-MG8): the photographer chosen on this Mac when the publish was confirmed;
    /// `None` when nobody was (then no completion is owed).
    #[serde(default)]
    pub frozen_worker: Option<String>,
}

impl PublishItem {
    /// MC-A10's n: the pending keys without a resolution. The one count the row label and the
    /// progress text use.
    pub fn unresolved_conflicts(&self) -> usize {
        self.pending_conflicts
            .keys()
            .filter(|key| !self.resolved_attributes.contains_key(*key))
            .count()
    }
    /// The values a run sends (MC-A10): the frozen list plus each resolved key's frozen value;
    /// a resolution that recorded "no value" (`value: null`) is left out.
    pub fn run_attributes(&self) -> std::collections::BTreeMap<String, Json> {
        let mut out = self.frozen_attributes.clone();
        for (key, entry) in &self.resolved_attributes {
            match entry.get("value") {
                Some(value) if !value.is_null() => {
                    out.insert(key.clone(), value.clone());
                }
                _ => {
                    out.remove(key);
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhotoLink {
    pub photo_id: i64,
    pub item_id: i64,
    pub role: String,
    /// The output slot this link uploads (10D MC-29): `single`, or `left`/`right` of a split.
    pub slot: crate::domain::composition::OutputSlot,
    pub external_id: Option<String>,
    pub upload_state: String,
    pub export_sha256: Option<String>,
    pub superseded_ids: Vec<String>,
    pub revision: i64,
    pub retouch_gen: i64,
    /// The composition revision the uploaded output was rendered from (10D MC-29 §Links).
    pub composition_rev: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notification {
    pub id: i64,
    pub item_id: i64,
    pub session_id: i64,
    pub run_id: i64,
    pub kind: String,
    pub text: String,
    pub created_at: i64,
}

/// P64: what the publish progress popover shows for a session's latest publish item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishActivity {
    pub item_id: i64,
    pub step: crate::domain::session::PublishStep,
    /// The current step in words: `Preparing outputs`, `Checking Shopify`, `Uploading main
    /// photos 3 of 8`, `Uploading condition photos 1 of 3`, `Updating the product`, `Writing the
    /// description`, `Cancelling…`, `Publish failed`, `Publish cancelled`, `Published`.
    pub text: String,
    pub percent: u8,
    /// Milliseconds since this attempt started (since the confirmation when unknown).
    pub elapsed_ms: i64,
    /// The last error of this publish item, if any.
    pub error: Option<String>,
    /// `retrying` while a retried step runs again, `retry_available` while it waits for Retry.
    pub retry: Option<String>,
    /// Whether Cancel publish is offered (an active step, no cancel requested yet).
    pub can_cancel: bool,
    /// P69 (changelog 47): `Masters ready in advance: n of m` while the item publishes and its
    /// export is known in this process.
    pub masters_ready: Option<String>,
}

/// Changelog 45 (P65): the stock a newly created item starts with: the platform location (its id
/// and name as the platform lists them) and the quantity available there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockChoice {
    pub location_id: String,
    pub location_name: String,
    pub quantity: i64,
}

/// One stock location of the platform (active locations only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockLocation {
    pub id: String,
    pub name: String,
}

/// The platform's stock locations, or the sentence saying why they cannot be read (the platform
/// app lacks the permission); never an error the photographer has to act on to publish.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockLocations {
    pub locations: Vec<StockLocation>,
    pub missing_access: Option<String>,
}

/// What an item created with a stock choice ended up with on the platform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StockOutcome {
    /// Tracked with the quantity at the location; `verified` when the read-back matched.
    Tracked { verified: bool },
    /// Created without tracking (the platform refused the stock fields); `reason` says why.
    Untracked { reason: String },
}
