use crate::{
    Error, Result,
    domain::composition::{
        Allowance, Composition, CompositionKind, CompositionState, CompositionValues, Flip, Frame,
        FrameSource, Orientation, Origin, Perspective, Rect, ReviewReason, Shape,
    },
    domain::develop::DevelopSource,
    events::AppEvent,
    mechanisms::{
        composition::{
            default_rect, refit_rect, refit_rect_in, turned_frame, validate, validate_in,
        },
        perspective::{
            PerspectiveFrame, Point, default_rect_in, map_rect_corners, perspective_frame,
            turned_point, turned_region, validate_points,
        },
    },
    ports::{
        clock::Clock,
        events::EventSink,
        store::{Store, StoreTx},
    },
    services::history::{CompositionChange, History, Step, StepKind},
};
use std::sync::Arc;

pub struct CompositionService {
    pub store: Arc<dyn Store>,
    pub clock: Arc<dyn Clock>,
    pub events: Arc<dyn EventSink>,
    pub history: Arc<History>,
    pub default_shape: Shape,
}

/// The photo's allowance as one transactional read of placement, clean-up and registration.
pub fn allowance_in(tx: &mut dyn StoreTx, photo_id: i64) -> Result<Allowance> {
    use crate::{
        domain::{develop::DevelopSource, studio::CleanupPreset},
        mechanisms::{
            composition::turned_allowance,
            studio_cleanup::{allowance, applies_to},
        },
    };
    let photo = tx.photo(photo_id)?;
    let composition = tx.composition(photo_id)?;
    let cleanup = tx.photo_cleanup(photo_id)?;
    let source = tx
        .photo_develop(photo_id)?
        .map_or(DevelopSource::CaptureOne, |d| d.source);
    let place = tx.photo_place_row(photo_id)?;
    let template = crate::services::current_shot::template_of(tx, photo.session_id)?;
    let preset = template
        .and_then(|template| {
            let id = place?.shot?.container_id?;
            template
                .containers
                .into_iter()
                .find(|c| c.id == id)
                .and_then(|c| c.presets.cleanup)
        })
        .unwrap_or_else(CleanupPreset::default);
    let enabled = cleanup.as_ref().is_some_and(|c| c.enabled);
    let applies = applies_to(source, photo.classification, enabled, &preset).applies;
    if !applies || preset.margins.is_none() || composition.perspective.is_some() {
        return Ok(Allowance::default());
    }
    let source_coverage = tx.plate_coverage(photo_id, cleanup.and_then(|c| c.set_id))?;
    let coverage = turned_allowance(source_coverage, composition.quarter_turns, composition.flip);
    Ok(allowance(applies, preset.margins.as_ref(), false, coverage))
}

pub fn allowance_for(store: &dyn Store, photo_id: i64) -> Result<Allowance> {
    let mut value = Allowance::default();
    store.transaction(&mut |tx| {
        value = allowance_in(tx, photo_id)?;
        Ok(())
    })?;
    Ok(value)
}

