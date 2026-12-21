//! The current shot (book 10J MC-LV3; `master_plan_live.md` §5 CS). One value per process, held in
//! memory only: a relaunch or a session switch starts again from the default. Every exposure of a
//! templated session is bound, inside the transaction that inserts it, to the shot that is current
//! at that moment; a photo is then placed by its binding whenever its file arrives (CS3).
//!
//! Lock order: the store's transaction first, then the held value (never the other way round).
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::Mutex,
};

use crate::{
    Error, Result,
    domain::{
        camera::{CaptureId, LATE_REPORT_MS, NewExposure},
        photo::Classification,
        studio::ArmEnd,
        template::{PlaceRow, ShotBinding, Template},
    },
    events::AppEvent,
    mechanisms::{
        capture_ledger::{seq_of, stem_key},
        current_shot::next_untaken,
        shot_order::{self, Occupant, Shot},
        studio_cleanup::{ArmState, arm_state},
    },
    ports::{
        events::EventSink,
        store::{Store, StoreTx},
    },
};

/// The shot the next exposure is bound to: a template container (by id) or none (Condition).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Current {
    Shot(i64),
    Free,
}

impl Current {
    fn from_container(c: Option<i64>) -> Self {
        c.map_or(Self::Free, Self::Shot)
    }
    fn container(self) -> Option<i64> {
        match self {
            Self::Shot(c) => Some(c),
            Self::Free => None,
        }
    }
}

/// CS1: the held value, `(session id, current)`, for one session at a time.
#[derive(Default)]
pub struct CurrentShots {
    held: Mutex<Option<(i64, Current)>>,
    /// SF3 (CR15): the shots phone captures named, oldest first.
    named: Mutex<VecDeque<NamedShot>>,
    /// NR6 (CR19): the app exposures bound, by capture id, oldest first (a second exposure of one
    /// capture takes the same binding and does not advance).
    bound: Mutex<VecDeque<BoundCapture>>,
}

/// NR6 (CR19): the binding an app capture's exposure received.
struct BoundCapture {
    capture_id: String,
    session_id: i64,
    binding: ShotBinding,
    at: i64,
}

/// SF3 (CR15): how long a capture's named shot is kept (the App's clock).
pub const NAMED_SHOT_MS: i64 = 60_000;
/// SF3 (CR15): how many named shots are kept (the oldest goes).
pub const NAMED_SHOT_COUNT: usize = 32;

/// SF3 (CR15): the shot a phone capture named, by its capture id.
struct NamedShot {
    capture_id: String,
    session_id: i64,
    /// `None` = Free (bound to no container).
    container_id: Option<i64>,
    at: i64,
}

/// One photo's place in the session's shot order (CS2, CS3).
#[derive(Debug, Clone, Copy)]
pub(crate) struct PhotoShot {
    /// CS3: `None` = unbound (shot before this track: placement never moves it).
    pub binding: Option<ShotBinding>,
    /// CS2: the exposure that owns the photo's slot, if any.
    pub owner: Option<i64>,
    /// 1-based position in the shot order (holds counted).
    pub rank: usize,
}

/// The session's shot order read for placement: each unreleased photo's binding and rank, and
/// the containers held by reported shutters whose files are on the way.
pub(crate) struct ShotPlan {
    pub photos: HashMap<i64, PhotoShot>,
    pub held: HashSet<i64>,
    /// PH6b: the reported shutters on the way that are bound to no container (→ Condition).
    pub held_free: u32,
    /// QP3 (CR14): each reported shutter on the way, in shot order: its exposure and the container
    /// its slot is bound to (`None` → Condition).
    pub holds: Vec<(i64, Option<i64>)>,
}

/// The containers of the template in shooting order (`shoot_no` ascending).
pub fn order(template: &Template) -> Vec<i64> {
    let mut containers: Vec<_> = template.containers.iter().collect();
    containers.sort_by_key(|c| (c.shoot_no, c.id));
    containers.into_iter().map(|c| c.id).collect()
}

