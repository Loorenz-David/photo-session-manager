//! SC1 (master plan §4.6; book `10M` MC-SR7): the wiring of `StudioService` over the app's store,
//! and the durable `plate_copy` job: a plate's RAW is copied into app storage
//! (`plates/<set_id>/<plate_id>.<ext>`, temp + rename, hash checked; skipped when the copy is
//! already there) and its camera key and focal length are read from the engine's `raw_info`, best
//! effort (projection L4, L8). The plate diversion itself sits in the arrival's transaction
//! (`SqliteStore::arrival_insert`) and in the capture ledger. SC3 (MC-SR9): the build's finders
//! and methods lists, and a kind's merged candidates on a photo's analysis rendition.
use std::sync::Arc;

use psm_core::{
    Error, Result,
    domain::{
        develop::{AnalysisRendition, Mask},
        editing::Job,
        studio::{RollerKind, StudioCandidate},
    },
    mechanisms::{
        develop::{analysis_key, camera_key, hash12},
        studio_cleanup::merge_candidates,
    },
    ports::{
        develop::{Analysis, DevelopEngine, DevelopStore},
        store::Store,
        studio::{FeatureSource, StudioFinder, StudioMethod, StudioStore},
    },
    services::studio::StudioService,
};
use psm_infra::{
    imaging::studio::{
        features::LooseFeatures,
        finders::{ColourFinder, ShapeFinder},
        methods::SurroundMethod,
        register::register,
    },
    paths::AppPaths,
    settings_file::Settings,
};
use psm_infra::{jobs::JobHandler, media_store::PlateFiles, sqlite::store::SqliteStore};

use crate::{App, AppHandles};

/// SC3 (MC-SR9 §1): the build's finders (`location` is the gate, not a finder).
pub fn finders() -> Vec<Box<dyn StudioFinder>> {
    vec![Box::new(ColourFinder), Box::new(ShapeFinder)]
}

/// SC3 (MC-SR9 §6, N14): the build's methods (no plate method: `plate` is reserved).
pub fn methods() -> Vec<Box<dyn StudioMethod>> {
    vec![Box::new(SurroundMethod)]
}

/// SC3 (MC-SR9 §1–§2): the candidates of `kind` from each finder it lists (in its order, except
/// `location`), merged.
pub fn candidates(
    image: &AnalysisRendition,
    subject: &Mask,
    kind: &RollerKind,
) -> Vec<StudioCandidate> {
    let finders = finders();
    let found = kind
        .finders
        .iter()
        .filter_map(|id| finders.iter().find(|f| f.id() == id))
        .flat_map(|finder| finder.find(image, subject, kind))
        .collect();
    merge_candidates(found)
}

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

/// One durable `studio_cleanup` job's registration step (SC2). Later phases append decisions.
pub fn register_photo(
    store: &SqliteStore,
    paths: &AppPaths,
    engine: Arc<dyn DevelopEngine>,
    analysis: Arc<dyn Analysis>,
    photo_id: i64,
    now: i64,
) -> Result<()> {
    let develop = store
        .photo_develop(photo_id)?
        .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))?;
    if develop.source != psm_core::domain::develop::DevelopSource::Native {
        return Ok(());
    }
    let set = store.studio_active_set(now)?;
    let plates = store.plates(set.id)?;
    let Some(id) = psm_core::mechanisms::studio_cleanup::current_plate(&plates) else {
        return Ok(());
    };
    let plate = plates
        .into_iter()
        .find(|plate| plate.id == id)
        .ok_or_else(|| Error::NotFound(format!("plate {id}")))?;
    let photo = Store::photo(store, photo_id)?;
    let photo_key = develop
        .analysis_key
        .as_deref()
        .ok_or_else(|| Error::InvalidData("analysis key is missing".into()))?;
    let plate_raw = PlateFiles(paths.clone()).path(&plate.file);
    let info = engine.raw_info(&plate_raw)?;
    let identity = engine.identity()?;
    let (w, h) = info.preview_size();
    let plate_key = analysis_key(&plate.raw_hash, &identity, [w, h]);
    let settings = Settings::open(paths)?;
    let thresholds = &settings.studio.registration;
    let sources: Vec<Box<dyn FeatureSource>> = vec![Box::new(LooseFeatures)];
    let versions: Vec<_> = sources.iter().map(|s| (s.id(), s.version())).collect();
    let key = format!(
        "{plate_key}:{photo_key}:{}:{}",
        serde_json::to_string(&versions).map_err(|e| Error::InvalidData(e.to_string()))?,
        serde_json::to_string(thresholds).map_err(|e| Error::InvalidData(e.to_string()))?
    );
    if store
        .registration(photo_id, id)?
        .is_some_and(|row| row.key == key)
    {
        return Ok(());
    }
    let files = PlateFiles(paths.clone());
    let (plate_image, plate_mask) = match files.read_analysis(&plate, hash12(&plate_key))? {
        Some(pair) => pair,
        None => {
            let image = analysis.rendition(&plate_raw)?;
            let mask = analysis.subject_mask(&image)?;
            files.write_analysis(&plate, hash12(&plate_key), &image, &mask)?;
            (image, mask)
        }
    };
    let photo_image = analysis.rendition(std::path::Path::new(&photo.raw_path))?;
    let photo_mask = analysis.subject_mask(&photo_image)?;
    let fit = register(
        &sources,
        (&plate_image, &plate_mask),
        (&photo_image, &photo_mask),
        &plate_key,
        photo_key,
        thresholds,
    );
    store.put_registration(&psm_core::domain::studio::PlateRegistration {
        photo_id,
        plate_id: id,
        key,
        outcome: fit.outcome,
        inliers: fit.inliers,
        matches: fit.matches,
        at: now,
    })
}

/// `plate_copy` (target = the plate id).
pub struct PlateCopyJob {
    pub studio: Arc<dyn StudioStore>,
    pub files: PlateFiles,
    pub engine: Arc<dyn DevelopEngine>,
    pub develop: Arc<crate::develop::DevelopRuntime>,
}

impl JobHandler for PlateCopyJob {
    fn run(&self, job: &Job, now: i64) -> Result<()> {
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
        // The plate uses the same neutral rendition and Subject-mask contract as a photo.
        // SC1 can run with no engine; in that case registration will make these on demand.
        if let (Ok(info), Ok(identity)) = (self.engine.raw_info(&target), self.engine.identity()) {
            let (w, h) = info.preview_size();
            let key = analysis_key(&plate.raw_hash, &identity, [w, h]);
            if self.files.read_analysis(&plate, hash12(&key))?.is_none() {
                let analysis = self.develop.analysis();
                let rendition = analysis.rendition(&target)?;
                let mask = analysis.subject_mask(&rendition)?;
                self.files
                    .write_analysis(&plate, hash12(&key), &rendition, &mask)?;
            }
        }
        // A new wide plate causes only following native photos to be registered to it.
        self.studio.queue_following_registrations(id, now)?;
        Ok(())
    }
}