/// Called in the same transaction as a change that can take away space beyond the frame.
pub fn check_allowance(tx: &mut dyn StoreTx, photo_id: i64) -> Result<Option<(i64, i64)>> {
    let current = tx.composition(photo_id)?;
    let (Some(values), Some(frame)) = (current.values(), current.frame()) else {
        return Ok(None);
    };
    if validate(&values, frame, allowance_in(tx, photo_id)?).is_err() {
        tx.mark_frame_review(photo_id)
    } else {
        Ok(None)
    }
}
struct SavedChange {
    composition: Composition,
    before: (CompositionValues, Origin),
    after: (CompositionValues, Origin),
    changed: bool,
}
impl CompositionService {
    pub fn apply(&self, items: Vec<(i64, CompositionValues)>) -> ApplyResult {
        self.apply_made_on(
            items
                .into_iter()
                .map(|(photo_id, values)| (photo_id, values, None))
                .collect(),
        )
    }
    /// FM1 (CR25): [`Self::apply`] with each item's `made_on`, the frame its values were made on
    /// (fitted to the stored frame before validating, FM2).
    pub fn apply_made_on(
        &self,
        items: Vec<(i64, CompositionValues, Option<Frame>)>,
    ) -> ApplyResult {
        let mut result = ApplyResult::default();
        let mut changes = Vec::new();
        let mut session_id = None;
        for (photo_id, values, made_on) in items {
            match self.set_unrecorded(photo_id, values, made_on) {
                Ok(saved) => {
                    result.applied.push(photo_id);
                    if saved.changed {
                        session_id.get_or_insert(
                            self.store.photo(photo_id).expect("saved photo").session_id,
                        );
                        changes.push(CompositionChange {
                            photo_id,
                            before: saved.before,
                            after: saved.after,
                            before_full: None,
                            after_full: None,
                        });
                    }
                }
                Err(error) => result.refused.push(ApplyRefusal {
                    photo_id,
                    reason: match error {
                        Error::CompositionInvalid { reason } => reason,
                        other => other.to_string(),
                    },
                }),
            }
        }
        if let Some(session_id) = session_id {
            let n = changes.len();
            self.history.record(
                session_id,
                Step {
                    label: format!(
                        "Apply framing to {n} photo{}",
                        if n == 1 { "" } else { "s" }
                    ),
                    kind: StepKind::Composition {
                        session_id,
                        photos: changes,
                    },
                },
            );
        }
        result
    }
    pub fn set(&self, photo_id: i64, values: CompositionValues) -> Result<Composition> {
        self.set_made_on(photo_id, values, None)
    }
    /// FM1 (CR25): [`Self::set`] with `made_on`, the frame the values were made on (fitted to the
    /// stored frame before validating when it differs, FM2; `None` = today's behaviour).
    pub fn set_made_on(
        &self,
        photo_id: i64,
        values: CompositionValues,
        made_on: Option<Frame>,
    ) -> Result<Composition> {
        let saved = self.set_unrecorded(photo_id, values, made_on)?;
        if saved.changed {
            self.record_one(photo_id, saved.before, saved.after)?;
        }
        Ok(saved.composition)
    }
    /// PH4b: [`Self::set`], refused with `CompositionChanged` (nothing saved) when the stored
    /// composition is no longer at `revision`: the caller framed an older state. Values equal to
    /// the stored ones (state `ok`) save nothing: same revision, no step, no event, whatever the
    /// stored origin (looking at a framing and sending it back is not a change, 10D MC-29).
    pub fn set_at_revision(
        &self,
        photo_id: i64,
        revision: i64,
        values: CompositionValues,
    ) -> Result<Composition> {
        self.set_at_revision_made_on(photo_id, revision, values, None)
    }
    /// FM1 (CR25): [`Self::set_at_revision`] with `made_on`; "same values save nothing" compares
    /// the fitted values (FM2).
    pub fn set_at_revision_made_on(
        &self,
        photo_id: i64,
        revision: i64,
        values: CompositionValues,
        made_on: Option<Frame>,
    ) -> Result<Composition> {
        let current = self.at_revision(photo_id, revision)?;
        let values = fit_made_on(self.store.as_ref(), photo_id, &current, values, made_on)?;
        if current.state == CompositionState::Ok && current.values().as_ref() == Some(&values) {
            return Ok(current);
        }
        self.set_made_on(photo_id, values, made_on)
    }
    /// PH4b: [`Self::reset`] behind the same revision check as [`Self::set_at_revision`].
    pub fn reset_at_revision(&self, photo_id: i64, revision: i64) -> Result<Composition> {
        self.at_revision(photo_id, revision)?;
        self.reset(photo_id)
    }
    /// The stored composition if it is at `revision`, else `CompositionChanged`.
    fn at_revision(&self, photo_id: i64, revision: i64) -> Result<Composition> {
        let current = self.store.composition(photo_id)?;
        if current.revision == revision {
            Ok(current)
        } else {
            Err(Error::CompositionChanged)
        }
    }
    /// The one place the Mac's set, apply and the phone's set reach (FM2): a framing made on
    /// another frame is fitted to the stored one, then validated; a refusal is logged (FM4).
    fn set_unrecorded(
        &self,
        photo_id: i64,
        values: CompositionValues,
        made_on: Option<Frame>,
    ) -> Result<SavedChange> {
        crate::services::retention::ensure_photo_not_cleared(self.store.as_ref(), photo_id)?;
        let current = self.store.composition(photo_id)?;
        let frame = current.frame().ok_or(Error::FrameUnknown)?;
        let values = fit_made_on(self.store.as_ref(), photo_id, &current, values, made_on)?;
        // MC-ND13 §4: with a perspective the rect must lie inside the valid region.
        let region = self.region_for(&current, values.quarter_turns, values.flip)?;
        let valid = region.as_ref().map(|(valid, _)| valid.as_slice());
        if let Err(reason) = validate_in(
            &values,
            frame,
            allowance_for(self.store.as_ref(), photo_id)?,
            valid,
        ) {
            let made_on = made_on.map_or_else(|| "-".to_owned(), |f| format!("{}x{}", f.w, f.h));
            tracing::info!(
                target: "psm::composition",
                "composition.refused photo={photo_id} reason={reason} frame={}x{} made_on={made_on}",
                frame.w,
                frame.h
            );
            return Err(Error::CompositionInvalid {
                reason: reason.into(),
            });
        }
        let before = (current.values().ok_or(Error::FrameUnknown)?, current.origin);
        let (result, changed) = self.save(photo_id, &values, Origin::User)?;
        Ok(SavedChange {
            composition: result,
            before,
            after: (values, Origin::User),
            changed,
        })
    }
    pub fn reset(&self, photo_id: i64) -> Result<Composition> {
        crate::services::retention::ensure_photo_not_cleared(self.store.as_ref(), photo_id)?;
        let current = self.store.composition(photo_id)?;
        let frame = current.frame().ok_or(Error::FrameUnknown)?;
        let mut values = reset_values(self.default_shape, frame);
        // MC-ND13 §6: with a perspective the default lies in the valid region.
        if let Some((valid, centre)) =
            self.region_for(&current, values.quarter_turns, values.flip)?
        {
            values.rect = default_rect_in(
                values.kind,
                values.shape,
                values.orientation,
                turned_frame(frame, values.quarter_turns),
                &valid,
                centre,
            );
        }
        let before = (current.values().ok_or(Error::FrameUnknown)?, current.origin);
        let (result, changed) = self.save(photo_id, &values, Origin::Default)?;
        if changed {
            self.record_one(photo_id, before, (values, Origin::Default))?;
        }
        Ok(result)
    }
    fn record_one(
        &self,
        photo_id: i64,
        before: (CompositionValues, Origin),
        after: (CompositionValues, Origin),
    ) -> Result<()> {
        let photo = self.store.photo(photo_id)?;
        let session_id = photo.session_id;
        let label = photo
            .position
            .map(|n| format!("Compose {n:02}"))
            .unwrap_or_else(|| "Compose photo".into());
        self.history.record(
            session_id,
            Step {
                label,
                kind: StepKind::Composition {
                    session_id,
                    photos: vec![CompositionChange {
                        photo_id,
                        before,
                        after,
                        before_full: None,
                        after_full: None,
                    }],
                },
            },
        );
        Ok(())
    }
    fn save(
        &self,
        photo_id: i64,
        values: &CompositionValues,
        origin: Origin,
    ) -> Result<(Composition, bool)> {
        let mut saved = None;
        self.store.transaction(&mut |tx| {
            let value = tx.save_composition(photo_id, values, origin, self.clock.now_ms())?;
            if value.1 {
                tx.photo_place_mark(photo_id, false, true, None)?;
            }
            saved = Some(value);
            Ok(())
        })?;
        let (_, changed) = saved.expect("transaction saved composition");
        let result = self.store.composition(photo_id)?;
        if changed {
            let session_id = self.store.photo(photo_id)?.session_id;
            self.events.emit(AppEvent::PhotoChanged {
                photo_id,
                session_id,
            });
            self.events.emit(AppEvent::SessionChanged { session_id });
        }
        Ok((result, changed))
    }