/// The template of a templated session (10G P1): one exists for the item's type and has containers.
/// CR8 RU1: the **effective** template (the type's with the rule in use, chosen from the item's
/// current properties at this read; `template_rules::settle`). Every reader goes through here.
pub(crate) fn template_of(tx: &mut dyn StoreTx, session_id: i64) -> Result<Option<Template>> {
    Ok(crate::services::template_rules::settle(tx, session_id)?
        .filter(|t| !t.containers.is_empty()))
}

/// CS3's last sentence: a binding to a container no longer in the template counts as `None`.
fn in_template(binding: ShotBinding, template: &Template) -> ShotBinding {
    ShotBinding {
        container_id: binding
            .container_id
            .filter(|c| template.containers.iter().any(|part| part.id == *c)),
    }
}

/// CS2 + CS3 at `now`: the slot owners of the session's unreleased shots and holds, then each
/// photo's binding (its place row's, else its slot owner's exposure's, else unbound).
pub(crate) fn shot_plan(
    tx: &dyn StoreTx,
    session_id: i64,
    now: i64,
    template: &Template,
) -> Result<ShotPlan> {
    let shots = tx
        .shot_keys(session_id)?
        .into_iter()
        .filter(|s| !s.released)
        .map(|s| Shot {
            photo_id: s.photo_id,
            at: s.at,
            counter: s.name.as_deref().and_then(|name| seq_of(&stem_key(name))),
            exposure: s.exposure_id,
        })
        .collect();
    let mut plan = ShotPlan {
        photos: HashMap::new(),
        held: HashSet::new(),
        held_free: 0,
        holds: Vec::new(),
    };
    for (i, slot) in shot_order::slot_owners(shots, tx.hold_times(session_id, now)?)
        .into_iter()
        .enumerate()
    {
        let owner_binding = match slot.owner {
            Some(exposure) => tx.exposure_shot(exposure)?,
            None => None,
        };
        match slot.occupant {
            Occupant::Photo(photo_id) => {
                let row_binding = tx.photo_place_row(photo_id)?.and_then(|r| r.shot);
                plan.photos.insert(
                    photo_id,
                    PhotoShot {
                        binding: row_binding
                            .or(owner_binding)
                            .map(|b| in_template(b, template)),
                        owner: slot.owner,
                        rank: i + 1,
                    },
                );
            }
            Occupant::Hold(exposure) => match owner_binding.map(|b| in_template(b, template)) {
                Some(ShotBinding {
                    container_id: Some(c),
                }) => {
                    plan.held.insert(c);
                    plan.holds.push((exposure, Some(c)));
                }
                Some(ShotBinding { container_id: None }) => {
                    plan.held_free += 1;
                    plan.holds.push((exposure, None));
                }
                None => {}
            },
        }
    }
    Ok(plan)
}

/// CS4 `taken(s, now)`: the containers a photo is in (not Deleted, Main, its place row's slot is
/// the container's final number), and the bindings of the slots reported shutters hold.
pub fn taken(
    tx: &dyn StoreTx,
    session_id: i64,
    now: i64,
    template: &Template,
) -> Result<HashSet<i64>> {
    let mut result = shot_plan(tx, session_id, now, template)?.held;
    for photo in tx.photos(session_id)? {
        if photo.classification != Classification::Main {
            continue;
        }
        if let Some(slot) = tx.photo_place_row(photo.id)?.and_then(|r| r.slot)
            && let Some(c) = template.containers.iter().find(|c| c.final_no == slot)
        {
            result.insert(c.id);
        }
    }
    Ok(result)
}

/// CS4 `default_shot(s)`: the first container in shooting order that is not taken, else `Free`.
pub fn default_shot(
    tx: &dyn StoreTx,
    session_id: i64,
    now: i64,
    template: &Template,
) -> Result<Current> {
    advance(tx, session_id, now, template, None)
}

/// CS4 `advance(s, from)`: the first container after `from` in shooting order that is not taken,
/// else the first not taken, else `Free`. `from = None` (after a Free binding, or no shot yet)
/// is the first not taken.
pub fn advance(
    tx: &dyn StoreTx,
    session_id: i64,
    now: i64,
    template: &Template,
    from: Option<i64>,
) -> Result<Current> {
    let taken = taken(tx, session_id, now, template)?;
    Ok(Current::from_container(next_untaken(
        &order(template),
        &taken,
        from,
    )))
}

