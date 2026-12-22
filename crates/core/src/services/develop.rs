//! `DevelopService` (master plan §4.3): the photo's develop row (PC-1), its resolve (MC-ND9 §4)
//! and, in NE4, the shadow previews of book `10K` migration step 1 (PC-2, MC-ND10 §2, §4): a
//! native preview and thumbnail made in the background beside Capture One's, named by the photo
//! row and its render key. Capture One still makes the photo's preview, master and outputs.
//!
//! NE6 (book `10M` MC-ND9 §1–§4, §6): which photo follows which change. The person's actions
//! (write the photo layer, Back to look, the look picker, Re-develop, Copy to selected) apply one
//! cell of MC-ND9 §2's table in one transaction each and record one undo step; a saved look,
//! baseline or session revision re-resolves the photos it reaches (§3), one photo per
//! transaction, never failing the save (projection L1, L2); a publish confirmation pins the
//! photos of its frozen lists inside its own transaction without an engine call.
//!
//! NE8 (book `10K` §What the photographer gets 2, NS7; `10M` MC-ND9 §2, MC-ND10 §2, MC-ND15 §6):
//! what the Look section calls. The editor's view (look and where it came from, the controls per
//! layer), adjust with one undo step per gesture, the actions on several photos as one step,
//! Save as look, the session layer's changes, and the recipe of an unsaved interactive change.
//! Nothing here waits for a render.
//!
//! NE13 (book `10M` MC-ND9 §5, MC-ND10 §1–§3; master plan PC-4): the one generation reader every
//! "is this output or link stale" asks (`generations`), and what a native output render starts
//! from (`output_start`: the photo's current state, its output render key).
//!
//! NE10 (book `10K` §Design 4, MC-ND7; `10M` MC-ND8 §1, §4, MC-ND17): the writes of Settings ›
//! Looks (each a new revision or a field of the look, then `looks_changed`; a new revision
//! reaches the photos following the look as any other), the reference photo's renderings
//! (Before = the camera baseline only; After = the look's newest revision) and Match to
//! reference.
use crate::{
    Error, Result,
    domain::{
        composition::{EditorGeometry, Fingerprint, Frame, FrameSource, NativeFrame},
        develop::{
            CameraBaseline, DevelopControlValue, DevelopControlsView, DevelopLookView,
            DevelopSource, DevelopState, DevelopView, Finished, LanePurpose, Layer, LayerName,
            LookId, LookOrigin, LookRevision, PhotoDevelop, PinState, Pins, RawInfo, RecipeLayers,
            RenderPurpose, RenderSpec, ResolvedRecipe, SessionDevelop,
        },
        photo::{Classification, Photo},
        studio::{CleanupInputs, CleanupPreset},
    },
    events::AppEvent,
    mechanisms::develop::{
        CONTROLS, LayerChange, Origin, OverridesChange, PinChange, PinEvent, analysis_key,
        camera_key, canonical_bytes, counters_for, hash12, next_pin_state, reaches, render_key,
        resolve, resolved_hash, spec_render_key, validate_layer,
    },
    mechanisms::studio_cleanup::applies_to,
    ports::{
        clock::Clock,
        develop::{
            DevelopEngine, DevelopLane, DevelopScope, DevelopStore, MatchFit, NativePreviewStore,
        },
        events::EventSink,
        images::uid12,
        store::{Store, StoreTx},
    },
    services::{
        history::{CleanupStepState, DevelopChange, DevelopHook, History, Step, StepKind},
        looks::{ApprovedPicture, LookView, LooksService, MatchedState},
    },
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

/// NE20 (book `10M` MC-ND14 §5, `10K` §Migration step 5; plan A4): Capture One is in the app's
/// path while the setting is `capture_one` or some photo that is not pinned is Capture
/// One-sourced. While it is not, nothing at start-up, in a session switch, arrival, colour tag,
/// export or publish calls the editing provider.
pub fn editing_needed(setting_source: DevelopSource, unpinned_capture_one_photos: bool) -> bool {
    setting_source == DevelopSource::CaptureOne || unpinned_capture_one_photos
}

/// The `develop_native` row's retry code while the photo's RAW hash is not computed yet (NE4
/// projection L5): the analysis key needs it, so the row waits for the hash job.
pub const HASH_PENDING: &str = "hash_pending";
/// MC-ND10 §1: the clean-up part of a render key when clean-up does not apply (a Capture One
/// photo's shadow preview, Match to reference, a photo without decisions).
pub const CLEANUP_OFF: &str = "off";

/// SC4 (MC-ND10 §1, MC-SR11 §1 with projection L4, L5): the effective clean-up of a photo — the
/// decisions' result hash when clean-up applies to it (SC6: `applies_to`: native, `main` or
/// `unreviewed`, its `photo_cleanup` row enabled) and the audit did not drop it; else `"off"`.
/// So a reclassification changes the render key (MC-SR11 §2).
fn effective_cleanup_in(tx: &dyn StoreTx, row: &PhotoDevelop) -> Result<String> {
    if row.source != DevelopSource::Native {
        return Ok(CLEANUP_OFF.into());
    }
    let Some(cleanup) = tx.photo_cleanup(row.photo_id)? else {
        return Ok(CLEANUP_OFF.into());
    };
    let classification = tx.photo(row.photo_id)?.classification;
    if !applies_to(
        row.source,
        classification,
        cleanup.enabled,
        &CleanupPreset::default(),
    )
    .applies
    {
        return Ok(CLEANUP_OFF.into());
    }
    Ok(cleanup
        .effective()
        .map(str::to_owned)
        .unwrap_or_else(|| CLEANUP_OFF.into()))
}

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

/// PC-4 (MC-ND9 §4–§5): a photo's generations, read from its develop row for a native photo and
/// from its RAW's `raw_state` for a Capture One photo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Generations {
    pub adjusted: i64,
    pub rendered: i64,
    pub retouch: i64,
}

/// NE13 (MC-ND10 §1, §3; MC-ND15 §3): what a native output render starts from, read when it
/// starts: the spec at purpose `output` (SC4: with the effective clean-up), its output
/// render key (the file name's `h<render12>`) and the photo's `adjusted` generation then.
#[derive(Debug, Clone, PartialEq)]
pub struct OutputStart {
    pub spec: RenderSpec,
    pub render_key: String,
    pub adjusted: i64,
}

/// Which revision of one layer a resolve uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rev {
    /// The newest revision now.
    Current,
    /// This stored revision (`None`: the layer is not applied).
    Pinned(Option<i64>),
}

impl Rev {
    fn of(change: PinChange, stored: Option<i64>) -> Self {
        match change {
            PinChange::Current => Self::Current,
            PinChange::Unchanged => Self::Pinned(stored),
        }
    }
}

/// What a recorded person's action changed (for its undo step and its events).
struct Done {
    session_id: i64,
    before: DevelopState,
    after: DevelopState,
    session_touched: bool,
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
    /// NE6 (projection L5): `development.main_look` and `condition_look`, set at build and on
    /// each settings save.
    looks: Mutex<(Option<LookId>, Option<LookId>)>,
    /// NE6 (projection L4): every person's action records its undo step here.
    history: Arc<History>,
    /// NE12 (MC-ND14 §1, §5): `development.source`, set at build and on each settings save.
    source: Mutex<DevelopSource>,
    readiness: Mutex<Option<Arc<crate::services::readiness::ReadinessService>>>,
    /// NE18 (projection L14): the one chart measurement waiting for confirmation in this
    /// process; a new measure replaces it, a successful confirm consumes it.
    chart_pending: Mutex<Option<PendingChart>>,
}

/// NE18: what `chart_confirm` writes for a measurement's token (MC-ND16 §A.5).
#[derive(Debug, Clone)]
struct PendingChart {
    token: String,
    camera_key: String,
    edition: String,
    matrix: [[f64; 3]; 3],
    mean: f64,
    max: f64,
}

