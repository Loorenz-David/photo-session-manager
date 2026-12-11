//! The activity tracker (book 09D §6.1–§6.6; MC-MG8–MC-MG11, MC-MG13 §1–§2; master plan §5 TK).
//!
//! Inputs (the tracked session, idle, published?) give one desired value D (MC-MG11 §1). Every
//! part advances only in [`WorkService::tick`] and in the input methods; nothing here sleeps or
//! owns a timer: waits are instants compared at tick time against `Clock::mono()`. The input
//! methods only record inputs and recompute D; the activity lane's next tick sends (TK.3), so a
//! command never waits on the work tracker.
//!
//! The tracker's memory ([`Tracker`]) belongs to the process (`WorkRuntime`): it survives a
//! settings rebuild of the app, which makes a new `WorkService` over the same memory.
use super::WorkService;
use crate::{
    Result,
    domain::{remote::RemoteState, work::*},
    mechanisms::{
        remote::remote_state,
        work::{
            DesiredInputs, Fallback, Published, PublishedFacts, TrackedItem, desired, item_ref,
            published,
        },
    },
};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Mutex,
    time::{Duration, Instant},
};

/// Session 1 is Unassigned: it never names an item (MC-MG8 §1).
pub const UNASSIGNED_SESSION: i64 = 1;
/// The launch reconciliation waits for the window's first report at most this long (§6.5).
pub const LAUNCH_WAIT: Duration = Duration::from_secs(5);

/// Why D changed (MC-MG11 §4). The first seven are photographer actions (`takeOver: true`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cause {
    /// The window's own capture target changed (MC-MG8 §3).
    Window,
    /// A phone `open`, `leave`, `finish` or `start` (MC-MG8 §1).
    Phone,
    /// An activity signal ended an idle pause (MC-MG9 §3).
    LeftIdle,
    /// Continue or Track here (MC-MG11 §8).
    Continue,
    /// The photographer changed (MC-MG11 §9).
    Photographer,
    /// The tracked session was deleted (MC-MG8 §4).
    Deleted,
    /// Tracking was switched off in Settings (MC-MG11 §1).
    SwitchOff,
    /// The launch reconciliation (§6.5).
    Launch,
    /// The item became published (MC-MG10).
    Published,
    /// A first-open read's result (MC-MG10, R-MG3).
    FirstRead,
    /// A recovery after an answer (`connection_lost`, a changed `current`, a takeover window).
    Recovery,
    /// The idle pause began (MC-MG9 §2).
    WentIdle,
    /// A save of Settings → Manager other than the photographer.
    Settings,
}

impl Cause {
    /// MC-MG11 §4: a photographer action.
    pub fn photographer(self) -> bool {
        matches!(
            self,
            Cause::Window
                | Cause::Phone
                | Cause::LeftIdle
                | Cause::Continue
                | Cause::Photographer
                | Cause::Deleted
                | Cause::SwitchOff
        )
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Cause::Window => "window",
            Cause::Phone => "phone",
            Cause::LeftIdle => "left_idle",
            Cause::Continue => "continue",
            Cause::Photographer => "photographer",
            Cause::Deleted => "deleted",
            Cause::SwitchOff => "switch_off",
            Cause::Launch => "launch",
            Cause::Published => "published",
            Cause::FirstRead => "first_read",
            Cause::Recovery => "recovery",
            Cause::WentIdle => "went_idle",
            Cause::Settings => "settings",
        }
    }
}

/// The settings and whether a key is stored, read once and kept until a save changes them.
#[derive(Debug, Clone)]
pub(super) struct Cached {
    pub settings: WorkSettings,
    pub key: bool,
}

/// The tracked item's facts as last read (what D was computed from).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Seen {
    pub item_id: i64,
    pub sku: String,
    pub item: ItemRef,
    pub published: Published,
}

/// The process's tracker memory (master plan §5 TK.4): created once per launch by `WorkRuntime`
/// with the launch's `instanceId`; shared by every `WorkService` the app builds.
pub struct Tracker {
    pub(super) instance_id: String,
    pub(super) inner: Mutex<Inner>,
    /// The activity lane: one tick at a time (a tick that finds it busy does nothing).
    pub(super) lane: Mutex<()>,
}

impl Tracker {
    pub fn new(instance_id: String) -> Self {
        Self {
            instance_id,
            inner: Mutex::new(Inner::default()),
            lane: Mutex::new(()),
        }
    }

    pub fn instance_id(&self) -> &str {
        &self.instance_id
    }
}

