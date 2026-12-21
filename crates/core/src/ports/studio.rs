//! SC1 (master plan §4.2): the studio's storage port; SC2 added `FeatureSource`, SC3 the
//! `StudioFinder` and `StudioMethod` ports (book `10M` MC-SR9, `10L` MC-SR3). Later phases extend
//! `StudioStore` only with methods their plans name (SC6: `queue_following_cleanup`). The plate decision at arrival is not here: it runs inside the arrival's own transaction
//! (`Store::arrival_accept`, MC-SR7 §4), and the ledger's inside the exposure's (`StoreTx`).
use crate::{
    Result,
    domain::develop::{AnalysisRendition, LinearFrame, Mask},
    domain::studio::{
        ArmEnd, CleanupDecided, CleanupMark, ContactShadow, PhotoCleanup, Plate, PlateArm, PlateId,
        PlateRegistration, Region, RollerKind, RollerKindDraft, StudioCalibration, StudioCandidate,
        StudioSet,
    },
};

/// MC-SR9 §1: a finder of one kind's things on a photo's analysis rendition and its Subject mask.
/// A change to what a finder finds bumps its `version()` and `DEVELOP_ENGINE_VERSION` (PC-5).
pub trait StudioFinder: Send + Sync {
    /// The id a kind lists (`colour`, `shape`).
    fn id(&self) -> &'static str;
    fn version(&self) -> u32;
    /// Candidates `{region, foot_point, confidence, finders: [id]}` of `kind`, at analysis size.
    fn find(
        &self,
        image: &AnalysisRendition,
        subject: &Mask,
        kind: &RollerKind,
    ) -> Vec<StudioCandidate>;
}

/// What a method sees besides the frame it rebuilds: the photo's analysis rendition and Subject
/// mask (the region is at their size), the plate (MC-SR3: the port keeps its optional plate; the
/// first build always passes `None`, N14), the seed of any noise (MC-ND11 §3: from the caller,
/// the render key) and the surround texture limit (`studio.surround.max_texture`).
pub struct MethodContext<'a> {
    pub analysis: &'a AnalysisRendition,
    pub subject: &'a Mask,
    pub plate: Option<&'a LinearFrame>,
    pub seed: u64,
    pub max_texture: f64,
}

