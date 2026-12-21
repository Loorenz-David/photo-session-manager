//! SC1 (master plan §4.6; book `10M` MC-SR7): the wiring of `StudioService` over the app's store,
//! and the durable `plate_copy` job: a plate's RAW is copied into app storage
//! (`plates/<set_id>/<plate_id>.<ext>`, temp + rename, hash checked; skipped when the copy is
//! already there) and its camera key and focal length are read from the engine's `raw_info`, best
//! effort (projection L4, L8). The plate diversion itself sits in the arrival's transaction
//! (`SqliteStore::arrival_insert`) and in the capture ledger.
use std::sync::Arc;

use psm_core::{
    Error, Result,
    domain::editing::Job,
    mechanisms::develop::camera_key,
    ports::{develop::DevelopEngine, studio::StudioStore},
    services::studio::StudioService,
};
use psm_infra::{jobs::JobHandler, media_store::PlateFiles, sqlite::store::SqliteStore};

use crate::{App, AppHandles};

/// The studio service over an App's store, events and clock.
pub fn service_of(
    store: Arc<SqliteStore>,
    events: Arc<crate::EventHub>,
    clock: Arc<dyn psm_core::ports::clock::Clock>,
) -> StudioService {
    StudioService::new(store.clone(), store, events, clock)
}

/// The studio service of the App behind a phone request.
pub fn service(h: &AppHandles) -> StudioService {
    service_of(h.store.clone(), h.events.clone(), h.clock.clone())
}

/// The studio service of `app` (the Mac's commands).
pub fn service_of_app(app: &App) -> StudioService {
    service_of(app.store.clone(), app.events.clone(), app.clock.clone())
}

/// `plate_copy` (target = the plate id).
pub struct PlateCopyJob {
    pub studio: Arc<dyn StudioStore>,
    pub files: PlateFiles,
    pub engine: Arc<dyn DevelopEngine>,
}

impl JobHandler for PlateCopyJob {
    fn run(&self, job: &Job, _: i64) -> Result<()> {
        let id: i64 = job
            .target
            .parse()
            .map_err(|_| Error::InvalidData(format!("plate_copy target {}", job.target)))?;
        let plate = self
            .studio
            .plate(id)?
            .ok_or_else(|| Error::NotFound(format!("plate {id}")))?;
        let source = self
            .studio
            .plate_source(id)?
            .ok_or_else(|| Error::NotFound(format!("plate {id} source")))?;
        let (target, written) =
            self.files
                .copy_in(std::path::Path::new(&source), &plate.file, &plate.raw_hash)?;
        tracing::info!(
            target: "psm::studio",
            "plate.copied plate={id} written={written} file={}",
            plate.file
        );
        if plate.camera_key.is_none() {
            match self.engine.raw_info(&target) {
                Ok(info) => self.studio.set_plate_camera(
                    id,
                    Some(&camera_key(info.make.as_deref(), info.model.as_deref())),
                    info.f35,
                )?,
                Err(error) => {
                    tracing::info!(target: "psm::studio", %error, "plate.raw_info_unavailable plate={id}");
                }
            }
        }
        Ok(())
    }
}