    /// A native photo's source frame (the oriented native size) and its `f35` (MC-ND13 §1, §3).
    /// A photo that is not natively developed takes no perspective (10M scope; NE16 task 4).
    fn native_source(&self, photo_id: i64) -> Result<(Frame, Option<f64>)> {
        self.native_source_if_native(photo_id)?.ok_or_else(|| {
            Error::InvalidValue("only a natively developed photo takes a perspective".into())
        })
    }
    /// [`Self::native_source`], `None` when the photo is not natively developed.
    fn native_source_if_native(&self, photo_id: i64) -> Result<Option<(Frame, Option<f64>)>> {
        let mut found = None;
        self.store.transaction(&mut |tx| {
            found = tx.photo_develop(photo_id)?;
            Ok(())
        })?;
        let Some(row) = found.filter(|row| row.source == DevelopSource::Native) else {
            return Ok(None);
        };
        native_source_of(&row).map(Some)
    }
    /// The stored perspective's frame (MC-ND13 §4), `None` without a perspective. A photo that is
    /// not natively developed has none in effect (NE16 fix 1: no framing command fails on it
    /// because of a stored perspective).
    fn perspective_frame_of(&self, c: &Composition) -> Result<Option<PerspectiveFrame>> {
        let Some(p) = &c.perspective else {
            return Ok(None);
        };
        let Some((source, f35)) = self.native_source_if_native(c.photo_id)? else {
            return Ok(None);
        };
        perspective_frame(p, source, f35)
            .map(Some)
            .ok_or(Error::PerspectiveInvalid)
    }
    /// The valid region and the rectangle's centre in the frame turned and flipped as `turns`
    /// and `flip` say (pixels), when the photo has a perspective.
    fn region_for(
        &self,
        c: &Composition,
        turns: u8,
        flip: Flip,
    ) -> Result<Option<(Vec<Point>, Point)>> {
        Ok(self
            .perspective_frame_of(c)?
            .map(|pf| turned_valid_region(&pf, turns, flip)))
    }
    /// MC-ND13 §2, §7, §8: sets the photo's four points and fine tune (`perspective_set`).
    pub fn set_perspective(
        &self,
        photo_id: i64,
        points: [[f64; 2]; 4],
        aspect: f64,
        revision: i64,
    ) -> Result<Composition> {
        self.change_perspective(photo_id, Some(Perspective { points, aspect }), revision)
    }
    /// MC-ND13 §7, §8: removes the photo's perspective (`perspective_clear`).
    pub fn clear_perspective(&self, photo_id: i64, revision: i64) -> Result<Composition> {
        self.change_perspective(photo_id, None, revision)
    }
    /// One saved composition change (revision + 1, one undo step, dirty as 10D MC-29): the new
    /// frame and fingerprint, and the framing by MC-ND13 §7 row 1 — `origin = default`: the
    /// default made again in the new frame (§6); `origin = user`: `needs_review` (`geometry`)
    /// with the old rect's corners mapped into the new frame, boxed, then refitted.
    fn change_perspective(
        &self,
        photo_id: i64,
        next: Option<Perspective>,
        revision: i64,
    ) -> Result<Composition> {
        crate::services::retention::ensure_photo_not_cleared(self.store.as_ref(), photo_id)?;
        let current = self.at_revision(photo_id, revision)?;
        let (source, f35) = self.native_source(photo_id)?;
        if current.fingerprint.as_ref().map(|f| f.source) != Some(FrameSource::Native) {
            return Err(Error::FrameUnknown);
        }
        if next.as_ref().is_some_and(|p| !validate_points(p, source)) {
            return Err(Error::PerspectiveInvalid);
        }
        if current.perspective == next {
            return Ok(current);
        }
        let values = current.values().ok_or(Error::FrameUnknown)?;
        let mut target = perspective_change(&current, next, source, f35)?;
        if target.perspective.is_some()
            && current.values().is_some_and(|v| {
                validate(&v, current.frame().unwrap_or(source), Allowance::default()).is_err()
            })
        {
            target.rect = current.rect;
            target.state = CompositionState::NeedsReview;
            target.review_reason = Some(ReviewReason::Frame);
        }
        let mut saved = None;
        self.store.transaction(&mut |tx| {
            let result = tx.save_perspective_composition(&target, self.clock.now_ms())?;
            check_allowance(tx, photo_id)?;
            tx.photo_place_mark(photo_id, false, true, None)?;
            saved = Some(result);
            Ok(())
        })?;
        let _ = saved.expect("transaction saved the perspective");
        let saved = self.store.composition(photo_id)?;
        let photo = self.store.photo(photo_id)?;
        let session_id = photo.session_id;
        let label = photo
            .position
            .map(|n| format!("Perspective {n:02}"))
            .unwrap_or_else(|| "Perspective".into());
        self.history.record(
            session_id,
            Step {
                label,
                kind: StepKind::Composition {
                    session_id,
                    photos: vec![CompositionChange {
                        photo_id,
                        before: (values, current.origin),
                        after: (saved.values().ok_or(Error::FrameUnknown)?, saved.origin),
                        before_full: Some(current),
                        after_full: Some(saved.clone()),
                    }],
                },
            },
        );
        self.events.emit(AppEvent::PhotoChanged {
            photo_id,
            session_id,
        });
        self.events.emit(AppEvent::SessionChanged { session_id });
        Ok(saved)
    }
}

