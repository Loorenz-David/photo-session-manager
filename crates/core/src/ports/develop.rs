use crate::{
    Result,
    domain::develop::{CameraBaseline, Look, LookRevision, RecipeLayers, SessionDevelop},
};

/// Recipe facts only. Rendering and per-photo pins join this port in later phases.
pub trait DevelopStore: Send + Sync {
    fn create_look(
        &self,
        name: &str,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<Look>;
    fn save_look(
        &self,
        id: i64,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<LookRevision>;
    fn rename_look(&self, id: i64, name: &str) -> Result<()>;
    fn look(&self, id: i64, rev: Option<i64>) -> Result<Option<Look>>;
    fn put_baseline(&self, baseline: &CameraBaseline, at: i64) -> Result<CameraBaseline>;
    fn baseline(&self, camera_key: &str, rev: Option<i64>) -> Result<Option<CameraBaseline>>;
    fn set_session_layer(
        &self,
        session_id: i64,
        layers: &RecipeLayers,
        at: i64,
    ) -> Result<SessionDevelop>;
    fn session_layer(&self, session_id: i64, rev: Option<i64>) -> Result<Option<SessionDevelop>>;
}
