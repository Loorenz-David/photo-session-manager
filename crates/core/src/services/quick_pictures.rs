//! QP (CR14, book 10J LV-D23 (3)): the quick picture. At every exposure the newest live frame the
//! Mac holds is kept as that exposure's picture (QP1, QP2); the photo that arrives for the
//! exposure shows it until Capture One's preview exists (QP4); it is removed by QP6's rules only.
//! The binding, placement and files of the photo are exactly as without it (invariant QP).
use std::{path::PathBuf, sync::Arc};

use crate::{
    Result,
    domain::{
        camera::{FIFO_WINDOW_MS, QUICK_KEEP_MS, QUICK_MAX_AGE_MS, QuickPicture},
        composition::{EditorGeometry, Fingerprint, Frame, FrameSource},
        live::LiveFrame,
        photo::Photo,
    },
    ports::store::Store,
};

/// Why a quick picture was removed (QP6), as the `quick.dropped` line names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropReason {
    /// Capture One's first preview of the photo was committed.
    Preview,
    /// The exposure is no longer on the way and no photo came (CS4a's window passed).
    NeverCame,
    /// Older than `QUICK_KEEP_MS`.
    Expired,
}
impl DropReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preview => "preview",
            Self::NeverCame => "never_came",
            Self::Expired => "expired",
        }
    }
}

/// The quick pictures over the store and the quick folder (`<data root>/quick`).
pub struct QuickPictures {
    pub store: Arc<dyn Store>,
    pub folder: PathBuf,
}

impl QuickPictures {
    pub fn new(store: Arc<dyn Store>, folder: PathBuf) -> Self {
        Self { store, folder }
    }

    /// QP1, QP2: keeps `frame` (the hub's newest at the exposure) as exposure `exposure_id`'s quick
    /// picture, unless there is none or it was captured more than `QUICK_MAX_AGE_MS` before the
    /// exposure's `created_at`. The file is written before its row; a failed write leaves no row
    /// and only warns (the exposure is unaffected). Returns the kept picture.
    pub fn keep(
        &self,
        exposure_id: i64,
        frame: Option<&LiveFrame>,
        created_at: i64,
    ) -> Option<QuickPicture> {
        let Some(frame) = frame else {
            tracing::info!(
                target: "psm::camera",
                "quick.none exposure={exposure_id} reason=no_live"
            );
            return None;
        };
        let age_ms = created_at - frame.captured_at_ms;
        if age_ms > QUICK_MAX_AGE_MS {
            tracing::info!(
                target: "psm::camera",
                "quick.none exposure={exposure_id} reason=stale"
            );
            return None;
        }
        let file = self.folder.join(format!("{exposure_id}.jpg"));
        let written = std::fs::create_dir_all(&self.folder)
            .and_then(|()| std::fs::write(&file, &frame.jpeg[..]));
        if let Err(error) = written {
            tracing::warn!(target: "psm::camera", %error, "quick.write_failed exposure={exposure_id}");
            return None;
        }
        let picture = QuickPicture {
            exposure_id,
            file: file.to_string_lossy().into_owned(),
            width: i64::from(frame.width),
            height: i64::from(frame.height),
            seq: frame.seq as i64,
            age_ms,
            created_at,
        };
        if let Err(error) = self.store.insert_quick_picture(&picture) {
            tracing::warn!(target: "psm::camera", %error, "quick.write_failed exposure={exposure_id}");
            let _ = std::fs::remove_file(&file);
            return None;
        }
        tracing::info!(
            target: "psm::camera",
            "quick.kept exposure={exposure_id} seq={} age_ms={age_ms} bytes={}",
            frame.seq,
            frame.jpeg.len()
        );
        Some(picture)
    }

    /// QP4: the quick picture of the photo's exposure, while its file exists.
    pub fn for_photo(&self, photo_id: i64) -> Result<Option<QuickPicture>> {
        Ok(self
            .store
            .quick_picture_of_photo(photo_id)?
            .filter(|q| std::path::Path::new(&q.file).is_file()))
    }