/// The move after a binding (CS5, CS6): the bound container counts as taken even before its
/// file is placed, then `advance` from it (from the first container after a Free binding).
fn advance_after_binding(
    tx: &dyn StoreTx,
    session_id: i64,
    now: i64,
    template: &Template,
    bound: Option<i64>,
) -> Result<Current> {
    let mut taken = taken(tx, session_id, now, template)?;
    taken.extend(bound);
    Ok(Current::from_container(next_untaken(
        &order(template),
        &taken,
        bound,
    )))
}

fn container_text(c: Option<i64>) -> String {
    c.map_or("none".to_owned(), |c| c.to_string())
}

impl CurrentShots {
    /// CS1 for the active session, inside the caller's transaction: hold the default when another
    /// session (or nothing) is held; move on from a held shot that is taken or left the template.
    fn resolve(
        held: &mut Option<(i64, Current)>,
        tx: &dyn StoreTx,
        session_id: i64,
        now: i64,
        template: &Template,
    ) -> Result<Current> {
        let value = match *held {
            Some((s, Current::Shot(c))) if s == session_id => {
                let in_order = template.containers.iter().any(|part| part.id == c);
                if in_order && !taken(tx, session_id, now, template)?.contains(&c) {
                    Current::Shot(c)
                } else {
                    let next = advance(tx, session_id, now, template, Some(c))?;
                    tracing::info!(
                        target: "psm::current_shot",
                        "current_shot.set session={session_id} container={} by=advance",
                        container_text(next.container())
                    );
                    next
                }
            }
            Some((s, Current::Free)) if s == session_id => Current::Free,
            _ => {
                let value = default_shot(tx, session_id, now, template)?;
                tracing::info!(
                    target: "psm::current_shot",
                    "current_shot.set session={session_id} container={} by=default",
                    container_text(value.container())
                );
                value
            }
        };
        *held = Some((session_id, value));
        Ok(value)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<(i64, Current)>> {
        self.held.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// CS7: a session switch (`ActiveSessionChanged`) forgets the held value (and, SF3, the named
    /// shots of captures not yet bound).
    pub fn clear(&self) {
        *self.lock() = None;
        self.named().clear();
        self.bound().clear();
    }

    fn bound(&self) -> std::sync::MutexGuard<'_, VecDeque<BoundCapture>> {
        self.bound.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// NR6: the binding an earlier exposure of `capture_id` received in `session_id`, while
    /// remembered (`NAMED_SHOT_MS`; not forgotten at use).
    fn bound_before(
        &self,
        capture_id: Option<&str>,
        session_id: Option<i64>,
        now: i64,
    ) -> Option<ShotBinding> {
        let capture_id = capture_id?;
        let mut bound = self.bound();
        bound.retain(|b| now - b.at < NAMED_SHOT_MS);
        bound
            .iter()
            .find(|b| b.capture_id == capture_id && Some(b.session_id) == session_id)
            .map(|b| b.binding)
    }

    /// NR6: remembers the binding of an app exposure (at most `NAMED_SHOT_COUNT`, the oldest goes).
    fn remember_bound(&self, capture_id: &str, session_id: i64, binding: ShotBinding, now: i64) {
        let mut bound = self.bound();
        bound.retain(|b| now - b.at < NAMED_SHOT_MS);
        bound.push_back(BoundCapture {
            capture_id: capture_id.to_owned(),
            session_id,
            binding,
            at: now,
        });
        while bound.len() > NAMED_SHOT_COUNT {
            bound.pop_front();
        }
    }

    fn named(&self) -> std::sync::MutexGuard<'_, VecDeque<NamedShot>> {
        self.named.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// SF3: sends a phone capture that named its shot (`container_id`, `None` = Free) through
    /// `capture` and records `(capture id → session, shot)` before the named-shot lock is released.
    /// The binding of that capture's exposure (`bind_exposure`) takes the same lock first, so the
    /// record exists before the exposure can be bound, by construction. At most
    /// `NAMED_SHOT_COUNT` records are kept (the oldest goes).
    pub fn capture_named(
        &self,
        session_id: i64,
        container_id: Option<i64>,
        now: i64,
        capture: impl FnOnce() -> Result<CaptureId>,
    ) -> Result<CaptureId> {
        let mut named = self.named();
        let id = capture()?;
        named.retain(|n| now - n.at < NAMED_SHOT_MS);
        named.push_back(NamedShot {
            capture_id: id.0.clone(),
            session_id,
            container_id,
            at: now,
        });
        while named.len() > NAMED_SHOT_COUNT {
            named.pop_front();
        }
        Ok(id)
    }

    /// SF3: the named shot of `capture_id` for `session_id` at `now`, forgotten at use (a record
    /// older than `NAMED_SHOT_MS`, or of another session, is not used). `Some(None)` = Free.
    fn take_named(
        &self,
        capture_id: Option<&str>,
        session_id: Option<i64>,
        now: i64,
    ) -> Option<Option<i64>> {
        let capture_id = capture_id?;
        let mut named = self.named();
        named.retain(|n| now - n.at < NAMED_SHOT_MS);
        let at = named.iter().position(|n| n.capture_id == capture_id)?;
        let record = named.remove(at)?;
        (Some(record.session_id) == session_id).then_some(record.container_id)
    }

    /// CS1 `current(s)`: `None` for an untemplated session (nothing held changes). For the active
    /// session the held value (resolved as CS1 says); for any other session its default, without
    /// touching what is held (CS8: the Mac shows another session's default).
    pub fn current(&self, store: &dyn Store, session_id: i64, now: i64) -> Result<Option<Current>> {
        let active = store.active_session_id()? == Some(session_id);
        let mut value = None;
        store.transaction(&mut |tx| {
            value = None;
            let Some(template) = template_of(tx, session_id)? else {
                return Ok(());
            };
            value = Some(self.current_in(tx, session_id, now, &template, active)?);
            Ok(())
        })?;
        Ok(value)
    }

    /// CS1 `current(s)` inside the caller's transaction, with the session's effective template
    /// the caller already settled (SA4, CR15: the phone view settles it once per build). `active`:
    /// whether `session_id` is the active session.
    pub(crate) fn current_in(
        &self,
        tx: &dyn StoreTx,
        session_id: i64,
        now: i64,
        template: &Template,
        active: bool,
    ) -> Result<Current> {
        if active {
            Self::resolve(&mut self.lock(), tx, session_id, now, template)
        } else {
            default_shot(tx, session_id, now, template)
        }
    }

    /// CS7 `set(s, Shot(c) | Free)`: the person (the phone) chooses the current shot.
    pub fn set(
        &self,
        store: &dyn Store,
        events: &dyn EventSink,
        session_id: i64,
        value: Current,
        now: i64,
    ) -> Result<()> {
        if store.active_session_id()? != Some(session_id) {
            return Err(Error::SessionChanged);
        }
        store.transaction(&mut |tx| {
            let template = template_of(tx, session_id)?.ok_or(Error::NoTemplate)?;
            if let Current::Shot(c) = value {
                if !template.containers.iter().any(|part| part.id == c) {
                    return Err(Error::NotInTemplate);
                }
                if taken(tx, session_id, now, &template)?.contains(&c) {
                    return Err(Error::ShotFilled);
                }
            }
            *self.lock() = Some((session_id, value));
            Ok(())
        })?;
        tracing::info!(
            target: "psm::current_shot",
            "current_shot.set session={session_id} container={} by=phone",
            container_text(value.container())
        );
        events.emit(AppEvent::SessionChanged { session_id });
        Ok(())
    }

    /// CS7 (Retake): after the denial committed, the retaken container becomes current.
    pub(crate) fn set_after_retake(&self, session_id: i64, container_id: i64) {
        *self.lock() = Some((session_id, Current::Shot(container_id)));
        tracing::info!(
            target: "psm::current_shot",
            "current_shot.set session={session_id} container={container_id} by=retake"
        );
    }

    /// PH4a (classify): after the move committed, the container the photo was taken out of becomes
    /// current, as Retake's (CS1 moves it on when a shutter on the way has taken it meanwhile).
    pub(crate) fn set_after_take_out(&self, session_id: i64, container_id: i64) {
        *self.lock() = Some((session_id, Current::Shot(container_id)));
        tracing::info!(
            target: "psm::current_shot",
            "current_shot.set session={session_id} container={container_id} by=classify"
        );
    }

    /// CS5: inserts the exposure row bound to the current shot of its (active, templated) session
    /// in one transaction, then moves the current shot on with the new exposure counted as a hold.
    /// A late match to a file that was bound at arrival (CS6) gives the exposure that binding and
    /// does not advance again. The late match (LR1) takes only a file of the exposure's own
    /// session filed at most `LATE_REPORT_MS` before it and, when `requested_at` is known, not
    /// before the capture's request. Called under the ledger worker lock. Returns the exposure id.
    /// SF3 (CR15): a phone capture that named its shot is bound to that shot (a container no longer
    /// in the effective template counts as none), and the current shot moves on from it.
    pub fn bind_exposure(
        &self,
        store: &dyn Store,
        events: &dyn EventSink,
        exposure: &NewExposure,
        requested_at: Option<i64>,
    ) -> Result<i64> {
        // NR6 (CR19): a second exposure of a capture already bound takes that binding (its photo
        // goes where CS3 puts a later photo of one binding) and does not move the current shot.
        let repeat = self.bound_before(
            exposure.capture_id.as_deref(),
            exposure.session_id,
            exposure.created_at,
        );
        let named = if repeat.is_some() {
            None
        } else {
            self.take_named(
                exposure.capture_id.as_deref(),
                exposure.session_id,
                exposure.created_at,
            )
        };
        let from = (exposure.exposed_at - LATE_REPORT_MS).max(requested_at.unwrap_or(i64::MIN));
        let to = exposure.exposed_at;
        let mut id = 0;
        let mut bound = None;
        let mut late = None;
        let mut plate = false;
        store.transaction(&mut |tx| {
            bound = None;
            late = None;
            plate = false;
            // SC1 (book `10M` MC-SR7 §2–§3): while an arm is open, the first exposure at or after
            // it is the set's wide plate: no binding, no late match, no move of the current shot;
            // the arm is consumed in this transaction.
            if let Some(arm) = tx.open_plate_arm()?
                && exposure.exposed_at >= arm.armed_at
                && arm_state(&arm, exposure.exposed_at, exposure.session_id) == ArmState::Armed
            {
                id = tx.insert_exposure(&NewExposure {
                    shot: None,
                    ..exposure.clone()
                })?;
                tx.set_exposure_plate(id)?;
                tx.end_plate_arm(arm.id, ArmEnd::Exposure, exposure.created_at)?;
                plate = true;
                return Ok(());
            }
            let template = match exposure.session_id {
                Some(s) => template_of(tx, s)?.map(|t| (s, t)),
                None => None,
            };
            let Some((s, template)) = template else {
                id = tx.insert_exposure(&NewExposure {
                    shot: None,
                    ..exposure.clone()
                })?;
                late = tx.match_late_exposure(id, exposure.session_id, from, to)?;
                // SC1 (projection L1): the late exposure of a file filed as the plate is the plate's.
                if late.is_some_and(|m| m.plate) {
                    tx.set_exposure_plate(id)?;
                }
                return Ok(());
            };
            let mut held = self.lock();
            if let Some(earlier) = repeat {
                let binding = in_template(earlier, &template);
                id = tx.insert_exposure(&NewExposure {
                    shot: Some(binding),
                    ..exposure.clone()
                })?;
                late = tx.match_late_exposure(id, exposure.session_id, from, to)?;
                if late.is_some_and(|m| m.plate) {
                    tx.set_exposure_plate(id)?;
                    return Ok(());
                }
                bound = Some((s, binding, false));
                return Ok(());
            }
            let current = Self::resolve(&mut held, tx, s, exposure.created_at, &template)?;
            let binding = match named {
                Some(container_id) => in_template(ShotBinding { container_id }, &template),
                None => ShotBinding {
                    container_id: current.container(),
                },
            };
            id = tx.insert_exposure(&NewExposure {
                shot: Some(binding),
                ..exposure.clone()
            })?;
            late = tx.match_late_exposure(id, exposure.session_id, from, to)?;
            // SC1 (projection L1): the late exposure of the wide plate's file takes `kind = plate`
            // and leaves the current shot where it is.
            if late.is_some_and(|m| m.plate) {
                tx.set_exposure_plate(id)?;
                return Ok(());
            }
            match late.and_then(|m| m.binding) {
                Some(earlier) => bound = Some((s, earlier, false)),
                None => {
                    let next = advance_after_binding(
                        tx,
                        s,
                        exposure.created_at,
                        &template,
                        binding.container_id,
                    )?;
                    *held = Some((s, next));
                    bound = Some((s, binding, true));
                }
            }
            Ok(())
        })?;
        if let Some(m) = late {
            tracing::info!(
                target: "psm::camera",
                "ledger.late_match exposure={id} delivery={} age_ms={}",
                m.delivery_id,
                exposure.exposed_at - m.completed_at
            );
        }
        if plate || late.is_some_and(|m| m.plate) {
            tracing::info!(target: "psm::studio", "plate.exposure exposure={id}");
            // SC1 (projection L9): the arm ended; the Mac's studio read and the phone's feed hear it.
            events.emit(AppEvent::StudioChanged);
            if let Some(s) = exposure.session_id {
                events.emit(AppEvent::SessionChanged { session_id: s });
            }
            return Ok(id);
        }
        if let Some((s, binding, advanced)) = bound {
            match (&exposure.capture_id, repeat) {
                (Some(capture), Some(_)) => tracing::info!(
                    target: "psm::current_shot",
                    "current_shot.repeat capture={capture} exposure={id} container={}",
                    container_text(binding.container_id)
                ),
                (capture, _) => {
                    tracing::info!(
                        target: "psm::current_shot",
                        "current_shot.bound session={s} exposure={id} container={}",
                        container_text(binding.container_id)
                    );
                    if let Some(capture) = capture {
                        self.remember_bound(capture, s, binding, exposure.created_at);
                    }
                }
            }
            if advanced {
                let next = self.lock().and_then(|(held, c)| (held == s).then_some(c));
                if let Some(next) = next {
                    tracing::info!(
                        target: "psm::current_shot",
                        "current_shot.set session={s} container={} by=advance",
                        container_text(next.container())
                    );
                }
            }
            events.emit(AppEvent::SessionChanged { session_id: s });
        }
        Ok(id)
    }

    /// CS6, inside the arrival's transaction: a templated session's photo with no slot owner and
    /// an unbound place row (Capture One tether, a file no exposure matched) is bound to the
    /// current shot on its place row, once; the current shot then moves on as after an exposure.
    /// Returns whether it bound the photo.
    pub fn bind_arrival(
        &self,
        tx: &mut dyn StoreTx,
        session_id: i64,
        photo_id: i64,
        now: i64,
    ) -> Result<bool> {
        let Some(template) = template_of(tx, session_id)? else {
            return Ok(false);
        };
        let mut row = tx.photo_place_row(photo_id)?.unwrap_or(PlaceRow {
            photo_id,
            ..PlaceRow::default()
        });
        if row.shot.is_some() {
            return Ok(false);
        }
        let mut held = self.lock();
        let current = Self::resolve(&mut held, tx, session_id, now, &template)?;
        let binding = ShotBinding {
            container_id: current.container(),
        };
        row.shot = Some(binding);
        tx.photo_place_put(&row)?;
        let next = advance_after_binding(tx, session_id, now, &template, binding.container_id)?;
        *held = Some((session_id, next));
        drop(held);
        tracing::info!(
            target: "psm::current_shot",
            "current_shot.bound session={session_id} exposure=none photo={photo_id} container={}",
            container_text(binding.container_id)
        );
        tracing::info!(
            target: "psm::current_shot",
            "current_shot.set session={session_id} container={} by=advance",
            container_text(next.container())
        );
        Ok(true)
    }
}