#[derive(Debug)]
pub(super) struct Inner {
    pub cached: Option<Cached>,
    /// The first moment this process's tracker was asked anything (the launch's 5 s, §6.5).
    pub opened: Option<Instant>,
    /// The window reported its target at least once.
    pub reported: bool,
    /// MC-MG8: the tracked session.
    pub tracked: Option<i64>,
    /// MC-MG9 §1: the last activity signal (`None`: none since launch, so idle, §4).
    pub last_activity: Option<Instant>,
    /// MC-MG9 §2: the screen locked or the Mac went to sleep since the last activity signal.
    pub idle_forced: bool,
    /// The tracked item's facts behind D.
    pub seen: Option<Seen>,
    /// Whether D was computed idle.
    pub was_idle: bool,
    /// MC-MG11 §1: D.
    pub desired: Desired,
    /// The causes of D's changes since the last `set` was built (MC-MG11 §4).
    pub causes: BTreeSet<Cause>,
    /// Off by an answer, kept until the next save of Settings → Manager (MC-MG11 §1, D7).
    pub answer_off: Option<OffReason>,
    /// MC-MG11 §1: per item id, the item reference an answer was about and what it taught.
    pub fallbacks: HashMap<i64, (ItemRef, Fallback)>,
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            cached: None,
            opened: None,
            reported: false,
            tracked: None,
            last_activity: None,
            idle_forced: false,
            seen: None,
            was_idle: true,
            desired: Desired::Nothing,
            causes: BTreeSet::new(),
            answer_off: None,
            fallbacks: HashMap::new(),
        }
    }
}

impl WorkService {
    fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.tracker.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The settings and the key's presence, from memory once read.
    pub(super) fn cached(&self, inner: &mut Inner) -> Result<Cached> {
        if let Some(cached) = &inner.cached {
            return Ok(cached.clone());
        }
        let cached = Cached {
            settings: self.config()?,
            key: self.key_stored()?,
        };
        inner.cached = Some(cached.clone());
        Ok(cached)
    }

    /// MC-MG11 §1: missing configuration first, then an answer's refusal, then the switch.
    fn off_reason(&self, inner: &mut Inner) -> Result<Option<OffReason>> {
        let Cached { settings, key } = self.cached(inner)?;
        if !key || settings.current.is_none() || settings.pause_reason.is_none() {
            return Ok(Some(OffReason::NotConfigured));
        }
        if let Some(reason) = inner.answer_off {
            return Ok(Some(reason));
        }
        Ok((!settings.enabled).then_some(OffReason::Disabled))
    }

    /// MC-MG9 §2: idle by the timer, or forced by a lock or sleep until the next signal.
    fn idle(&self, inner: &mut Inner, mono: Instant) -> Result<bool> {
        if inner.idle_forced {
            return Ok(true);
        }
        let minutes = self.cached(inner)?.settings.idle_minutes;
        Ok(match inner.last_activity {
            None => true,
            Some(at) => {
                mono.saturating_duration_since(at) >= Duration::from_secs(u64::from(minutes) * 60)
            }
        })
    }

    /// The tracked item's D inputs from one `work_facts` read (MC-MG8 §4: a session whose row is
    /// gone is no longer tracked).
    fn tracked_item(&self, inner: &mut Inner) -> Result<(Option<TrackedItem>, bool)> {
        let Some(session_id) = inner.tracked else {
            inner.seen = None;
            return Ok((None, false));
        };
        let Some(facts) = self.store.work_facts(session_id)? else {
            inner.tracked = None;
            inner.seen = None;
            return Ok((None, true));
        };
        let Some(item_id) = facts.item_id.filter(|_| session_id != UNASSIGNED_SESSION) else {
            inner.seen = None;
            return Ok((None, false));
        };
        let unknown = self.remote.connected() && remote_state(facts.remote) == RemoteState::Unknown;
        let published = published(&PublishedFacts {
            published_at: facts.published_at.is_some(),
            cleared: facts.cleared_at.is_some(),
            restored: facts.restored_at.is_some(),
            shop_pictures: facts.shop_pictures_at.is_some(),
            unknown,
            read_failed: unknown && self.remote.first_read_failed(session_id),
        });
        let item = item_ref(
            &facts.sku,
            facts.barcode.as_deref(),
            facts.supplier_id.as_deref(),
        );
        let fallback = inner
            .fallbacks
            .get(&item_id)
            .filter(|(about, _)| *about == item)
            .map(|(_, fallback)| *fallback);
        inner.seen = Some(Seen {
            item_id,
            sku: facts.sku.trim().to_owned(),
            item: item.clone(),
            published,
        });
        Ok((
            Some(TrackedItem {
                session_id,
                sku: facts.sku.trim().to_owned(),
                barcode: facts.barcode.clone(),
                item,
                published,
                fallback,
            }),
            false,
        ))
    }

