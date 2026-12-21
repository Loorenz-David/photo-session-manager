//! SC1 (book `10L` SR17, MC-SR1; `10M` MC-SR7 §1, §5; master plan §4.3): `StudioService` — the
//! studio's sets, the set's wide plate and arming Retake wide plate. The plate itself is made at
//! arrival (`ArrivalService`, `Store::arrival_insert`) and by the capture ledger; the copy into app
//! storage is the durable `plate_copy` job (`integrations/studio`).
use std::sync::Arc;

use crate::{
    Error, Result,
    domain::studio::{ArmEnd, PlateArm, PlateRegistration, StudioSet, StudioView, WidePlate},
    events::AppEvent,
    mechanisms::studio_cleanup::{ArmState, arm_state, current_plate},
    ports::{clock::Clock, events::EventSink, store::Store, studio::StudioStore},
};

/// The `plate_copy` job kind (projection L4): target = the plate id.
pub const PLATE_COPY_JOB: &str = "plate_copy";

pub struct StudioService {
    pub studio: Arc<dyn StudioStore>,
    pub store: Arc<dyn Store>,
    pub events: Arc<dyn EventSink>,
    pub clock: Arc<dyn Clock>,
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
            set,
        })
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
