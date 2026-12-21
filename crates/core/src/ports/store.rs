use crate::Result;
use crate::domain::{
    attribute::{AttributeGroup, Definition, Preset, Value as AttributeValue},
    camera::{
        DeliveryOutcome, DeliveryRow, Exposure, ExposureStatus, HeldFramingRow, NewDelivery,
        NewExposure, PendingUpdate, QuickPicture, QuickPictureState,
    },
    composition::{Allowance, Composition, CompositionValues, Fingerprint, Origin},
    dimension_guide::{DimensionGuide, EligibleDimensionField, GuideEntity, GuideSetDiff},
    editing::Job,
    item::{Item, NewItem},
    photo::{Classification, Integrity, NewPhoto, Photo},
    publish::{DefinitionLink, Notification, PhotoLink, PublishItem},
    session::{LatestPublish, Session, SessionDto, SessionListRecord},
    storage::{ArchivedImage, DeletedRows, ItemRetention, PhotoDenial, RetentionBlock},
    studio::{ArmEnd, Plate, PlateArm, PlateId},
    template::{
        CardRef, PlaceRow, Presets, Rule, SessionRule, ShotBinding, ShotKey, Template,
        TemplateSummary,
    },
};
use crate::mechanisms::remote::RemoteInput;

/// LR1: what the late match took (the delivery for the log line, and the binding of its file's
/// place row when it is bound).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LateMatch {
    pub delivery_id: i64,
    pub completed_at: i64,
    pub binding: Option<ShotBinding>,
    /// SC1 (projection L1): the delivery was filed as the wide plate (outcome `plate`); the
    /// exposure then takes `kind = plate` and no binding.
    pub plate: bool,
}

/// MC-2 rule 0 (SC1 projection L6): the newest delivery filed at a path: its session (if that
/// session still exists), the matched exposure's `exposed_at` else its completion, its outcome and
/// its SHA-256.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryAt {
    pub session_id: Option<i64>,
    pub at: i64,
    pub outcome: DeliveryOutcome,
    pub sha256: String,
}

/// What one arrival transaction did (`Store::arrival_insert`; MC-SR7 §4, MC-2).
#[derive(Debug, Clone, PartialEq)]
pub enum ArrivalInserted {
    /// The photo row of the RAW (`inserted`: created by this call).
    Photo { photo: Box<Photo>, inserted: bool },
    /// The RAW is the set's wide plate: no photo row, now or later (`inserted`: the plate was
    /// created by this call; else the path was already in `plate_sources`).
    Plate { plate_id: PlateId, inserted: bool },
}

#[derive(Debug, Clone)]
pub struct RawPreviewState {
    pub raw_path: String,
    pub adjusted_gen: i64,
    pub rendered_gen: i64,
    pub retouch_gen: i64,
    pub last_own_write_at: Option<i64>,
    pub adjusted_preview_path: Option<String>,
    /// The settings-sidecar fingerprint recorded at the last preview render or sidecar check
    /// (`NO_SIDECAR` when there was none; `None` before P56 recorded one).
    pub settings_fingerprint: Option<String>,
}

pub struct PreviewCommit {
    pub previous_path: Option<String>,
    pub previous_thumbnail: Option<String>,
    pub needs_review: Vec<(i64, i64)>,
    pub photos: Vec<(i64, i64)>,
}

/// The outcome of comparing an observed frame with the stored fingerprints of a RAW's photos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameCommit {
    /// `(photo_id, session_id)` of the compositions this observation made `needs_review`.
    pub needs_review: Vec<(i64, i64)>,
    /// FM5 (CR25): `(photo_id, session_id)` of the photos whose stored frame size or rect this
    /// observation changed and that did not become `needs_review`.
    pub changed: Vec<(i64, i64)>,
}

