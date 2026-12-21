//! SC1 (book `10L` SR17, MC-SR1; `10M` MC-SR7 §1, §5; master plan §4.3): `StudioService` — the
//! studio's sets, the set's wide plate and arming Retake wide plate. The plate itself is made at
//! arrival (`ArrivalService`, `Store::arrival_insert`) and by the capture ledger; the copy into app
//! storage is the durable `plate_copy` job (`integrations/studio`). SC3 (book `10M` MC-SR9 §5–§6,
//! `10L` §Domain model): the roller kinds, the set's method order and the person's marks. SC4
//! (book `10M` MC-SR10, MC-SR12 §1; `10L` §What the photographer gets 4): `cleanup_get`. The
//! decisions themselves are made by the durable `studio_cleanup` job on the engine lane
//! (`integrations/studio`). SC6 (book `10M` MC-SR11 §3, §5, §6): a person's clean-up action
//! (mark, unmark, evening, the switch) goes through `DevelopService::cleanup_action` (one undo
//! step, retouch); a studio change queues the following photos of the set.
use std::sync::Arc;

use crate::{
    Error, Result,
    domain::studio::{
        ArmEnd, CleanupMark, CleanupSummary, CleanupView, METHOD_PLATE, MarkBox, PlateArm,
        PlateRegistration, RollerKindDraft, STUDIO_METHODS, StudioSet, StudioView, WidePlate,
    },
    events::AppEvent,
    mechanisms::studio_cleanup::{ArmState, arm_state, current_plate, effective_evening},
    ports::{clock::Clock, events::EventSink, store::Store, studio::StudioStore},
    services::develop::DevelopService,
};

/// The `plate_copy` job kind (projection L4): target = the plate id.
pub const PLATE_COPY_JOB: &str = "plate_copy";

pub struct StudioService {
    pub studio: Arc<dyn StudioStore>,
    pub store: Arc<dyn Store>,
    pub events: Arc<dyn EventSink>,
    pub clock: Arc<dyn Clock>,
    /// SC6: the develop service a person's clean-up action goes through (absent in a service
    /// without one: the store is written directly, no undo step).
    pub develop: Option<Arc<DevelopService>>,
}