    /// QP3: the quick picture of an exposure, while its file exists.
    pub fn for_exposure(&self, exposure_id: i64) -> Result<Option<QuickPicture>> {
        Ok(self
            .store
            .quick_picture_of_exposure(exposure_id)?
            .filter(|q| std::path::Path::new(&q.file).is_file()))
    }

    /// QP6 (at each new exposure and at start): removes the quick pictures older than
    /// `QUICK_KEEP_MS`, and those whose exposure is no longer on the way (CS4a's
    /// `FIFO_WINDOW_MS`) and has no photo. Returns how many went.
    pub fn sweep(&self, now: i64) -> Result<usize> {
        let mut dropped = 0;
        for state in self.store.quick_picture_states()? {
            let reason = if now - state.picture.created_at > QUICK_KEEP_MS {
                DropReason::Expired
            } else if !state.has_photo
                && state.exposed_at.is_none_or(|at| now - at > FIFO_WINDOW_MS)
            {
                DropReason::NeverCame
            } else {
                continue;
            };
            self.remove(&state.picture, reason)?;
            dropped += 1;
        }
        // QF6 (CR16): a held framing goes in any case 24 h after it was last written.
        self.store
            .delete_held_framings_before(now - QUICK_KEEP_MS)?;
        Ok(dropped)
    }

    /// QP6 (after the photo's Capture One preview is committed): removes the photo's quick picture.
    pub fn drop_for_photo(&self, photo_id: i64) -> Result<bool> {
        match self.store.quick_picture_of_photo(photo_id)? {
            Some(picture) => {
                self.remove(&picture, DropReason::Preview)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// The row first (nothing serves it after), then the file. QF6 (CR16): the exposure's held
    /// framing goes with it when the file never came or it expired, never at Capture One's preview
    /// (an editor still open on it can save, QF4 (d)).
    fn remove(&self, picture: &QuickPicture, reason: DropReason) -> Result<()> {
        self.store.delete_quick_picture(picture.exposure_id)?;
        if reason != DropReason::Preview {
            self.store.delete_held_framing(picture.exposure_id)?;
        }
        if let Err(error) = std::fs::remove_file(&picture.file)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(target: "psm::camera", %error, "quick.remove_failed exposure={}", picture.exposure_id);
        }
        tracing::info!(
            target: "psm::camera",
            "quick.dropped exposure={} reason={}",
            picture.exposure_id,
            reason.as_str()
        );
        Ok(())
    }
}

/// QP4: the photo's frame from its quick picture — P58's provisional camera frame (`source:
/// Camera`), so the composition is fractions of it and Capture One's frame replaces it later.
pub fn adopt_quick_frame(store: &dyn Store, raw: &str, picture: &QuickPicture) -> Result<()> {
    store.adopt_frame(
        raw,
        Fingerprint {
            frame: Frame {
                w: picture.width,
                h: picture.height,
            },
            source: FrameSource::Camera,
            geometry: EditorGeometry::default(),
            native: None,
        },
    )?;
    Ok(())
}

/// QP4 for a late match (LR1): the photos already filed for the exposure take its quick picture's
/// frame. Returns those photos.
pub fn adopt_for_exposure(
    store: &dyn Store,
    exposure_id: i64,
    picture: &QuickPicture,
) -> Result<Vec<Photo>> {
    let mut photos = Vec::new();
    for delivery in store.deliveries_for_exposure(exposure_id)? {
        if delivery.outcome == crate::domain::camera::DeliveryOutcome::Duplicate {
            continue;
        }
        let found = store.photos_for_raw(&delivery.final_path)?;
        if !found.is_empty() {
            adopt_quick_frame(store, &delivery.final_path, picture)?;
        }
        photos.extend(found);
    }
    Ok(photos)
}
