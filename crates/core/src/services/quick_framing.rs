//! QF (CR16, book 10J LV-D24 (4)): framing on the quick picture before the photo. An exposure with a
//! quick picture and no photo yet has a framing on the quick frame — its saved values, else the start
//! (the framing its photo would get at arrival, QF2); a save stores it on the exposure (QF4 (c)); at
//! arrival, or at a late match, a saved framing becomes the photo's, by hand (QF5); a save that lands
//! after the arrival goes to the photo unless the photo's framing changed meanwhile (QF4 (d)). Held
//! framings go only by QF6 (`QuickPictures::sweep`). The binding, placement and files of the photo
//! are exactly as without it (invariant QF).
use crate::{
    Error, Result,
    domain::{
        camera::HeldFramingRow,
        composition::{CompositionValues, Frame, Origin},
        template::{HeldFraming, Presets},
    },
    events::AppEvent,
    mechanisms::composition::validate,
    ports::store::{Store, StoreTx},
    services::{
        composition::{CompositionService, fitted},
        template_placement::arrival_framing,
    },
};

/// QF2, QF3: the framing on the quick picture of exposure `exposure_id` (bound to a container with
/// `presets`, or none), read in the caller's transaction: `None` without a quick picture row. The
/// caller gives it only while the quick picture's file exists and the exposure has no photo.
pub fn held_in(
    tx: &dyn StoreTx,
    exposure_id: i64,
    presets: Option<&Presets>,
) -> Result<Option<HeldFraming>> {
    let Some(quick) = tx.quick_picture(exposure_id)? else {
        return Ok(None);
    };
    let frame = Frame {
        w: quick.width,
        h: quick.height,
    };
    Ok(Some(match tx.held_framing(exposure_id)? {
        Some(row) => HeldFraming {
            frame,
            values: row.values,
            revision: row.revision,
        },
        None => HeldFraming {
            frame,
            values: arrival_framing(presets, tx.default_shape(), frame).0,
            revision: 0,
        },
    }))
}

/// QF5: at arrival, right after the quick frame was adopted (or at a late match, for a photo already
/// filed): a held framing saved before the photo (revision ≥ 1, no photo yet) becomes the photo's
/// composition (origin user, framed by hand, as a save); in every case the exposure's row records the
/// photo and its composition revision after this step. Returns whether a framing was carried.
pub fn carry(store: &dyn Store, now: i64, exposure_id: i64, photo_id: i64) -> Result<bool> {
    let mut carried = false;
    store.transaction(&mut |tx| {
        carried = false;
        let row = tx.held_framing(exposure_id)?;
        if let Some(held) = row
            .as_ref()
            .filter(|r| r.revision >= 1 && r.photo_id.is_none())
        {
            // FR3 (CR20): values made on the quick frame are fitted to the photo's frame (none yet:
            // carried as they are; FR2 fits them at the first frame).
            let values = match tx.composition(photo_id)?.frame() {
                Some(frame) => {
                    let quick = tx.quick_picture(exposure_id)?.map(|q| Frame {
                        w: q.width,
                        h: q.height,
                    });
                    fitted(photo_id, &held.values, quick, frame)
                }
                None => held.values.clone(),
            };
            tx.save_composition(photo_id, &values, Origin::User, now)?;
            tx.photo_place_mark(photo_id, false, true, None)?;
            carried = true;
        }
        let composition = tx.composition(photo_id)?;
        let Some(values) = row
            .as_ref()
            .map(|r| r.values.clone())
            .or_else(|| composition.values())
        else {
            return Ok(());
        };
        tx.put_held_framing(&HeldFramingRow {
            exposure_id,
            values,
            revision: row.as_ref().map_or(0, |r| r.revision),
            photo_id: Some(photo_id),
            photo_revision: Some(composition.revision),
            updated_at: now,
        })
    })?;
    if carried {
        tracing::info!(
            target: "psm::camera",
            "quick.framing_carried exposure={exposure_id} photo={photo_id}"
        );
    }
    Ok(carried)
}

/// Where a save on an exposure goes (QF4 (c), (d)).
enum Target {
    /// Stored on the exposure: the new held revision, in that session.
    Held { revision: i64, session_id: i64 },
    /// The photo exists (QF5 recorded it): saved to it at its recorded revision. `quick` is the
    /// quick frame the values were made on.
    Photo {
        photo_id: i64,
        photo_revision: i64,
        quick: Option<Frame>,
    },
}