impl StudioService {
    pub fn registration(&self, photo_id: i64, plate_id: i64) -> Result<Option<PlateRegistration>> {
        self.studio.registration(photo_id, plate_id)
    }
    pub fn new(
        studio: Arc<dyn StudioStore>,
        store: Arc<dyn Store>,
        events: Arc<dyn EventSink>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            studio,
            store,
            events,
            clock,
            develop: None,
        }
    }

    /// SC6: the develop service a person's clean-up action goes through.
    pub fn with_develop(mut self, develop: Arc<DevelopService>) -> Self {
        self.develop = Some(develop);
        self
    }

    /// SC6 (MC-SR11 §3, §5; projection L4, L20): after a change of set `set_id`'s studio inputs,
    /// a `studio_cleanup` job (`set_changed`) for each following photo of the set
    /// (`without_override`: only those without an evening override).
    fn follow_set(&self, set_id: i64, without_override: bool) {
        match self.studio.queue_following_cleanup(
            set_id,
            "set_changed",
            without_override,
            self.clock.now_ms(),
        ) {
            Ok(n) => tracing::info!(
                target: "psm::studio",
                "cleanup.set_changed set={set_id} queued={n}"
            ),
            Err(error) => {
                tracing::warn!(target: "psm::studio", set_id, %error, "cleanup.follow_failed")
            }
        }
    }

    /// SC6 (MC-SR11 §6, projection L6, L7, L24): a person's clean-up action on one photo through
    /// the develop service (one undo step); without one, `store` writes it directly.
    fn person_action(
        &self,
        photo_id: i64,
        label: &str,
        write: &dyn Fn(&mut crate::domain::studio::CleanupInputs) -> Result<()>,
        store: &dyn Fn() -> Result<()>,
    ) -> Result<()> {
        match &self.develop {
            Some(develop) => develop.cleanup_action(photo_id, label, write).map(|_| ()),
            None => store(),
        }
    }

    /// The active set ("Studio", created active the first time one is needed).
    pub fn active_set(&self) -> Result<StudioSet> {
        self.studio.studio_active_set(self.clock.now_ms())
    }

    /// The open arm while it is armed now (MC-SR7 §1; expiry is judged here, at the read).
    pub fn armed(&self) -> Result<Option<PlateArm>> {
        let active = self.store.active_session_id()?;
        let now = self.clock.now_ms();
        Ok(self
            .studio
            .plate_arm_open()?
            .filter(|arm| arm_state(arm, now, active) == ArmState::Armed))
    }

    /// `studio_get`: the active set, every set, the set's wide plate (`missing`, or `present` with
    /// its capture time) and the open arm with its session.
    pub fn get(&self) -> Result<StudioView> {
        let set = self.active_set()?;
        let plates = self.studio.plates(set.id)?;
        let current = current_plate(&plates).and_then(|id| plates.iter().find(|p| p.id == id));
        let armed = self.armed()?;
        Ok(StudioView {
            wide_plate: WidePlate::of(current),
            armed: armed.is_some(),
            armed_session_id: armed.map(|arm| arm.session_id),
            sets: self.studio.studio_sets()?,
            roller_kinds: self.studio.roller_kinds(set.id)?,
            set,
        })
    }

    /// `roller_kind_create` (SC3): a new kind of the active set (`role` roller, `threshold` 0.8
    /// unless given, `rev` 1); `InvalidData` for a wrong field.
    pub fn roller_kind_create(&self, draft: RollerKindDraft) -> Result<StudioView> {
        let draft = draft.checked()?;
        let set = self.active_set()?;
        let kind = self.studio.roller_kind_insert(set.id, &draft)?;
        tracing::info!(target: "psm::studio", "roller_kind.created kind={} set={}", kind.id, set.id);
        self.follow_set(set.id, false);
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    /// `roller_kind_save` (SC3): replaces kind `id`'s fields (`rev` + 1).
    pub fn roller_kind_save(&self, id: i64, draft: RollerKindDraft) -> Result<StudioView> {
        let draft = draft.checked()?;
        let kind = self.studio.roller_kind_update(id, &draft)?;
        tracing::info!(target: "psm::studio", "roller_kind.saved kind={} rev={}", kind.id, kind.rev);
        self.follow_set(kind.set_id, false);
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    /// `roller_kind_remove` (SC3).
    pub fn roller_kind_remove(&self, id: i64) -> Result<StudioView> {
        let set_id = self.studio.roller_kind(id)?.map(|kind| kind.set_id);
        self.studio.roller_kind_delete(id)?;
        tracing::info!(target: "psm::studio", "roller_kind.removed kind={id}");
        if let Some(set_id) = set_id {
            self.follow_set(set_id, false);
        }
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    /// `studio_set_methods(order)` (MC-SR9 §6, N14): the active set's method order. A name this
    /// build does not provide, a repeated name and the reserved `plate` are refused
    /// (`InvalidData`).
    pub fn set_methods(&self, order: &[String]) -> Result<StudioView> {
        for (n, name) in order.iter().enumerate() {
            if name == METHOD_PLATE {
                return Err(Error::InvalidData(
                    "plate is reserved: the per-shot plate method is not built".into(),
                ));
            }
            if !STUDIO_METHODS.contains(&name.as_str()) {
                return Err(Error::InvalidData(format!("unknown method {name}")));
            }
            if order[..n].contains(name) {
                return Err(Error::InvalidData(format!("method {name} is listed twice")));
            }
        }
        let set = self.active_set()?;
        self.studio.studio_set_methods(set.id, order)?;
        self.follow_set(set.id, false);
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    /// The photo's marks (`photo_cleanup.marks`).
    pub fn marks(&self, photo_id: i64) -> Result<Vec<CleanupMark>> {
        self.studio.cleanup_marks(photo_id)
    }

    /// `cleanup_mark_roller(photo_id, kind_id, box)` (MC-SR9 §5): the box becomes a mark of kind
    /// `kind_id` on that photo only, creating its `photo_cleanup` row (stamped with the kind's
    /// set). `NotFound` for a missing photo or kind; `InvalidData` for a box outside the photo or
    /// a kind of another set than the photo's row names.
    pub fn mark_roller(
        &self,
        photo_id: i64,
        kind_id: i64,
        bounds: MarkBox,
    ) -> Result<Vec<CleanupMark>> {
        let bounds = bounds.checked()?;
        self.store.photo(photo_id)?;
        let kind = self
            .studio
            .roller_kind(kind_id)?
            .ok_or_else(|| Error::NotFound(format!("roller kind {kind_id}")))?;
        if let Some(set_id) = self.studio.cleanup_set_of(photo_id)?
            && set_id != kind.set_id
        {
            return Err(Error::InvalidData(
                "this roller kind belongs to another studio set".into(),
            ));
        }
        let mark = CleanupMark { kind_id, bounds };
        self.person_action(
            photo_id,
            "Mark roller",
            &|inputs| {
                inputs.set_id = inputs.set_id.or(Some(kind.set_id));
                inputs.marks.push(mark);
                Ok(())
            },
            &|| {
                self.studio
                    .cleanup_mark_add(photo_id, kind.set_id, &mark)
                    .map(|_| ())
            },
        )?;
        tracing::info!(target: "psm::studio", "cleanup.marked photo={photo_id} kind={kind_id}");
        self.marks(photo_id)
    }

    /// `cleanup_unmark(photo_id, index)`: removes the photo's mark at `index` (`NotFound` when
    /// there is none).
    pub fn unmark(&self, photo_id: i64, index: usize) -> Result<Vec<CleanupMark>> {
        self.person_action(
            photo_id,
            "Unmark roller",
            &|inputs| {
                if index >= inputs.marks.len() {
                    return Err(Error::NotFound(format!("mark {index} of photo {photo_id}")));
                }
                inputs.marks.remove(index);
                Ok(())
            },
            &|| self.studio.cleanup_mark_remove(photo_id, index).map(|_| ()),
        )?;
        tracing::info!(target: "psm::studio", "cleanup.unmarked photo={photo_id} index={index}");
        self.marks(photo_id)
    }

    /// SC6 `cleanup_set_enabled(photo_id, on)` (MC-SR11 §1, §6): the photo's clean-up switch, a
    /// person's action (one undo step). `NotFound` for a missing photo.
    pub fn set_enabled(&self, photo_id: i64, on: bool) -> Result<CleanupView> {
        self.store.photo(photo_id)?;
        let now = self.clock.now_ms();
        let set_id = match self.studio.cleanup_set_of(photo_id)? {
            Some(id) => id,
            None => self.active_set()?.id,
        };
        self.person_action(
            photo_id,
            if on { "Clean-up on" } else { "Clean-up off" },
            &|inputs| {
                inputs.set_id = inputs.set_id.or(Some(set_id));
                inputs.enabled = on;
                Ok(())
            },
            &|| self.studio.cleanup_enable(photo_id, set_id, on, now),
        )?;
        tracing::info!(target: "psm::studio", "cleanup.enabled photo={photo_id} on={on}");
        self.cleanup_get(photo_id)
    }

    /// `cleanup_get(photo_id)` (SC4; F3): the photo's clean-up as decided — status, reasons and
    /// the accepted regions (bounding boxes in fractions of the source frame, with finders,
    /// confidence and method) and the summary counts. A photo without decisions, or whose
    /// clean-up is switched off, carries no status (MC-SR12 §1). `NotFound` for a missing photo.
    pub fn cleanup_get(&self, photo_id: i64) -> Result<CleanupView> {
        self.store.photo(photo_id)?;
        let Some(row) = self.studio.photo_cleanup(photo_id)? else {
            return Ok(CleanupView {
                photo_id,
                enabled: false,
                even_override: None,
                evening: false,
                status: None,
                reasons: Vec::new(),
                found: Vec::new(),
                summary: CleanupSummary::default(),
            });
        };
        let decided = row.enabled && row.decision_key.is_some();
        let found = if decided { row.found } else { Vec::new() };
        let rebuilt = found.iter().filter(|f| f.method.is_some()).count() as u32;
        let set = if let Some(id) = row.set_id {
            self.studio
                .studio_sets()?
                .into_iter()
                .find(|set| set.id == id)
        } else {
            None
        };
        // SC6 (MC-SR11 §5): a pinned row keeps the evening pinned at confirmation.
        let pinned = row.pinned_evening.filter(|_| row.pinned);
        let evening = set
            .is_some_and(|set| effective_evening(row.even_override, pinned, set.even_background));
        Ok(CleanupView {
            photo_id,
            enabled: row.enabled,
            even_override: row.even_override,
            evening,
            status: row.status.filter(|_| decided),
            reasons: if decided { row.reasons } else { Vec::new() },
            summary: CleanupSummary {
                rollers: found.len() as u32,
                rebuilt,
                unresolved: found.len() as u32 - rebuilt,
            },
            found,
        })
    }

    pub fn set_even_background(&self, on: bool) -> Result<StudioView> {
        let set = self.active_set()?;
        self.studio.studio_set_even_background(set.id, on)?;
        // SC6 (MC-SR11 §5): only following photos without an override follow the switch.
        if set.even_background != on {
            self.follow_set(set.id, true);
        }
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    pub fn set_reference_white(&self, value: [f64; 3]) -> Result<StudioView> {
        if !value.iter().all(|v| v.is_finite() && *v > 0.0 && *v <= 1.0) {
            return Err(Error::InvalidData(
                "reference white must be linear RGB in (0, 1]".into(),
            ));
        }
        let set = self.active_set()?;
        self.studio.studio_set_reference_white(set.id, value)?;
        self.follow_set(set.id, false);
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    pub fn set_outline(&self, points: Vec<[f64; 2]>) -> Result<StudioView> {
        if points.len() < 3
            || !points
                .iter()
                .flatten()
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
        {
            return Err(Error::InvalidData(
                "the set outline needs at least three in-frame points".into(),
            ));
        }
        let set = self.active_set()?;
        if !self.get()?.wide_plate.plate_id.is_some() {
            return Err(Error::InvalidData(
                "a wide plate is needed for the set outline".into(),
            ));
        }
        self.studio.studio_set_outline(set.id, Some(&points))?;
        self.follow_set(set.id, false);
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    pub fn cleanup_set_evening(&self, photo_id: i64, on: Option<bool>) -> Result<CleanupView> {
        self.store.photo(photo_id)?;
        if self.studio.photo_cleanup(photo_id)?.is_none() {
            return Err(Error::NotFound(format!("clean-up row of photo {photo_id}")));
        }
        let now = self.clock.now_ms();
        self.person_action(
            photo_id,
            "Even background",
            &|inputs| {
                inputs.even_override = on;
                Ok(())
            },
            &|| self.studio.cleanup_set_evening(photo_id, on, now),
        )?;
        self.cleanup_get(photo_id)
    }

    /// `studio_set_name`: renames set `id`.
    pub fn set_name(&self, id: i64, name: &str) -> Result<StudioView> {
        self.studio.studio_set_name(id, name)?;
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    /// `studio_set_active`: set `id` becomes the one active set.
    pub fn set_active(&self, id: i64) -> Result<StudioView> {
        self.studio.studio_set_active(id)?;
        self.events.emit(AppEvent::StudioChanged);
        self.get()
    }

    /// `plate_arm(session_id)` (Retake wide plate, Mac or phone; MC-SR7 §1, N14): one arm for the
    /// active set's wide plate, replacing the open one. `session_id` must be the active session
    /// (an arm ends when the active session changes, so any other would be dead on arrival:
    /// projection L14), else `InvalidValue`.
    pub fn arm(&self, session_id: i64) -> Result<StudioView> {
        if self.store.active_session_id()? != Some(session_id) {
            return Err(Error::InvalidValue(
                "Retake wide plate needs the active session".into(),
            ));
        }
        let set = self.active_set()?;
        let arm = self
            .studio
            .plate_arm(set.id, session_id, self.clock.now_ms())?;
        tracing::info!(
            target: "psm::studio",
            "plate.armed arm={} set={} session={session_id}",
            arm.id,
            set.id
        );
        self.events.emit(AppEvent::StudioChanged);
        self.events.emit(AppEvent::SessionChanged { session_id });
        self.get()
    }

    /// `plate_arm_cancel`: Cancel ends the open arm (nothing happens when none is open).
    pub fn cancel(&self) -> Result<StudioView> {
        if let Some(arm) = self
            .studio
            .plate_arm_end(ArmEnd::Cancel, self.clock.now_ms())?
        {
            tracing::info!(target: "psm::studio", "plate.cancelled arm={}", arm.id);
            self.events.emit(AppEvent::StudioChanged);
            self.events.emit(AppEvent::SessionChanged {
                session_id: arm.session_id,
            });
        }
        self.get()
    }
}