/// MC-SR9 §6: a way to rebuild an accepted region. Tried in the set's order; the first available
/// is recorded `name@version`. A change bumps its `version()` and `DEVELOP_ENGINE_VERSION` (PC-5).
pub trait StudioMethod: Send + Sync {
    fn name(&self) -> &'static str;
    fn version(&self) -> u32;
    fn available(&self, context: &MethodContext<'_>, region: &Region) -> bool;
    /// Rebuilds the pixels of `region` (scaled from analysis size to the frame) and only them.
    fn rebuild(&self, frame: &mut LinearFrame, context: &MethodContext<'_>, region: &Region);
}

/// A point and a compact descriptor in analysis-pixel coordinates.
#[derive(Debug, Clone)]
pub struct RegistrationFeature {
    pub x: f64,
    pub y: f64,
    pub descriptor: [u8; 16],
}

/// MC-SR8 §6: sources stay an ordered list so set marks can join later.
pub trait FeatureSource: Send + Sync {
    fn id(&self) -> &'static str;
    fn version(&self) -> u32;
    fn find(&self, image: &AnalysisRendition, subject: &Mask) -> Vec<RegistrationFeature>;
}

pub trait StudioStore: Send + Sync {
    /// Every set, by id.
    fn studio_sets(&self) -> Result<Vec<StudioSet>>;
    /// The active set; the first time one is needed, the set "Studio" is created active (`now`).
    fn studio_active_set(&self, now: i64) -> Result<StudioSet>;
    /// Renames set `id` (its `rev` moves on); `NotFound` when absent, `InvalidValue` for a blank
    /// name.
    fn studio_set_name(&self, id: i64, name: &str) -> Result<StudioSet>;
    /// Makes set `id` the one active set; `NotFound` when absent.
    fn studio_set_active(&self, id: i64) -> Result<StudioSet>;
    fn studio_set_even_background(&self, id: i64, on: bool) -> Result<StudioSet>;
    fn studio_set_reference_white(&self, id: i64, value: [f64; 3]) -> Result<StudioSet>;
    fn studio_set_outline(&self, id: i64, points: Option<&[[f64; 2]]>) -> Result<StudioSet>;
    fn cleanup_set_evening(&self, photo_id: i64, on: Option<bool>, at: i64) -> Result<()>;
    /// The arm not yet ended in the table (`ended_at` NULL), if any. Whether it is still armed now
    /// is `mechanisms::studio_cleanup::arm_state`'s answer.
    fn plate_arm_open(&self) -> Result<Option<PlateArm>>;
    /// MC-SR7 §1: one arm `(set_id, session_id, now)`. The arm it replaces is ended in the same
    /// transaction: `expired` when it was already 10 minutes old, else `cancel`.
    fn plate_arm(&self, set_id: i64, session_id: i64, now: i64) -> Result<PlateArm>;
    /// Ends the open arm with `by` at `now`; the arm as ended, or `None` when none was open.
    fn plate_arm_end(&self, by: ArmEnd, now: i64) -> Result<Option<PlateArm>>;
    /// The plates of set `set_id`, by id.
    fn plates(&self, set_id: i64) -> Result<Vec<Plate>>;
    fn plate(&self, id: PlateId) -> Result<Option<Plate>>;
    /// The canonical path of the RAW the plate was made from (`plate_sources`).
    fn plate_source(&self, id: PlateId) -> Result<Option<String>>;
    /// The camera key and focal length read from the plate's RAW after its copy (L8).
    fn set_plate_camera(
        &self,
        id: PlateId,
        camera_key: Option<&str>,
        focal_mm: Option<f64>,
    ) -> Result<()>;
    fn registration(&self, photo_id: i64, plate_id: PlateId) -> Result<Option<PlateRegistration>>;
    fn put_registration(&self, row: &PlateRegistration) -> Result<()>;
    /// A newly copied wide plate causes following native photos to register to it.
    fn queue_following_registrations(&self, plate_id: PlateId, at: i64) -> Result<()>;

    // ---- SC3 (MC-SR9; 10L §Domain model)
    /// Set `set_id`'s roller kinds, by id.
    fn roller_kinds(&self, set_id: i64) -> Result<Vec<RollerKind>>;
    fn roller_kind(&self, id: i64) -> Result<Option<RollerKind>>;
    /// A new kind of set `set_id` (`role` roller, `threshold` the draft's or 0.8, `rev` 1). The
    /// draft is checked by the caller.
    fn roller_kind_insert(&self, set_id: i64, draft: &RollerKindDraft) -> Result<RollerKind>;
    /// Replaces kind `id`'s name, height, finders, params and (when given) threshold; `rev` + 1.
    /// `NotFound` when absent.
    fn roller_kind_update(&self, id: i64, draft: &RollerKindDraft) -> Result<RollerKind>;
    /// Removes kind `id`; `NotFound` when absent.
    fn roller_kind_delete(&self, id: i64) -> Result<()>;
    /// Set `set_id`'s method order (checked by the caller); its `rev` moves on. `NotFound` when
    /// absent.
    fn studio_set_methods(&self, set_id: i64, order: &[String]) -> Result<StudioSet>;
    /// Photo `photo_id`'s marks (`photo_cleanup.marks`; none without a row).
    fn cleanup_marks(&self, photo_id: i64) -> Result<Vec<CleanupMark>>;
    /// Appends `mark` to the photo's marks, creating its `photo_cleanup` row (`set_id`, enabled)
    /// when absent; the row's `rev` moves on. The photo's marks after it.
    fn cleanup_mark_add(
        &self,
        photo_id: i64,
        set_id: i64,
        mark: &CleanupMark,
    ) -> Result<Vec<CleanupMark>>;
    /// Removes the photo's mark at `index` (`NotFound` when there is none); `rev` moves on.
    fn cleanup_mark_remove(&self, photo_id: i64, index: usize) -> Result<Vec<CleanupMark>>;
    /// The set the photo's `photo_cleanup` row names, if it has one.
    fn cleanup_set_of(&self, photo_id: i64) -> Result<Option<i64>>;

    // ---- SC4 (MC-SR10; projection L4, L6)
    /// The photo's `photo_cleanup` row, if any.
    fn photo_cleanup(&self, photo_id: i64) -> Result<Option<PhotoCleanup>>;
    /// SC4's interim switch (projection L4; SC6's `cleanup_set_enabled` calls it later): the
    /// photo's row is created (`set_id`, no marks) when absent and its `enabled` set to `on`; the
    /// row's `rev` moves on. Turning it on queues the photo's durable `studio_cleanup` job (at
    /// `at`) unless one is already waiting.
    fn cleanup_enable(&self, photo_id: i64, set_id: i64, on: bool, at: i64) -> Result<()>;
    /// Writes a job's decisions on the photo's row (MC-SR10 §1); `rev` moves on.
    fn cleanup_decided(&self, photo_id: i64, decided: &CleanupDecided, at: i64) -> Result<()>;
    /// MC-SR10 §6 at an output render (projection L6): the audit failed, so the row becomes
    /// `check` with `outside_zone` (the decision file is left as it is).
    fn cleanup_audit_failed(&self, photo_id: i64, at: i64) -> Result<()>;

    // ---- SC6 (MC-SR11 §3, §5; projection L4, L20)
    /// A `studio_cleanup` job (`cause`) for every following row of set `set_id` (not pinned,
    /// clean-up on, native, `main` or `unreviewed`); `without_override`: only the rows whose
    /// evening follows the set's switch. How many rows were reached.
    fn queue_following_cleanup(
        &self,
        set_id: i64,
        cause: &str,
        without_override: bool,
        at: i64,
    ) -> Result<usize>;

    // ---- SC7 (book `10L` MC-SR5; `studio_calibration`)
    /// A new `studio_calibration` revision of set `set_id` (its newest `rev` + 1, 1 for the first)
    /// holding `contact_shadow`.
    fn studio_calibration_add(
        &self,
        set_id: i64,
        contact_shadow: &ContactShadow,
    ) -> Result<StudioCalibration>;
    /// Set `set_id`'s calibration revision `rev`, or its newest when `rev` is `None`; `None` when
    /// there is none.
    fn studio_calibration(
        &self,
        set_id: i64,
        rev: Option<i64>,
    ) -> Result<Option<StudioCalibration>>;
}
