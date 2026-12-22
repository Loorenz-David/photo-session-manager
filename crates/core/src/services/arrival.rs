use crate::{
    Result,
    domain::{
        camera::DeliveryOutcome,
        photo::{Classification, NewPhoto, PhotoSource},
    },
    events::AppEvent,
    mechanisms::{
        arrival::{attribute, is_candidate, path_key},
        canon::canon,
        hash::sha256_file,
    },
    ports::{
        camera::{ArrivalFollow, CameraProvider},
        clock::Clock,
        editing::EditingProvider,
        events::EventSink,
        store::{ArrivalInserted, Store},
    },
};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant, UNIX_EPOCH},
};

/// A file seen but not yet accepted. It is accepted at the first check that finds it unchanged
/// since the previous one. Owner correction A10 (2026-11-18): the give-up counts *checks*, not
/// wall time, so a background loop held up elsewhere can never drop a file that is complete
/// (the work Mac lost three filed photos to a 120 s wall-clock limit while the loop was busy).
struct Pending {
    first: (u64, std::time::SystemTime),
    checks: u32,
    next: Instant,
    event_ids: Vec<i64>,
}

/// Checks (about one a second) a file may keep changing, or stay missing, before it is given up
/// as `stability_timeout`.
pub const STABILITY_CHECKS: u32 = 120;

pub struct ArrivalService {
    pub store: std::sync::Arc<dyn Store>,
    pub editing: std::sync::Arc<dyn EditingProvider>,
    pub camera: std::sync::Arc<dyn CameraProvider>,
    pub events: std::sync::Arc<dyn EventSink>,
    pub clock: std::sync::Arc<dyn Clock>,
    pub current_shots: std::sync::Arc<crate::services::current_shot::CurrentShots>,
    capture_root_cache: Mutex<Option<PathBuf>>,
    /// 10E R-I28: with the direct camera adapter the capture root comes from the receiver's
    /// formula (`canon(<document>/Capture)`) instead of the editing provider.
    capture_root_source: Option<CaptureRootFn>,
    /// NE20 (MC-ND14 §6): the capture roots scanned and watched, the first being the root new
    /// files are filed under; without it, the one capture root.
    capture_roots_source: Option<CaptureRootsFn>,
    /// NE20: whether the filing root (`capture_root`, as before NE20) is added to the list when
    /// it is not in it (while Capture One is in the app's path).
    capture_roots_with_filing: bool,
    capture_roots_cache: Mutex<Option<Vec<PathBuf>>>,
    follow: Option<std::sync::Arc<dyn ArrivalFollow>>,
    follow_capture: bool,
    pending: Mutex<HashMap<PathBuf, Pending>>,
    /// NE4 (PC-2): whether an arriving photo gets its background native preview's job row.
    develop: Option<std::sync::Arc<crate::services::develop::DevelopService>>,
}

pub type CaptureRootFn = std::sync::Arc<dyn Fn() -> Result<PathBuf> + Send + Sync>;
/// NE20 (MC-ND14 §6): the list of capture roots, in order (see [`capture_roots`]).
pub type CaptureRootsFn = std::sync::Arc<dyn Fn() -> Result<Vec<PathBuf>> + Send + Sync>;

/// NE20 (book `10M` MC-ND14 §6, plan A6): the capture roots, in order: the app-owned root, then
/// the Capture One root while it is still needed (a photo that is not cleared has its RAW there,
/// or Capture One is in the app's path). Paths are compared canonical (05A MC-1): the callers pass
/// canonical paths, and a Capture One root equal to the app-owned root is listed once.
pub fn capture_roots(
    app_root: &Path,
    capture_one_root: Option<&Path>,
    capture_one_needed: bool,
) -> Vec<PathBuf> {
    let mut roots = vec![app_root.to_path_buf()];
    if capture_one_needed
        && let Some(root) = capture_one_root
        && !roots.iter().any(|r| same_root(r, root))
    {
        roots.push(root.to_path_buf());
    }
    roots
}

fn same_root(a: &Path, b: &Path) -> bool {
    let trim = |p: &Path| p.to_string_lossy().trim_end_matches('/').to_owned();
    trim(a) == trim(b)
}