/// MC-ND13 §7 row 1 on a native photo's composition: `current` with the perspective `next`, its
/// frame (`H`'s perspective frame, or the source frame without one) and native fingerprint, and
/// its framing — `origin = default`: the default made again in the new frame (§6); `origin =
/// user`: `needs_review` (`geometry`) with the old rect's corners mapped into the new frame,
/// boxed, then refitted. Also the photo leaving native (NE16 fix 1), with `next = None`.
pub(crate) fn perspective_change(
    current: &Composition,
    next: Option<Perspective>,
    source: Frame,
    f35: Option<f64>,
) -> Result<Composition> {
    let project =
        |p: &Perspective| perspective_frame(p, source, f35).ok_or(Error::PerspectiveInvalid);
    let old = current.perspective.as_ref().map(project).transpose()?;
    let new = next.as_ref().map(project).transpose()?;
    let values = current.values().ok_or(Error::FrameUnknown)?;
    let frame = new.as_ref().map_or(source, |p| p.frame);
    let turned = turned_frame(frame, values.quarter_turns);
    let region = new
        .as_ref()
        .map(|pf| turned_valid_region(pf, values.quarter_turns, values.flip));
    let default = || match &region {
        Some((valid, centre)) => default_rect_in(
            values.kind,
            values.shape,
            values.orientation,
            turned,
            valid,
            *centre,
        ),
        None => default_rect(values.kind, values.shape, values.orientation, turned),
    };
    let mut target = current.clone();
    target.perspective = next;
    if current.origin == Origin::Default {
        target.rect = Some(default());
        target.state = CompositionState::Ok;
        target.review_reason = None;
    } else {
        let valid = region.as_ref().map(|(valid, _)| valid.as_slice());
        let proposal = map_rect_corners(&values, old.as_ref(), new.as_ref(), source)
            .map(|boxed| {
                let mut proposal = values.clone();
                proposal.rect = boxed;
                refit_rect_in(&proposal, frame, valid)
            })
            .filter(|rect| {
                let mut check = values.clone();
                check.rect = *rect;
                validate_in(&check, frame, Default::default(), valid).is_ok()
            });
        target.rect = Some(proposal.unwrap_or_else(default));
        target.state = CompositionState::NeedsReview;
        target.review_reason = Some(ReviewReason::Geometry);
    }
    let fingerprint = target.fingerprint.as_mut().ok_or(Error::FrameUnknown)?;
    fingerprint.frame = frame;
    fingerprint
        .native
        .as_mut()
        .ok_or(Error::FrameUnknown)?
        .perspective = target.perspective.as_ref().map(Perspective::canonical);
    Ok(target)
}

