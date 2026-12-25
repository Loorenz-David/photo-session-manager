#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("not_a_dimension_field: {0}")]
    NotADimensionField(String),
    #[error("view_source_invalid: {0}")]
    ViewSourceInvalid(String),
    #[error("dimension_already_in_view")]
    DimensionAlreadyInView,
    #[error("line_place_taken: {side} row {row}")]
    LinePlaceTaken {
        side: String,
        row: u32,
        line_id: i64,
    },
    #[error("line_place_taken: {view} {side} row {row}")]
    LinePlaceTakenInView {
        view: String,
        side: String,
        row: u32,
        line_id: i64,
    },
    #[error("illustration_action_refused")]
    IllustrationActionRefused,
    #[error("illustration_busy: {state}")]
    IllustrationBusy { state: String },
    /// DS6 (08D MC-DI12 "By hand"): the view cannot be sized; `state` is `not_set_up` or
    /// `waiting_values`, `names` the missing measurements in guide order.
    #[error("view_not_ready: {state}")]
    ViewNotReady { state: String, names: Vec<String> },
    /// 10I MC-MT19: Open session while required dimensions are missing (their labels).
    #[error("Still needed: {}", labels.join(", "))]
    ValuesMissing { labels: Vec<String> },
    #[error("correction_limit")]
    CorrectionLimit,
    #[error("reference_exists")]
    ReferenceExists,
    #[error("dimension_in_use")]
    DimensionInUse,
    #[error("template_exists")]
    TemplateExists,
    #[error("The app could not read that file as an image. Use a JPEG, PNG or TIFF.")]
    TemplateImageUnreadable,
    #[error("no_template")]
    NoTemplate,
    #[error("shot_filled")]
    ShotFilled,
    #[error("session_changed")]
    SessionChanged,
    #[error("The measuring changed on another screen")]
    RunChanged,
    /// DS11 (book 10I MC-MT17): a measuring action names a field that is not in the list now.
    #[error("The list changed — choose the row again")]
    StepGone,
    #[error("Type a number of 0 or more")]
    InvalidNumber,
    #[error("This session has no item to measure")]
    NothingToMeasure,
    #[error("not_in_template")]
    NotInTemplate,
    #[error("pairing_unknown")]
    PairingUnknown,
    #[error("phone_port_invalid")]
    PhonePortInvalid,
    /// T4: Shift the rest back with no denied photo before a template-placed one.
    #[error("There is nothing to shift back")]
    NothingToShift,
    /// Export research with a choice that matches no run (owner correction A8).
    #[error("No research runs match this choice.")]
    NothingToExport,
    /// "Delete session" refused (owner correction A17): the sentence the owner reads.
    #[error("{0}")]
    DeleteRefused(String),
    /// Photo files cannot move now (owner correction A21): the sentence the owner reads.
    #[error("{0}")]
    FilesBusy(String),
    #[error("composition_invalid: {reason}")]
    CompositionInvalid { reason: String },
    #[error("frame_unknown")]
    FrameUnknown,
    /// PH4b: a save at a revision the stored composition no longer has (it changed meanwhile).
    #[error("composition_changed")]
    CompositionChanged,
    /// Export or publish refused while main or condition photos need re-framing (10D MC-27
    /// §Revisions); `photos` are their labels in display order (`Main 02`, `Condition 01`).
    #[error("Re-frame first: {}", photos.join(", "))]
    NeedsReview { photos: Vec<String> },
    #[error("operation timed out")]
    Timeout,
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid data: {0}")]
    InvalidData(String),
    #[error("provider: {0}")]
    Provider(String),
    #[error("relative_path")]
    RelativePath,
    #[error("sku_collision: {existing_sku}")]
    SkuCollision { existing_sku: String },
    #[error("sku_in_shop: {sku}")]
    SkuInShop { sku: String },
    #[error("no_integration")]
    NoIntegration,
    #[error("several_products_carry_sku: {sku}")]
    SeveralProductsCarrySku { sku: String },
    #[error("foreign_media_added: {n}")]
    ForeignMediaAdded { n: usize },
    #[error("gallery_verification")]
    GalleryVerification,
    #[error("upload_incomplete")]
    UploadIncomplete,
    #[error("invalid_value: {0}")]
    InvalidValue(String),
    #[error("source_link_unavailable")]
    SourceLinkUnavailable,
    #[error("not_found: {0}")]
    NotFound(String),
    #[error("target_has_raw")]
    TargetHasRaw,
    #[error("target_published")]
    TargetPublished,
    #[error("nothing_to_undo")]
    NothingToUndo,
    #[error("nothing_to_redo")]
    NothingToRedo,
    #[error("Can't {direction} {label}: {reason}")]
    StepCannotApply {
        direction: String,
        label: String,
        reason: String,
    },
    #[error("capture_folder_not_set")]
    CaptureFolderNotSet,
    /// The direct camera adapter has no SDK session (10E MC-31).
    #[error("camera_not_connected")]
    CameraNotConnected,
    #[error("focus_unsupported")]
    FocusUnsupported,
    /// A reconnect is offered only on a Wi-Fi session (10E MC-33 R-I29).
    #[error("reconnect_on_cable_refused")]
    ReconnectOnCableRefused,
    /// The camera helper reported that it cannot run (`sdk.unavailable`).
    #[error("sidecar_unavailable")]
    SidecarUnavailable,
    #[error("support_archive_invalid: {file}")]
    SupportArchiveInvalid { file: String },
    #[error("support_version_unsupported: {version}")]
    SupportVersionUnsupported { version: String },
    #[error("support_not_installed")]
    SupportNotInstalled,
    #[error("fingerprint_not_pending")]
    FingerprintNotPending,
    #[error("fingerprint_changed")]
    FingerprintChanged,
    /// A script that would launch Capture One was refused while "Take the camera back" holds the
    /// editor-launch gate (10E MC-34 R-I32).
    #[error("editor_launch_deferred")]
    EditorLaunchDeferred,
    /// "Take the camera back" is not possible now; `reason` says why (R-I32, master plan §6.6).
    #[error("Take the camera back is not possible: {reason}")]
    TakeBackBlocked { reason: String },
    /// "Take the camera back" stopped at `step` (2–5) because of `cause` (R-I32).
    #[error("Take the camera back stopped at step {step}: {cause}")]
    TakeBackFailed { step: u8, cause: String },
    #[error("hooks_not_installed")]
    HooksNotInstalled,
    #[error("recipe_missing: {name}")]
    RecipeMissing { name: String },
    #[error("tag_verification")]
    TagVerification,
    #[error("variant_not_found")]
    VariantNotFound,
    #[error("document_not_open")]
    DocumentNotOpen,
    #[error("document_not_front")]
    DocumentNotFront,
    #[error("document_not_session")]
    DocumentNotSession,
    #[error("raw_changed: photo {photo_id}")]
    RawChanged { photo_id: i64 },
    #[error("raw_missing: photo {photo_id}")]
    RawMissing { photo_id: i64 },
    /// Attribute writes the platform refused or that did not read back (07A MC-13).
    #[error("attribute_verification: {}", keys.join(", "))]
    AttributeVerification { keys: Vec<String> },
    /// A mutation was attempted without a run committed as confirmed (07A MC-10).
    #[error("not_confirmed")]
    NotConfirmed,
    /// 09A MC-23 grant refusals, with the messages shown to the photographer.
    #[error("This Shopify store is not in the app's organization")]
    ShopNotPermitted,
    #[error("The Session Manager app is not installed on this store")]
    AppNotInstalled,
    /// P68 (owner 2026-11-11): the sentence names the fields to check.
    #[error("The Shopify client ID or secret is wrong")]
    CredentialsRejected,
    /// P68: the stored shop domain cannot be a host name (no request was sent).
    #[error("The shop domain looks wrong: {domain}")]
    ShopDomainInvalid { domain: String },
    /// Anything that needs a cleared item's images was refused (10F Q3, P62).
    #[error("This item's files were cleared after publishing")]
    FilesCleared,
    /// The platform says the picture is not there (a download answered 403 or 404; 10H §4).
    #[error("image_gone")]
    ImageGone,
    /// Refresh (and later bring back) asked for an item whose photos are on this Mac (MC-H3.3).
    #[error("This item's photos are on this Mac, not in the shop")]
    NotRemote,
    /// MC-H4.1: a bring back of this session is already running.
    #[error("The photos are already being brought back")]
    BringBackRunning,
    /// MC-H4.1, .3: a bring back could not finish; nothing was imported.
    #[error("Could not bring back the photos: {reason}")]
    BringBackFailed { reason: String },
    /// Changelog 45 (P65): an export or publish waited 10 minutes for the editor; the sentence
    /// names the photo (`Capture One has not loaded DSC05162.ARW after 10 minutes`).
    #[error("{0}")]
    EditorWaitExpired(String),
    /// MC-A10 (R-IA22): the withheld count or the conflict set changed since the popover showed
    /// them; nothing was confirmed.
    #[error("AI suggestions changed while you were confirming")]
    SuggestionsChanged,
    /// SX5 (CR23; 10H §6): a session whose item is remote is never opened as the capture target.
    #[error("Bring this item back on the Mac to shoot it")]
    RemoteItem,
    #[error("control_out_of_range: {0}")]
    ControlOutOfRange(String),
    /// 10K NS1: no develop engine is bound on this Mac (master plan §4.8).
    #[error("This Mac cannot develop photos")]
    EngineUnavailable,
    /// MC-ND17 §1 (NE10): the approved picture's frame differs from the reference's by more
    /// than 1 %.
    #[error("This picture is not of the same photo")]
    NotSamePhoto,
    /// NE10 (master plan §4.8): a look named by a template shot, a rule, Settings or a photo is
    /// not removed.
    #[error("This look is still used")]
    LookInUse,
    /// MC-ND14 §4 (NE12): a Capture One photo's render needs the editing provider while it is
    /// absent; it is never developed natively without Develop natively.
    #[error("Capture One is needed to render this photo")]
    CaptureOneNeeded,
    /// MC-ND13 §2 (NE16): the four points are not convex, have an interior angle outside
    /// 20°…160°, cover less than 5 % of the frame, or the fine tune is outside 0.5…2.0; the
    /// previous composition stays.
    #[error("Those four points do not form a usable rectangle")]
    PerspectiveInvalid,
    /// NE20 (plan A11, PC-8): Settings › Storage's capture folder is refused: inside the app's
    /// data directory ([`CAPTURE_ROOT_IN_DATA`]) or not writable ([`CAPTURE_ROOT_NOT_WRITABLE`]).
    #[error("{0}")]
    CaptureRootRefused(String),
}