pub trait StoreTx {
    fn template_for_session(&self, session_id: i64) -> Result<Option<Template>>;
    /// Writes a type shot's cleanup preset in the caller's transaction.
    fn template_cleanup_write(
        &mut self,
        container_id: i64,
        cleanup: Option<&crate::domain::studio::CleanupPreset>,
        at: i64,
    ) -> Result<Template>;
    fn photos_bound_to_container(&self, container_id: i64) -> Result<Vec<i64>>;
    /// CR8: the type template `id` (`NotFound("template")` when absent).
    fn template_by_id(&self, id: i64) -> Result<Template>;
    /// CR8 ET1: the template's rules in list order, each with its conditions (in order), changes
    /// and added shots (`example_path` not filled).
    fn template_rules(&self, template_id: i64) -> Result<Vec<Rule>>;
    /// CR8: the template a rule belongs to, `None` when there is no such rule.
    fn template_rule_owner(&self, rule_id: i64) -> Result<Option<i64>>;
    /// CR8: the rule an added shot belongs to, `None` when there is no such shot.
    fn template_rule_shot_owner(&self, shot_id: i64) -> Result<Option<i64>>;
    /// CR8: a new rule at the end of the template's list (no condition, auto name "New set", CR10).
    fn template_rule_insert(&mut self, template_id: i64, at: i64) -> Result<i64>;
    /// CR8 ET1: writes the rule's position, names, conditions and changes (replaced), and its
    /// added shots (upserted by id; the rule's shots not in `rule.added` are deleted).
    fn template_rule_save(&mut self, rule: &Rule, at: i64) -> Result<()>;
    /// CR8 ET3: a new added shot of the rule with default presets; its id (≥ 2^40).
    fn template_rule_shot_insert(&mut self, rule_id: i64) -> Result<i64>;
    /// CR8: deletes the rule with its conditions, changes and added shots.
    fn template_rule_delete(&mut self, rule_id: i64) -> Result<()>;
    /// CR11 CP1: the template's comparison rows `(card, other)` in `(rule_id, container_id)`
    /// order (the Original first). Read only by the editor's service (CP4).
    fn template_comparisons(&self, template_id: i64) -> Result<Vec<(CardRef, CardRef)>>;
    /// CR11 CP1: stores the card's comparison, replacing the one it had in that set.
    fn template_comparison_put(&mut self, card: &CardRef, other: &CardRef, at: i64) -> Result<()>;
    /// CR11 CP2: deletes the card's comparison in that set (none → nothing).
    fn template_comparison_delete(&mut self, card: &CardRef) -> Result<()>;
    /// CR8 RU2: the session's stored rule row.
    fn session_rule(&self, session_id: i64) -> Result<Option<SessionRule>>;
    fn session_rule_put(&mut self, row: &SessionRule) -> Result<()>;
    /// CR10 RU5 (amended): `run` is called, in queue order on the same thread, once the
    /// transaction has committed; it is dropped unrun when the operation or the commit fails.
    fn after_commit(&mut self, run: Box<dyn FnOnce() + Send>);
    fn shot_keys(&self, session_id: i64) -> Result<Vec<ShotKey>>;
    /// The session's reported shutters on their way at `now_ms` (`(exposed_at, exposure id)`):
    /// within the FIFO window and without a photo yet. SC1 (MC-SR7 §3, projection L2): never a
    /// plate exposure.
    fn hold_times(&self, session_id: i64, now_ms: i64) -> Result<Vec<(i64, i64)>>;
    /// The binding of a `camera_exposures` row (`None` when `shot_bound = 0` or no such row).
    fn exposure_shot(&self, exposure_id: i64) -> Result<Option<ShotBinding>>;
    /// QP3 (CR14): the quick picture kept at that exposure.
    fn quick_picture(&self, exposure_id: i64) -> Result<Option<QuickPicture>>;
    /// QP4 (CR14): the quick picture of the photo's exposure (through the delivery whose
    /// `final_path` is the photo's RAW).
    fn quick_picture_for_photo(&self, photo_id: i64) -> Result<Option<QuickPicture>>;
    /// SA4 (CR15): `quick_picture_for_photo` of every photo of the session, by photo id, in one read.
    fn session_quick_pictures(
        &self,
        session_id: i64,
    ) -> Result<std::collections::HashMap<i64, QuickPicture>>;
    /// QF1 (CR16): the framing held on that exposure's quick picture.
    fn held_framing(&self, exposure_id: i64) -> Result<Option<HeldFramingRow>>;
    /// QF1 (CR16): inserts or replaces the exposure's held framing.
    fn put_held_framing(&mut self, row: &HeldFramingRow) -> Result<()>;
    /// QF4 (a) (CR16): whether that exposure exists and belongs to session `session_id`.
    fn exposure_in_session(&self, exposure_id: i64, session_id: i64) -> Result<bool>;
    /// QF3 (CR16): the exposure of each photo of the session that has one (its latest filed,
    /// non-duplicate delivery's), by photo id, in one read.
    fn session_photo_exposures(
        &self,
        session_id: i64,
    ) -> Result<std::collections::HashMap<i64, i64>>;
    /// SA4 (CR15): the place rows of the session's photos, by photo id, in one read.
    fn session_place_rows(
        &self,
        session_id: i64,
    ) -> Result<std::collections::HashMap<i64, PlaceRow>>;
    /// SA4 (CR15): the compositions of the session's photos, by photo id, in one read.
    fn session_compositions(
        &self,
        session_id: i64,
    ) -> Result<std::collections::HashMap<i64, Composition>>;
    /// The ledger's exposure insert, inside the caller's transaction (CS5).
    fn insert_exposure(&mut self, exposure: &NewExposure) -> Result<i64>;
    /// R-I25's late match inside the caller's transaction (LR1): the oldest completed delivery
    /// with no exposure, of the same session (`session_id`, NULL-safe), completed within
    /// `from..=to`, takes `exposure_id`; the exposure becomes `received` (its session is never
    /// written). When the file's place row is bound (CS6), the exposure takes that binding.
    fn match_late_exposure(
        &mut self,
        exposure_id: i64,
        session_id: Option<i64>,
        from: i64,
        to: i64,
    ) -> Result<Option<LateMatch>>;
    /// SC1 (MC-SR7 §1): the arm not yet ended in the table (`ended_at` NULL), if any.
    fn open_plate_arm(&self) -> Result<Option<PlateArm>>;
    /// SC1: ends arm `id` with `by` at `at` (an arm already ended is left as it is).
    fn end_plate_arm(&mut self, id: i64, by: ArmEnd, at: i64) -> Result<()>;
    /// SC1 (MC-SR7 §2–§3): the exposure made the wide plate: `kind = plate`, no shot binding.
    fn set_exposure_plate(&mut self, exposure_id: i64) -> Result<()>;
    /// SC1 (MC-SR7 §5): the active set's current wide plate (no set is created by this read).
    fn active_wide_plate(&self) -> Result<Option<Plate>>;
    fn photo_place_row(&self, photo_id: i64) -> Result<Option<PlaceRow>>;
    fn photo_place_put(&mut self, row: &PlaceRow) -> Result<()>;
    fn photo_place_mark(
        &mut self,
        photo_id: i64,
        place: bool,
        frame: bool,
        slot: Option<i64>,
    ) -> Result<()>;
    fn photo_place_delete(&mut self, photo_id: i64) -> Result<()>;
    #[allow(clippy::too_many_arguments)]
    fn template_frame_unknown(
        &mut self,
        photo_id: i64,
        kind: crate::domain::composition::CompositionKind,
        shape: crate::domain::composition::Shape,
        origin: Origin,
        zoom: Option<u8>,
        // CR7 FP3: the frame position stored with `zoom`.
        position: Option<crate::domain::template::FramePosition>,
        at: i64,
    ) -> Result<()>;
    fn default_shape(&self) -> crate::domain::composition::Shape;
    fn enqueue_mirror_tag(&mut self, raw_path: &str, photo_id: i64, now_ms: i64) -> Result<()>;
    fn session(&self, id: i64) -> Result<Session>;
    /// CR28: the screen's complete session row, in the caller's one transaction.
    fn session_dto(&self, id: i64) -> Result<SessionDto>;
    fn active_session_id(&self) -> Result<Option<i64>>;
    fn latest_publish(&self, session_id: i64) -> Result<Option<LatestPublish>>;
    fn remote_input(&self, session_id: i64) -> Result<RemoteInput>;
    fn photo_link(
        &self,
        photo_id: i64,
        item_id: i64,
        role: &str,
        slot: crate::domain::composition::OutputSlot,
    ) -> Result<Option<PhotoLink>>;
    fn photo(&self, id: i64) -> Result<Photo>;
    fn photos(&self, session_id: i64) -> Result<Vec<Photo>>;
    fn set_photo_review(
        &mut self,
        id: i64,
        session_id: i64,
        classification: Classification,
        position: Option<i64>,
    ) -> Result<()>;
    fn set_positions(&mut self, positions: &[(i64, i64)]) -> Result<()>;
    fn copy_photo(
        &mut self,
        photo: &Photo,
        target_session: i64,
        position: Option<i64>,
    ) -> Result<i64>;
    fn delete_photo_row(&mut self, id: i64) -> Result<()>;
    /// P66: the photo was denied at `at` (its undo window starts). A later classification other
    /// than `deleted` (undo) removes the mark unless its files are already deleted.
    fn set_photo_denied(&mut self, id: i64, at: i64) -> Result<()>;
    /// When the photo was denied, if it has a denial row whose files are not deleted (P66).
    fn photo_denied_at(&self, id: i64) -> Result<Option<i64>>;
    fn publish_confirmed_since(&self, session_id: i64, seq: i64) -> Result<bool>;
    fn touch_session(&mut self, session_id: i64, at: i64) -> Result<()>;
    /// Counts a change made by a photo's arrival (A10: its reason is `arrival`, not an app edit).
    fn touch_session_on_arrival(&mut self, session_id: i64, at: i64) -> Result<()>;
    /// "Keep as published" (A10): the session's current changes count as published.
    fn set_published_seq(&mut self, session_id: i64, seq: i64) -> Result<()>;
    fn items(&self) -> Result<Vec<Item>>;
    /// CR32: the items whose SKU lies in `[from, to)` (byte order), e.g. one SKU prefix.
    fn items_by_sku_range(&self, from: &str, to: &str) -> Result<Vec<Item>>;
    /// CR32: the items that may collide with `sku` and the folder key `key`: the same SKU, a
    /// `folder_key` equal to `key` ignoring ASCII case, or an ASCII-lower-cased SKU in
    /// `[lower_from, lower_to)`. A superset; the caller decides.
    fn items_colliding(
        &self,
        sku: &str,
        key: &str,
        lower_from: &str,
        lower_to: &str,
    ) -> Result<Vec<Item>>;
    fn item(&self, id: i64) -> Result<Item>;
    fn insert_item(&mut self, item: NewItem<'_>) -> Result<i64>;
    fn update_item_identity(
        &mut self,
        id: i64,
        sku: &str,
        folder_key: &str,
        barcode: Option<&str>,
        at: i64,
    ) -> Result<()>;
    /// Sets the item's title (its one home, ch05) and its `updated_at`.
    fn update_item_title(&mut self, id: i64, title: &str, at: i64) -> Result<()>;
    fn update_item_type(&mut self, id: i64, item_type: &str, at: i64) -> Result<()>;
    fn item_has_photos(&self, item_id: i64) -> Result<bool>;
    fn insert_session(&mut self, item_id: i64, at: i64) -> Result<i64>;
    fn insert_item_link(
        &mut self,
        item_id: i64,
        integration: &str,
        external_id: &str,
        external_url: Option<&str>,
    ) -> Result<()>;
    fn replace_attribute_definition_links(
        &mut self,
        integration: &str,
        links: &[(String, DefinitionLink)],
    ) -> Result<()>;
    fn insert_publish_run(&mut self, integration: &str, at: i64, summary: &str) -> Result<i64>;
    fn insert_publish_item(&mut self, item: &PublishItem) -> Result<i64>;
    /// PA3: recheck each frozen candidate and approve it in this transaction.
    fn illustrations_approve_for_publish(
        &mut self,
        sent: &[crate::domain::publish::FrozenIllustration],
        at: i64,
    ) -> Result<crate::domain::publish::PublishApprovals>;
    /// MC-A10 (R5·U2): the `held` publish item of the product `item_id`: among the item's
    /// sessions, the session's latest publish item (as the row label reads it) when it is held.
    fn held_publish_item_for_item(&self, item_id: i64) -> Result<Option<PublishItem>>;
    fn publish_item_in_tx(&self, id: i64) -> Result<PublishItem>;
    /// Stores the item's `resolved_attributes` (key → entry).
    fn set_publish_resolved(
        &mut self,
        id: i64,
        resolved: &std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Result<()>;
    /// MC-A10 release: step `prepare`, `released_at = at`, and its `publish_step` job queued.
    fn release_publish_item(&mut self, id: i64, at: i64) -> Result<()>;
    /// MC-A10 cancel of a held item: step `cancelled` when it is still `held`; whether it was.
    fn cancel_held_publish_item(&mut self, id: i64) -> Result<bool>;
    /// The stored definitions of one integration, in import order.
    fn attribute_definitions(&self, integration: &str) -> Result<Vec<Definition>>;
    /// Replaces the whole stored definition set of `integration` with `definitions` (in this order).
    fn replace_attribute_definitions(
        &mut self,
        integration: &str,
        definitions: &[Definition],
    ) -> Result<()>;
    /// Every stored value row of the item, cleared rows included, ordered by key.
    fn attribute_values(&self, item_id: i64) -> Result<Vec<AttributeValue>>;
    fn feedback_by_key(
        &self,
        item_id: i64,
        key: &str,
    ) -> Result<Vec<crate::domain::research::Feedback>>;
    /// The feedback rows written by the undo step `step_token` (MC-A12), oldest first.
    fn feedback_by_step(&self, step_token: &str) -> Result<Vec<crate::domain::research::Feedback>>;
    /// Sets the `final_value` of one feedback row (a coalesced edit, R5·U1).
    fn update_feedback_final_value(&mut self, id: i64, final_value: Option<&str>) -> Result<()>;
    fn insert_feedback(&mut self, feedback: &crate::domain::research::Feedback) -> Result<i64>;
    fn delete_feedback_by_step(&mut self, step_token: &str) -> Result<()>;
    fn reinsert_feedback(&mut self, feedback: &crate::domain::research::Feedback) -> Result<()>;
    fn delete_attribute_value(&mut self, item_id: i64, key: &str) -> Result<()>;
    /// Inserts or replaces the row (`item_id`, `key`).
    fn put_attribute_value(&mut self, value: &AttributeValue) -> Result<()>;
    fn composition(&self, photo_id: i64) -> Result<Composition>;
    /// Current plate coverage for the photo's stamped set, in the unturned source frame.
    fn plate_coverage(&self, photo_id: i64, set_id: Option<i64>) -> Result<Allowance>;
    /// Marks an invalidated framing without changing its rect; returns the changed photo/session.
    fn mark_frame_review(&mut self, photo_id: i64) -> Result<Option<(i64, i64)>>;
    fn plate_registration_write(
        &mut self,
        row: &crate::domain::studio::PlateRegistration,
    ) -> Result<()>;
    fn save_composition(
        &mut self,
        photo_id: i64,
        values: &CompositionValues,
        origin: Origin,
        now_ms: i64,
    ) -> Result<(Composition, bool)>;
    /// Sets `last_activity_at` of the item's sessions; `change_seq` is left as it is (MC-6).
    fn set_item_activity(&mut self, item_id: i64, at: i64) -> Result<()>;
    fn attribute_preset(&self, item_type: &str, group: AttributeGroup) -> Result<Option<Preset>>;
    fn put_attribute_preset(&mut self, preset: &Preset) -> Result<()>;
    /// P67 (changelog 46 (4)): the saved values (canonical JSON text) of one field for one item
    /// type, most recently saved first.
    fn saved_attribute_values(&self, item_type: &str, key: &str) -> Result<Vec<String>>;
    /// CU2 (CR25): the `unit` of each valid, not-cleared stored value of `key` of the items whose
    /// `item_type` is `item_type` (one entry per value; values without a unit are skipped).
    fn measured_units(&self, item_type: &str, key: &str) -> Result<Vec<String>>;
    /// Adds the value, or moves it to the top when it is already saved.
    fn put_saved_attribute_value(
        &mut self,
        item_type: &str,
        key: &str,
        value: &str,
        at: i64,
    ) -> Result<()>;
    fn delete_saved_attribute_value(
        &mut self,
        item_type: &str,
        key: &str,
        value: &str,
    ) -> Result<()>;
    /// P67 (changelog 46 (3)): the item's title as last read from `integration`.
    fn item_title_base(&self, item_id: i64, integration: &str) -> Result<Option<String>>;
    fn set_item_title_base(&mut self, item_id: i64, integration: &str, title: &str) -> Result<()>;
    /// 05B MC-22 amended (10E R-I28): the item has a photo row in one of its sessions, or a
    /// `photo`/`renamed_photo` delivery in state `pending` or `done` for one of its sessions.
    fn item_folder_key_frozen(&self, item_id: i64) -> Result<bool>;
    /// Inserts a `pending` `camera_deliveries` row and returns its id.
    fn insert_delivery(&mut self, delivery: &NewDelivery) -> Result<i64>;
    /// The take-over of a `pending` row by a re-sent staging file, and the rewrite of a
    /// `pending` row's final path after `EEXIST`.
    fn update_pending_delivery(&mut self, id: i64, update: &PendingUpdate) -> Result<()>;
    fn set_exposure_status(&mut self, id: i64, status: ExposureStatus) -> Result<()>;
    // --- NE6 (book `10M` MC-ND9; projection L3): the photo's develop row inside a shared
    // transaction (placement, Back to template, publish confirmation, undo / redo). ---
    /// The photo's develop row, `None` when it has none.
    fn photo_develop(&self, photo_id: i64) -> Result<Option<crate::domain::develop::PhotoDevelop>>;
    /// SC4 (MC-ND10 §1, projection L4, L5): the photo's `photo_cleanup` row when it has one (the
    /// develop resolve reads the effective clean-up from it inside its transaction).
    fn photo_cleanup(&self, photo_id: i64) -> Result<Option<crate::domain::studio::PhotoCleanup>>;
    /// Save a perspective and its new frame as one composition revision (MC-ND13 §7).
    fn save_perspective_composition(
        &mut self,
        target: &Composition,
        at: i64,
    ) -> Result<Composition>;
    /// MC-ND9 §1: stamps the photo's look (placement); nothing else of the row changes.
    fn set_photo_look(
        &mut self,
        photo_id: i64,
        look_id: Option<crate::domain::develop::LookId>,
    ) -> Result<()>;
    /// MC-ND9 §2 (confirmation): the row is `pinned` on `pins`; nothing else changes.
    fn pin_photo_develop(
        &mut self,
        photo_id: i64,
        pins: &crate::domain::develop::Pins,
    ) -> Result<()>;
    /// Writes `state` (look, layer, mark, pin state, pins and the stored resolve) on the row.
    fn restore_photo_develop(
        &mut self,
        photo_id: i64,
        state: &crate::domain::develop::DevelopState,
    ) -> Result<()>;
    /// MC-ND9 §4: `adjusted_gen += 1` and / or `retouch_gen += 1`; with `queue_native` one
    /// `develop_native` row at `background` (NE4's shadow preview of the new recipe).
    fn bump_photo_develop(
        &mut self,
        photo_id: i64,
        bumps: crate::mechanisms::develop::Bumps,
        queue_native: bool,
        at: i64,
    ) -> Result<()>;
    /// Caches what the engine reported about the photo's RAW on its develop row.
    fn set_photo_develop_raw_info(
        &mut self,
        photo_id: i64,
        info: &crate::domain::develop::RawInfo,
    ) -> Result<()>;
    /// A look at `rev` (`None` = its newest revision).
    fn develop_look(
        &self,
        look_id: i64,
        rev: Option<i64>,
    ) -> Result<Option<crate::domain::develop::Look>>;
    /// A camera's baseline at `rev` (`None` = its newest).
    fn develop_baseline(
        &self,
        camera_key: &str,
        rev: Option<i64>,
    ) -> Result<Option<crate::domain::develop::CameraBaseline>>;
    /// A session's layer at `rev` (`None` = its newest).
    fn develop_session_layer(
        &self,
        session_id: i64,
        rev: Option<i64>,
    ) -> Result<Option<crate::domain::develop::SessionDevelop>>;
    // --- NE12 (book `10M` MC-ND14 §1–§2): the development source of sessions and photos ---
    /// MC-ND14 §2: the photo's develop row takes `source`. Switched to `native`, its
    /// `retouch_gen` is first raised to at least the RAW's (`raw_state.retouch_gen`, projection
    /// L13). Nothing else of the row changes.
    fn set_photo_develop_source(
        &mut self,
        photo_id: i64,
        source: crate::domain::develop::DevelopSource,
        at: i64,
    ) -> Result<()>;
    /// MC-ND14 §2: the session's own source (what its later arrivals take).
    fn set_session_development_source(
        &mut self,
        session_id: i64,
        source: crate::domain::develop::DevelopSource,
    ) -> Result<()>;
    /// SC10 (orchestrator note, C4(b)): the session's stored source, read in the caller's
    /// transaction (`DevelopStore::session_source` semantics: absent reads `capture_one`).
    fn session_development_source(
        &self,
        session_id: i64,
    ) -> Result<crate::domain::develop::DevelopSource>;
    /// NE12 Task 4 ("one switched to Capture One follows today's path"): one `render_preview`
    /// row for the RAW unless one waits already.
    fn enqueue_render_preview(&mut self, raw: &str, at: i64) -> Result<()>;
    // --- SC6 (book `10M` MC-SR11 §3–§6; projection L6, L7, L10, L20, L22) ---
    /// The person's clean-up inputs written on the photo's `photo_cleanup` row (created when
    /// absent; its decisions and pins are left as they are).
    fn put_cleanup_inputs(
        &mut self,
        photo_id: i64,
        inputs: &crate::domain::studio::CleanupInputs,
        at: i64,
    ) -> Result<()>;
    /// One durable `studio_cleanup` row for the photo with its `cause` (L20), unless one is
    /// already queued (a person's cause then replaces the waiting row's). `true` when written.
    fn queue_studio_cleanup(&mut self, photo_id: i64, cause: &str, at: i64) -> Result<bool>;
    /// MC-SR11 §6 (L22), in the confirmation's transaction: a native photo's row is pinned with
    /// its effective evening now (created, pinned, when absent); a pinned row is unchanged.
    fn pin_photo_cleanup(&mut self, photo_id: i64, at: i64) -> Result<()>;
    /// L10: `(RAW path, decision key)` of every `photo_cleanup` row with decisions.
    fn cleanup_decision_keys(&self) -> Result<Vec<(String, String)>>;
}

pub trait Store: Send + Sync {
    fn guide_drafts(
        &self,
        view_id: i64,
        set_id: Option<i64>,
    ) -> Result<Vec<crate::domain::dimension_guide::LineDraft>>;
    fn guide_draft_get(&self, id: i64)
    -> Result<Option<crate::domain::dimension_guide::LineDraft>>;
    fn guide_draft_put(
        &self,
        draft: &crate::domain::dimension_guide::LineDraft,
    ) -> Result<crate::domain::dimension_guide::LineDraft>;
    fn guide_draft_remove(&self, id: i64) -> Result<()>;
    fn guide_draft_commit(
        &self,
        draft: &crate::domain::dimension_guide::LineDraft,
        spec: &crate::domain::dimension_guide::GuideLineSpec,
    ) -> Result<i64>;
    fn view_example_get(
        &self,
        view_id: i64,
        container_id: i64,
    ) -> Result<Option<crate::domain::dimension_guide::ViewExample>>;
    fn view_example_set(&self, example: &crate::domain::dimension_guide::ViewExample)
    -> Result<()>;
    fn dimension_guide_get(&self, item_type: &str) -> Result<DimensionGuide>;
    /// Replace one guide atomically. Non-positive ids denote new rows and are assigned here.
    fn dimension_guide_replace(&self, guide: &DimensionGuide) -> Result<DimensionGuide>;
    fn eligible_dimension_fields(&self) -> Result<Vec<EligibleDimensionField>>;
    /// LC3 (b): the keys of the `decimal` and `decimal_list` fields some guide's dimension uses
    /// (any item type, the Original or a set's own dimension).
    fn guide_length_keys(&self) -> Result<std::collections::BTreeSet<String>>;
    /// LC4 (a)–(c), (e): the Original dimension `id` shows `attribute_key` from now on (its label
    /// cleared when it was the old field's own name), and every drawing of a view with a line of
    /// it has its values snapshot re-keyed, in one transaction. The caller has checked the key.
    fn guide_dimension_field(&self, id: i64, attribute_key: &str) -> Result<()>;
    /// LC4: the same for the set `set_id`'s own dimension `id`.
    fn guide_set_dimension_field(&self, set_id: i64, id: i64, attribute_key: &str) -> Result<()>;
    fn dimension_guide_owner(&self, entity: GuideEntity, id: i64) -> Result<Option<String>>;
    fn dimension_guide_set_of_view(&self, view_id: i64) -> Result<Option<i64>>;
    fn dimension_guide_set_get(&self, set_id: i64, item_type: &str) -> Result<GuideSetDiff>;
    fn dimension_guide_set_replace(
        &self,
        diff: &GuideSetDiff,
        item_type: &str,
    ) -> Result<GuideSetDiff>;
    fn photo_place_row(&self, photo_id: i64) -> Result<Option<PlaceRow>>;
    fn template_list(&self) -> Result<Vec<TemplateSummary>>;
    fn template_get(&self, type_key: &str) -> Result<Option<Template>>;
    fn template_get_by_id(&self, id: i64) -> Result<Template>;
    fn template_create(&self, item_type: &str, type_key: &str, at: i64) -> Result<Template>;
    fn template_delete(&self, id: i64) -> Result<()>;
    fn template_container_add(
        &self,
        id: i64,
        example_file: Option<&str>,
        at: i64,
    ) -> Result<Template>;
    fn template_container_example_set(
        &self,
        id: i64,
        example_file: &str,
        at: i64,
    ) -> Result<(Template, Option<String>)>;
    /// Removes a type container; the example files it leaves unused (its own, and the sets' own
    /// copies of it, OP4) for the caller to remove after the commit.
    fn template_container_remove(&self, id: i64, at: i64) -> Result<(Template, Vec<String>)>;
    fn template_order_set(&self, id: i64, ids: &[i64], shooting: bool, at: i64)
    -> Result<Template>;
    fn template_container_presets_set(
        &self,
        id: i64,
        presets: &Presets,
        at: i64,
    ) -> Result<Template>;
    /// NE6 (MC-ND9 §1, projection L7): the look the container's shot names; the other presets
    /// stay. `template_container_presets_set` never changes it.
    fn template_container_look_set(
        &self,
        id: i64,
        look: Option<crate::domain::develop::LookId>,
        at: i64,
    ) -> Result<Template>;
    /// SC3 (10L §Domain model): the container's shot clean-up (`None` = all on); the other
    /// presets stay. `template_container_presets_set` never changes it.
    fn template_container_cleanup_set(
        &self,
        id: i64,
        cleanup: Option<&crate::domain::studio::CleanupPreset>,
        at: i64,
    ) -> Result<Template>;
    /// The container's name and description (owner 2026-11-16); `None` clears them.
    fn template_container_label_set(
        &self,
        id: i64,
        name: Option<&str>,
        description: Option<&str>,
        at: i64,
    ) -> Result<Template>;
    fn preview_states(&self) -> Result<Vec<RawPreviewState>>;
    /// A16 (owner 2026-11-18): the RAWs recurring preview work looks at: a photo that is not
    /// deleted, in a session neither published (unchanged since) nor cleared.
    fn preview_states_live(&self) -> Result<Vec<RawPreviewState>> {
        self.preview_states()
    }
    /// A16: one session's photos that are not deleted (what a session switch looks at).
    fn preview_states_in_session(&self, session_id: i64) -> Result<Vec<RawPreviewState>> {
        let _ = session_id;
        self.preview_states()
    }
    fn preview_state(&self, raw: &str) -> Result<Option<RawPreviewState>>;
    fn ensure_initial_generation(&self, raw: &str) -> Result<Option<i64>>;
    fn adjusted_event(&self, raw: &str, retouch: bool) -> Result<Option<Vec<i64>>>;
    fn complete_preview(
        &self,
        raw: &str,
        generation: i64,
        path: &str,
        thumbnail: Option<&str>,
        observed: Option<Fingerprint>,
    ) -> Result<PreviewCommit>;
    fn composition(&self, photo_id: i64) -> Result<Composition>;
    fn compositions_in_session(&self, session_id: i64) -> Result<Vec<Composition>>;
    fn save_composition(
        &self,
        photo_id: i64,
        values: &CompositionValues,
        origin: Origin,
        now_ms: i64,
    ) -> Result<(Composition, bool)>;
    fn backfill_compositions(&self, default_shape: &str, now_ms: i64) -> Result<usize>;
    /// FR4 (CR20): each composition with state `ok`, a known frame and values failing `validate`
    /// on it gets `rect := refit_rect(values, frame)` (the rect columns only). Returns how many.
    fn repair_compositions(&self) -> Result<usize>;
    fn mark_previews_stale_once(&self, flag_key: &str, now_ms: i64) -> Result<usize>;
    /// The materialise/fingerprint rule of P28 for any render: a frameless composition gets its
    /// rect and fingerprint, an incompatible observation sets `needs_review` and replaces the
    /// fingerprint, a compatible master observation replaces it (the master size becomes the frame).
    fn adopt_frame(&self, raw: &str, observed: Fingerprint) -> Result<FrameCommit>;
    /// NE12 (book `10M` MC-ND13 §1, §7; projection L10): the native frame of one native photo,
    /// when its develop starts. A composition without a frame is completed as at arrival; one on
    /// the camera's provisional frame takes it as from Capture One; one on Capture One's frame
    /// follows MC-ND13 §7's source rows; a native one is compared by `fingerprint_compatible`.
    fn adopt_native_frame(&self, photo_id: i64, observed: Fingerprint) -> Result<FrameCommit>;
    /// 10M MC-ND14: whether the photo is developed by the native engine (`photo_develop.source`).
    fn is_native_photo(&self, photo_id: i64) -> Result<bool>;
    /// The RAW's current `adjusted_gen` (0 when the RAW has no state row yet).
    fn adjusted_gen(&self, raw: &str) -> Result<i64>;
    /// Queues one `render_output` job (target = the RAW) and returns its id.
    fn enqueue_render_output(&self, raw: &str, payload: &str, now_ms: i64) -> Result<i64>;
    fn set_missing_preview_paths(&self, raw: &str, path: &str) -> Result<Vec<(i64, i64)>>;
    fn new_render_job(&self, raw: &str, now_ms: i64) -> Result<i64>;
    fn finish_render_job(&self, id: i64, error: Option<&str>, now_ms: i64) -> Result<()>;
    /// Records an export run (a running `render_export` job row whose payload is the frozen photo
    /// lists) and returns its id, the export run id.
    fn new_export_run(&self, session_id: i64, snapshot: &str, now_ms: i64) -> Result<i64>;
    /// The tracking row of one master render (`render_master`, target = the RAW, payload
    /// `{run_id, photo_id, adjusted_gen}`).
    fn new_master_render_job(
        &self,
        raw: &str,
        run_id: i64,
        photo_id: i64,
        adjusted_gen: i64,
        now_ms: i64,
    ) -> Result<i64>;
    fn active_session_id(&self) -> Result<Option<i64>>;
    fn set_active_session_id(&self, id: Option<i64>) -> Result<()>;
    /// PH1 (`phone_pairings`): a new pairing; returns its id.
    fn phone_pairing_insert(&self, name: &str, token_sha256: &str, created_at: i64) -> Result<i64>;
    /// PH1: the number of pairings ever made (revoked ones included), for "Phone <n>".
    fn phone_pairings_ever(&self) -> Result<i64>;
    /// PH1: the live pairing (not revoked) with that token hash, its `last_seen_at` set to `at`.
    fn phone_pairing_seen(
        &self,
        token_sha256: &str,
        at: i64,
    ) -> Result<Option<crate::domain::live::PhonePairing>>;
    /// PH1: `revoked_at = at` (no change for an unknown or already revoked pairing).
    fn phone_pairing_revoke(&self, id: i64, at: i64) -> Result<()>;
    fn phone_pairing_rename(&self, id: i64, name: &str) -> Result<()>;
    /// PH1: the pairings not revoked, oldest first.
    fn phone_pairings(&self) -> Result<Vec<crate::domain::live::PhonePairing>>;
    fn job_due(
        &self,
        now_ms: i64,
        only_kind: Option<&str>,
        excluded_kinds: &[&str],
    ) -> Result<Option<Job>>;
    fn job_done(&self, id: i64, now_ms: i64) -> Result<()>;
    fn job_retry(&self, id: i64, code: &str, next_attempt_at: i64, now_ms: i64) -> Result<()>;
    fn job_fail(&self, id: i64, code: &str, now_ms: i64) -> Result<()>;
    fn count_jobs(&self, kind: &str, status: &str, exclude_error: Option<&str>) -> Result<i64>;
    fn requeue_failed_jobs(
        &self,
        kind: &str,
        exclude_error: Option<&str>,
        now_ms: i64,
    ) -> Result<usize>;
    fn requeue_running_jobs(&self) -> Result<()>;
    fn mark_own_write(&self, raw_path: &str, now_ms: i64) -> Result<()>;
    fn set_settings_fingerprint(&self, raw_path: &str, fingerprint: &str) -> Result<()>;
    fn job(&self, id: i64) -> Result<Job>;
    fn transaction(&self, op: &mut dyn FnMut(&mut dyn StoreTx) -> Result<()>) -> Result<()>;
    fn item(&self, id: i64) -> Result<Item>;
    fn session(&self, id: i64) -> Result<SessionDto>;
    /// Sets the first arranged timestamp, returning whether this call set it.
    fn arrange_session_once(&self, id: i64, at: i64) -> Result<bool>;
    fn session_list_records(&self) -> Result<Vec<SessionListRecord>>;
    fn session_list_record(&self, id: i64) -> Result<Option<SessionListRecord>>;
    fn latest_publish(&self, session_id: i64) -> Result<Option<LatestPublish>>;
    fn photo_insert_or_get(&self, photo: NewPhoto) -> Result<Photo>;
    /// MC-1 arrival: the photo row once per (session, RAW), as `classification` — at the end of
    /// its group when the group is ordered (changelog 46 (2): `main`). Its colour tag is mirrored
    /// once the editing provider has delivered its first adjusted preview. NE4 (PC-1): the
    /// photo's `photo_develop` row is written in the same transaction and, when `shadow_job`,
    /// one `develop_native` row at `background` (PC-2, NE4 projection L4).
    /// SC1 (MC-SR7 §4, projection L5, L6): in the same transaction, first: a path already in
    /// `plate_sources` is that plate (nothing written); else a path whose newest delivery has
    /// outcome `plate`, or (a captured path with no delivery row: the Capture One tether) any
    /// path while an arm is open (`arm_state` = armed at `photo.created_at`), becomes the active
    /// set's wide plate: `plates` (kind `wide`, `shot_key` NULL, `captured_at` =
    /// `photo.captured_at`, superseding the set's previous wide plate), `plate_sources(path,
    /// raw_hash, plate_id)` and a durable `plate_copy` job; the tether's arm is consumed (`ended_by
    /// = exposure`). `plate_hash` is the RAW's SHA-256 when the caller already has it (it is
    /// computed here otherwise). No `photos` row is written for a plate.
    fn arrival_insert(
        &self,
        photo: NewPhoto,
        path_key: &str,
        classification: Classification,
        shadow_job: bool,
        plate_hash: Option<&str>,
    ) -> Result<ArrivalInserted>;
    fn session_folder_candidates(&self, folder_key: &str) -> Result<Vec<(String, i64)>>;
    fn session_for_item(&self, item_id: i64) -> Result<Option<i64>>;
    fn photos_in_session(&self, session_id: i64) -> Result<Vec<Photo>>;
    fn record_arrival_event(
        &self,
        source: &str,
        payload: &str,
        at: i64,
        error: Option<&str>,
    ) -> Result<i64>;
    fn set_capture_event_error(&self, id: i64, error: &str) -> Result<()>;
    fn set_raw_hash(&self, raw_path: &str, hash: &str) -> Result<()>;
    fn set_original_preview(
        &self,
        raw_path: &str,
        path: Option<&str>,
        orientation: Option<i64>,
    ) -> Result<()>;
    fn photos_for_raw(&self, raw_path: &str) -> Result<Vec<Photo>>;
    fn photo(&self, id: i64) -> Result<Photo>;
    fn set_photo_integrity(&self, id: i64, integrity: Integrity) -> Result<()>;
    fn upsert_raw_state(&self, raw_path: &str, path_key: Option<&str>) -> Result<()>;
    fn mark_style_eligible(&self, raw_path: &str) -> Result<()>;
    fn style_eligible_before_first_render(&self, raw_path: &str) -> Result<bool>;
    fn style_applied_at(&self, raw_path: &str) -> Result<Option<i64>>;
    fn mark_style_applied(&self, raw_path: &str, now_ms: i64) -> Result<()>;
    fn mechanism_version(&self) -> Result<String>;
    /// The run's `confirmed_at` when the `publish_runs` row exists and is confirmed (07A MC-10).
    fn confirmed_run(&self, run_id: i64) -> Result<Option<i64>>;
    fn item_link(
        &self,
        item_id: i64,
        integration: &str,
    ) -> Result<Option<crate::domain::item::ItemLink>>;
    fn all_item_links(&self, integration: &str) -> Result<Vec<crate::domain::item::ItemLink>>;
    fn set_item_tags_base(&self, item_id: i64, integration: &str, tags: &[String]) -> Result<()>;
    fn set_item_type_base(&self, item_id: i64, integration: &str, item_type: &str) -> Result<()>;
    fn definition_links(&self, integration: &str) -> Result<Vec<(String, DefinitionLink)>>;
    fn publish_item(&self, item_id: i64) -> Result<PublishItem>;
    fn active_publish_items(&self) -> Result<Vec<i64>>;
    fn set_publish_step(
        &self,
        item_id: i64,
        step: crate::domain::session::PublishStep,
        failed_step: Option<crate::domain::session::PublishStep>,
        error: Option<&str>,
        at: i64,
    ) -> Result<()>;
    fn set_publish_progress(&self, item_id: i64, uploaded: i64, total: i64) -> Result<()>;
    fn enqueue_publish_item(&self, item_id: i64, at: i64) -> Result<()>;
    /// Changelog 45 (P65): marks a running export run as waiting for the editor (or not).
    fn set_export_waiting(&self, export_run_id: i64, waiting: bool) -> Result<()>;
    /// Changelog 45 (P65): the stock chosen in the item form for a new item on `integration`.
    fn item_stock(
        &self,
        item_id: i64,
        integration: &str,
    ) -> Result<Option<crate::domain::publish::StockChoice>>;
    fn set_item_stock(
        &self,
        item_id: i64,
        integration: &str,
        choice: Option<&crate::domain::publish::StockChoice>,
    ) -> Result<()>;
    /// The stock frozen with a confirmed publish item (the create uses it).
    fn publish_item_stock(
        &self,
        publish_item_id: i64,
    ) -> Result<Option<crate::domain::publish::StockChoice>>;
    fn set_publish_item_stock(
        &self,
        publish_item_id: i64,
        choice: &crate::domain::publish::StockChoice,
    ) -> Result<()>;
    fn set_publish_export(&self, item_id: i64, export_run_id: i64) -> Result<()>;
    /// RAW retouch generation captured when this export run started (the run row records it).
    fn export_retouch_gen(&self, export_run_id: i64, photo_id: i64) -> Result<Option<i64>>;
    /// The link of one output slot of the photo for this item and role (10D MC-29 §Links).
    fn photo_link(
        &self,
        photo_id: i64,
        item_id: i64,
        role: &str,
        slot: crate::domain::composition::OutputSlot,
    ) -> Result<Option<PhotoLink>>;
    /// Inserts or updates the link keyed by `(photo, integration, item, role, slot)`; writes
    /// `composition_rev` too.
    fn upsert_photo_link(&self, link: &PhotoLink, at: i64) -> Result<()>;
    /// 10D MC-29 §Links: every link of that photo/item/role whose slot is not in `keep` and whose
    /// state is not already `retired` becomes `upload_state = 'retired'` (external id kept, so it
    /// stays in the item's `own` set); returns the links retired by this call.
    fn retire_photo_links(
        &self,
        item_id: i64,
        photo_id: i64,
        role: &str,
        keep: &[crate::domain::composition::OutputSlot],
        at: i64,
    ) -> Result<Vec<PhotoLink>>;
    fn photo_links_for_item(&self, item_id: i64) -> Result<Vec<PhotoLink>>;
    /// The publish item's success commit. MG7 (MC-MG12 §1): `completion`, when given, is inserted
    /// as a pending completion row in the same transaction (`next_at` and `created_at` = `at`).
    fn complete_publish_item(
        &self,
        item_id: i64,
        at: i64,
        text: &str,
        completion: Option<&crate::domain::work::NewCompletion>,
    ) -> Result<()>;
    fn notifications(&self, session_id: Option<i64>) -> Result<Vec<Notification>>;
    fn record_hook(
        &self,
        spool_name: &str,
        hook: &str,
        payload: &str,
        received_at: i64,
    ) -> Result<()>;
    // Capture ledger (10E MC-33, P44).
    fn insert_exposure(&self, exposure: &NewExposure) -> Result<i64>;
    fn set_exposure_status(&self, id: i64, status: ExposureStatus) -> Result<()>;
    /// Every exposure with status `from` becomes `to`; returns the number changed.
    fn set_exposures_status_where(&self, from: ExposureStatus, to: ExposureStatus)
    -> Result<usize>;
    /// Exposures with that status (all when `None`), oldest `exposed_at` first, then id.
    fn exposures(&self, status: Option<ExposureStatus>) -> Result<Vec<Exposure>>;
    fn exposure(&self, id: i64) -> Result<Option<Exposure>>;
    fn set_delivery_done(&self, id: i64) -> Result<()>;
    /// Delivery rows (any state) whose `file_key` equals `file_key`, in id order.
    fn deliveries_by_key(&self, file_key: &str) -> Result<Vec<DeliveryRow>>;
    /// Delivery rows (any state) whose file key's stem equals `stem_key`, in id order.
    fn deliveries_by_stem(&self, stem_key: &str) -> Result<Vec<DeliveryRow>>;
    /// Delivery rows (any state) associated with that exposure, in id order.
    fn deliveries_for_exposure(&self, exposure_id: i64) -> Result<Vec<DeliveryRow>>;
    /// QP2 (CR14): stores a quick picture's row (its file is written first).
    fn insert_quick_picture(&self, picture: &QuickPicture) -> Result<()>;
    /// QP3 (CR14): the quick picture kept at that exposure.
    fn quick_picture_of_exposure(&self, exposure_id: i64) -> Result<Option<QuickPicture>>;
    /// QP4 (CR14): the quick picture of the photo's exposure.
    fn quick_picture_of_photo(&self, photo_id: i64) -> Result<Option<QuickPicture>>;
    /// QP3 (CR14): the quick picture of an exposure of session `session_id` (none for an exposure
    /// of another session).
    fn quick_picture_in_session(
        &self,
        session_id: i64,
        exposure_id: i64,
    ) -> Result<Option<QuickPicture>>;
    /// QP6 (CR14): every quick picture with its exposure's time and whether its photo exists.
    fn quick_picture_states(&self) -> Result<Vec<QuickPictureState>>;
    /// QP6 (CR14): removes the row of that exposure's quick picture.
    fn delete_quick_picture(&self, exposure_id: i64) -> Result<()>;
    /// QF6 (CR16): removes the exposure's held framing.
    fn delete_held_framing(&self, exposure_id: i64) -> Result<()>;
    /// QF6 (CR16): removes the held framings last updated before `cutoff`; returns how many.
    fn delete_held_framings_before(&self, cutoff: i64) -> Result<usize>;
    fn pending_deliveries(&self) -> Result<Vec<DeliveryRow>>;
    fn pending_delivery_for_written_path(&self, written_path: &str) -> Result<Option<DeliveryRow>>;
    /// MC-2 rule 0: the newest delivery (pending or done) whose `final_path` equals `canonical`
    /// (SC1 L6: with its outcome and SHA-256).
    fn delivery_for_path(&self, canonical: &str) -> Result<Option<DeliveryAt>>;
    /// DF5 (CR12): the size of the latest `done` delivery the capture ledger filed at `canonical`
    /// (its `final_path`), if any.
    fn filed_delivery_size(&self, canonical: &str) -> Result<Option<u64>>;
    /// `(camera_filename, size, completed_at)` of `done` deliveries completed at or after
    /// `since_ms`, one per name (the latest), oldest first.
    fn completed_names_since(&self, since_ms: i64) -> Result<Vec<(String, u64, i64)>>;
    fn item_folder_key_frozen(&self, item_id: i64) -> Result<bool>;
    /// Every delivery row in id order (tests).
    fn deliveries(&self) -> Result<Vec<DeliveryRow>>;
    // Retention after publish (10F §3, Q2, Q3; P62).
    /// The item's pin and clearing time (both unset for an item never pinned or cleared).
    fn item_retention(&self, item_id: i64) -> Result<ItemRetention>;
    fn set_item_keep_files(&self, item_id: i64, keep: bool) -> Result<()>;
    /// DF3 (CR12): blocks the item's clearing (`Some((why, published_seq))`) or lifts the block.
    fn item_retention_block(
        &self,
        item_id: i64,
        block: Option<(RetentionBlock, i64)>,
    ) -> Result<()>;
    /// Marks the item cleared at `at` and stores the published images it is shown from.
    fn mark_item_cleared(&self, item_id: i64, at: i64, images: &[ArchivedImage]) -> Result<()>;
    /// The item's remote pictures, gallery first, each role in order.
    fn archived_images(&self, item_id: i64) -> Result<Vec<ArchivedImage>>;
    // Remote items (10H §3, §6; H1).
    /// MC-H3.2, one transaction: replaces the item's record of remote pictures with `images` and
    /// sets `remote_checked_at`; the pin, `cleared_at` and `restored_at` stay as they are. With
    /// `first_read` (the first-open read, never Refresh), an `origin = linked` item with at least
    /// one picture and no shop-pictures fact gets the fact `checked_at` in the same transaction
    /// (MC-MG10 (c), master plan §5 ST.2).
    fn set_remote_record(
        &self,
        item_id: i64,
        images: &[ArchivedImage],
        checked_at: i64,
        first_read: bool,
    ) -> Result<()>;
    // Work tracking (book 09D; master plan §4.4).
    /// Atomically replace this Mac's last reconciled launch and return its instance id.
    fn swap_work_instance(&self, instance_id: &str, at: i64) -> Result<Option<String>>;
    /// One read: what the tracker needs about the session (`None` when the session row is gone).
    fn work_facts(&self, session_id: i64) -> Result<Option<crate::domain::work::WorkFacts>>;
    /// MC-MG13 §1–§2: the item's accepted task work and stored work reference, if any.
    fn work_item(&self, item_id: i64) -> Result<Option<crate::domain::work::WorkItem>>;
    /// MC-MG13 §1: accepted task work at `at` (first kept, last moved); a non-null `work_ref`
    /// becomes the stored one (§2). Never cleared but with the item's session.
    fn record_task_work(&self, item_id: i64, at: i64, work_ref: Option<&str>) -> Result<()>;
    /// MC-MG13 §2: the most recent non-null work reference of a 200 about the item.
    fn set_work_ref(&self, item_id: i64, work_ref: &str, at: i64) -> Result<()>;
    /// MC-MG12 §4: the lowest-id `pending` completion row when its `next_at` is at or before
    /// `now` (`None` also when that row is not due yet: later rows wait behind it).
    fn work_completion_due(&self, now: i64) -> Result<Option<crate::domain::work::Completion>>;
    /// A delivery's outcome: the row's `work_ref`, `state`, `attempts`, `next_at`,
    /// `held_reason`, `result` and `final_at` become `row`'s.
    fn work_completion_update(&self, row: &crate::domain::work::Completion) -> Result<()>;
    /// MC-MG12 §7: every `held` row becomes `pending`, due at `now` (its reason cleared).
    /// Returns how many.
    fn work_completions_release_held(&self, now: i64) -> Result<usize>;
    /// The `held` rows, in id order.
    fn work_completions_held(&self) -> Result<Vec<crate::domain::work::Completion>>;
    /// MC-MG12 §9: deletes the `final` rows whose final answer came before `before`. Returns how
    /// many.
    fn work_completions_prune(&self, before: i64) -> Result<usize>;
    /// MC-MG14 §3, one transaction: the item's link to the item supplier becomes `supplier_id`
    /// when it has none, and its barcode becomes `barcode_if_empty` when it has none (empty after
    /// trimming). Returns the different link the item already had, which is kept.
    fn link_supplier_item(
        &self,
        item_id: i64,
        supplier_id: &str,
        barcode_if_empty: Option<&str>,
        at: i64,
    ) -> Result<Option<String>>;
    /// MC-H1.4, one transaction: each `(media_id, url, bytes)` updates that picture's URL (a
    /// `None` URL stores the empty string: gone) and, when given, its size.
    fn update_remote_urls(
        &self,
        item_id: i64,
        updates: &[(String, Option<String>, Option<i64>)],
    ) -> Result<()>;
    /// MC-H4.4, one transaction, called only when every file is on disk: retires every photo row
    /// the session had (deleted, no position, no preview paths, `raw_missing`, its links for the
    /// item gone, its place released), adds one photo per file (composition `original` with no
    /// crop and no turn, a `raw_state` row, the `original_preview` and `render_preview` jobs; in a
    /// templated session main photo *k* placed by hand in container *k*), links each to its media
    /// as uploaded (`ready`, revision 0, the stored retouch generation), clears `cleared_at` and
    /// sets `restored_at`. The session's `change_seq` is not changed. Returns the new photo ids in
    /// the order of `files`.
    fn bring_back(&self, input: crate::domain::remote::BringBackInput) -> Result<Vec<i64>>;
    /// MC-H3.1, one read: what the remote state rule needs about the session's item (all-false
    /// for a session without an item).
    fn remote_input(&self, session_id: i64) -> Result<RemoteInput>;
    /// MC-H1.1 (H2), one read: for every item session, what the row picture rule needs about
    /// its item (the remote state inputs and the record's cover picture).
    fn remote_covers(&self) -> Result<Vec<crate::mechanisms::remote::RemoteCover>>;
    /// The remote cover inputs for one session, without reading other sessions.
    fn remote_cover(
        &self,
        session_id: i64,
    ) -> Result<Option<crate::mechanisms::remote::RemoteCover>>;
    /// The sessions whose item's local files were cleared.
    fn cleared_sessions(&self) -> Result<Vec<i64>>;
    fn session_cleared(&self, session_id: i64) -> Result<bool>;
    // Denied photos (changelog 46 (2); P66).
    /// Every photo denied since P66 whose files are not deleted yet, oldest deny first.
    fn pending_denials(&self) -> Result<Vec<PhotoDenial>>;
    /// The photo's deny mark, if it has one.
    fn photo_denial(&self, photo_id: i64) -> Result<Option<PhotoDenial>>;
    /// The denied photo's files were deleted at `at`.
    fn mark_denial_files_deleted(&self, photo_id: i64, at: i64) -> Result<()>;
    // Delete session (owner correction A17).
    /// Whether a research run of the session is running now (its rows must not go under it).
    fn session_research_running(&self, session_id: i64) -> Result<bool>;
    /// Removes the session and every row that names it, in one transaction: its photos and their
    /// compositions, places, denials and links; its item and the item's values, links, stock,
    /// retention, archived images, saved pages and research feedback; its publish items (with
    /// their stock rows and `publish_export:` settings), notifications, change reasons, research
    /// runs (steps, calls, outbound, stage outputs) and jobs; the `raw_state` and jobs of RAWs no
    /// other session uses. Capture-ledger rows keep their history without a session; the filing
    /// target is cleared when it was this session. The Unassigned session is refused.
    fn delete_session_rows(&self, session_id: i64) -> Result<DeletedRows>;
    /// ID2 (KG.3): retention clears the illustrations and drawings of the item's sessions in one
    /// transaction; returns the illustration files (SHA-256 names) no remaining row references.
    /// The dimension guide and its references are never touched.
    fn clear_item_illustrations(&self, item_id: i64) -> Result<Vec<String>>;
    /// ID4 (PB.1, PB.3): the session's illustrations with their view's 0-based index in the
    /// item type's guide order (`position`, then id), in that order.
    fn publish_illustrations(
        &self,
        session_id: i64,
    ) -> Result<Vec<crate::domain::publish::PublishIllustration>>;
    /// ID4 (PB.4): the upload record of one drawing version.
    fn illustration_link(
        &self,
        illustration_id: i64,
        integration: &str,
        webp_sha: &str,
    ) -> Result<Option<crate::domain::publish::IllustrationLink>>;
    /// ID4 (PB.4): inserts or replaces the record of (illustration, integration, sha).
    fn upsert_illustration_link(
        &self,
        link: &crate::domain::publish::IllustrationLink,
        at: i64,
    ) -> Result<()>;
    /// A21: the RAW at `old` now lives at `new` (its files were moved into its session's folder):
    /// in one transaction every row naming the RAW by path follows (photos, `raw_state` with its
    /// path key, change reasons, jobs), and the photos' preview paths under each moved cache folder
    /// `(old folder, new folder)` too. Fails (and changes nothing) when another RAW already has
    /// `new`.
    fn relocate_raw(&self, old: &str, new: &str, cache_dirs: &[(String, String)]) -> Result<()>;
}