/// A native photo's source frame (the oriented native size) and its `f35` from its develop row
/// (MC-ND13 §1, §3); `FrameUnknown` before its first develop measured them.
pub(crate) fn native_source_of(
    row: &crate::domain::develop::PhotoDevelop,
) -> Result<(Frame, Option<f64>)> {
    let info = row.raw_info.as_ref().ok_or(Error::FrameUnknown)?;
    Ok((
        Frame {
            w: info.width.into(),
            h: info.height.into(),
        },
        info.f35,
    ))
}

/// A perspective frame's valid region and rectangle centre in the frame turned and flipped.
fn turned_valid_region(pf: &PerspectiveFrame, turns: u8, flip: Flip) -> (Vec<Point>, Point) {
    (
        turned_region(&pf.valid, pf.frame, turns, flip),
        turned_point(pf.rectangle_centre(), pf.frame, turns, flip),
    )
}

/// SC11 (MC-SR13 §4, R-N11): whether a rect reaches past the frame (an edge outside 0…1, with
/// `validate`'s tolerance). Such a rect is never refitted: a refit would clamp it silently.
pub fn reaches_past_frame(rect: Rect) -> bool {
    rect.x < -1e-9 || rect.y < -1e-9 || rect.x + rect.w > 1.0 + 1e-9 || rect.y + rect.h > 1.0 + 1e-9
}