    /// Recomputes D from the inputs now. A change records `cause`, or, at a tick (`None`), the
    /// cause the changed input implies. Returns whether D changed.
    pub(super) fn recompute(&self, inner: &mut Inner, cause: Option<Cause>) -> Result<bool> {
        let mono = self.clock.mono();
        if inner.opened.is_none() {
            inner.opened = Some(mono);
        }
        let off = self.off_reason(inner)?;
        let before = inner.seen.clone();
        let (tracked, deleted) = if off.is_some() {
            (None, false)
        } else {
            self.tracked_item(inner)?
        };
        let idle = self.idle(inner, mono)?;
        let went_idle = idle && !inner.was_idle;
        inner.was_idle = idle;
        let next = desired(&DesiredInputs { off, idle, tracked });
        if next == inner.desired {
            return Ok(false);
        }
        let implied = if deleted {
            Cause::Deleted
        } else if went_idle {
            Cause::WentIdle
        } else if before
            .as_ref()
            .is_some_and(|b| b.published == Published::Pending)
        {
            Cause::FirstRead
        } else if matches!(inner.desired, Desired::Off(_)) || off.is_some() {
            Cause::Settings
        } else {
            Cause::Published
        };
        inner.causes.insert(cause.unwrap_or(implied));
        inner.desired = next;
        Ok(true)
    }

    /// An activity signal (MC-MG9 §1): `last_activity` is now; leaving idle is `LeftIdle`.
    fn signal(&self, inner: &mut Inner) -> Result<()> {
        inner.last_activity = Some(self.clock.mono());
        inner.idle_forced = false;
        self.recompute(inner, Some(Cause::LeftIdle))?;
        Ok(())
    }

    /// MC-MG8 §1, §3: the window's own capture target (`Cause::Window`) or a phone `open`,
    /// `leave`, `finish` or `start` (`Cause::Phone`); applied in arrival order. Session 1 and
    /// `None` track no item.
    pub fn target(&self, session_id: Option<i64>, cause: Cause) -> Result<()> {
        let mut inner = self.inner();
        if cause == Cause::Window {
            inner.reported = true;
        }
        inner.tracked = session_id;
        self.recompute(&mut inner, Some(cause))?;
        Ok(())
    }

    /// MC-MG9 §1 (a): a key-down, pointer-down or wheel event in the window.
    pub fn input(&self) -> Result<()> {
        let mut inner = self.inner();
        self.signal(&mut inner)
    }

    /// MC-MG9 §1 (b): a phone request that is an action.
    pub fn phone_action(&self) -> Result<()> {
        let mut inner = self.inner();
        self.signal(&mut inner)
    }

    /// MC-MG9 §1 (c): a photo row committed to `session_id`; a signal only for the tracked
    /// session's item.
    pub fn photo_committed(&self, session_id: i64) -> Result<()> {
        let mut inner = self.inner();
        let Some(tracked) = inner.tracked else {
            return Ok(());
        };
        let same_item = tracked == session_id || {
            let theirs = self.store.work_facts(session_id)?.and_then(|f| f.item_id);
            theirs.is_some() && theirs == inner.seen.as_ref().map(|s| s.item_id)
        };
        if same_item {
            self.signal(&mut inner)?;
        }
        Ok(())
    }

    /// MC-MG9 §2: the screen locked or the Mac goes to sleep: idle at once, until the next
    /// activity signal.
    pub fn idle_now(&self) -> Result<()> {
        let mut inner = self.inner();
        inner.idle_forced = true;
        self.recompute(&mut inner, Some(Cause::WentIdle))?;
        Ok(())
    }

    /// D as it stands (MC-MG11 §1).
    pub fn desired(&self) -> Desired {
        self.inner().desired.clone()
    }

    /// A save of Settings → Manager changed the settings or the key: they are read again, an
    /// answer's Off ends (MC-MG11 §1, D7), and D is recomputed with `cause`.
    pub(super) fn settings_changed(&self, cause: Cause) -> Result<()> {
        let mut inner = self.inner();
        inner.cached = None;
        inner.answer_off = None;
        self.recompute(&mut inner, Some(cause))?;
        Ok(())
    }

    /// One turn of the activity lane (master plan §5 TK.1): D is recomputed from the inputs now.
    pub fn tick(&self) -> Result<()> {
        let Ok(_lane) = self.tracker.lane.try_lock() else {
            return Ok(());
        };
        let mut inner = self.inner();
        self.recompute(&mut inner, None)?;
        Ok(())
    }
}