/// QF4: saving and resetting a framing on an exposure (the phone's exposure routes, the Mac's
/// `exposure_composition_set` / `_reset`), over the composition service of photo saves.
pub struct QuickFraming<'a> {
    pub compositions: &'a CompositionService,
}

impl QuickFraming<'_> {
    pub fn new(compositions: &CompositionService) -> QuickFraming<'_> {
        QuickFraming { compositions }
    }

    /// QF4 with `values`: the answer's revision (the held one, or the photo's under (d)).
    pub fn save(&self, exposure_id: i64, revision: i64, values: CompositionValues) -> Result<i64> {
        self.write(exposure_id, revision, Some(values))
    }

    /// QF4's reset: the default framing (`CompositionService::reset`'s values on the quick frame).
    pub fn reset(&self, exposure_id: i64, revision: i64) -> Result<i64> {
        self.write(exposure_id, revision, None)
    }

    fn write(
        &self,
        exposure_id: i64,
        revision: i64,
        values: Option<CompositionValues>,
    ) -> Result<i64> {
        let c = self.compositions;
        let now = c.clock.now_ms();
        let active = c.store.active_session_id()?;
        let mut target = None;
        c.store.transaction(&mut |tx| {
            target = None;
            let not_found = || Error::NotFound(format!("exposure {exposure_id}"));
            // (a) an exposure of the active session with a quick picture or a held row.
            let session_id = active.ok_or_else(not_found)?;
            if !tx.exposure_in_session(exposure_id, session_id)? {
                return Err(not_found());
            }
            let frame = tx.quick_picture(exposure_id)?.map(|q| Frame {
                w: q.width,
                h: q.height,
            });
            let row = tx.held_framing(exposure_id)?;
            if frame.is_none() && row.is_none() {
                return Err(not_found());
            }
            // (b) the values validate on the quick frame (a reset's always do).
            if let (Some(frame), Some(values)) = (frame, values.as_ref()) {
                validate(values, frame, Default::default()).map_err(|reason| {
                    Error::CompositionInvalid {
                        reason: reason.into(),
                    }
                })?;
            }
            let held_revision = row.as_ref().map_or(0, |r| r.revision);
            if revision != held_revision {
                return Err(Error::CompositionChanged);
            }
            if let Some((photo_id, photo_revision)) = row
                .as_ref()
                .and_then(|r| r.photo_id.map(|p| (p, r.photo_revision)))
            {
                // (d) the photo exists: saved to it below, at its recorded revision.
                target = Some(Target::Photo {
                    photo_id,
                    photo_revision: photo_revision.unwrap_or(-1),
                    quick: frame,
                });
                return Ok(());
            }
            // (c) no photo yet: stored on the exposure.
            let frame = frame.ok_or_else(not_found)?;
            let values = values.clone().unwrap_or_else(|| {
                crate::services::composition::reset_values(c.default_shape, frame)
            });
            tx.put_held_framing(&HeldFramingRow {
                exposure_id,
                values,
                revision: held_revision + 1,
                photo_id: None,
                photo_revision: None,
                updated_at: now,
            })?;
            target = Some(Target::Held {
                revision: held_revision + 1,
                session_id,
            });
            Ok(())
        })?;
        match target.expect("the transaction decided the target") {
            Target::Held {
                revision,
                session_id,
            } => {
                c.events.emit(AppEvent::SessionChanged { session_id });
                tracing::info!(
                    target: "psm::camera",
                    "quick.framing_saved exposure={exposure_id} revision={revision}"
                );
                Ok(revision)
            }
            Target::Photo {
                photo_id,
                photo_revision,
                quick,
            } => {
                let saved = match values {
                    Some(values) => {
                        // FR3 (CR20): fitted to the photo's frame (QF4 (b) validated them on the
                        // quick frame).
                        let values = match c.store.composition(photo_id)?.frame() {
                            Some(frame) => fitted(photo_id, &values, quick, frame),
                            None => values,
                        };
                        c.set_at_revision(photo_id, photo_revision, values)?
                    }
                    None => c.reset_at_revision(photo_id, photo_revision)?,
                };
                c.store.transaction(&mut |tx| {
                    if let Some(mut row) = tx.held_framing(exposure_id)? {
                        row.revision += 1;
                        row.photo_revision = Some(saved.revision);
                        if let Some(values) = saved.values() {
                            row.values = values;
                        }
                        row.updated_at = now;
                        tx.put_held_framing(&row)?;
                    }
                    Ok(())
                })?;
                Ok(saved.revision)
            }
        }
    }
}