/// NE20 (MC-ND14 §6): whether a photo of a session that is not cleared has its RAW under `root`
/// (`root` canonical). Read from the stored rows; no file and no provider is asked.
pub fn raws_kept_under(store: &dyn Store, root: &Path) -> Result<bool> {
    let cleared = store.cleared_sessions()?;
    let mut sessions: Vec<i64> = store
        .session_list_records()?
        .iter()
        .map(|record| record.session.session.id)
        .collect();
    sessions.push(1);
    sessions.sort_unstable();
    sessions.dedup();
    for id in sessions {
        if cleared.contains(&id) {
            continue;
        }
        if store
            .photos_in_session(id)?
            .iter()
            .any(|photo| Path::new(&photo.raw_path).starts_with(root))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

impl ArrivalService {
    pub fn new(
        store: std::sync::Arc<dyn Store>,
        editing: std::sync::Arc<dyn EditingProvider>,
        camera: std::sync::Arc<dyn CameraProvider>,
        events: std::sync::Arc<dyn EventSink>,
        clock: std::sync::Arc<dyn Clock>,
    ) -> Self {
        Self {
            store,
            editing,
            camera,
            events,
            clock,
            current_shots: std::sync::Arc::new(
                crate::services::current_shot::CurrentShots::default(),
            ),
            capture_root_cache: Mutex::new(None),
            capture_root_source: None,
            capture_roots_source: None,
            capture_roots_with_filing: false,
            capture_roots_cache: Mutex::new(None),
            follow: None,
            follow_capture: false,
            pending: Mutex::new(HashMap::new()),
            develop: None,
        }
    }
    /// NE4 (PC-2, projection L4, L9): the arrival transaction asks `develop` whether to queue
    /// the shadow preview's job (the switch is read at each arrival, so a saved "off" holds
    /// without a rebuild).
    pub fn with_develop(
        mut self,
        develop: std::sync::Arc<crate::services::develop::DevelopService>,
    ) -> Self {
        self.develop = Some(develop);
        self
    }
    pub fn with_current_shots(
        mut self,
        shots: std::sync::Arc<crate::services::current_shot::CurrentShots>,
    ) -> Self {
        self.current_shots = shots;
        self
    }
    /// The capture root is resolved by `source` and never asked of the editing provider.
    pub fn with_capture_root(mut self, source: CaptureRootFn) -> Self {
        self.capture_root_source = Some(source);
        self
    }
    /// NE20 (MC-ND14 §6): the capture roots scanned and watched (read once every root exists,
    /// then kept). With `with_filing`, the filing root is added when the list lacks it.
    pub fn with_capture_roots(mut self, source: CaptureRootsFn, with_filing: bool) -> Self {
        self.capture_roots_source = Some(source);
        self.capture_roots_with_filing = with_filing;
        self
    }
    pub fn with_follow(
        mut self,
        follow: std::sync::Arc<dyn ArrivalFollow>,
        follow_capture: bool,
    ) -> Self {
        self.follow = Some(follow);
        self.follow_capture = follow_capture;
        self
    }
    pub fn capture_root(&self) -> Result<PathBuf> {
        let mut cache = self
            .capture_root_cache
            .lock()
            .map_err(|e| crate::Error::InvalidData(e.to_string()))?;
        if let Some(root) = cache.as_ref() {
            return Ok(root.clone());
        }
        let root = match &self.capture_root_source {
            Some(source) => source()?,
            None => fs::canonicalize(self.editing.inspect_document()?.capture_root)?,
        };
        *cache = Some(root.clone());
        Ok(root)
    }
    /// NE20 (MC-ND14 §6): the capture roots, in order (the one capture root without a list).
    pub fn capture_roots(&self) -> Result<Vec<PathBuf>> {
        let Some(source) = &self.capture_roots_source else {
            return Ok(vec![self.capture_root()?]);
        };
        let mut cache = self
            .capture_roots_cache
            .lock()
            .map_err(|e| crate::Error::InvalidData(e.to_string()))?;
        if let Some(roots) = cache.as_ref() {
            return Ok(roots.clone());
        }
        let mut roots = source()?;
        let mut complete = true;
        if self.capture_roots_with_filing {
            drop(cache);
            match self.capture_root() {
                Ok(filing) if !roots.contains(&filing) => roots.push(filing),
                Ok(_) => {}
                Err(_) => complete = false,
            }
            cache = self
                .capture_roots_cache
                .lock()
                .map_err(|e| crate::Error::InvalidData(e.to_string()))?;
        }
        // A root not created yet (the app-owned one before its first file) is not kept: its
        // canonical path is only known once it exists.
        if complete && roots.iter().all(|root| root.is_dir()) {
            *cache = Some(roots.clone());
        }
        Ok(roots)
    }
    /// The root of the list `path` is under (the deepest one), else the first.
    fn root_of(&self, path: &Path) -> Result<PathBuf> {
        let roots = self.capture_roots()?;
        Ok(roots
            .iter()
            .filter(|root| path.starts_with(root))
            .max_by_key(|root| root.components().count())
            .or(roots.first())
            .cloned()
            .unwrap_or_else(|| path.to_path_buf()))
    }
    fn candidate(&self, path: &Path) -> Result<bool> {
        if !path.is_file() {
            return Ok(false);
        }
        let canonical = PathBuf::from(canon(path)?);
        Ok(self
            .capture_roots()?
            .iter()
            .any(|root| is_candidate(&canonical, root, self.camera.raw_extensions())))
    }
    pub fn on_hook_paths(&self, paths: &[String]) -> Result<()> {
        for path in paths {
            let path = Path::new(path);
            if self.candidate(path)? {
                self.accept(path, PhotoSource::Capture)?;
            }
        }
        Ok(())
    }
    pub fn watcher_event(&self, path: &Path) -> Result<()> {
        self.observe(path, "watcher")
    }
    pub fn scan(&self) -> Result<()> {
        let mut candidates = Vec::new();
        // NE20 (MC-ND14 §6, 05A MC-2): every root of the list; with several, one that cannot be
        // read (not created yet, or gone) is logged and the others are still scanned.
        let roots = self.capture_roots()?;
        for (at, root) in roots.iter().enumerate() {
            match Self::list_root(root, &mut candidates) {
                Ok(()) => {}
                Err(error) if roots.len() > 1 => {
                    tracing::warn!(target: "psm::arrival", %error, "arrival.scan_skipped root={at}");
                }
                Err(error) => return Err(error),
            }
        }
        let mut first = Vec::new();
        for path in candidates {
            if self.candidate(&path)? {
                let canonical = PathBuf::from(canon(&path)?);
                let event_id = self.store.record_arrival_event(
                    "scan",
                    &canonical.to_string_lossy(),
                    self.clock.now_ms(),
                    None,
                )?;
                let meta = fs::metadata(&canonical)?;
                first.push((canonical, meta.len(), meta.modified()?, event_id));
            }
        }
        if !first.is_empty() {
            std::thread::sleep(Duration::from_secs(1));
        }
        for (path, len, mtime, event_id) in first {
            if let Ok(meta) = fs::metadata(&path) {
                if meta.len() == len && meta.modified()? == mtime {
                    self.accept(&path, PhotoSource::Capture)?;
                } else {
                    let now = self.clock.mono();
                    let mut pending = self
                        .pending
                        .lock()
                        .map_err(|e| crate::Error::InvalidData(e.to_string()))?;
                    if let Some(state) = pending.get_mut(&path) {
                        state.event_ids.push(event_id);
                    } else {
                        pending.insert(
                            path,
                            Pending {
                                first: (meta.len(), meta.modified()?),
                                checks: 0,
                                next: now + Duration::from_secs(1),
                                event_ids: vec![event_id],
                            },
                        );
                    }
                }
            }
        }
        Ok(())
    }
    fn list_root(root: &Path, candidates: &mut Vec<PathBuf>) -> Result<()> {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if entry.file_name().to_string_lossy().starts_with('.')
                    || entry.file_name() == "CaptureOne"
                {
                    continue;
                }
                for file in fs::read_dir(entry.path())? {
                    candidates.push(file?.path());
                }
            } else {
                candidates.push(entry.path());
            }
        }
        Ok(())
    }
    fn observe(&self, path: &Path, source: &str) -> Result<()> {
        if !self.candidate(path)? {
            return Ok(());
        }
        let canonical = PathBuf::from(canon(path)?);
        let event_id = self.store.record_arrival_event(
            source,
            &canonical.to_string_lossy(),
            self.clock.now_ms(),
            None,
        )?;
        let metadata = fs::metadata(&canonical)?;
        // DF5 (CR12): a file the capture ledger filed (a `done` delivery with this final path and
        // this size) is complete by construction (received, size-checked and renamed into place
        // without replacing, 10E R-I27): taken at once, without the stability look.
        if self
            .store
            .filed_delivery_size(&canonical.to_string_lossy())?
            == Some(metadata.len())
        {
            self.pending
                .lock()
                .map_err(|e| crate::Error::InvalidData(e.to_string()))?
                .remove(&canonical);
            return self.accept(&canonical, PhotoSource::Capture);
        }
        let now = self.clock.mono();
        let mut pending = self
            .pending
            .lock()
            .map_err(|e| crate::Error::InvalidData(e.to_string()))?;
        if let Some(state) = pending.get_mut(&canonical) {
            state.event_ids.push(event_id);
        } else {
            pending.insert(
                canonical,
                Pending {
                    first: (metadata.len(), metadata.modified()?),
                    checks: 0,
                    next: now + Duration::from_secs(1),
                    event_ids: vec![event_id],
                },
            );
        }
        Ok(())
    }
    pub fn tick(&self) -> Result<()> {
        let now = self.clock.mono();
        let mut ready = Vec::new();
        let mut timed_out = Vec::new();
        {
            let mut pending = self
                .pending
                .lock()
                .map_err(|e| crate::Error::InvalidData(e.to_string()))?;
            let due: Vec<_> = pending
                .iter()
                .filter(|(_, v)| now >= v.next)
                .map(|(p, _)| p.clone())
                .collect();
            for path in due {
                let Some(state) = pending.get_mut(&path) else {
                    continue;
                };
                let current = fs::metadata(&path)
                    .ok()
                    .and_then(|meta| Some((meta.len(), meta.modified().ok()?)));
                if current == Some(state.first) {
                    // Unchanged since the last look: complete, however long ago it was seen.
                    ready.push(path.clone());
                    pending.remove(&path);
                    continue;
                }
                state.checks += 1;
                if state.checks >= STABILITY_CHECKS {
                    if let Some(expired) = pending.remove(&path) {
                        timed_out.extend(expired.event_ids);
                    }
                    continue;
                }
                if let Some(current) = current {
                    state.first = current;
                }
                state.next = now + Duration::from_secs(1);
            }
        }
        for id in timed_out {
            tracing::warn!(target: "psm::arrival", event_id = id, "arrival.given_up reason=stability_timeout");
            self.store
                .set_capture_event_error(id, "stability_timeout")?;
        }
        for path in ready {
            self.accept(&path, PhotoSource::Capture)?;
        }
        Ok(())
    }
    pub fn import(&self, path: &Path) -> Result<()> {
        if !path.is_file() {
            return Err(crate::Error::InvalidValue(
                "import path is not a file".into(),
            ));
        }
        self.store
            .record_arrival_event("import", &canon(path)?, self.clock.now_ms(), None)?;
        self.accept(path, PhotoSource::Import)
    }
    /// SC1: whether an arm is open in the table (the transaction re-checks it).
    fn arm_open(&self) -> Result<bool> {
        let mut open = false;
        self.store.transaction(&mut |tx| {
            open = tx.open_plate_arm()?.is_some();
            Ok(())
        })?;
        Ok(open)
    }
    fn accept(&self, path: &Path, source: PhotoSource) -> Result<()> {
        let canonical = canon(path)?;
        let root = self.root_of(Path::new(&canonical))?;
        let parent = Path::new(&canonical)
            .parent()
            .expect("canonical file has parent")
            .to_path_buf();
        // MC-2 rule 0 (10E R-I28): a file the capture ledger placed joins that delivery's session
        // (null or deleted → Unassigned) with the exposure's time, else the completion time.
        let delivered = if source == PhotoSource::Capture {
            self.store.delivery_for_path(&canonical)?
        } else {
            None
        };
        let session_id = if let Some(delivery) = &delivered {
            delivery.session_id.unwrap_or(1)
        } else if source == PhotoSource::Import {
            self.store.active_session_id()?.unwrap_or(1)
        } else {
            let candidates = if let Ok(relative) = parent.strip_prefix(&root) {
                if relative.components().count() == 1 {
                    self.store
                        .session_folder_candidates(&relative.to_string_lossy())?
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };
            attribute(&parent, &root, &candidates, self.store.active_session_id()?)
        };
        // A cleared item is read-only (10F Q3): what arrives while it is active, or in its folder,
        // is not added to it. It goes to Unassigned, so retention never takes a file nobody
        // published (H2, M41).
        let session_id = if session_id != 1 && self.store.cleared_sessions()?.contains(&session_id)
        {
            1
        } else {
            session_id
        };
        let captured_at = match &delivered {
            Some(delivery) => delivery.at,
            None => fs::metadata(&canonical)?
                .modified()?
                .duration_since(UNIX_EPOCH)
                .map_err(|e| crate::Error::InvalidData(e.to_string()))?
                .as_millis() as i64,
        };
        let key = path_key(&canonical);
        // Changelog 46 (2): a new photo is approved on arrival — `main`, at the end of Main in
        // arrival order, mirrored green; the photographer marks Condition or Deny instead.
        let shadow_job = self
            .develop
            .as_ref()
            .is_some_and(|develop| develop.queues_shadow());
        // SC1 (book `10M` MC-SR7 §4, projection L18 (d)): a RAW that may be the wide plate is
        // hashed before the transaction (the ledger's delivery already holds its SHA-256); the
        // transaction itself decides (L5).
        let plate_hash = match &delivered {
            Some(delivery) if delivery.outcome == DeliveryOutcome::Plate => {
                Some(delivery.sha256.clone())
            }
            None if source == PhotoSource::Capture && self.arm_open()? => {
                Some(sha256_file(Path::new(&canonical))?)
            }
            _ => None,
        };
        let created_at = self.clock.now_ms();
        let inserted = self.store.arrival_insert(
            NewPhoto {
                session_id,
                raw_path: canonical,
                raw_hash: None,
                captured_at: Some(captured_at),
                source,
                created_at,
            },
            &key,
            Classification::Main,
            shadow_job,
            plate_hash.as_deref(),
        )?;
        let (photo, inserted) = match inserted {
            ArrivalInserted::Photo { photo, inserted } => (*photo, inserted),
            ArrivalInserted::Plate { plate_id, inserted } => {
                if inserted {
                    // R-N8: no photo, no placement, no quick picture, no Capture One follow-up.
                    tracing::info!(
                        target: "psm::studio",
                        "plate.arrived plate={plate_id} file={} folder={}",
                        file_name(path.to_string_lossy().as_ref()),
                        folder_name(path.to_string_lossy().as_ref()),
                    );
                    self.events.emit(AppEvent::StudioChanged);
                    if let Some(active) = self.store.active_session_id()? {
                        self.events
                            .emit(AppEvent::SessionChanged { session_id: active });
                    }
                }
                return Ok(());
            }
        };
        if inserted {
            // A10 (owner 2026-11-18): one line per photo, the arrival timeline's first half
            // (`filed` = the file's last write; the preview half is `arrival.preview_ready`).
            let filed_at = fs::metadata(&photo.raw_path)
                .ok()
                .and_then(|meta| meta.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64);
            tracing::info!(
                target: "psm::arrival",
                "arrival.photo_added file={} folder={} session={} photo={} source={} filed_to_row_ms={}",
                file_name(&photo.raw_path),
                folder_name(&photo.raw_path),
                session_id,
                photo.id,
                source.as_str(),
                filed_at.map_or("unknown".to_owned(), |at| (photo.created_at - at).max(0).to_string()),
            );
            // NE6 (MC-ND9 §1, projection L5): Settings' looks reach the placement.
            let looks = self
                .develop
                .as_ref()
                .map(|develop| develop.looks())
                .unwrap_or_default();
            let reclassified = match crate::services::template_placement::place_arrival(
                self.store.as_ref(),
                self.clock.as_ref(),
                self.events.as_ref(),
                self.current_shots.as_ref(),
                photo.id,
                looks,
            ) {
                Ok(reclassified) => reclassified,
                Err(error) => {
                    tracing::warn!(photo_id = photo.id, %error, "template placement failed; photo kept");
                    Vec::new()
                }
            };
            // SC6 (MC-SR11 §3, projection L3): the clean-up job is queued from the placed
            // classification; photos the placement reclassified follow theirs.
            if let Some(develop) = &self.develop {
                develop.cleanup_after_arrival(photo.id, &reclassified);
            }
            // QP4 (CR14): a photo whose exposure has a quick picture takes its frame (P58's
            // provisional camera frame) before the embedded-JPEG job runs.
            match self.store.quick_picture_of_photo(photo.id) {
                Ok(Some(quick)) => {
                    match crate::services::quick_pictures::adopt_quick_frame(
                        self.store.as_ref(),
                        &photo.raw_path,
                        &quick,
                    ) {
                        // QF5 (CR16): then a framing held on the quick picture becomes the photo's.
                        Ok(()) => {
                            if let Err(error) = crate::services::quick_framing::carry(
                                self.store.as_ref(),
                                self.clock.now_ms(),
                                quick.exposure_id,
                                photo.id,
                            ) {
                                tracing::warn!(photo_id = photo.id, %error, "quick.carry_failed");
                            }
                        }
                        Err(error) => {
                            tracing::warn!(photo_id = photo.id, %error, "quick.frame_failed");
                        }
                    }
                }
                Ok(None) => {}
                Err(error) => tracing::warn!(photo_id = photo.id, %error, "quick.read_failed"),
            }
            // NE12 (MC-ND14 §3, 10K MC-ND4; projection L5): a native photo never waits on
            // Capture One: no style, variant wait, folder sync or collection switch.
            let native = self
                .develop
                .as_ref()
                .is_some_and(|develop| develop.is_native(photo.id));
            if let Some(follow) = &self.follow
                && !native
                && (source == PhotoSource::Import || self.follow_capture)
            {
                follow.photo_arrived(session_id, &photo.raw_path, &parent);
            }
            self.events.emit(AppEvent::PhotoAdded {
                photo_id: photo.id,
                session_id,
            });
        }
        Ok(())
    }
}

/// The file name of a path, for log lines (never the user's home folder).
pub fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}
/// The name of a path's folder (the session folder), for log lines.
pub fn folder_name(path: &str) -> String {
    Path::new(path)
        .parent()
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod ne20_capture_roots {
    use super::capture_roots;
    use std::path::{Path, PathBuf};

    #[test]
    fn ne20_capture_roots_both_in_order_app_owned_first() {
        assert_eq!(
            capture_roots(
                Path::new("/a/Capture"),
                Some(Path::new("/c1/Capture")),
                true
            ),
            vec![PathBuf::from("/a/Capture"), PathBuf::from("/c1/Capture")]
        );
    }

    #[test]
    fn ne20_capture_roots_capture_one_root_left_out_when_not_needed() {
        assert_eq!(
            capture_roots(
                Path::new("/a/Capture"),
                Some(Path::new("/c1/Capture")),
                false
            ),
            vec![PathBuf::from("/a/Capture")]
        );
    }

    #[test]
    fn ne20_capture_roots_equal_roots_listed_once() {
        assert_eq!(
            capture_roots(
                Path::new("/a/Capture"),
                Some(Path::new("/a/Capture/")),
                true
            ),
            vec![PathBuf::from("/a/Capture")]
        );
    }

    #[test]
    fn ne20_capture_roots_unknown_capture_one_root() {
        assert_eq!(
            capture_roots(Path::new("/a/Capture"), None, true),
            vec![PathBuf::from("/a/Capture")]
        );
    }
}