/// FM2 (CR25): `values` fitted to the stored frame when they were made on another one (`made_on`
/// given and different in `w` or `h`); otherwise as sent. SC11: judged with the photo's current
/// allowance; a rect valid with it, or one reaching past the frame, is kept as sent (the save's
/// validation then accepts or refuses it; it is never clamped silently).
fn fit_made_on(
    store: &dyn Store,
    photo_id: i64,
    current: &Composition,
    values: CompositionValues,
    made_on: Option<Frame>,
) -> Result<CompositionValues> {
    Ok(match (made_on, current.frame()) {
        (Some(made_on), Some(stored)) if made_on != stored => {
            if reaches_past_frame(values.rect)
                || validate(&values, stored, allowance_for(store, photo_id)?).is_ok()
            {
                values
            } else {
                fitted(photo_id, &values, Some(made_on), stored)
            }
        }
        _ => values,
    })
}

/// FR1 (CR20): `values` with the rect fitted to `to` (`refit_rect`: unchanged when it validates
/// there). Logs `composition.refit` when the rect changed; `from` is the frame the values were made
/// on, when known.
pub fn fitted(
    photo_id: i64,
    values: &CompositionValues,
    from: Option<Frame>,
    to: Frame,
) -> CompositionValues {
    let Err(reason) = validate(values, to, Default::default()) else {
        return values.clone();
    };
    let rect = refit_rect(values, to);
    if rect != values.rect {
        let from = from.map_or_else(|| "-".to_owned(), |f| format!("{}x{}", f.w, f.h));
        tracing::info!(
            target: "psm::composition",
            "composition.refit photo={photo_id} reason={reason} from={from} to={}x{}",
            to.w,
            to.h
        );
    }
    CompositionValues {
        rect,
        ..values.clone()
    }
}

/// A reset's framing on `frame` (the phone's `resetValues(frame, default_shape)`, PH12): the default
/// shape, named, unturned, its default rect.
pub fn reset_values(default_shape: Shape, frame: Frame) -> CompositionValues {
    CompositionValues {
        kind: CompositionKind::Normal,
        shape: default_shape,
        orientation: Orientation::Named,
        quarter_turns: 0,
        flip: Flip::None,
        straighten: 0.0,
        rect: default_rect(
            CompositionKind::Normal,
            default_shape,
            Orientation::Named,
            turned_frame(frame, 0),
        ),
    }
}

#[derive(Debug, Default)]
pub struct ApplyResult {
    pub applied: Vec<i64>,
    pub refused: Vec<ApplyRefusal>,
}

#[derive(Debug)]
pub struct ApplyRefusal {
    pub photo_id: i64,
    pub reason: String,
}
