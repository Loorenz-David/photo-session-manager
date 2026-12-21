//! SC1 (master plan §4.2): the studio's storage port. Later phases add `StudioFinder`,
//! `StudioMethod` and `FeatureSource` here and extend `StudioStore` only with methods their plans
//! name. The plate decision at arrival is not here: it runs inside the arrival's own transaction
//! (`Store::arrival_accept`, MC-SR7 §4), and the ledger's inside the exposure's (`StoreTx`).
use crate::{
    Result,
    domain::studio::{ArmEnd, Plate, PlateArm, PlateId, StudioSet},
};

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
}
