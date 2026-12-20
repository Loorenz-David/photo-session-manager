//! `DevelopService` (master plan §4.3): the photo's develop row (PC-1), its resolve (MC-ND9 §4)
//! and, in NE4, the shadow previews of book `10K` migration step 1 (PC-2, MC-ND10 §2, §4): a
//! native preview and thumbnail made in the background beside Capture One's, named by the photo
//! row and its render key. Capture One still makes the photo's preview, master and outputs.
use crate::{
    Error, Result,
    domain::develop::{
        DevelopResolve, DevelopSource, DevelopView, Finished, LanePurpose, PhotoDevelop, PinState,
        RecipeLayers, RenderPurpose, RenderSpec, ResolvedRecipe,
    },
    events::AppEvent,
    mechanisms::develop::{
        analysis_key, camera_key, canonical_bytes, hash12, render_key, resolve, resolved_hash,
    },
    ports::{
        clock::Clock,
        develop::{DevelopEngine, DevelopStore, NativePreviewStore},
        events::EventSink,
        images::uid12,
        store::Store,
    },
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

/// The `develop_native` row's retry code while the photo's RAW hash is not computed yet (NE4
/// projection L5): the analysis key needs it, so the row waits for the hash job.
pub const HASH_PENDING: &str = "hash_pending";
/// A shadow preview is never cleaned up in NE4 (MC-ND10 §1: the clean-up part of the key).
const CLEANUP_OFF: &str = "off";

/// What a `develop_native` row does when it starts (MC-ND15 §3: it reads the photo's current
/// state then).
#[derive(Debug, Clone, PartialEq)]
pub enum ShadowStart {
    /// Render this spec; `generation` is the row's `adjusted_gen` read now (projection L1).
    Render {
        spec: Box<RenderSpec>,
        generation: i64,
    },
    /// Nothing to render (the switch is off, the photo is gone, or a pinned row has no recipe):
    /// the job row ends `done` without an engine call (projection L16).
    Nothing,
    /// Not yet: the job row is retried by the runner's backoff with this code.
    Wait(&'static str),
}

pub struct DevelopService {
    store: Arc<dyn Store>,
    develop: Arc<dyn DevelopStore>,
    engine: Arc<dyn DevelopEngine>,
    files: Arc<dyn NativePreviewStore>,
    events: Arc<dyn EventSink>,
    clock: Arc<dyn Clock>,
    /// `development.shadow_previews`; a simple settings save sets it (projection L9).
    shadow_previews: AtomicBool,
}

impl DevelopService {
    pub fn new(
        store: Arc<dyn Store>,
        develop: Arc<dyn DevelopStore>,
        engine: Arc<dyn DevelopEngine>,
        files: Arc<dyn NativePreviewStore>,
        events: Arc<dyn EventSink>,
        clock: Arc<dyn Clock>,
        shadow_previews: bool,
    ) -> Self {
        Self {
            store,
            develop,
            engine,
            files,
            events,
            clock,
            shadow_previews: AtomicBool::new(shadow_previews),
        }
    }

    /// `development.shadow_previews` saved without an App rebuild (MC-ND15 §5, projection L9).
    pub fn set_shadow_previews(&self, on: bool) {
        self.shadow_previews.store(on, Ordering::SeqCst);
    }

    pub fn shadow_previews(&self) -> bool {
        self.shadow_previews.load(Ordering::SeqCst)
    }

    /// PC-2 with projection L12: a background native preview is queued only while the switch is
    /// on and an engine is bound (Health `engine` says when there is none).
    pub fn queues_shadow(&self) -> bool {
        self.shadow_previews() && self.engine.identity().is_ok()
    }

    /// PC-1: the photo's develop row; a photo made before NE4 gets it on this first read.
    pub fn get(&self, photo_id: i64) -> Result<PhotoDevelop> {
        self.develop
            .photo_develop_or_create(photo_id, self.clock.now_ms())
    }

    /// NE5 (`develop_get`; 10K §Design 3, MC-ND10 §2, §4): the photo's source and both Adjusted
    /// previews. The native one only when `rendered_gen = adjusted_gen` and its file is recorded,
    /// so an old native image is never offered as current.
    pub fn view(&self, photo_id: i64) -> Result<DevelopView> {
        let photo = self.store.photo(photo_id)?;
        let row = self.get(photo_id)?;
        let stale = row.adjusted_gen > row.rendered_gen;
        let current = if stale { None } else { row.preview_path };
        let render12 = match (&current, row.render_key.as_deref()) {
            (Some(_), Some(key)) => Some(hash12(key).to_string()),
            _ => None,
        };
        Ok(DevelopView {
            photo_id,
            source: row.source,
            native_preview: current,
            capture_one_preview: photo.adjusted_preview_path,
            render12,
            stale,
        })
    }

    /// MC-ND9 §4, PC-2 (projection L3, L4, L11): resolves the photo with its camera's newest
    /// baseline, its session's newest layer (no look before NE6) and the current engine. When the
    /// render key changed (a first resolve counts), the recipe is stored with `adjusted_gen += 1`
    /// and, while shadow previews are on and the photo is Capture One's, one `develop_native` row
    /// at `background` in the same transaction. A pinned row is left as it is.
    pub fn resolve(&self, photo_id: i64) -> Result<PhotoDevelop> {
        self.resolve_with(photo_id, true)
    }

    fn resolve_with(&self, photo_id: i64, queue: bool) -> Result<PhotoDevelop> {
        let row = self.get(photo_id)?;
        if row.pin_state == PinState::Pinned {
            return Ok(row);
        }
        let photo = self.store.photo(photo_id)?;
        let raw_hash = photo
            .raw_hash
            .clone()
            .ok_or_else(|| Error::NotFound(format!("{HASH_PENDING}: photo {photo_id}")))?;
        let identity = self.engine.identity()?;
        let now = self.clock.now_ms();
        let info = match row.raw_info.clone() {
            Some(info) => info,
            None => {
                let info = self.engine.raw_info(Path::new(&photo.raw_path))?;
                self.develop.set_develop_raw_info(photo_id, &info, now)?;
                info
            }
        };
        let camera = camera_key(info.make.as_deref(), info.model.as_deref());
        // MC-ND8 §7–§8: an unknown camera matches no baseline.
        let baseline = if camera == "UNKNOWN" {
            None
        } else {
            self.develop.baseline(&camera, None)?
        };
        let session = self.develop.session_layer(photo.session_id, None)?;
        let session_layers = session
            .as_ref()
            .map(|s| s.overrides.clone())
            .unwrap_or_default();
        let (width, height) = info.preview_size();
        let analysis = analysis_key(&raw_hash, &identity, [width, height]);
        let recipe = resolve(
            &camera,
            baseline.as_ref(),
            [&RecipeLayers::default(), &session_layers, &row.overrides],
            None,
            identity.clone(),
            analysis.clone(),
        );
        let hash = resolved_hash(&recipe)?;
        let key = render_key(&hash, CLEANUP_OFF, RenderPurpose::Preview);
        if row.render_key.as_deref() == Some(key.as_str()) {
            return Ok(row);
        }
        let resolved_json = String::from_utf8(canonical_bytes(&recipe)?)
            .map_err(|e| Error::InvalidData(e.to_string()))?;
        let engine =
            serde_json::to_string(&identity).map_err(|e| Error::InvalidData(e.to_string()))?;
        let queue = queue && self.shadow_previews() && row.source == DevelopSource::CaptureOne;
        self.develop.store_develop_resolve(
            photo_id,
            &DevelopResolve {
                baseline_rev: baseline.map(|b| b.rev),
                session_rev: session.map(|s| s.rev),
                engine,
                resolved_json,
                resolved_hash: hash,
                analysis_key: analysis,
                render_key: key,
            },
            queue,
            now,
        )
    }

    /// The `develop_native` row's source (projection L1, L4, L5, L16): the photo's current
    /// state when the row starts; one `raw_info` at the first resolve, then cached.
    pub fn shadow_start(&self, photo_id: i64) -> Result<ShadowStart> {
        if !self.shadow_previews() {
            return Ok(ShadowStart::Nothing);
        }
        let photo = match self.store.photo(photo_id) {
            Ok(photo) => photo,
            Err(Error::NotFound(_)) => return Ok(ShadowStart::Nothing),
            Err(error) => return Err(error),
        };
        if photo.raw_hash.is_none() {
            return Ok(ShadowStart::Wait(HASH_PENDING));
        }
        let row = self.resolve_with(photo_id, false)?;
        let Some(json) = row.resolved_json.as_deref() else {
            return Ok(ShadowStart::Nothing);
        };
        let recipe: ResolvedRecipe =
            serde_json::from_str(json).map_err(|e| Error::InvalidData(e.to_string()))?;
        Ok(ShadowStart::Render {
            spec: Box::new(RenderSpec {
                raw: PathBuf::from(&photo.raw_path),
                recipe,
                studio_cleanup: CLEANUP_OFF.into(),
                purpose: RenderPurpose::Preview,
            }),
            generation: row.adjusted_gen,
        })
    }

    /// The `develop_native` row's sink (projection L1, L2, L7; MC-ND10 §2, 10F rule 2): pixels
    /// rendered from `render_key` become `native-<uid12>-<render12>.jpg` and its thumbnail only
    /// while that key is still the row's; then the paths and `rendered_gen = max(rendered_gen,
    /// generation)` are committed, the row's previous files deleted (when their names differ)
    /// and `DevelopChanged` emitted. A stale result writes nothing.
    pub fn shadow_finished(
        &self,
        photo_id: i64,
        render_key: &str,
        generation: i64,
        finished: Finished,
    ) -> Result<()> {
        let Some(row) = self.develop.photo_develop(photo_id)? else {
            return Ok(());
        };
        if row.render_key.as_deref() != Some(render_key) {
            tracing::debug!(photo_id, "stale native preview discarded");
            return Ok(());
        }
        let photo = match self.store.photo(photo_id) {
            Ok(photo) => photo,
            Err(Error::NotFound(_)) => return Ok(()),
            Err(error) => return Err(error),
        };
        let (preview, thumbnail) = self.files.write(
            &photo.raw_path,
            &uid12(&photo.uid),
            hash12(render_key),
            &finished,
        )?;
        let (new_preview, new_thumbnail) = (
            preview.to_string_lossy().into_owned(),
            thumbnail.to_string_lossy().into_owned(),
        );
        let committed = self.develop.commit_native_preview(
            photo_id,
            render_key,
            generation,
            &new_preview,
            &new_thumbnail,
            self.clock.now_ms(),
        )?;
        let Some((old_preview, old_thumbnail)) = committed else {
            // The key moved while the files were written: they are nobody's (MC-ND15 §2).
            for path in [&preview, &thumbnail] {
                self.files.remove(path)?;
            }
            return Ok(());
        };
        for old in [old_preview, old_thumbnail].into_iter().flatten() {
            if old != new_preview
                && old != new_thumbnail
                && let Err(error) = self.files.remove(Path::new(&old))
            {
                tracing::warn!(photo_id, %error, "previous native preview not removed");
            }
        }
        self.events.emit(AppEvent::DevelopChanged { photo_id });
        Ok(())
    }

    /// Projection L12, L14 (beside `PreviewService::check_missing_files`): with the switch on and
    /// an engine bound, one `develop_native` row for every row whose native preview or thumbnail
    /// file is missing (not pinned, RAW present, session not cleared, none already waiting).
    /// Returns how many rows it queued.
    pub fn check_missing_previews(&self) -> Result<usize> {
        if !self.queues_shadow() {
            return Ok(0);
        }
        let now = self.clock.now_ms();
        let mut queued = 0;
        for (photo_id, preview, thumbnail) in self.develop.native_preview_rows()? {
            let missing = !Path::new(&preview).is_file()
                || thumbnail
                    .as_deref()
                    .is_none_or(|path| !Path::new(path).is_file());
            if missing {
                self.develop.enqueue_develop_job(
                    "develop_native",
                    photo_id,
                    LanePurpose::Background,
                    0,
                    now,
                )?;
                queued += 1;
            }
        }
        if queued > 0 {
            tracing::info!(queued, "native previews missing at start: queued again");
        }
        Ok(queued)
    }
}