/// NE20·C6 (plan A11): the refusal's text for a capture folder inside the app's data directory.
pub const CAPTURE_ROOT_IN_DATA: &str = "Choose a folder outside Session Manager's own data";
/// NE20 (plan A11, A14): the refusal's text for a capture folder Session Manager cannot write to.
pub const CAPTURE_ROOT_NOT_WRITABLE: &str = "Session Manager cannot write to that folder";

impl Error {
    /// The refusal's code and its data (the Mac's `CommandError {code, message, data}`; IA9's
    /// `outcome=refused:<code>`). The message is the error's text.
    pub fn code_and_data(&self) -> (&'static str, std::collections::BTreeMap<String, String>) {
        let mut data = std::collections::BTreeMap::new();
        let code = match self {
            Error::NotADimensionField(_) => "not_a_dimension_field",
            Error::ViewSourceInvalid(_) => "view_source_invalid",
            Error::DimensionAlreadyInView => "dimension_already_in_view",
            Error::LinePlaceTaken { side, row, line_id } => {
                data.insert("side".into(), side.clone());
                data.insert("row".into(), row.to_string());
                data.insert("line_id".into(), line_id.to_string());
                "line_place_taken"
            }
            Error::LinePlaceTakenInView {
                side, row, line_id, ..
            } => {
                data.insert("side".into(), side.to_lowercase());
                data.insert("row".into(), row.to_string());
                data.insert("line_id".into(), line_id.to_string());
                "line_place_taken"
            }
            Error::IllustrationActionRefused => "illustration_action_refused",
            Error::IllustrationBusy { state } => {
                data.insert("state".into(), state.clone());
                "illustration_busy"
            }
            Error::ViewNotReady { state, names } => {
                data.insert("state".into(), state.clone());
                data.insert("names".into(), names.join(", "));
                "view_not_ready"
            }
            Error::ValuesMissing { labels } => {
                data.insert("labels".into(), labels.join(", "));
                "values_missing"
            }
            Error::CorrectionLimit => "correction_limit",
            Error::ReferenceExists => "reference_exists",
            Error::DimensionInUse => "dimension_in_use",
            Error::TemplateExists => "template_exists",
            Error::TemplateImageUnreadable => "template_image_unreadable",
            Error::NoTemplate => "no_template",
            Error::ShotFilled => "shot_filled",
            Error::SessionChanged => "session_changed",
            Error::RunChanged => "run_changed",
            Error::StepGone => "step_gone",
            Error::InvalidNumber => "invalid_number",
            Error::NothingToMeasure => "nothing_to_measure",
            Error::NotInTemplate => "not_in_template",
            Error::PairingUnknown => "pairing_unknown",
            Error::PhonePortInvalid => "phone_port_invalid",
            Error::NothingToShift => "nothing_to_shift",
            Error::NothingToExport => "nothing_to_export",
            Error::DeleteRefused(_) => "delete_refused",
            Error::FilesBusy(_) => "files_busy",
            Error::CompositionInvalid { reason } => {
                data.insert("reason".into(), reason.clone());
                "composition_invalid"
            }
            Error::FrameUnknown => "frame_unknown",
            Error::CompositionChanged => "composition_changed",
            Error::NeedsReview { photos } => {
                data.insert("photos".into(), photos.join(", "));
                "needs_review"
            }
            Error::SkuCollision { existing_sku } => {
                data.insert("existing_sku".into(), existing_sku.clone());
                "sku_collision"
            }
            Error::SkuInShop { sku } => {
                data.insert("sku".into(), sku.clone());
                "sku_in_shop"
            }
            Error::NoIntegration => "no_integration",
            Error::SeveralProductsCarrySku { sku } => {
                data.insert("sku".into(), sku.clone());
                "several_products_carry_sku"
            }
            Error::ForeignMediaAdded { n } => {
                data.insert("n".into(), n.to_string());
                "foreign_media_added"
            }
            Error::GalleryVerification => "gallery_verification",
            Error::UploadIncomplete => "upload_incomplete",
            Error::RelativePath => "relative_path",
            Error::InvalidValue(_) => "invalid_value",
            Error::SourceLinkUnavailable => "source_link_unavailable",
            Error::NotFound(_) => "not_found",
            Error::Timeout => "timeout",
            Error::Io(_) => "io",
            Error::InvalidData(_) => "invalid_data",
            Error::Provider(_) => "provider",
            Error::EditorWaitExpired(_) => "editor_wait_expired",
            Error::SuggestionsChanged => "suggestions_changed",
            Error::TargetHasRaw => "target_has_raw",
            Error::TargetPublished => "target_published",
            Error::NothingToUndo => "nothing_to_undo",
            Error::NothingToRedo => "nothing_to_redo",
            Error::StepCannotApply { label, reason, .. } => {
                data.insert("label".into(), label.clone());
                data.insert("reason".into(), reason.clone());
                "step_cannot_apply"
            }
            Error::CaptureFolderNotSet => "capture_folder_not_set",
            Error::CameraNotConnected => "camera_not_connected",
            Error::FocusUnsupported => "focus_unsupported",
            Error::ReconnectOnCableRefused => "reconnect_on_cable_refused",
            Error::SidecarUnavailable => "sidecar_unavailable",
            Error::SupportArchiveInvalid { file } => {
                data.insert("file".into(), file.clone());
                "support_archive_invalid"
            }
            Error::SupportVersionUnsupported { version } => {
                data.insert("version".into(), version.clone());
                "support_version_unsupported"
            }
            Error::SupportNotInstalled => "support_not_installed",
            Error::FingerprintNotPending => "fingerprint_not_pending",
            Error::FingerprintChanged => "fingerprint_changed",
            Error::EditorLaunchDeferred => "editor_launch_deferred",
            Error::TakeBackBlocked { reason } => {
                data.insert("reason".into(), reason.clone());
                "take_back_blocked"
            }
            Error::TakeBackFailed { step, cause } => {
                // `data` is a string map: the step arrives as "2"…"5" (P48 L18).
                data.insert("step".into(), step.to_string());
                data.insert("cause".into(), cause.clone());
                "take_back_failed"
            }
            Error::HooksNotInstalled => "hooks_not_installed",
            Error::RecipeMissing { name } => {
                data.insert("name".into(), name.clone());
                "recipe_missing"
            }
            Error::TagVerification => "tag_verification",
            Error::VariantNotFound => "variant_not_found",
            Error::DocumentNotOpen => "document_not_open",
            Error::DocumentNotFront => "document_not_front",
            Error::DocumentNotSession => "document_not_session",
            Error::RawChanged { photo_id } => {
                data.insert("photo_id".into(), photo_id.to_string());
                "raw_changed"
            }
            Error::RawMissing { photo_id } => {
                data.insert("photo_id".into(), photo_id.to_string());
                "raw_missing"
            }
            Error::AttributeVerification { keys } => {
                data.insert("keys".into(), keys.join(","));
                "attribute_verification"
            }
            Error::NotConfirmed => "not_confirmed",
            Error::ShopNotPermitted => "shop_not_permitted",
            Error::AppNotInstalled => "app_not_installed",
            Error::CredentialsRejected => "credentials_rejected",
            Error::ShopDomainInvalid { domain } => {
                data.insert("domain".into(), domain.clone());
                "shop_domain_invalid"
            }
            Error::FilesCleared => "files_cleared",
            Error::ImageGone => "image_gone",
            Error::NotRemote => "not_remote",
            Error::BringBackRunning => "bring_back_running",
            Error::BringBackFailed { .. } => "bring_back_failed",
            Error::RemoteItem => "remote_item",
            Error::ControlOutOfRange(_) => "control_out_of_range",
            Error::EngineUnavailable => "engine_unavailable",
            Error::NotSamePhoto => "not_same_photo",
            Error::LookInUse => "look_in_use",
            Error::CaptureOneNeeded => "capture_one_needed",
            Error::PerspectiveInvalid => "perspective_invalid",
            Error::CaptureRootRefused(_) => "capture_root_refused",
        };
        (code, data)
    }

    /// The refusal's code (`invalid_value`, `not_found`, …).
    pub fn code(&self) -> &'static str {
        self.code_and_data().0
    }
}

pub type Result<T> = std::result::Result<T, Error>;