impl DevelopService {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        store: Arc<dyn Store>,
        develop: Arc<dyn DevelopStore>,
        engine: Arc<dyn DevelopEngine>,
        files: Arc<dyn NativePreviewStore>,
        events: Arc<dyn EventSink>,
        clock: Arc<dyn Clock>,
        settings: crate::domain::develop::DevelopSettings,
        history: Arc<History>,
    ) -> Self {
        let service = Self {
            store,
            develop,
            engine,
            files,
            events,
            clock,
            shadow_previews: AtomicBool::new(settings.shadow_previews),
            looks: Mutex::new((None, None)),
            history,
            source: Mutex::new(settings.source),
            readiness: Mutex::new(None),
            chart_pending: Mutex::new(None),
        };
        service.set_settings(&settings);
        service
    }

    pub fn set_readiness(&self, readiness: Arc<crate::services::readiness::ReadinessService>) {
        *self.readiness.lock().unwrap() = Some(readiness);
    }

    /// `development.shadow_previews` saved without an App rebuild (MC-ND15 §5, projection L9).
    pub fn set_shadow_previews(&self, on: bool) {
        self.shadow_previews.store(on, Ordering::SeqCst);
    }

    /// NE6 (projection L5, L6): the saved `development` settings, without an App rebuild: the
    /// shadow switch, and the main and condition looks (the main look also stamps every new
    /// photo row that is not a copy, in the transaction that creates it).
    pub fn set_settings(&self, settings: &crate::domain::develop::DevelopSettings) {
        self.set_shadow_previews(settings.shadow_previews);
        *self.looks.lock().unwrap_or_else(|p| p.into_inner()) =
            (settings.main_look, settings.condition_look);
        self.develop.set_new_photo_look(settings.main_look);
        // NE12 (MC-ND14 §1, projection L4): new sessions and Unassigned arrivals take it.
        *self.source.lock().unwrap_or_else(|p| p.into_inner()) = settings.source;
        self.develop.set_new_session_source(settings.source);
    }

    /// NE12: whether the photo is natively developed (a photo without a develop row is Capture
    /// One's).
    pub fn is_native(&self, photo_id: i64) -> bool {
        self.develop
            .photo_develop(photo_id)
            .ok()
            .flatten()
            .is_some_and(|row| row.source == DevelopSource::Native)
    }

    /// NE12: `development.source` as last saved.
    pub fn source(&self) -> DevelopSource {
        *self.source.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// NE12 (MC-ND14 §5, projection L7): whether Health shows Capture One. NE20 (A4): the same
    /// predicate as [`editing_needed`], one rule.
    pub fn capture_one_shown(&self) -> bool {
        self.editing_needed()
    }

    /// NE20 (MC-ND14 §5, 10K §Migration step 5): whether Capture One is in the app's path now,
    /// read from the saved setting and the photos (a count that cannot be read keeps it in).
    pub fn editing_needed(&self) -> bool {
        editing_needed(self.source(), self.unpinned_capture_one())
    }

    /// NE20 (plan A7): a session's stored development source (`capture_one` when unreadable).
    pub fn session_source(&self, session_id: i64) -> DevelopSource {
        self.develop
            .session_source(session_id)
            .unwrap_or(DevelopSource::CaptureOne)
    }

    /// Whether some photo that is not pinned is Capture One-sourced (`true` when unreadable).
    pub fn unpinned_capture_one(&self) -> bool {
        self.develop
            .unpinned_capture_one_exists()
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "capture one photos not counted");
                true
            })
    }

    /// Settings' `(main_look, condition_look)` (MC-ND9 §1).
    pub fn looks(&self) -> (Option<LookId>, Option<LookId>) {
        *self.looks.lock().unwrap_or_else(|p| p.into_inner())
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
    /// NE6 (projection L21, backlog NE5 note 2): reading never creates the row; a photo without
    /// one reads as Capture One's with no native preview.
    pub fn view(&self, photo_id: i64) -> Result<DevelopView> {
        let photo = self.store.photo(photo_id)?;
        // NE12 (projection L2): Capture One's own file, never the native one the read model
        // serves as a native photo's Adjusted preview.
        let capture_one_preview = self.develop.capture_one_preview(photo_id)?;
        let Some(row) = self.develop.photo_develop(photo_id)? else {
            return Ok(DevelopView {
                photo_id,
                source: DevelopSource::CaptureOne,
                native_preview: None,
                capture_one_preview,
                render12: None,
                stale: false,
                look: None,
                by_hand: false,
                pin_state: PinState::Following,
                controls: DevelopControlsView::default(),
            });
        };
        let look = self.look_view(&photo, row.look_id)?;
        let controls = controls_view(&row)?;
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
            capture_one_preview,
            render12,
            stale,
            look,
            by_hand: row.by_hand,
            pin_state: row.pin_state,
            controls,
        })
    }

    /// NE8 Task 1 (MC-ND9 §1): the photo's look and where it came from, derived when read: the
    /// look of the template shot the photo sits in (the effective template, a rule's change
    /// included) → `template_shot`; Settings' condition look on a Condition photo →
    /// `settings_condition`; Settings' main look → `settings_main`; anything else was picked.
    /// A look that no longer exists reads as none (NE6 projection L23).
    fn look_view(&self, photo: &Photo, look_id: Option<LookId>) -> Result<Option<DevelopLookView>> {
        let Some(id) = look_id else {
            return Ok(None);
        };
        let Some(look) = self.develop.look(id, None)? else {
            return Ok(None);
        };
        let slot = self
            .store
            .photo_place_row(photo.id)?
            .filter(|row| !row.released)
            .and_then(|row| row.slot);
        let shot = match slot {
            Some(slot) => crate::services::template_placement::session_view_at(
                self.store.as_ref(),
                self.clock.now_ms(),
                photo.session_id,
            )?
            .containers
            .into_iter()
            .find(|c| c.final_no == slot && c.presets.look == Some(id)),
            None => None,
        };
        let (main, condition) = self.looks();
        let (origin, shot_name) = match shot {
            Some(container) => (LookOrigin::TemplateShot, container.name),
            None if photo.classification == Classification::Condition && condition == Some(id) => {
                (LookOrigin::SettingsCondition, None)
            }
            None if main == Some(id) => (LookOrigin::SettingsMain, None),
            None => (LookOrigin::Picked, None),
        };
        Ok(Some(DevelopLookView {
            id,
            name: look.name,
            origin,
            shot_name,
        }))
    }

    /// MC-ND9 §4, PC-2 (NE4 projection L3, L4, L11; NE6 §3, §6): resolves the photo on what its
    /// pin state follows: a `following` photo on its camera's newest baseline, its look's newest
    /// revision and its session's newest layer; a `look_pinned` one on its pinned look revision; a
    /// `pinned` photo is left as it is (its stored recipe is the authority), unless it was never
    /// resolved, when it resolves on its pins (projection L2). Always on the current engine. When
    /// the render key changed (a first resolve counts) `adjusted_gen += 1` and, while shadow
    /// previews are on and the photo is Capture One's, one `develop_native` row at `background`,
    /// in the same transaction. Every resolve records the revisions it used.
    pub fn resolve(&self, photo_id: i64) -> Result<PhotoDevelop> {
        self.resolve_with(photo_id, true)
    }

    fn resolve_with(&self, photo_id: i64, queue: bool) -> Result<PhotoDevelop> {
        let row = self.get(photo_id)?;
        if row.pin_state == PinState::Pinned && row.resolved_json.is_some() {
            return self.rekey_pinned(photo_id, queue);
        }
        self.cache_raw_info(&row)?;
        let queue = Queue {
            shadow: queue && self.shadow_previews(),
            native: queue,
        };
        let at = self.clock.now_ms();
        // As NE4: an automatic resolve emits nothing; the window hears of the photo when its
        // native preview lands (`shadow_finished`).
        self.store.transaction(&mut |tx| {
            let photo = tx.photo(photo_id)?;
            let Some(before) = tx.photo_develop(photo_id)? else {
                return Err(Error::NotFound(format!("develop row of photo {photo_id}")));
            };
            let Some(after) = automatic_state_in(tx, self.engine.as_ref(), &photo, &before)? else {
                return Ok(());
            };
            commit_in(tx, &photo, &before, &after, Origin::Automatic, queue, at)?;
            Ok(())
        })?;
        self.get(photo_id)
    }

    /// SC6 (MC-SR11 §2, §6; MC-ND9 §6): a `pinned` photo keeps its stored recipe; only its render
    /// key follows its effective clean-up, which moves only by a person's action on it (its
    /// classification, its clean-up controls) or an audit (nothing automatic reaches its
    /// clean-up row). A changed key is committed as an automatic change (`adjusted_gen`).
    fn rekey_pinned(&self, photo_id: i64, queue: bool) -> Result<PhotoDevelop> {
        let queue = Queue {
            shadow: queue && self.shadow_previews(),
            native: queue,
        };
        let at = self.clock.now_ms();
        self.store.transaction(&mut |tx| {
            let photo = tx.photo(photo_id)?;
            let Some(before) = tx.photo_develop(photo_id)? else {
                return Ok(());
            };
            let Some(hash) = before.resolved_hash.as_deref() else {
                return Ok(());
            };
            let key = render_key(
                hash,
                &effective_cleanup_in(tx, &before)?,
                RenderPurpose::Preview,
            );
            if before.render_key.as_deref() == Some(key.as_str()) {
                return Ok(());
            }
            let mut after = before.state();
            after.render_key = Some(key);
            commit_in(tx, &photo, &before, &after, Origin::Automatic, queue, at)?;
            Ok(())
        })?;
        self.get(photo_id)
    }

    // --- SC6: which photos are cleaned (book `10M` MC-SR11 §1–§3, §6) ---

    /// MC-SR11 §2 (projection L2): after a step that changed these photos' classification
    /// committed, each native photo's render key follows its effective clean-up (previews
    /// re-render), and a photo clean-up applies to again gets a `studio_cleanup` job
    /// (`reclassified`; the job reuses the decision file its key already has). A photo it does
    /// not apply to is logged `cleanup.skipped`. Never fails the step.
    pub fn follow_classification(&self, photo_ids: &[i64]) {
        for &photo_id in photo_ids {
            if let Err(error) = self.follow_one(photo_id, "reclassified") {
                tracing::warn!(target: "psm::studio", photo_id, %error, "cleanup.follow_failed");
            }
        }
    }

    /// SC6 Task 3 (MC-SR11 §3, projection L3): an arrival placed by the template (or not): a
    /// native photo clean-up applies to gets its job (`arrival`); one placed as Condition is
    /// logged `cleanup.skipped why=condition`. Other photos the placement reclassified follow
    /// [`Self::follow_classification`].
    pub fn cleanup_after_arrival(&self, photo_id: i64, reclassified: &[i64]) {
        if let Err(error) = self.follow_one(photo_id, "arrival") {
            tracing::warn!(target: "psm::studio", photo_id, %error, "cleanup.follow_failed");
        }
        self.follow_classification(reclassified);
    }

    fn follow_one(&self, photo_id: i64, cause: &str) -> Result<()> {
        let Some(row) = self.develop.photo_develop(photo_id)? else {
            return Ok(());
        };
        if row.source != DevelopSource::Native {
            return Ok(());
        }
        if cause != "arrival" {
            match self.resolve(photo_id) {
                Ok(_) => {}
                Err(error) if not_resolvable(&error) => {}
                Err(error) => return Err(error),
            }
        }
        let photo = self.store.photo(photo_id)?;
        let at = self.clock.now_ms();
        let mut queued = None;
        self.store.transaction(&mut |tx| {
            queued = None;
            let Some(cleanup) = tx.photo_cleanup(photo_id)? else {
                return Ok(());
            };
            let parts = applies_to(
                row.source,
                photo.classification,
                cleanup.enabled,
                &CleanupPreset::default(),
            );
            if parts.applies {
                tx.queue_studio_cleanup(photo_id, cause, at)?;
                queued = Some(None);
            } else {
                queued = Some(Some(skip_reason(photo.classification, cleanup.enabled)));
            }
            Ok(())
        })?;
        if let Some(Some(why)) = queued {
            tracing::info!(target: "psm::studio", "cleanup.skipped photo={photo_id} why={why}");
        }
        Ok(())
    }

    /// SC6 Task 6 (MC-SR11 §6, MC-ND9 §2 and §4; projection L6, L7, L24): a person's clean-up
    /// action on one photo — its switch, a mark, an unmark, its evening override — is "the person
    /// writes the photo layer": `write` changes the photo's inputs, a `following` photo becomes
    /// `look_pinned` by hand, and, when clean-up applies to the photo (before or after) and the
    /// inputs changed, `retouch_gen` and its own session's `change_seq` move in this transaction
    /// (a render key the action changes moves them through MC-ND9 §4 as any person's action);
    /// the later automatic refresh moves `adjusted_gen` only. A native photo gets a
    /// `studio_cleanup` job (`manual`; it reaches a pinned photo, L8). One undo step
    /// (`StepKind::Cleanup`) when the inputs changed; `false` when nothing changed.
    pub fn cleanup_action(
        &self,
        photo_id: i64,
        label: &str,
        write: &dyn Fn(&mut CleanupInputs) -> Result<()>,
    ) -> Result<bool> {
        crate::services::retention::ensure_photo_not_cleared(self.store.as_ref(), photo_id)?;
        let row = self.get(photo_id)?;
        if let Err(error) = self.cache_raw_info(&row)
            && !not_resolvable(&error)
        {
            return Err(error);
        }
        let queue = Queue::of(self.shadow_previews());
        let at = self.clock.now_ms();
        let op = self.history.lock();
        let mut done: Option<(i64, CleanupStepState, CleanupStepState, bool)> = None;
        self.store.transaction(&mut |tx| {
            done = None;
            let photo = tx.photo(photo_id)?;
            let before = tx
                .photo_cleanup(photo_id)?
                .map(|r| r.inputs())
                .unwrap_or_default();
            let mut after = before.clone();
            write(&mut after)?;
            if after == before {
                return Ok(());
            }
            let develop_before = tx.photo_develop(photo_id)?;
            tx.put_cleanup_inputs(photo_id, &after, at)?;
            crate::services::composition::check_allowance(tx, photo_id)?;
            let (develop_after, retouched) = cleanup_commit_in(
                tx,
                self.engine.as_ref(),
                &photo,
                develop_before.as_ref(),
                [before.enabled, after.enabled],
                None,
                queue,
                at,
            )?;
            done = Some((
                photo.session_id,
                CleanupStepState {
                    inputs: before,
                    develop: develop_before.map(|r| r.state()),
                },
                CleanupStepState {
                    inputs: after,
                    develop: develop_after,
                },
                retouched,
            ));
            Ok(())
        })?;
        let Some((session_id, before, after, retouched)) = done else {
            drop(op);
            return Ok(false);
        };
        self.history.record_held(
            op,
            session_id,
            Step {
                label: label.into(),
                kind: StepKind::Cleanup {
                    photo_id,
                    before: Box::new(before),
                    after: Box::new(after),
                },
            },
            false,
            true,
        );
        self.events.emit(AppEvent::DevelopChanged { photo_id });
        if retouched {
            self.history
                .announce(&[(photo_id, session_id)], &[session_id]);
        }
        Ok(true)
    }

    /// Caches the RAW's facts on the row before a transaction needs them (one engine call per
    /// photo, outside the store lock).
    fn cache_raw_info(&self, row: &PhotoDevelop) -> Result<()> {
        if row.raw_info.is_some() {
            return Ok(());
        }
        let photo = self.store.photo(row.photo_id)?;
        if photo.raw_hash.is_none() {
            return Err(Error::NotFound(format!(
                "{HASH_PENDING}: photo {}",
                row.photo_id
            )));
        }
        let info = self.engine.raw_info(Path::new(&photo.raw_path))?;
        self.develop
            .set_develop_raw_info(row.photo_id, &info, self.clock.now_ms())
    }

    // --- NE6: the person's actions (MC-ND9 §2, §4; R-N4) ---

    /// MC-ND9 §2 "person writes the photo layer" (projection L23): `changes` are absolute values
    /// in control units, written into the photo's `layer`; a value out of its range is refused
    /// with `ControlOutOfRange` and nothing is stored. One undo step "Adjust".
    pub fn write_photo_layer(
        &self,
        photo_id: i64,
        layer: LayerName,
        changes: &Layer,
    ) -> Result<PhotoDevelop> {
        self.adjust(photo_id, layer, changes, None)
    }

    /// NE8 `develop_adjust` (MC-ND9 §2, 10K §What the photographer gets 2): `changes` maps a
    /// control id to its new value, or to `null` to stop the photo layer holding it. Writes
    /// carrying the same `gesture_id` for the same photo and layer join one undo step "Adjust"
    /// (a slider drag is one step, 05A MC-30); a different or absent id starts a new step.
    pub fn adjust(
        &self,
        photo_id: i64,
        layer: LayerName,
        changes: &Layer,
        gesture_id: Option<String>,
    ) -> Result<PhotoDevelop> {
        validate_changes(changes, layer)?;
        self.person_action(
            photo_id,
            "Adjust",
            PinEvent::PersonWrites,
            None,
            gesture_id.map(|id| (id, layer)),
            &|layers| apply_changes(layer_mut(layers, layer), changes),
        )
    }

    /// MC-ND9 §2 "Back to look". One undo step "Back to look".
    pub fn back_to_look(&self, photo_id: i64) -> Result<PhotoDevelop> {
        self.person_action(
            photo_id,
            "Back to look",
            PinEvent::BackToLook,
            None,
            None,
            &|_| {},
        )
    }

    /// NE8 `develop_back_to_look(photo_ids)`: Back to look on each photo, one undo step for the
    /// whole action. Answers each photo's view.
    pub fn back_to_look_many(&self, photo_ids: &[i64]) -> Result<Vec<DevelopView>> {
        self.person_actions(
            photo_ids,
            None,
            "Back to look",
            PinEvent::BackToLook,
            None,
            &|_| {},
        )?;
        self.views(photo_ids)
    }

    /// MC-ND9 §1–§2 (projection L11): the look picker, a person's write of the photo layer:
    /// `look_id` and `look_rev` become the picked look's current revision in every state; the
    /// baseline and session pins stay as the state says. One undo step "Change look".
    pub fn set_look(&self, photo_id: i64, look_id: Option<LookId>) -> Result<PhotoDevelop> {
        self.person_action(
            photo_id,
            "Change look",
            PinEvent::PersonWrites,
            Some(look_id),
            None,
            &|_| {},
        )
    }

    /// NE8 `develop_set_look(photo_ids, look_id)`: the look picker on each photo, one undo step.
    pub fn set_look_many(
        &self,
        photo_ids: &[i64],
        look_id: Option<LookId>,
    ) -> Result<Vec<DevelopView>> {
        self.person_actions(
            photo_ids,
            None,
            "Change look",
            PinEvent::PersonWrites,
            Some(look_id),
            &|_| {},
        )?;
        self.views(photo_ids)
    }

    /// MC-ND9 §2 "Re-develop" for one photo (the batch and its command are NE14's). One undo
    /// step "Re-develop".
    pub fn redevelop_one(&self, photo_id: i64) -> Result<PhotoDevelop> {
        self.person_action(
            photo_id,
            "Re-develop",
            PinEvent::Redevelop,
            None,
            None,
            &|_| {},
        )
    }

    /// One Re-develop action over the session or explicit selection. Capture One rows are left
    /// alone; a batch is one undo step. The existing person's-action transaction applies the
    /// pin and generation table and queues each changed preview at background priority.
    pub fn redevelop(
        &self,
        session_id: Option<i64>,
        photo_ids: &[i64],
    ) -> Result<Vec<DevelopView>> {
        let ids = match session_id {
            Some(id) => self
                .store
                .photos_in_session(id)?
                .into_iter()
                .map(|p| p.id)
                .collect::<Vec<_>>(),
            None => photo_ids.to_vec(),
        };
        let mut native = Vec::new();
        for id in ids {
            if self.get(id)?.source == DevelopSource::Native && !native.contains(&id) {
                native.push(id);
            }
        }
        let decoder = self
            .engine
            .identity()?
            .get("raw_decoder")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned();
        self.person_actions(
            &native,
            session_id,
            "Re-develop",
            PinEvent::Redevelop,
            None,
            &|_| {},
        )?;
        for id in &native {
            if self
                .develop
                .redevelop_frame(*id, &decoder, self.clock.now_ms())?
            {
                let session_id = self.store.photo(*id)?.session_id;
                self.events.emit(AppEvent::PhotoChanged {
                    photo_id: *id,
                    session_id,
                });
                self.events.emit(AppEvent::SessionChanged { session_id });
            }
        }
        self.views(&native)
    }

    /// NE8 Task 6, MC-ND9 §2 "Copy to selected onto it": the source photo's layer and `look_id`
    /// become each target's, a person's write on each target, one undo step "Copy adjustments"
    /// for the whole action (recorded in the source photo's session). The source is never
    /// changed (it is skipped when selected); clean-up marks are not copied (10L: "used only on
    /// that photo"). Answers each target's view.
    pub fn copy_develop(&self, from: i64, to: &[i64]) -> Result<Vec<DevelopView>> {
        let source = self.get(from)?;
        let session_id = self.store.photo(from)?.session_id;
        let mut targets: Vec<i64> = Vec::new();
        for id in to {
            if *id != from && !targets.contains(id) {
                targets.push(*id);
            }
        }
        if targets.is_empty() {
            return Ok(Vec::new());
        }
        let overrides = source.overrides.clone();
        self.person_actions(
            &targets,
            Some(session_id),
            "Copy adjustments",
            PinEvent::PersonWrites,
            Some(source.look_id),
            &|layers| *layers = overrides.clone(),
        )?;
        self.views(&targets)
    }

    /// NE8 Task 6 (10K §Design 2, MC-ND8 §4): a new look `name` whose layers hold the photo's
    /// look values (the revision it uses) with its own layer on top (the session layer and the
    /// baseline excluded; the look's matched transform kept), then the photo is set to it with
    /// an empty layer: one undo step "Save as look" (the new look stays). The recipe, and so
    /// `resolved_hash`, is unchanged unless the session layer also holds a control the photo
    /// held (the session layer sits between a look and the photo).
    pub fn save_as_look(&self, photo_id: i64, name: &str) -> Result<DevelopView> {
        let row = self.get(photo_id)?;
        let look = match row.look_id {
            Some(id) => self.develop.look(id, row.look_rev)?,
            None => None,
        };
        let mut layers = look
            .as_ref()
            .map(|l| l.revision.layers.clone())
            .unwrap_or_default();
        for (target, own) in [
            (&mut layers.global, &row.overrides.global),
            (&mut layers.subject, &row.overrides.subject),
            (&mut layers.background, &row.overrides.background),
        ] {
            target.extend(own.iter().map(|(id, value)| (id.clone(), value.clone())));
        }
        let matched = look.as_ref().and_then(|l| l.revision.matched.clone());
        let created = LooksService::new(self.develop.as_ref()).create(
            name,
            &layers,
            matched.as_deref(),
            self.clock.now_ms(),
        )?;
        self.events.emit(AppEvent::LooksChanged);
        self.person_action(
            photo_id,
            "Save as look",
            PinEvent::PersonWrites,
            Some(Some(created.id)),
            None,
            &|layers| *layers = RecipeLayers::default(),
        )?;
        self.view(photo_id)
    }

    /// NE8 `develop_session_layer_set(session_id, changes)` (MC-ND9 §3): `changes` per layer
    /// (control id → value, `null` = not held) on top of the session's newest layer, saved as a
    /// new revision; the photos it reaches re-resolve (no session becomes dirty). Answers the
    /// views of the session's photos.
    pub fn set_session_layer_changes(
        &self,
        session_id: i64,
        changes: &RecipeLayers,
    ) -> Result<Vec<DevelopView>> {
        validate_changes(&changes.global, LayerName::Global)?;
        validate_changes(&changes.subject, LayerName::Subject)?;
        validate_changes(&changes.background, LayerName::Background)?;
        let mut layers = LooksService::new(self.develop.as_ref())
            .session_layer(session_id, None)?
            .map(|s| s.overrides)
            .unwrap_or_default();
        apply_changes(&mut layers.global, &changes.global);
        apply_changes(&mut layers.subject, &changes.subject);
        apply_changes(&mut layers.background, &changes.background);
        self.set_session_layer(session_id, &layers)?;
        let ids: Vec<i64> = self
            .store
            .photos_in_session(session_id)?
            .into_iter()
            .map(|p| p.id)
            .collect();
        self.views(&ids)
    }

    /// NE8 `develop_interactive` (MC-ND15 §6, MC-ND10 §2, 10K NS7): the recipe `develop_adjust`
    /// would store for these unsaved `changes` (MC-ND9 §2's cell for a person's write, on the
    /// pins it uses), as the lane's render spec at purpose preview, and its `render12`. Nothing
    /// is stored.
    pub fn interactive_spec(
        &self,
        photo_id: i64,
        layer: LayerName,
        changes: &Layer,
    ) -> Result<(RenderSpec, String)> {
        validate_changes(changes, layer)?;
        let row = self.get(photo_id)?;
        self.cache_raw_info(&row)?;
        let mut planned = None;
        // Reads only: the row's RAW facts are cached above, so the transaction writes nothing.
        self.store.transaction(&mut |tx| {
            let photo = tx.photo(photo_id)?;
            let before = tx
                .photo_develop(photo_id)?
                .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))?;
            let after = person_state_in(
                tx,
                self.engine.as_ref(),
                &photo,
                &before,
                PinEvent::PersonWrites,
                None,
                &|layers| apply_changes(layer_mut(layers, layer), changes),
            )?;
            let cleanup = effective_cleanup_in(tx, &before)?;
            planned = Some((photo.raw_path, after, cleanup));
            Ok(())
        })?;
        let (raw, after, cleanup) =
            planned.ok_or_else(|| Error::InvalidData("no recipe".into()))?;
        let json = after
            .resolved_json
            .ok_or_else(|| Error::InvalidData("photo is not resolved".into()))?;
        let recipe: ResolvedRecipe =
            serde_json::from_str(&json).map_err(|e| Error::InvalidData(e.to_string()))?;
        let spec = RenderSpec {
            raw: PathBuf::from(raw),
            recipe,
            studio_cleanup: cleanup,
            purpose: RenderPurpose::Preview,
        };
        let render12 = hash12(&spec_render_key(&spec)?).to_owned();
        Ok((spec, render12))
    }

    fn views(&self, photo_ids: &[i64]) -> Result<Vec<DevelopView>> {
        photo_ids.iter().map(|id| self.view(*id)).collect()
    }

    /// One person's action on one photo (MC-ND9 §2's `event`, with the look picker's look when
    /// `picked`), applied, resolved and counted in one transaction; one undo step when anything
    /// changed. `gesture`: the step joins the session's last step when that one carries the same
    /// gesture id for this photo and layer (NE8 Task 5). Fails, storing nothing, when the photo
    /// cannot be resolved now (no engine, the RAW's hash not yet computed).
    fn person_action(
        &self,
        photo_id: i64,
        label: &str,
        event: PinEvent,
        picked: Option<Option<LookId>>,
        gesture: Option<(String, LayerName)>,
        write: &dyn Fn(&mut RecipeLayers),
    ) -> Result<PhotoDevelop> {
        crate::services::retention::ensure_photo_not_cleared(self.store.as_ref(), photo_id)?;
        let row = self.get(photo_id)?;
        self.cache_raw_info(&row)?;
        let queue = Queue::of(self.shadow_previews());
        let at = self.clock.now_ms();
        let op = self.history.lock();
        let mut done = None;
        self.store.transaction(&mut |tx| {
            done = None;
            let photo = tx.photo(photo_id)?;
            let before = tx
                .photo_develop(photo_id)?
                .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))?;
            let after = person_state_in(
                tx,
                self.engine.as_ref(),
                &photo,
                &before,
                event,
                picked,
                write,
            )?;
            if after == before.state() {
                return Ok(());
            }
            let changed = commit_in(tx, &photo, &before, &after, Origin::Person, queue, at)?;
            done = Some(Done {
                session_id: photo.session_id,
                before: before.state(),
                after,
                session_touched: changed && before.source == DevelopSource::Native,
            });
            Ok(())
        })?;
        match done {
            Some(done) => {
                let merge = gesture.is_some();
                self.history.record_held(
                    op,
                    done.session_id,
                    Step {
                        label: label.into(),
                        kind: StepKind::Develop {
                            photo_id,
                            before: Box::new(done.before),
                            after: Box::new(done.after),
                            gesture,
                        },
                    },
                    merge,
                    true,
                );
                self.events.emit(AppEvent::DevelopChanged { photo_id });
                if done.session_touched {
                    self.history
                        .announce(&[(photo_id, done.session_id)], &[done.session_id]);
                }
            }
            None => drop(op),
        }
        self.get(photo_id)
    }

    /// NE8: one person's action on several photos, all in one transaction and one undo step
    /// (`StepKind::DevelopBatch`, recorded in `session_id` or the first photo's session). One
    /// photo is [`Self::person_action`]'s step, as NE6 records it.
    fn person_actions(
        &self,
        photo_ids: &[i64],
        session_id: Option<i64>,
        label: &str,
        event: PinEvent,
        picked: Option<Option<LookId>>,
        write: &dyn Fn(&mut RecipeLayers),
    ) -> Result<()> {
        let mut ids: Vec<i64> = Vec::new();
        for id in photo_ids {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        match ids.as_slice() {
            [] => return Ok(()),
            [one] if session_id.is_none() => {
                return self
                    .person_action(*one, label, event, picked, None, write)
                    .map(|_| ());
            }
            _ => {}
        }
        for id in &ids {
            crate::services::retention::ensure_photo_not_cleared(self.store.as_ref(), *id)?;
            let row = self.get(*id)?;
            self.cache_raw_info(&row)?;
        }
        let step_session = match session_id {
            Some(id) => id,
            None => self.store.photo(ids[0])?.session_id,
        };
        let queue = Queue::of(self.shadow_previews());
        let at = self.clock.now_ms();
        let op = self.history.lock();
        let mut changes: Vec<DevelopChange> = Vec::new();
        let mut touched: Vec<(i64, i64)> = Vec::new();
        self.store.transaction(&mut |tx| {
            changes.clear();
            touched.clear();
            for id in &ids {
                let photo = tx.photo(*id)?;
                let before = tx
                    .photo_develop(*id)?
                    .ok_or_else(|| Error::NotFound(format!("develop row of photo {id}")))?;
                let after = person_state_in(
                    tx,
                    self.engine.as_ref(),
                    &photo,
                    &before,
                    event,
                    picked,
                    write,
                )?;
                if after == before.state() {
                    continue;
                }
                let changed = commit_in(tx, &photo, &before, &after, Origin::Person, queue, at)?;
                if changed && before.source == DevelopSource::Native {
                    touched.push((*id, photo.session_id));
                }
                changes.push(DevelopChange {
                    photo_id: *id,
                    before: before.state(),
                    after,
                });
            }
            Ok(())
        })?;
        if changes.is_empty() {
            drop(op);
            return Ok(());
        }
        let changed: Vec<i64> = changes.iter().map(|c| c.photo_id).collect();
        self.history.record_held(
            op,
            step_session,
            Step {
                label: label.into(),
                kind: StepKind::DevelopBatch { changes },
            },
            false,
            true,
        );
        for photo_id in changed {
            self.events.emit(AppEvent::DevelopChanged { photo_id });
        }
        if !touched.is_empty() {
            let sessions: Vec<i64> = touched.iter().map(|(_, s)| *s).collect();
            self.history.announce(&touched, &sessions);
        }
        Ok(())
    }

    // --- NE6: propagation (MC-ND9 §3; projection L1, L2) ---

    /// Saves a new revision of look `id` (NE1's checks), then re-resolves every `following`
    /// photo stamped with it. The save never fails because of a photo.
    pub fn save_look(
        &self,
        id: LookId,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
    ) -> Result<LookRevision> {
        let revision = LooksService::new(self.develop.as_ref()).save(
            id,
            layers,
            matched,
            self.clock.now_ms(),
        )?;
        self.propagate(DevelopScope::Look(id), LayerChange::Look, None);
        Ok(revision)
    }

    /// Saves a new baseline revision, then re-resolves every `following` and `look_pinned` photo
    /// of that camera.
    pub fn put_baseline(&self, baseline: &CameraBaseline) -> Result<CameraBaseline> {
        let readiness = self.readiness.lock().unwrap().clone();
        let before = readiness.as_ref().map(|r| r.get()).transpose()?;
        let saved =
            LooksService::new(self.develop.as_ref()).put_baseline(baseline, self.clock.now_ms())?;
        self.propagate(
            DevelopScope::All,
            LayerChange::Baseline,
            Some(saved.camera_key.as_str()),
        );
        if let (Some(readiness), Some(before)) = (readiness, before) {
            readiness.announce_from(&before)?;
        }
        Ok(saved)
    }

    // --- NE18: calibrate from chart (book `10M` MC-ND16 §A; projection L1–L16) ---

    /// `chart_measure(photo_id, corners, edition)` (MC-ND16 §A.1–§A.5): `corners` are the outer
    /// corners of the 24-patch area as fractions of the photo's source frame, in the order the
    /// person places them (patch 1, 6, 24, 19 as seen). Refused with `invalid_data` for an edition
    /// without a reference or a photo whose camera key is `UNKNOWN`, and with
    /// `perspective_invalid` when the corners fail MC-ND13 §2 — each before any develop. Then
    /// the photo is developed on the lane in linear light at the preview size with lens
    /// correction on, as-shot white balance, exposure 0, no baseline, no look and no layer (the
    /// registry's defaults), sampled, fitted and evaluated. The result is held in memory under a
    /// new token (replacing any earlier one); nothing is stored.
    pub fn chart_measure(
        &self,
        photo_id: i64,
        corners: [[f64; 2]; 4],
        edition: &str,
        lane: &dyn DevelopLane,
    ) -> Result<crate::domain::develop::ChartResult> {
        use crate::{
            domain::{
                composition::Perspective,
                develop::{ChartResult, DevelopRequest},
            },
            mechanisms::{
                chart::{
                    corrected, evaluate, fit_matrix, reference_lab, reference_linear_srgb,
                    sample_patches,
                },
                perspective::validate_points,
            },
        };
        let reference = reference_linear_srgb(edition)?;
        let reference_lab = reference_lab(edition)?;
        let row = self.get(photo_id)?;
        self.cache_raw_info(&row)?;
        let info = self
            .get(photo_id)?
            .raw_info
            .ok_or_else(|| Error::InvalidData(format!("photo {photo_id} has no RAW facts")))?;
        let camera = camera_key(info.make.as_deref(), info.model.as_deref());
        if camera == "UNKNOWN" {
            return Err(Error::InvalidData(
                "the photo's camera is unknown: no baseline can be made for it".into(),
            ));
        }
        let points = Perspective {
            points: corners,
            aspect: 1.0,
        };
        let source = Frame {
            w: i64::from(info.width),
            h: i64::from(info.height),
        };
        if !validate_points(&points, source) {
            return Err(Error::PerspectiveInvalid);
        }
        let photo = self.store.photo(photo_id)?;
        let raw_hash = photo
            .raw_hash
            .clone()
            .ok_or_else(|| Error::NotFound(format!("{HASH_PENDING}: photo {photo_id}")))?;
        let identity = self.engine.identity()?;
        let (width, height) = info.preview_size();
        let empty = RecipeLayers::default();
        let recipe = resolve(
            &camera,
            None,
            [&empty, &empty, &empty],
            None,
            identity.clone(),
            analysis_key(&raw_hash, &identity, [width, height]),
        );
        let frame = lane.develop_now(
            photo_id,
            LanePurpose::VisiblePreview,
            DevelopRequest {
                raw: PathBuf::from(&photo.raw_path),
                recipe,
                purpose: RenderPurpose::Preview,
            },
        )?;
        let samples = sample_patches(&frame, corners)?;
        let (scale, matrix) = fit_matrix(&samples, &reference)?;
        let (per_patch, mean, max) = evaluate(&samples, scale, &matrix, &reference_lab);
        let measured = corrected(&samples, scale, &matrix);
        let token = uuid::Uuid::new_v4().to_string();
        *self.chart_pending.lock().unwrap_or_else(|p| p.into_inner()) = Some(PendingChart {
            token: token.clone(),
            camera_key: camera.clone(),
            edition: edition.to_owned(),
            matrix,
            mean,
            max,
        });
        Ok(ChartResult {
            token,
            camera_key: camera,
            mean,
            max,
            per_patch: per_patch.to_vec(),
            reference: reference.to_vec(),
            measured: measured.to_vec(),
        })
    }

    /// `chart_confirm(token)` (MC-ND16 §A.5, MC-ND8 §1): the measurement held under `token`
    /// becomes a new baseline revision of its camera (the matrix, the edition, mean and max; no
    /// LUT, identity tone curve) through [`Self::put_baseline`] (the photos it reaches
    /// re-resolve by MC-ND9 §3; `readiness_changed` when a pass flips), then `looks_changed`.
    /// An unknown or already used token → `invalid_data`, nothing written.
    pub fn chart_confirm(&self, token: &str) -> Result<CameraBaseline> {
        let pending = {
            let mut slot = self.chart_pending.lock().unwrap_or_else(|p| p.into_inner());
            match slot.take() {
                Some(pending) if pending.token == token => pending,
                other => {
                    *slot = other;
                    return Err(Error::InvalidData(
                        "this chart measurement is unknown or already saved".into(),
                    ));
                }
            }
        };
        let baseline = CameraBaseline {
            camera_key: pending.camera_key.clone(),
            rev: 0,
            calibration: crate::domain::develop::Calibration {
                matrix: pending.matrix,
                lut_digest: None,
            },
            tone_curve: Vec::new(),
            chart_edition: pending.edition.clone(),
            delta_e_mean: Some(pending.mean),
            delta_e_max: Some(pending.max),
            created_at: None,
        };
        match self.put_baseline(&baseline) {
            Ok(saved) => {
                self.events.emit(AppEvent::LooksChanged);
                Ok(saved)
            }
            Err(error) => {
                let mut slot = self.chart_pending.lock().unwrap_or_else(|p| p.into_inner());
                if slot.is_none() {
                    *slot = Some(pending);
                }
                Err(error)
            }
        }
    }

    /// Saves a new revision of the session's layer, then re-resolves every `following` and
    /// `look_pinned` photo of the session.
    pub fn set_session_layer(
        &self,
        session_id: i64,
        layers: &RecipeLayers,
    ) -> Result<SessionDevelop> {
        let saved = LooksService::new(self.develop.as_ref()).set_session_layer(
            session_id,
            layers,
            self.clock.now_ms(),
        )?;
        self.propagate(
            DevelopScope::Session(session_id),
            LayerChange::Session,
            None,
        );
        Ok(saved)
    }

    /// MC-ND9 §3: one transaction per photo the change reaches; a `pinned` row is never read.
    /// A photo that cannot be resolved now (no engine, hash pending) is left for its next
    /// resolve; nothing here fails the save.
    fn propagate(&self, scope: DevelopScope, change: LayerChange, camera: Option<&str>) {
        let states: Vec<PinState> = [PinState::Following, PinState::LookPinned, PinState::Pinned]
            .into_iter()
            .filter(|state| reaches(*state, change))
            .collect();
        let rows = match self.develop.develop_rows_in(scope, &states) {
            Ok(rows) => rows,
            Err(error) => {
                tracing::warn!(%error, "develop propagation: rows not read");
                return;
            }
        };
        for (photo_id, info) in rows {
            if let (Some(camera), Some(info)) = (camera, info.as_ref())
                && camera_key(info.make.as_deref(), info.model.as_deref()) != camera
            {
                continue;
            }
            if let Err(error) = self.propagate_one(photo_id, change) {
                tracing::debug!(photo_id, %error, "develop propagation: left for its next resolve");
            }
        }
    }

    fn propagate_one(&self, photo_id: i64, change: LayerChange) -> Result<()> {
        let Some(row) = self.develop.photo_develop(photo_id)? else {
            return Ok(());
        };
        if !reaches(row.pin_state, change) {
            return Ok(());
        }
        self.cache_raw_info(&row)?;
        let queue = Queue::of(self.shadow_previews());
        let at = self.clock.now_ms();
        let mut changed = false;
        self.store.transaction(&mut |tx| {
            changed = false;
            let photo = tx.photo(photo_id)?;
            let Some(before) = tx.photo_develop(photo_id)? else {
                return Ok(());
            };
            if !reaches(before.pin_state, change) {
                return Ok(());
            }
            let Some(after) = automatic_state_in(tx, self.engine.as_ref(), &photo, &before)? else {
                return Ok(());
            };
            changed = commit_in(tx, &photo, &before, &after, Origin::Automatic, queue, at)?;
            Ok(())
        })?;
        if changed {
            self.events.emit(AppEvent::DevelopChanged { photo_id });
        }
        Ok(())
    }

    // --- NE10: Settings › Looks (master plan §4.8) ---

    fn looks_service(&self) -> LooksService<'_> {
        LooksService::new(self.develop.as_ref())
    }

    /// `looks_list`: every look not removed, with where it is used (Settings' looks included).
    pub fn looks_list(&self) -> Result<Vec<LookView>> {
        self.looks_service().list(self.looks())
    }

    /// One look not removed, as `looks_list` shows it.
    pub fn look_get(&self, id: LookId) -> Result<LookView> {
        let looks = self.looks_service();
        looks.view(looks.live(id)?, self.looks())
    }

    /// `baselines_list`: the newest baseline of every camera.
    pub fn baselines(&self) -> Result<Vec<CameraBaseline>> {
        self.looks_service().baselines()
    }

    /// `look_create(name, from)`: a new look at revision 1, empty, or holding the layers of
    /// look `from`'s newest revision (not its `matched`).
    pub fn look_create(&self, name: &str, from: Option<LookId>) -> Result<LookView> {
        let name = look_name(name)?;
        let looks = self.looks_service();
        let layers = match from {
            Some(id) => looks.live(id)?.look.revision.layers,
            None => RecipeLayers::default(),
        };
        let created = looks.create(&name, &layers, None, self.clock.now_ms())?;
        self.events.emit(AppEvent::LooksChanged);
        self.look_get(created.id)
    }

    /// `look_rename` (MC-ND8 §4): the name only; no revision, nothing re-resolves.
    pub fn look_rename(&self, id: LookId, name: &str) -> Result<LookView> {
        let name = look_name(name)?;
        let looks = self.looks_service();
        looks.live(id)?;
        looks.rename(id, &name)?;
        self.events.emit(AppEvent::LooksChanged);
        self.look_get(id)
    }

    /// `look_save(id, layer, changes)` (MC-ND8 §1, MC-ND9 §3, MC-ND17 §4): `changes` (control id
    /// → value, `null` = not held) on the newest revision's `layer`, saved as a new revision that
    /// keeps `matched` and the record of its fit; the photos following the look re-resolve.
    pub fn look_save_changes(
        &self,
        id: LookId,
        layer: LayerName,
        changes: &Layer,
    ) -> Result<LookView> {
        validate_changes(changes, layer)?;
        let record = self.looks_service().live(id)?;
        let revision = record.look.revision;
        let mut layers = revision.layers.clone();
        apply_changes(layer_mut(&mut layers, layer), changes);
        let fit = self.develop.look_fit(id, revision.rev)?;
        self.save_look_fitted(id, &layers, revision.matched.as_deref(), fit.as_ref())?;
        self.look_get(id)
    }

    /// `look_duplicate` (MC-ND8 §4): a new look "<name> copy" at revision 1 with the newest
    /// revision's layers and `matched` (still fitted when the original's is).
    pub fn look_duplicate(&self, id: LookId) -> Result<LookView> {
        let looks = self.looks_service();
        let record = looks.live(id)?;
        let state = looks.matched_state(&record.look)?;
        let revision = &record.look.revision;
        let fit = self
            .develop
            .look_fit(id, revision.rev)?
            .map(|fit| MatchFit {
                // The copy's revision 1 holds the layers; 0 names no revision ("earlier").
                fitted_on_look_rev: if state == MatchedState::Fitted { 1 } else { 0 },
                ..fit
            });
        let created = looks.create_fitted(
            &format!("{} copy", record.look.name),
            &revision.layers,
            revision.matched.as_deref(),
            fit.as_ref(),
            self.clock.now_ms(),
        )?;
        self.events.emit(AppEvent::LooksChanged);
        self.look_get(created.id)
    }

    /// `look_remove` (NE10 Task 2): refused with `LookInUse` while a template shot, a rule,
    /// Settings or any photo names the look; else `removed_at` is set and its revisions stay
    /// readable (pinned photos may name them).
    pub fn look_remove(&self, id: LookId) -> Result<()> {
        let looks = self.looks_service();
        looks.live(id)?;
        if looks.where_used(id, self.looks())?.in_use() {
            return Err(Error::LookInUse);
        }
        self.develop.remove_look(id, self.clock.now_ms())?;
        self.events.emit(AppEvent::LooksChanged);
        Ok(())
    }

    /// `look_set_reference(id, photo_id)`: the photo its Before / After and Match use.
    pub fn look_set_reference(&self, id: LookId, photo_id: Option<i64>) -> Result<LookView> {
        self.looks_service().live(id)?;
        if let Some(photo_id) = photo_id {
            self.store.photo(photo_id)?;
        }
        self.develop.set_look_reference(id, photo_id)?;
        self.events.emit(AppEvent::LooksChanged);
        self.look_get(id)
    }

    /// `look_clear_match(id)`: a new revision without `matched`.
    pub fn look_clear_match(&self, id: LookId) -> Result<LookView> {
        let record = self.looks_service().live(id)?;
        self.save_look_fitted(id, &record.look.revision.layers, None, None)?;
        self.look_get(id)
    }

    /// A new revision with the record of its fit, the photos following the look re-resolved,
    /// then `looks_changed` once.
    fn save_look_fitted(
        &self,
        id: LookId,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        fit: Option<&MatchFit>,
    ) -> Result<LookRevision> {
        let revision =
            self.looks_service()
                .save_fitted(id, layers, matched, fit, self.clock.now_ms())?;
        self.propagate(DevelopScope::Look(id), LayerChange::Look, None);
        self.events.emit(AppEvent::LooksChanged);
        Ok(revision)
    }

    /// NE10 Task 4 (10K §Design 4): the look's reference photo and the render specs of its
    /// Before (the camera baseline only) and After (the look's newest revision, `matched`
    /// included), at purpose preview. `None` while the look has no reference photo.
    pub fn look_reference_specs(
        &self,
        id: LookId,
    ) -> Result<Option<(i64, RenderSpec, RenderSpec)>> {
        let record = self.looks_service().live(id)?;
        let Some(photo_id) = record.reference_photo_id else {
            return Ok(None);
        };
        let before = self.reference_spec(photo_id, None, None)?;
        let revision = &record.look.revision;
        let after =
            self.reference_spec(photo_id, Some(&revision.layers), revision.matched.clone())?;
        Ok(Some((photo_id, before, after)))
    }

    /// MC-ND17 §1's `X`: the reference photo with the look's newest revision **without**
    /// `matched`, at purpose preview.
    pub fn look_match_spec(&self, id: LookId) -> Result<(i64, RenderSpec)> {
        let record = self.looks_service().live(id)?;
        let photo_id = record
            .reference_photo_id
            .ok_or_else(|| Error::InvalidData("the look has no reference photo".into()))?;
        let spec = self.reference_spec(photo_id, Some(&record.look.revision.layers), None)?;
        Ok((photo_id, spec))
    }

    /// `look_match(id, approved)` (MC-ND17 §1–§2): `X` rendered on the lane, the frames compared
    /// (`NotSamePhoto` beyond 1 %), both resized to 384 px on the long edge, the ten-term fit,
    /// then a new revision holding the 30 numbers, the revision it was fitted on, the reference
    /// photo's RAW hash and the approved file's SHA-256. Nothing is stored on a refusal.
    pub fn look_match(
        &self,
        id: LookId,
        lane: &dyn DevelopLane,
        approved: &ApprovedPicture,
    ) -> Result<LookView> {
        use crate::mechanisms::match_look::{fit_matched, match_size, resize, rgb_of, same_frame};
        let record = self.looks_service().live(id)?;
        let (photo_id, spec) = self.look_match_spec(id)?;
        let raw_hash = self
            .store
            .photo(photo_id)?
            .raw_hash
            .ok_or_else(|| Error::NotFound(format!("{HASH_PENDING}: photo {photo_id}")))?;
        let x = rgb_of(&lane.render_now(photo_id, LanePurpose::VisiblePreview, spec)?)?;
        let y = &approved.image;
        if !same_frame((x.width, x.height), (y.width, y.height)) {
            return Err(Error::NotSamePhoto);
        }
        let (width, height) = match_size(x.width, x.height);
        let matched = fit_matched(&resize(&x, width, height)?, &resize(y, width, height)?)?;
        let revision = &record.look.revision;
        self.save_look_fitted(
            id,
            &revision.layers,
            Some(&matched.to_vec()),
            Some(&MatchFit {
                fitted_on_look_rev: revision.rev,
                raw_hash,
                approved_sha256: approved.sha256.clone(),
            }),
        )?;
        self.look_get(id)
    }

    /// The reference photo resolved on the camera's newest baseline and `look` alone (no session
    /// layer, no photo layer), on the current engine, at purpose preview.
    fn reference_spec(
        &self,
        photo_id: i64,
        look: Option<&RecipeLayers>,
        matched: Option<Vec<f64>>,
    ) -> Result<RenderSpec> {
        let row = self.get(photo_id)?;
        self.cache_raw_info(&row)?;
        let mut out = None;
        // Reads only: the row's RAW facts are cached above.
        self.store.transaction(&mut |tx| {
            let photo = tx.photo(photo_id)?;
            let row = tx
                .photo_develop(photo_id)?
                .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))?;
            let raw_hash = photo
                .raw_hash
                .clone()
                .ok_or_else(|| Error::NotFound(format!("{HASH_PENDING}: photo {photo_id}")))?;
            let identity = self.engine.identity()?;
            let info = raw_info_in(tx, self.engine.as_ref(), &photo, &row)?;
            let camera = camera_key(info.make.as_deref(), info.model.as_deref());
            let baseline = if camera == "UNKNOWN" {
                None
            } else {
                tx.develop_baseline(&camera, None)?
            };
            let (width, height) = info.preview_size();
            let empty = RecipeLayers::default();
            let recipe = resolve(
                &camera,
                baseline.as_ref(),
                [look.unwrap_or(&empty), &empty, &empty],
                matched.clone(),
                identity.clone(),
                analysis_key(&raw_hash, &identity, [width, height]),
            );
            out = Some(RenderSpec {
                raw: PathBuf::from(&photo.raw_path),
                recipe,
                studio_cleanup: CLEANUP_OFF.into(),
                purpose: RenderPurpose::Preview,
            });
            Ok(())
        })?;
        out.ok_or_else(|| Error::InvalidData("no reference recipe".into()))
    }

    // --- NE6: confirmation (MC-ND9 §2, R-N2; projection L2) ---

    /// MC-ND9 §2 "confirmation", inside the confirmation's transaction: the photo is `pinned`
    /// with the pins of its table cell. Never calls the engine and never fails for want of one:
    /// a pin set to "current" is the revision the row's stored resolve used, or, for a row never
    /// resolved, the newest revision now (it resolves on those pins when first needed).
    pub fn pin_for_confirmation(tx: &mut dyn StoreTx, photo_id: i64) -> Result<()> {
        let Some(row) = tx.photo_develop(photo_id)? else {
            return Ok(());
        };
        // SC6 (MC-SR11 §6, projection L22, L23): the photo's decision key, decision file, plate
        // ids and effective evening are pinned with its recipe, in this same transaction.
        if row.source == DevelopSource::Native {
            tx.pin_photo_cleanup(photo_id, row.updated_at)?;
        }
        let t = next_pin_state(row.pin_state, PinEvent::Confirmation);
        if row.pin_state == t.state {
            return Ok(());
        }
        let resolved = row.resolved_json.is_some();
        let pick = |change: PinChange, stored: Option<i64>| -> Option<Option<i64>> {
            match change {
                PinChange::Unchanged => Some(stored),
                PinChange::Current if resolved => Some(stored),
                PinChange::Current => None,
            }
        };
        let baseline_rev = match pick(t.baseline, row.baseline_rev) {
            Some(rev) => rev,
            None => match row.raw_info.as_ref() {
                Some(info) => {
                    let camera = camera_key(info.make.as_deref(), info.model.as_deref());
                    if camera == "UNKNOWN" {
                        None
                    } else {
                        tx.develop_baseline(&camera, None)?.map(|b| b.rev)
                    }
                }
                None => None,
            },
        };
        let look_rev = match pick(t.look, row.look_rev) {
            Some(rev) => rev,
            None => match row.look_id {
                Some(id) => tx.develop_look(id, None)?.map(|l| l.revision.rev),
                None => None,
            },
        };
        let session_rev = match pick(t.session, row.session_rev) {
            Some(rev) => rev,
            None => {
                let session_id = tx.photo(photo_id)?.session_id;
                tx.develop_session_layer(session_id, None)?.map(|s| s.rev)
            }
        };
        tx.pin_photo_develop(
            photo_id,
            &Pins {
                baseline_rev,
                look_rev,
                session_rev,
            },
        )
    }

    /// The `develop_native` row's source (projection L1, L4, L5, L16): the photo's current
    /// state when the row starts; one `raw_info` at the first resolve, then cached.
    ///
    /// NE12 (MC-ND14 §3, projection L3, L10): a native photo's row runs whatever the shadow
    /// switch says, and its develop start adopts the engine's native frame (MC-ND13 §1, §7).
    pub fn shadow_start(&self, photo_id: i64) -> Result<ShadowStart> {
        let native = self
            .develop
            .photo_develop(photo_id)?
            .is_some_and(|row| row.source == DevelopSource::Native);
        if !native && !self.shadow_previews() {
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
        if row.source == DevelopSource::Native {
            self.adopt_native_frame(&photo, &row)?;
        }
        let Some(json) = row.resolved_json.as_deref() else {
            return Ok(ShadowStart::Nothing);
        };
        let recipe: ResolvedRecipe =
            serde_json::from_str(json).map_err(|e| Error::InvalidData(e.to_string()))?;
        Ok(ShadowStart::Render {
            spec: Box::new(RenderSpec {
                raw: PathBuf::from(&photo.raw_path),
                recipe,
                studio_cleanup: self.effective_cleanup(&row)?,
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
        if old_preview.is_none()
            && let Some(readiness) = self.readiness.lock().unwrap().clone()
        {
            readiness.record(
                "arrival_preview",
                self.clock.now_ms().saturating_sub(photo.created_at),
            )?;
        }
        for old in [old_preview, old_thumbnail].into_iter().flatten() {
            if old != new_preview
                && old != new_thumbnail
                && let Err(error) = self.files.remove(Path::new(&old))
            {
                tracing::warn!(photo_id, %error, "previous native preview not removed");
            }
        }
        self.events.emit(AppEvent::DevelopChanged { photo_id });
        // NE12 (projection L2): a native photo's Adjusted preview is this file.
        if row.source == DevelopSource::Native {
            self.events.emit(AppEvent::PhotoChanged {
                photo_id,
                session_id: photo.session_id,
            });
        }
        Ok(())
    }

    /// NE12 (book `10M` MC-ND13 §1, §7; projection L10, L11): at a native photo's develop start,
    /// its composition takes the engine's oriented native size as its frame with
    /// `frame_source = native` and the fingerprint `{native, size, raw_decoder, lens_correction:
    /// on, perspective: null}`: completed as at arrival when it has no frame yet, or by MC-ND13
    /// §7's source rows from Capture One's frame. A frame that is native already is left alone
    /// (a decoder change is Re-develop's, NE14).
    fn adopt_native_frame(&self, photo: &Photo, row: &PhotoDevelop) -> Result<()> {
        let Some(info) = row.raw_info.as_ref() else {
            return Ok(());
        };
        let composition = self.store.composition(photo.id)?;
        if composition
            .fingerprint
            .as_ref()
            .is_some_and(|f| f.source == FrameSource::Native)
        {
            return Ok(());
        }
        let identity = self.engine.identity()?;
        let raw_decoder = identity
            .get("raw_decoder")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned();
        let commit = self.store.adopt_native_frame(
            photo.id,
            Fingerprint {
                frame: Frame {
                    w: i64::from(info.width),
                    h: i64::from(info.height),
                },
                source: FrameSource::Native,
                geometry: EditorGeometry::default(),
                native: Some(NativeFrame {
                    raw_decoder,
                    lens_correction: true,
                    perspective: None,
                }),
            },
        )?;
        let mut sessions = Vec::new();
        for (photo_id, session_id) in commit.needs_review.iter().chain(&commit.changed) {
            self.events.emit(AppEvent::PhotoChanged {
                photo_id: *photo_id,
                session_id: *session_id,
            });
            sessions.push(*session_id);
        }
        if !commit.needs_review.is_empty() {
            sessions.dedup();
            for session_id in sessions {
                self.events.emit(AppEvent::SessionChanged { session_id });
            }
        }
        Ok(())
    }

    // --- NE12: the development source (book `10M` MC-ND14 §2) ---

    /// `session_source_set` (MC-ND14 §2): the session's own source becomes `source`, and every
    /// photo of it that is not `pinned` takes it; pinned photos keep theirs. A photo switched to
    /// native has its develop queued (`background`, projection L14) and its framing follows
    /// MC-ND13 §7 when that develop starts; one switched to Capture One follows today's path
    /// (its preview render, its colour tag). Returns the photos switched.
    pub fn set_session_source(&self, session_id: i64, source: DevelopSource) -> Result<Vec<i64>> {
        if session_id == 1 {
            return Err(Error::InvalidValue(
                "Unassigned photos take the development setting".into(),
            ));
        }
        crate::services::retention::ensure_session_not_cleared(self.store.as_ref(), session_id)?;
        // PC-1: every photo's row exists before "pinned" is read.
        for photo in self.store.photos_in_session(session_id)? {
            self.get(photo.id)?;
        }
        let at = self.clock.now_ms();
        let mut switched: Vec<i64> = Vec::new();
        self.store.transaction(&mut |tx| {
            switched.clear();
            tx.set_session_development_source(session_id, source)?;
            for photo in tx.photos(session_id)? {
                let Some(row) = tx.photo_develop(photo.id)? else {
                    continue;
                };
                if row.pin_state == PinState::Pinned || row.source == source {
                    continue;
                }
                switch_source_in(tx, &photo, source, false, at)?;
                switched.push(photo.id);
            }
            Ok(())
        })?;
        for photo_id in &switched {
            self.events.emit(AppEvent::DevelopChanged {
                photo_id: *photo_id,
            });
            self.events.emit(AppEvent::PhotoChanged {
                photo_id: *photo_id,
                session_id,
            });
        }
        self.events.emit(AppEvent::SessionChanged { session_id });
        Ok(switched)
    }

    /// `develop_natively(photo_ids)` (MC-ND14 §2, §4): each chosen Capture One photo, pinned ones
    /// included, becomes native as a person's action on it (MC-ND9 §4: `retouch_gen += 1`, after
    /// it is raised to the RAW's, and its own session's `change_seq += 1`). A pinned photo stays
    /// pinned and is re-resolved on its pins on the current engine (MC-ND9 §6); its develop is
    /// queued at `background`. Photos already native are left as they are.
    pub fn develop_natively(&self, photo_ids: &[i64]) -> Result<Vec<DevelopView>> {
        let mut ids: Vec<i64> = Vec::new();
        for id in photo_ids {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        for id in &ids {
            crate::services::retention::ensure_photo_not_cleared(self.store.as_ref(), *id)?;
            let row = self.get(*id)?;
            if let Err(error) = self.cache_raw_info(&row) {
                // Not resolvable now (no engine, hash pending): the source still changes and the
                // photo resolves when its develop starts.
                if !not_resolvable(&error) {
                    return Err(error);
                }
            }
        }
        let at = self.clock.now_ms();
        let mut touched: Vec<(i64, i64)> = Vec::new();
        self.store.transaction(&mut |tx| {
            touched.clear();
            for id in &ids {
                let photo = tx.photo(*id)?;
                let Some(before) = tx.photo_develop(*id)? else {
                    continue;
                };
                if before.source == DevelopSource::Native {
                    continue;
                }
                let revs = match before.pin_state {
                    PinState::Following => [Rev::Current; 3],
                    PinState::LookPinned => {
                        [Rev::Current, Rev::Pinned(before.look_rev), Rev::Current]
                    }
                    PinState::Pinned => [
                        Rev::Pinned(before.baseline_rev),
                        Rev::Pinned(before.look_rev),
                        Rev::Pinned(before.session_rev),
                    ],
                };
                match resolve_in(
                    tx,
                    self.engine.as_ref(),
                    &photo,
                    &before,
                    &before.state(),
                    revs,
                ) {
                    Ok(after) => {
                        if after != before.state() {
                            tx.restore_photo_develop(*id, &after)?;
                        }
                    }
                    Err(error) if not_resolvable(&error) => {}
                    Err(error) => return Err(error),
                }
                switch_source_in(tx, &photo, DevelopSource::Native, true, at)?;
                touched.push((*id, photo.session_id));
            }
            Ok(())
        })?;
        for (photo_id, _) in &touched {
            self.events.emit(AppEvent::DevelopChanged {
                photo_id: *photo_id,
            });
        }
        if !touched.is_empty() {
            let sessions: Vec<i64> = touched.iter().map(|(_, s)| *s).collect();
            self.history.announce(&touched, &sessions);
        }
        self.views(&ids)
    }

    // --- NE13: outputs (book `10M` MC-ND9 §5, MC-ND10; master plan PC-4) ---

    /// PC-4: the one generation reader. A native photo answers from its develop row
    /// (`adjusted_gen`, `rendered_gen`, `retouch_gen`); a Capture One photo (or one without a
    /// row) from its RAW's `raw_state` (zeros when the RAW has none yet).
    pub fn generations(&self, photo_id: i64) -> Result<Generations> {
        if let Some(row) = self.develop.photo_develop(photo_id)?
            && row.source == DevelopSource::Native
        {
            return Ok(Generations {
                adjusted: row.adjusted_gen,
                rendered: row.rendered_gen,
                retouch: row.retouch_gen,
            });
        }
        let photo = self.store.photo(photo_id)?;
        Ok(self
            .store
            .preview_state(&photo.raw_path)?
            .map_or_else(Generations::default, |state| Generations {
                adjusted: state.adjusted_gen,
                rendered: state.rendered_gen,
                retouch: state.retouch_gen,
            }))
    }

    /// SC4 (MC-ND10 §1, projection L4): the photo's effective clean-up as the render key's
    /// `cleanup` (its decisions' result hash, or `"off"`).
    pub fn effective_cleanup(&self, row: &PhotoDevelop) -> Result<String> {
        let mut out = CLEANUP_OFF.to_owned();
        self.store.transaction(&mut |tx| {
            out = effective_cleanup_in(tx, row)?;
            Ok(())
        })?;
        Ok(out)
    }

    /// MC-ND10 §1, §3 (MC-ND9 §6, MC-ND15 §3): a native photo's output as it stands now. The
    /// photo is resolved as any automatic resolve does (a `pinned` photo keeps its stored
    /// `resolved_json`; nothing is queued), then its spec at purpose `output` and its output
    /// render key `render_key(resolved_hash, cleanup, output)` (projection L10; SC4: `cleanup` is
    /// the effective clean-up). Refused for a
    /// Capture One photo.
    pub fn output_start(&self, photo_id: i64) -> Result<OutputStart> {
        let row = self.resolve_with(photo_id, false)?;
        if row.source != DevelopSource::Native {
            return Err(Error::InvalidValue(format!(
                "photo {photo_id} is not natively developed"
            )));
        }
        let (Some(json), Some(hash)) = (row.resolved_json.as_deref(), row.resolved_hash.as_deref())
        else {
            return Err(Error::InvalidData(format!(
                "photo {photo_id} has no resolved recipe"
            )));
        };
        let recipe: ResolvedRecipe =
            serde_json::from_str(json).map_err(|e| Error::InvalidData(e.to_string()))?;
        let photo = self.store.photo(photo_id)?;
        let cleanup = self.effective_cleanup(&row)?;
        Ok(OutputStart {
            render_key: render_key(hash, &cleanup, RenderPurpose::Output),
            spec: RenderSpec {
                raw: PathBuf::from(&photo.raw_path),
                recipe,
                studio_cleanup: cleanup,
                purpose: RenderPurpose::Output,
            },
            adjusted: row.adjusted_gen,
        })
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

// --- NE8: the wire's changes and the view's controls ---

/// A look's name: trimmed, not empty, at most 60 characters (as a template shot's).
fn look_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err(Error::InvalidValue("look name".into()));
    }
    Ok(name.to_owned())
}

/// The layer of `layers` a change is written to.
fn layer_mut(layers: &mut RecipeLayers, layer: LayerName) -> &mut Layer {
    match layer {
        LayerName::Global => &mut layers.global,
        LayerName::Subject => &mut layers.subject,
        LayerName::Background => &mut layers.background,
    }
}

/// MC-ND8 §2 on a change set: each value in its control's range (Subject and Background take
/// only their controls), refused and never clamped; `null` (not held) only for a registered
/// control of the layer.
fn validate_changes(changes: &Layer, layer: LayerName) -> Result<()> {
    let tonal_only = layer != LayerName::Global;
    let held: Layer = changes
        .iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(id, value)| (id.clone(), value.clone()))
        .collect();
    validate_layer(&held, tonal_only)?;
    for (id, _) in changes.iter().filter(|(_, value)| value.is_null()) {
        if !CONTROLS
            .iter()
            .any(|spec| spec.id == id && (!tonal_only || spec.tonal))
        {
            return Err(Error::ControlOutOfRange(id.clone()));
        }
    }
    Ok(())
}

/// A value is written (the layer holds it); `null` removes the control (not held).
fn apply_changes(target: &mut Layer, changes: &Layer) {
    for (id, value) in changes {
        if value.is_null() {
            target.remove(id);
        } else {
            target.insert(id.clone(), value.clone());
        }
    }
}

/// NE8 Task 1: per layer, every control of the stored recipe with whether the photo layer holds
/// it. Empty before the photo's first resolve.
fn controls_view(row: &PhotoDevelop) -> Result<DevelopControlsView> {
    let Some(json) = row.resolved_json.as_deref() else {
        return Ok(DevelopControlsView::default());
    };
    let recipe: ResolvedRecipe =
        serde_json::from_str(json).map_err(|e| Error::InvalidData(e.to_string()))?;
    let values = |resolved: &Layer, held: &Layer| {
        CONTROLS
            .iter()
            .filter_map(|spec| {
                resolved.get(spec.id).map(|value| {
                    (
                        spec.id.to_owned(),
                        DevelopControlValue {
                            value: value.clone(),
                            held_by_photo: held.contains_key(spec.id),
                        },
                    )
                })
            })
            .collect()
    };
    Ok(DevelopControlsView {
        global: values(&recipe.develop, &row.overrides.global),
        subject: values(&recipe.subject, &row.overrides.subject),
        background: values(&recipe.background, &row.overrides.background),
    })
}

// --- NE6: resolving and committing inside a transaction (MC-ND9 §2–§4, §6) ---

/// The RAW's facts of the row, cached by the caller before the transaction; asked of the engine
/// (and cached) when a caller inside a shared transaction meets a row without them.
fn raw_info_in(
    tx: &mut dyn StoreTx,
    engine: &dyn DevelopEngine,
    photo: &Photo,
    row: &PhotoDevelop,
) -> Result<RawInfo> {
    if let Some(info) = row.raw_info.clone() {
        return Ok(info);
    }
    let info = engine.raw_info(Path::new(&photo.raw_path))?;
    tx.set_photo_develop_raw_info(photo.id, &info)?;
    Ok(info)
}

/// MC-ND8 §4 on the chosen revisions: `state`'s look, its own layer, and for each of baseline,
/// look and session either the newest revision or a pinned one; the current engine. Returns
/// `state` with the revisions used and the stored resolve filled in.
fn resolve_in(
    tx: &mut dyn StoreTx,
    engine: &dyn DevelopEngine,
    photo: &Photo,
    row: &PhotoDevelop,
    state: &DevelopState,
    [baseline_rev, look_rev, session_rev]: [Rev; 3],
) -> Result<DevelopState> {
    let raw_hash = photo
        .raw_hash
        .clone()
        .ok_or_else(|| Error::NotFound(format!("{HASH_PENDING}: photo {}", photo.id)))?;
    let identity = engine.identity()?;
    let info = raw_info_in(tx, engine, photo, row)?;
    let camera = camera_key(info.make.as_deref(), info.model.as_deref());
    // MC-ND8 §7–§8: an unknown camera matches no baseline.
    let baseline = match (camera.as_str(), baseline_rev) {
        ("UNKNOWN", _) | (_, Rev::Pinned(None)) => None,
        (_, Rev::Current) => tx.develop_baseline(&camera, None)?,
        (_, Rev::Pinned(rev)) => tx.develop_baseline(&camera, rev)?,
    };
    // Projection L23: a look that no longer exists is kept on the photo and resolves as no look.
    let look = match (state.look_id, look_rev) {
        (None, _) | (_, Rev::Pinned(None)) => None,
        (Some(id), Rev::Current) => tx.develop_look(id, None)?,
        (Some(id), Rev::Pinned(rev)) => tx.develop_look(id, rev)?,
    };
    let session = match session_rev {
        Rev::Pinned(None) => None,
        Rev::Current => tx.develop_session_layer(photo.session_id, None)?,
        Rev::Pinned(rev) => tx.develop_session_layer(photo.session_id, rev)?,
    };
    let (width, height) = info.preview_size();
    let analysis = analysis_key(&raw_hash, &identity, [width, height]);
    let empty = RecipeLayers::default();
    let recipe = resolve(
        &camera,
        baseline.as_ref(),
        [
            look.as_ref().map_or(&empty, |l| &l.revision.layers),
            session.as_ref().map_or(&empty, |s| &s.overrides),
            &state.overrides,
        ],
        look.as_ref().and_then(|l| l.revision.matched.clone()),
        identity.clone(),
        analysis.clone(),
    );
    let hash = resolved_hash(&recipe)?;
    // SC4 (projection L5): the stored render key carries the effective clean-up.
    let key = render_key(
        &hash,
        &effective_cleanup_in(tx, row)?,
        RenderPurpose::Preview,
    );
    Ok(DevelopState {
        pins: Pins {
            baseline_rev: baseline.map(|b| b.rev),
            look_rev: look.map(|l| l.revision.rev),
            session_rev: session.map(|s| s.rev),
        },
        engine: Some(
            serde_json::to_string(&identity).map_err(|e| Error::InvalidData(e.to_string()))?,
        ),
        resolved_json: Some(
            String::from_utf8(canonical_bytes(&recipe)?)
                .map_err(|e| Error::InvalidData(e.to_string()))?,
        ),
        resolved_hash: Some(hash),
        analysis_key: Some(analysis),
        render_key: Some(key),
        ..state.clone()
    })
}

/// MC-ND9 §3, §6 for an automatic resolve: what the row's state follows. `None` for a pinned
/// row that has its stored recipe (nothing automatic touches it).
fn automatic_state_in(
    tx: &mut dyn StoreTx,
    engine: &dyn DevelopEngine,
    photo: &Photo,
    row: &PhotoDevelop,
) -> Result<Option<DevelopState>> {
    let revs = match row.pin_state {
        PinState::Following => [Rev::Current; 3],
        PinState::LookPinned => [Rev::Current, Rev::Pinned(row.look_rev), Rev::Current],
        PinState::Pinned if row.resolved_json.is_some() => return Ok(None),
        PinState::Pinned => [
            Rev::Pinned(row.baseline_rev),
            Rev::Pinned(row.look_rev),
            Rev::Pinned(row.session_rev),
        ],
    };
    resolve_in(tx, engine, photo, row, &row.state(), revs).map(Some)
}

/// MC-ND9 §2's cell for a person's `event` on `row`, resolved when the cell resolves (on the
/// current engine). `picked`: the look picker's look (projection L11: `look_rev` becomes its
/// current revision in every state).
fn person_state_in(
    tx: &mut dyn StoreTx,
    engine: &dyn DevelopEngine,
    photo: &Photo,
    row: &PhotoDevelop,
    event: PinEvent,
    picked: Option<Option<LookId>>,
    write: &dyn Fn(&mut RecipeLayers),
) -> Result<DevelopState> {
    let t = next_pin_state(row.pin_state, event);
    let mut state = row.state();
    state.pin_state = t.state;
    if let Some(by_hand) = t.by_hand {
        state.by_hand = by_hand;
    }
    match t.overrides {
        OverridesChange::Keep => {}
        OverridesChange::Write => write(&mut state.overrides),
        OverridesChange::Clear => state.overrides = RecipeLayers::default(),
    }
    let mut look = t.look;
    if let Some(picked) = picked {
        state.look_id = picked;
        look = PinChange::Current;
    }
    if t.engine == PinChange::Unchanged {
        return Ok(state);
    }
    resolve_in(
        tx,
        engine,
        photo,
        row,
        &state,
        [
            Rev::of(t.baseline, row.baseline_rev),
            Rev::of(look, row.look_rev),
            Rev::of(t.session, row.session_rev),
        ],
    )
}

/// Writes `after` and moves the counters of MC-ND9 §4 (projection L13–L15): a changed render key
/// moves `adjusted_gen` (and, while `queue` and the photo is Capture One's, queues its shadow
/// preview); when a person caused it and the photo is native, also `retouch_gen` and the
/// change sequence of the photo's own session (PC-2: a shadow recipe never dirties). Returns
/// whether the render key changed.
fn commit_in(
    tx: &mut dyn StoreTx,
    photo: &Photo,
    before: &PhotoDevelop,
    after: &DevelopState,
    origin: Origin,
    queue: Queue,
    at: i64,
) -> Result<bool> {
    let changed = before.render_key != after.render_key;
    if before.state() == *after {
        return Ok(false);
    }
    tx.restore_photo_develop(photo.id, after)?;
    let mut bumps = counters_for(origin, changed);
    if before.source != DevelopSource::Native {
        bumps.retouch = false;
    }
    if bumps.adjusted || bumps.retouch {
        // NE12 (projection L3): a native photo's new recipe is developed whatever the shadow
        // switch says (its preview is its Adjusted preview).
        let queue = changed
            && match before.source {
                DevelopSource::CaptureOne => queue.shadow,
                DevelopSource::Native => queue.native,
            };
        tx.bump_photo_develop(photo.id, bumps, queue, at)?;
    }
    if bumps.retouch {
        tx.touch_session(photo.session_id, at)?;
    }
    Ok(changed)
}

/// Which `develop_native` rows a changed render key queues (NE12): a Capture One photo's shadow
/// preview while the switch is on, a native photo's own preview unless the caller renders it.
#[derive(Debug, Clone, Copy)]
struct Queue {
    shadow: bool,
    native: bool,
}

impl Queue {
    /// A change whose renders follow: the shadow switch for Capture One photos, always for
    /// native ones.
    fn of(shadow: bool) -> Self {
        Self {
            shadow,
            native: true,
        }
    }
}

/// NE12 (MC-ND14 §2, projection L13, L14): one photo takes `source` inside the caller's
/// transaction. To native: its `retouch_gen` is first raised to the RAW's, `adjusted_gen += 1`
/// (its preview is now the native one) and its develop is queued at `background`; as a person's
/// action (Develop natively) also `retouch_gen += 1` and its session's `change_seq += 1`. To
/// Capture One: its preview render and its colour tag follow today's path.
fn switch_source_in(
    tx: &mut dyn StoreTx,
    photo: &Photo,
    source: DevelopSource,
    person: bool,
    at: i64,
) -> Result<()> {
    tx.set_photo_develop_source(photo.id, source, at)?;
    match source {
        DevelopSource::Native => {
            tx.bump_photo_develop(
                photo.id,
                crate::mechanisms::develop::Bumps {
                    adjusted: true,
                    retouch: person,
                },
                true,
                at,
            )?;
            if person {
                tx.touch_session(photo.session_id, at)?;
            }
        }
        DevelopSource::CaptureOne => {
            drop_perspective_in(tx, photo.id, at)?;
            tx.enqueue_render_preview(&photo.raw_path, at)?;
            if matches!(
                photo.classification,
                Classification::Main | Classification::Condition
            ) {
                tx.enqueue_mirror_tag(&photo.raw_path, photo.id, at)?;
            }
        }
    }
    Ok(())
}

/// NE16 fix 1 (MC-ND13 §2, §7; MC-ND14 §2): a photo leaving native takes its perspective with it,
/// inside the switch's transaction, as MC-ND13 §7's "perspective removed" row: the frame is the
/// source frame again, the native fingerprint's perspective null, the default re-made
/// (`origin = default`) or `needs_review` (`geometry`) with the mapped proposal (`origin = user`).
/// A saved composition change (revision + 1, dirty as 10D MC-29). From there the frame follows
/// NE12's native → Capture One row when Capture One's first frame arrives.
fn drop_perspective_in(tx: &mut dyn StoreTx, photo_id: i64, at: i64) -> Result<()> {
    let current = tx.composition(photo_id)?;
    if current.perspective.is_none() {
        return Ok(());
    }
    let row = tx
        .photo_develop(photo_id)?
        .ok_or_else(|| Error::NotFound(format!("develop row of photo {photo_id}")))?;
    let (source, f35) = crate::services::composition::native_source_of(&row)?;
    let target = crate::services::composition::perspective_change(&current, None, source, f35)?;
    tx.save_perspective_composition(&target, at)?;
    Ok(())
}

/// The engine cannot resolve this photo now (none bound, or the RAW's hash is not computed).
fn not_resolvable(error: &Error) -> bool {
    matches!(error, Error::EngineUnavailable)
        || matches!(error, Error::NotFound(text) if text.starts_with(HASH_PENDING))
}

/// SC6 (projection L20): why clean-up does not apply to a native photo with a row.
fn skip_reason(classification: Classification, enabled: bool) -> &'static str {
    match classification {
        Classification::Condition => "condition",
        Classification::Deleted => "deleted",
        _ if !enabled => "disabled",
        _ => "condition",
    }
}

/// SC6 Task 6 (MC-ND9 §2, §4; projection L6, L7, L24) inside the action's (or its undo's)
/// transaction, after the photo's clean-up inputs were written: the develop row takes `target`
/// (undo / redo: the step's state, its render key following the effective clean-up now) or the
/// person's transition (a native photo: "the person writes the photo layer", re-resolved when it
/// can be; MC-ND9 §2's state otherwise), committed as a person's action; then, when clean-up
/// applies to the photo before or after (`enabled` = the switch before and after) and the render
/// key did not already move them, `retouch_gen` and the session's `change_seq` move. A native
/// photo gets its `manual` job. Returns the develop state after and whether the photo was
/// retouched.
#[allow(clippy::too_many_arguments)]
fn cleanup_commit_in(
    tx: &mut dyn StoreTx,
    engine: &dyn DevelopEngine,
    photo: &Photo,
    before: Option<&PhotoDevelop>,
    enabled: [bool; 2],
    target: Option<&DevelopState>,
    queue: Queue,
    at: i64,
) -> Result<(Option<DevelopState>, bool)> {
    let Some(before) = before else {
        return Ok((None, false));
    };
    let native = before.source == DevelopSource::Native;
    let applies = enabled.iter().any(|&on| {
        applies_to(
            before.source,
            photo.classification,
            on,
            &CleanupPreset::default(),
        )
        .applies
    });
    if !applies {
        // L24: stored, one undo step, no counter moves and no develop transition.
        return Ok((Some(before.state()), false));
    }
    let after = match target {
        Some(target) => {
            let mut state = target.clone();
            if let Some(hash) = state.resolved_hash.as_deref() {
                state.render_key = Some(render_key(
                    hash,
                    &effective_cleanup_in(tx, before)?,
                    RenderPurpose::Preview,
                ));
            }
            state
        }
        None if native => match person_state_in(
            tx,
            engine,
            photo,
            before,
            PinEvent::PersonWrites,
            None,
            &|_| {},
        ) {
            Ok(state) => state,
            Err(error) if not_resolvable(&error) => {
                let t = next_pin_state(before.pin_state, PinEvent::PersonWrites);
                let mut state = before.state();
                state.pin_state = t.state;
                state.by_hand = t.by_hand.unwrap_or(state.by_hand);
                state
            }
            Err(error) => return Err(error),
        },
        None => before.state(),
    };
    let moved = commit_in(tx, photo, before, &after, Origin::Person, queue, at)?;
    if !moved {
        tx.bump_photo_develop(
            photo.id,
            crate::mechanisms::develop::Bumps {
                adjusted: false,
                retouch: true,
            },
            false,
            at,
        )?;
        tx.touch_session(photo.session_id, at)?;
    }
    if native {
        tx.queue_studio_cleanup(photo.id, "manual", at)?;
    }
    Ok((Some(after), true))
}

/// NE6 (projection L4, L10): what the undo history and Back to template need of the develop row.
impl DevelopHook for DevelopService {
    fn looks(&self) -> (Option<LookId>, Option<LookId>) {
        DevelopService::looks(self)
    }

    fn queues_shadow(&self) -> bool {
        DevelopService::queues_shadow(self)
    }

    /// Back to template's re-stamp (projection L10): the look picker on the photo inside the
    /// template step. When the photo cannot be resolved now the look, its revision, the state
    /// and the mark are written and the recipe waits for its next resolve.
    fn pick_look_in(
        &self,
        tx: &mut dyn StoreTx,
        photo_id: i64,
        look_id: Option<LookId>,
        at: i64,
    ) -> Result<()> {
        let photo = tx.photo(photo_id)?;
        let Some(before) = tx.photo_develop(photo_id)? else {
            return Ok(());
        };
        if before.look_id == look_id {
            return Ok(());
        }
        let after = match person_state_in(
            tx,
            self.engine.as_ref(),
            &photo,
            &before,
            PinEvent::PersonWrites,
            Some(look_id),
            &|_| {},
        ) {
            Ok(after) => after,
            // Back to template must not fail on a photo the engine cannot resolve now (no
            // engine, hash pending, a file it cannot read): the look is stamped, the state
            // follows the table, and the photo resolves on its next view.
            Err(error) => {
                if !not_resolvable(&error) {
                    tracing::warn!(photo_id, %error, "look re-stamped without a resolve");
                }
                let t = next_pin_state(before.pin_state, PinEvent::PersonWrites);
                let mut state = before.state();
                state.look_id = look_id;
                state.pin_state = t.state;
                state.by_hand = t.by_hand.unwrap_or(state.by_hand);
                state.pins.look_rev = match look_id {
                    Some(id) => tx.develop_look(id, None)?.map(|l| l.revision.rev),
                    None => None,
                };
                // The stored recipe was the old look's: the next resolve computes it again.
                state.resolved_json = None;
                state.resolved_hash = None;
                state
            }
        };
        commit_in(
            tx,
            &photo,
            &before,
            &after,
            Origin::Person,
            Queue::of(self.shadow_previews()),
            at,
        )?;
        Ok(())
    }

    fn classification_changed(&self, photo_ids: &[i64]) {
        self.follow_classification(photo_ids);
    }

    /// SC6 (projection L7): undo / redo of a clean-up action. While the photo's clean-up inputs
    /// and its develop row's person fields are as the step left them (else `false`), the inputs
    /// and the develop state are restored (its render key following the effective clean-up
    /// now), counted as a person's action, and the photo's `manual` job queued.
    fn apply_cleanup_step_in(
        &self,
        tx: &mut dyn StoreTx,
        photo_id: i64,
        expected: &CleanupStepState,
        target: &CleanupStepState,
        at: i64,
    ) -> Result<bool> {
        let photo = tx.photo(photo_id)?;
        let current = tx
            .photo_cleanup(photo_id)?
            .map(|r| r.inputs())
            .unwrap_or_default();
        if current != expected.inputs {
            return Ok(false);
        }
        let develop = tx.photo_develop(photo_id)?;
        let same_develop = match (&develop, &expected.develop) {
            (Some(row), Some(state)) => row.state().person_fields() == state.person_fields(),
            (None, None) => true,
            _ => false,
        };
        if !same_develop {
            return Ok(false);
        }
        tx.put_cleanup_inputs(photo_id, &target.inputs, at)?;
        cleanup_commit_in(
            tx,
            self.engine.as_ref(),
            &photo,
            develop.as_ref(),
            [expected.inputs.enabled, target.inputs.enabled],
            target.develop.as_ref(),
            Queue::of(self.shadow_previews()),
            at,
        )?;
        Ok(true)
    }

    /// MC-ND9 §2's undo / redo row: while the photo's look, layer, mark and state are as the
    /// step left them (else `false`), `target` is restored exactly, with no engine call; the
    /// counters move as for any person's action (§4).
    fn apply_step_in(
        &self,
        tx: &mut dyn StoreTx,
        photo_id: i64,
        expected: &DevelopState,
        target: &DevelopState,
        at: i64,
    ) -> Result<bool> {
        let photo = tx.photo(photo_id)?;
        let Some(current) = tx.photo_develop(photo_id)? else {
            return Ok(false);
        };
        if current.state().person_fields() != expected.person_fields() {
            return Ok(false);
        }
        commit_in(
            tx,
            &photo,
            &current,
            target,
            Origin::Person,
            Queue::of(self.shadow_previews()),
            at,
        )?;
        Ok(true)
    }
}

#[cfg(test)]
mod ne20_editing_needed {
    use super::editing_needed;
    use crate::domain::develop::DevelopSource;

    #[test]
    fn ne20_c1_setting_capture_one_no_photos_is_needed() {
        assert!(editing_needed(DevelopSource::CaptureOne, false));
    }

    #[test]
    fn ne20_c1_setting_native_no_photos_is_not_needed() {
        assert!(!editing_needed(DevelopSource::Native, false));
    }

    #[test]
    fn ne20_c1_native_with_an_unpinned_capture_one_photo_is_needed() {
        assert!(editing_needed(DevelopSource::Native, true));
    }

    #[test]
    fn ne20_c1_native_with_only_pinned_capture_one_photos_is_not_needed() {
        // Only pinned Capture One photos: the store's question "some unpinned one?" answers no.
        assert!(!editing_needed(DevelopSource::Native, false));
    }
}
