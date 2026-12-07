use crate::{
    Error, Result,
    domain::composition::{
        Composition, CompositionKind, CompositionState, CompositionValues, Flip, Frame,
        Orientation, Origin, Shape,
    },
    events::AppEvent,
    mechanisms::composition::{default_rect, refit_rect, turned_frame, validate},
    ports::{clock::Clock, events::EventSink, store::Store},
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
        let values = fit_made_on(photo_id, &current, values, made_on);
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
        let values = fit_made_on(photo_id, &current, values, made_on);
        if let Err(reason) = validate(&values, frame) {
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
        let values = reset_values(self.default_shape, frame);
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
        let (result, changed) = saved.expect("transaction saved composition");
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
}

/// FM2 (CR25): `values` fitted to the stored frame when they were made on another one (`made_on`
/// given and different in `w` or `h`); otherwise as sent.
fn fit_made_on(
    photo_id: i64,
    current: &Composition,
    values: CompositionValues,
    made_on: Option<Frame>,
) -> CompositionValues {
    match (made_on, current.frame()) {
        (Some(made_on), Some(stored)) if made_on != stored => {
            fitted(photo_id, &values, Some(made_on), stored)
        }
        _ => values,
    }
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
    let Err(reason) = validate(values, to) else {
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
