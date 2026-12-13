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
use super::{
    WorkService,
    wake::{Bar, Joiner, RESEND_EVERY, RESENDS, WakeFlow},
};
use crate::{
    Result,
    domain::{remote::RemoteState, work::*},
    mechanisms::{
        remote::remote_state,
        work::{
            DesiredInputs, Fallback, Published, PublishedFacts, TrackedItem, desired, item_ref,
            published, set_retry_delay_s,
        },
    },
    ports::activity::{ActivitySignal, ActivitySource},
};
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Mutex, mpsc},
    time::{Duration, Instant},
};

/// Session 1 is Unassigned: it never names an item (MC-MG8 §1).
pub const UNASSIGNED_SESSION: i64 = 1;
/// The launch reconciliation waits for the window's first report at most this long (§6.5).
pub const LAUNCH_WAIT: Duration = Duration::from_secs(5);
/// MC-MG11 §7: a heartbeat 60 s after the last activity request was sent.
pub const HEARTBEAT_EVERY: Duration = Duration::from_secs(60);
/// MC-MG11 §5 (R-MG4): a `takeOver` `set` unanswered this long after it was built is replaced.
pub const TAKEOVER_WINDOW: Duration = Duration::from_secs(60);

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

/// `work_state`'s answer (master plan §4.6 `WorkStateDto`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkView {
    pub state: TrackerState,
    pub photographer: Option<Photographer>,
}

/// The settings and whether a key is stored, read once and kept until a save changes them. The
/// key's presence is read only when it decides something (a photographer and a pause reason are
/// set, or a `set` nothing is owed): an app without Manager settings never reads the Keychain.
#[derive(Debug, Clone)]
pub(super) struct Cached {
    pub settings: WorkSettings,
    pub key: Option<bool>,
}

/// The tracked item's facts as last read (what D was computed from).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Seen {
    pub item_id: i64,
    pub sku: String,
    pub item: ItemRef,
    pub published: Published,
}

/// What a request names: the worker, the activity and the session reference; with the item it
/// is about (accepted task work, fallbacks) and what the indicator shows.
#[derive(Debug, Clone)]
pub(super) struct Want {
    pub worker: String,
    pub activity: Option<Activity>,
    pub session_ref: Option<String>,
    pub item_id: Option<i64>,
    pub item: Option<ItemRef>,
    pub sku: String,
    pub note: Option<TrackNote>,
}

impl Want {
    fn nothing(worker: String) -> Self {
        Self {
            worker,
            activity: None,
            session_ref: None,
            item_id: None,
            item: None,
            sku: String::new(),
            note: None,
        }
    }

    /// The same request content (worker, activity, session reference).
    fn same(&self, other: &Want) -> bool {
        self.worker == other.worker
            && self.activity == other.activity
            && self.session_ref == other.session_ref
    }

    /// An answer's `current` is this want (kind and session reference; none for nothing).
    fn is(&self, current: Option<&CurrentActivity>) -> bool {
        match (current, &self.activity) {
            (None, None) => true,
            (Some(c), Some(a)) => c.kind == a.kind && c.session_ref == self.session_ref,
            _ => false,
        }
    }

    fn label(&self) -> &'static str {
        match &self.activity {
            None => "nothing",
            Some(a) if a.kind == WorkKind::Task => "task",
            Some(a) if a.item.is_some() => "published",
            Some(_) => "unlinked",
        }
    }
}

/// A `set` built and not finally answered: its first send, or a retry of its stored request
/// (same sequence, `takeOver`, `observedAt`, activity: MC-MG11 §5).
#[derive(Debug, Clone)]
pub(super) struct Pending {
    pub req: ActivityRequest,
    pub want: Want,
    pub built: Instant,
    pub retry_at: Instant,
    pub attempt: u32,
    pub hold: Hold,
}

/// A pending `set` and the wake flow (MC-MG15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    /// MC-MG11's own rule: its first send, the §6 retries.
    Free,
    /// Waits for Manager: in the running flow, or parked while a bar holds (never sent then).
    Wake,
    /// Re-sent after `READY`; the re-sends after the first that were answered asleep (§3).
    Resend(u32),
    /// Had its wake: asleep answers follow MC-MG11 §6 without a new wake (§3).
    Woken,
}

/// MC-MG11 §8: what holds every `set` and heartbeat until a photographer acts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Latch {
    StoppedInManager,
    Superseded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Set,
    Heartbeat,
    /// The `set` nothing for the previous worker (a photographer change, switching off).
    Farewell,
    Launch,
}

struct Send {
    req: ActivityRequest,
    want: Want,
    kind: Kind,
}

enum Step {
    Launch,
    Send(Box<Send>),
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

    /// The process opened at `mono` (kept from the first call).
    pub(super) fn opened_at(&self, mono: Instant) {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.opened.is_none() {
            inner.opened = Some(mono);
        }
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
    /// The launch reconciliation ran (§6.5).
    pub launched: bool,
    /// MC-MG11 §2: the next sequence (one counter per instance, from 1).
    pub next_seq: u64,
    /// The `set` waiting for its send or a retry.
    pub pending: Option<Pending>,
    /// What the last `set` built named (`None`: unknown, a `set` is due).
    pub last_built: Option<Want>,
    /// MC-MG11 §7: the applied activity (not nothing).
    pub applied: Option<Want>,
    /// When the last activity request was sent.
    pub last_sent: Option<Instant>,
    pub latch: Option<Latch>,
    /// A refused `set`'s `takeOver`, carried to the fallback `set` (09D §6.4).
    pub carry_take_over: bool,
    /// The `set` nothing owed to a previous worker, and why (MC-MG11 §1, §9).
    pub farewell: Option<(String, Cause)>,
    /// The quit began: nothing more is sent (MC-MG11 §10).
    pub quitting: bool,
    /// What the indicator shows (master plan §4.1).
    pub state: TrackerState,
    /// The Off reasons logged since the last save (`work.off` once per cause).
    pub off_logged: Vec<OffReason>,
    /// `ended` · `connection_lost` was seen; shown until the recovery is answered (09D §6.4).
    pub resumed: bool,
    /// The route is not deployed; until the next `set` is built (09D §6.4).
    pub not_ready: bool,
    /// MG4 (WJ.1): the app's one wake flow.
    pub wake: WakeFlow,
    /// Test connection waits for a wake (its page is open, MC-MG15 §2).
    pub test_wait: bool,
    /// Test connection's re-send after `READY`: when, and the re-sends answered asleep so far.
    pub test_resend: Option<(Instant, u32)>,
    /// MG6: the item supplier's last search and its kept answer (`supplier.rs`).
    pub search: Option<super::supplier::SearchMemory>,
    /// MG6: the corrections their dialogs wait for, per session (`correction.rs`).
    pub corrections: HashMap<i64, super::correction::CorrectionMemory>,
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
            launched: false,
            next_seq: 1,
            pending: None,
            last_built: None,
            applied: None,
            last_sent: None,
            latch: None,
            carry_take_over: false,
            farewell: None,
            quitting: false,
            state: TrackerState::Idle,
            off_logged: Vec::new(),
            resumed: false,
            not_ready: false,
            wake: WakeFlow::default(),
            test_wait: false,
            test_resend: None,
            search: None,
            corrections: HashMap::new(),
        }
    }
}

/// MT1A: the work tracker is the activity signal. A signal that cannot be recorded (the settings
/// unreadable) is logged; the photographer's action itself never fails for it.
impl ActivitySignal for WorkService {
    fn signal(&self, source: ActivitySource) {
        if let Err(error) = self.activity(source) {
            tracing::warn!(target: "psm::work", %error, ?source, "work.activity signal not recorded");
        }
    }
}

impl WorkService {
    pub(super) fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.tracker.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The settings and the key's presence, from memory once read.
    pub(super) fn cached(&self, inner: &mut Inner) -> Result<Cached> {
        if let Some(cached) = &inner.cached {
            return Ok(cached.clone());
        }
        let cached = Cached {
            settings: self.config()?,
            key: None,
        };
        inner.cached = Some(cached.clone());
        Ok(cached)
    }

    /// Whether a key is stored, read once (with the settings' memory) when first asked.
    fn key(&self, inner: &mut Inner) -> Result<bool> {
        if let Some(key) = self.cached(inner)?.key {
            return Ok(key);
        }
        let key = self.key_stored()?;
        if let Some(cached) = inner.cached.as_mut() {
            cached.key = Some(key);
        }
        Ok(key)
    }

    /// MC-MG11 §1: missing configuration first, then an answer's refusal, then the switch.
    fn off_reason(&self, inner: &mut Inner) -> Result<Option<OffReason>> {
        let settings = self.cached(inner)?.settings;
        if settings.current.is_none() || settings.pause_reason.is_none() || !self.key(inner)? {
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
    fn mark_active(&self, inner: &mut Inner) -> Result<()> {
        inner.last_activity = Some(self.clock.mono());
        inner.idle_forced = false;
        self.recompute(inner, Some(Cause::LeftIdle))?;
        Ok(())
    }

    /// MC-MG8 §1, §3: the window's own capture target (`Cause::Window`) or a phone `open`,
    /// `leave`, `finish` or `start` (`Cause::Phone`); applied in arrival order. Session 1 and
    /// `None` track no item. The cause is recorded even when D stays (it may clear a latch,
    /// MC-MG11 §8).
    pub fn target(&self, session_id: Option<i64>, cause: Cause) -> Result<()> {
        let mut inner = self.inner();
        if cause == Cause::Window {
            inner.reported = true;
        }
        inner.tracked = session_id;
        inner.causes.insert(cause);
        self.recompute(&mut inner, Some(cause))?;
        self.settle(inner);
        Ok(())
    }

    /// MT1A (MC-MG9 §1 (a)–(d), D41): the one activity entry. `PhotoCommitted` is a signal only
    /// for the tracked session's item; every other source is a signal. It only records: the
    /// activity lane sends.
    pub fn activity(&self, source: ActivitySource) -> Result<()> {
        let mut inner = self.inner();
        let counts = match source {
            ActivitySource::PhotoCommitted { session_id } => match inner.tracked {
                None => false,
                Some(tracked) => {
                    tracked == session_id || {
                        let theirs = self.store.work_facts(session_id)?.and_then(|f| f.item_id);
                        theirs.is_some() && theirs == inner.seen.as_ref().map(|s| s.item_id)
                    }
                }
            },
            ActivitySource::WindowInput
            | ActivitySource::PhoneAction
            | ActivitySource::Edit { .. }
            | ActivitySource::TapePress => true,
        };
        if counts {
            self.mark_active(&mut inner)?;
        }
        self.settle(inner);
        Ok(())
    }

    /// MC-MG9 §1 (a): a key-down, pointer-down or wheel event in the window.
    pub fn input(&self) -> Result<()> {
        self.activity(ActivitySource::WindowInput)
    }

    /// MC-MG9 §1 (b): a phone request that is an action.
    pub fn phone_action(&self) -> Result<()> {
        self.activity(ActivitySource::PhoneAction)
    }

    /// MC-MG9 §1 (c): a photo row committed to `session_id`; a signal only for the tracked
    /// session's item.
    pub fn photo_committed(&self, session_id: i64) -> Result<()> {
        self.activity(ActivitySource::PhotoCommitted { session_id })
    }

    /// MC-MG9 §2: the screen locked or the Mac goes to sleep: idle at once, until the next
    /// activity signal.
    pub fn idle_now(&self) -> Result<()> {
        let mut inner = self.inner();
        inner.idle_forced = true;
        self.recompute(&mut inner, Some(Cause::WentIdle))?;
        self.settle(inner);
        Ok(())
    }

    /// `work_continue`: Continue (stopped in Manager) or Track here (superseded); the latch held
    /// decides which (D3). Without a latch it changes nothing.
    pub fn continue_here(&self) -> Result<()> {
        let mut inner = self.inner();
        inner.causes.insert(Cause::Continue);
        self.recompute(&mut inner, Some(Cause::Continue))?;
        self.settle(inner);
        Ok(())
    }

    /// D as it stands (MC-MG11 §1).
    pub fn desired(&self) -> Desired {
        self.inner().desired.clone()
    }

    /// What the indicator shows (master plan §4.1).
    pub fn state(&self) -> TrackerState {
        self.inner().state.clone()
    }

    /// `work_state`: what the indicator shows and who is shooting on this Mac (§4.6).
    pub fn view(&self) -> Result<WorkView> {
        let mut inner = self.inner();
        let settings = self.cached(&mut inner)?.settings;
        let photographer = settings
            .current
            .as_ref()
            .and_then(|c| settings.photographers.iter().find(|p| &p.worker_id == c))
            .cloned();
        Ok(WorkView {
            state: inner.state.clone(),
            photographer,
        })
    }

    /// The worker something non-null was last reported for (MC-MG11 §1, §9).
    fn reported_worker(inner: &Inner) -> Option<String> {
        let built = inner
            .last_built
            .as_ref()
            .filter(|w| w.activity.is_some())
            .map(|w| w.worker.clone());
        built.or_else(|| inner.applied.as_ref().map(|w| w.worker.clone()))
    }

    /// A save of Settings → Manager changed the settings or the key: they are read again, an
    /// answer's Off ends (MC-MG11 §1, D7), and D is recomputed with `cause`. A new photographer,
    /// or the switch turned off, owes the worker last reported a `set` nothing (§1, §9).
    pub(super) fn settings_changed(&self, cause: Cause) -> Result<()> {
        let mut inner = self.inner();
        let reported = Self::reported_worker(&inner);
        let before = inner.cached.as_ref().map(|c| c.settings.clone());
        let was_on = before.as_ref().is_none_or(|s| s.enabled);
        inner.cached = None;
        inner.answer_off = None;
        inner.off_logged.clear();
        let now = self.cached(&mut inner)?.settings;
        // A save from the page that turns the switch off, or names another photographer, is
        // that photographer action (MC-MG11 §4).
        let cause = if cause != Cause::Settings {
            cause
        } else if was_on && !now.enabled {
            Cause::SwitchOff
        } else if before.is_some_and(|b| b.current != now.current) {
            Cause::Photographer
        } else {
            cause
        };
        if let Some(old) = reported {
            let gone = !now.enabled || now.current.as_deref() != Some(old.as_str());
            if gone && matches!(cause, Cause::SwitchOff | Cause::Photographer) {
                inner.farewell = Some((old, cause));
                inner.applied = None;
                inner.pending = None;
            }
        }
        if cause.photographer() {
            inner.causes.insert(cause);
        }
        self.recompute(&mut inner, Some(cause))?;
        self.settle(inner);
        Ok(())
    }

    /// What the indicator shows now (master plan §4.1).
    fn shown(inner: &Inner) -> TrackerState {
        if let Desired::Off(reason) = inner.desired {
            return TrackerState::Off(reason);
        }
        match inner.latch {
            Some(Latch::StoppedInManager) => return TrackerState::StoppedInManager,
            Some(Latch::Superseded) => return TrackerState::Superseded,
            None => {}
        }
        // MG4 (09D §6.7): a `set` or heartbeat waits in the flow; a flow ended without `READY`.
        if inner.wake.running()
            && inner.wake.joiners.iter().any(|j| {
                matches!(j, Joiner::Set(_) | Joiner::Heartbeat) && Self::still_waiting(inner, j)
            })
        {
            return TrackerState::Waking {
                phase: inner.wake.phase,
            };
        }
        if let Some(state) = inner.wake.barred_state() {
            return state;
        }
        if inner.resumed {
            return TrackerState::Resumed;
        }
        if inner.not_ready {
            return TrackerState::NotReady;
        }
        if inner.pending.as_ref().is_some_and(|p| p.attempt > 0) {
            return TrackerState::Offline;
        }
        match &inner.applied {
            Some(Want {
                activity: Some(activity),
                sku,
                note,
                ..
            }) => TrackerState::Tracking {
                sku: sku.clone(),
                kind: activity.kind,
                note: *note,
            },
            _ => TrackerState::Idle,
        }
    }

    /// Releases the memory and emits `WorkChanged` when what the indicator shows changed.
    pub(super) fn settle(&self, mut inner: std::sync::MutexGuard<'_, Inner>) {
        let view = Self::shown(&inner);
        let changed = view != inner.state;
        inner.state = view;
        drop(inner);
        if changed {
            self.changed();
        }
    }

    /// The request D asks for now (`None` while Off).
    fn want(&self, inner: &mut Inner) -> Result<Option<Want>> {
        let worker = match &self.cached(inner)?.settings.current {
            Some(worker) => worker.clone(),
            None => return Ok(None),
        };
        let seen = inner.seen.clone();
        let note = seen.as_ref().and_then(|s| {
            inner
                .fallbacks
                .get(&s.item_id)
                .filter(|(about, _)| *about == s.item)
                .and_then(|(_, fallback)| match fallback {
                    Fallback::NoTask => Some(TrackNote::NoTask),
                    Fallback::CannotTell => Some(TrackNote::CannotTell),
                    Fallback::Completed => None,
                })
        });
        let about = |session_id: i64, activity: Activity| Want {
            worker: worker.clone(),
            item: activity.item.clone(),
            activity: Some(activity),
            session_ref: Some(session_id.to_string()),
            item_id: seen.as_ref().map(|s| s.item_id),
            sku: seen.as_ref().map(|s| s.sku.clone()).unwrap_or_default(),
            note,
        };
        Ok(match &inner.desired {
            Desired::Off(_) => None,
            Desired::Nothing => Some(Want::nothing(worker.clone())),
            Desired::Task { session_id, item } => Some(about(
                *session_id,
                Activity {
                    kind: WorkKind::Task,
                    item: Some(item.clone()),
                    description: None,
                },
            )),
            Desired::Published { session_id, item } => Some(about(
                *session_id,
                Activity {
                    kind: WorkKind::Published,
                    item: Some(item.clone()),
                    description: None,
                },
            )),
            Desired::PublishedUnlinked {
                session_id,
                description,
            } => Some(about(
                *session_id,
                Activity {
                    kind: WorkKind::Published,
                    item: None,
                    description: Some(description.clone()),
                },
            )),
        })
    }

    /// MC-MG11 §2: a request with the next sequence, its `observedAt` now.
    fn build(
        &self,
        inner: &mut Inner,
        want: &Want,
        intent: Intent,
        take_over: bool,
    ) -> ActivityRequest {
        let sequence = inner.next_seq;
        inner.next_seq += 1;
        ActivityRequest {
            instance_id: self.tracker.instance_id.clone(),
            sequence,
            intent,
            take_over,
            session_ref: want.session_ref.clone(),
            observed_at_ms: self.clock.now_ms(),
            activity: want.activity.clone(),
            worker_id: want.worker.clone(),
        }
    }

    /// MC-MG11 §3–§5: a new `set` naming `want`; the causes folded so far decide `takeOver`
    /// (`forced`: the takeover window's replacement, always `false`).
    fn new_set(&self, inner: &mut Inner, want: Want, forced: Option<bool>, kind: Kind) -> Send {
        let take_over = forced.unwrap_or_else(|| {
            inner.causes.iter().any(|c| c.photographer()) || inner.carry_take_over
        });
        let req = self.build(inner, &want, Intent::Set, take_over);
        let causes: Vec<&str> = inner.causes.iter().map(|c| c.as_str()).collect();
        tracing::info!(
            target: "psm::work",
            "work.set seq={} take_over={} activity={} causes={}",
            req.sequence,
            take_over,
            want.label(),
            if causes.is_empty() { "-".to_owned() } else { causes.join(",") }
        );
        inner.causes.clear();
        inner.carry_take_over = false;
        inner.not_ready = false;
        inner.last_built = Some(want.clone());
        let mono = self.clock.mono();
        if kind == Kind::Set {
            inner.pending = Some(Pending {
                req: req.clone(),
                want: want.clone(),
                built: mono,
                retry_at: mono,
                attempt: 0,
                hold: Hold::Free,
            });
        }
        Send { req, want, kind }
    }

    /// What the lane does next, if anything (MC-MG11 §2–§9, §6.5). At most one request. While a
    /// wake flow runs, or a bar holds, MC-MG15 decides what may leave (`hold_sets`).
    fn next_step(&self, inner: &mut Inner) -> Result<Option<Step>> {
        if inner.quitting {
            return Ok(None);
        }
        let mono = self.clock.mono();
        let off = matches!(inner.desired, Desired::Off(_));
        if !inner.launched {
            let waited = inner
                .opened
                .is_some_and(|at| mono.saturating_duration_since(at) >= LAUNCH_WAIT);
            if off || !(inner.reported || waited) {
                return Ok(None);
            }
            inner.launched = true;
            return Ok(Some(Step::Launch));
        }
        // MC-MG15: while a flow runs or `FAILED` bars the next one, no `set` leaves (it waits); a
        // `set` naming nothing never waits (WJ.4). Any bar holds retries and heartbeats (§4).
        let hold_sets = inner.wake.running() || inner.wake.barred == Some(Bar::Failed);
        let barred = inner.wake.barred.is_some();
        if let Some((worker, cause)) = inner.farewell.take() {
            let key = self.key(inner)?;
            let latched = inner.latch.is_some() && cause != Cause::Photographer;
            if key && !latched && !hold_sets {
                let want = Want::nothing(worker);
                let req = self.build(inner, &want, Intent::Set, true);
                tracing::info!(
                    target: "psm::work",
                    "work.set seq={} take_over=true activity=nothing causes={}",
                    req.sequence,
                    cause.as_str()
                );
                return Ok(Some(Step::Send(Box::new(Send {
                    req,
                    want,
                    kind: Kind::Farewell,
                }))));
            }
        }
        let Some(want) = self.want(inner)?.filter(|_| !off) else {
            inner.pending = None;
            inner.applied = None;
            inner.resumed = false;
            inner.causes.clear();
            inner.carry_take_over = false;
            return Ok(None);
        };
        if inner.latch.is_some() {
            let clearing = inner.causes.iter().any(|c| {
                matches!(
                    c,
                    Cause::Window | Cause::Phone | Cause::Continue | Cause::Photographer
                )
            });
            if !clearing {
                return Ok(None);
            }
            inner.latch = None;
            inner.causes.insert(Cause::Continue);
            if hold_sets && want.activity.is_none() {
                Self::nothing_waits(inner, want);
                return Ok(None);
            }
            let send = self.new_set(inner, want, Some(true), Kind::Set);
            return Ok(self.dispatch(inner, send, hold_sets));
        }
        if let Some(pending) = inner.pending.clone() {
            let waiting = pending.hold == Hold::Wake;
            if !pending.want.same(&want) {
                // §3: a newer `set` drops the pending retry; WJ.5: it replaces a waiting one.
                inner.pending = None;
            } else if pending.req.take_over
                && mono.saturating_duration_since(pending.built) >= TAKEOVER_WINDOW
            {
                // §5 (R-MG4): the takeover window closed; a waiting `set`'s replacement waits.
                inner.pending = None;
                inner.causes.clear();
                inner.causes.insert(Cause::Recovery);
                let send = self.new_set(inner, want, Some(false), Kind::Set);
                return Ok(self.dispatch(inner, send, hold_sets || (waiting && barred)));
            } else if waiting {
                // Sent once no flow runs and no bar holds (Manager answered meanwhile).
                if inner.wake.running() || barred {
                    return Ok(None);
                }
                if let Some(p) = inner.pending.as_mut() {
                    p.hold = Hold::Free;
                }
                return Ok(Some(Step::Send(Box::new(Send {
                    req: pending.req,
                    want: pending.want,
                    kind: Kind::Set,
                }))));
            } else if barred && pending.attempt > 0 {
                // MC-MG15 §4: retries make no call while a bar holds.
                return Ok(None);
            } else if mono >= pending.retry_at {
                return Ok(Some(Step::Send(Box::new(Send {
                    req: pending.req,
                    want: pending.want,
                    kind: Kind::Set,
                }))));
            } else {
                return Ok(None);
            }
        }
        if inner.last_built.as_ref().is_none_or(|b| !b.same(&want)) {
            if hold_sets && want.activity.is_none() {
                Self::nothing_waits(inner, want);
                return Ok(None);
            }
            let send = self.new_set(inner, want, None, Kind::Set);
            return Ok(self.dispatch(inner, send, hold_sets));
        }
        inner.causes.clear();
        inner.carry_take_over = false;
        // §7: heartbeats while an applied activity runs; none while a flow runs or a bar holds
        // (09D §6.7, MC-MG15 §4).
        if inner.wake.running() || barred {
            return Ok(None);
        }
        let due = inner
            .last_sent
            .is_none_or(|at| mono.saturating_duration_since(at) >= HEARTBEAT_EVERY);
        if let Some(applied) = inner.applied.clone().filter(|_| due) {
            let req = self.build(inner, &applied, Intent::Heartbeat, false);
            tracing::info!(target: "psm::work", "work.heartbeat seq={}", req.sequence);
            return Ok(Some(Step::Send(Box::new(Send {
                req,
                want: applied,
                kind: Kind::Heartbeat,
            }))));
        }
        Ok(None)
    }

    /// WJ.4: a `set` naming nothing never waits for a wake: a sleeping Manager has already
    /// stopped all time, so the applied activity becomes null and nothing is sent.
    fn nothing_waits(inner: &mut Inner, want: Want) {
        inner.pending = None;
        inner.applied = None;
        inner.last_built = Some(want);
        inner.causes.clear();
        inner.carry_take_over = false;
        inner.not_ready = false;
    }

    /// A new `set` leaves now, or (`wait`) waits for Manager in the flow (WJ.5), parked while
    /// `FAILED` bars it (MC-MG15 §4).
    fn dispatch(&self, inner: &mut Inner, send: Send, wait: bool) -> Option<Step> {
        if !wait || send.kind != Kind::Set {
            return Some(Step::Send(Box::new(send)));
        }
        self.wait_for_wake(inner, send.req.sequence, send.req.take_over);
        None
    }

    /// The pending `set` `seq` waits for Manager: it joins the running flow, starts one when it
    /// may (MC-MG15 §4: a photographer's `set` after a flow that did not end `FAILED`), or is
    /// parked.
    fn wait_for_wake(&self, inner: &mut Inner, seq: u64, take_over: bool) {
        if let Some(p) = inner.pending.as_mut().filter(|p| p.req.sequence == seq) {
            p.hold = Hold::Wake;
        }
        let may_start = inner.wake.may_start(take_over);
        inner
            .wake
            .join(Joiner::Set(seq), may_start, self.clock.mono());
    }

    /// The launch reconciliation (09D §6.5): `GET` the activity (`user`), then one `set` of D
    /// (claiming only this Mac's running leftover); an asleep Manager is left alone.
    fn launch(&self) -> Result<()> {
        let previous = match self
            .store
            .swap_work_instance(self.tracker.instance_id(), self.clock.now_ms())
        {
            Ok(previous) => previous,
            Err(_) => {
                tracing::info!(target: "psm::work", "work.launch previous=unreadable");
                None
            }
        };
        let worker = {
            let mut inner = self.inner();
            self.cached(&mut inner)?.settings.current
        };
        let Some(worker) = worker else {
            return Ok(());
        };
        let read = self.tracker_port.read_activity(&worker, CallKind::User);
        let mut inner = self.inner();
        let want = self.want(&mut inner)?;
        let state = match read {
            Ok(state) => state,
            Err(error) => {
                tracing::info!(target: "psm::work", "work.launch read={}", error_label(&error));
                // Nobody waits: whatever Manager holds is left to its sweeper.
                inner.last_built = want;
                match error {
                    WorkError::Refused => self.answer_off(&mut inner, OffReason::KeyRefused),
                    WorkError::Rejected {
                        refusal: Refusal::WorkerUnknown | Refusal::WorkerNotAllowed,
                        ..
                    } => self.answer_off(&mut inner, OffReason::WorkerRefused),
                    WorkError::NotDeployed => inner.not_ready = true,
                    _ => {}
                }
                self.recompute(&mut inner, Some(Cause::Launch))?;
                self.settle(inner);
                return Ok(());
            }
        };
        let Some(want) = want else {
            self.settle(inner);
            return Ok(());
        };
        inner.causes.insert(Cause::Launch);
        let own_leftover = crate::mechanisms::work::launch_take_over(&state, previous.as_deref());
        tracing::info!(target: "psm::work", "work.launch own_leftover={own_leftover}");
        let send = self.new_set(&mut inner, want, Some(own_leftover), Kind::Launch);
        drop(inner);
        self.send(send)
    }

    /// Sends one request (outside the memory's lock) and takes its answer.
    fn send(&self, send: Send) -> Result<()> {
        {
            let mut inner = self.inner();
            inner.last_sent = Some(self.clock.mono());
            // MC-MG15 §4: the photographer's `set` may wake again after a flow that did not
            // end `FAILED`.
            if send.kind == Kind::Set && send.req.take_over {
                inner.wake.lift();
            }
        }
        let result = self.tracker_port.put_activity(&send.req, CallKind::User);
        let mut inner = self.inner();
        if !matches!(result, Err(WorkError::Asleep)) {
            // Manager answered: it is awake.
            inner.wake.lift();
        }
        self.answer(&mut inner, &send, result)?;
        self.recompute(&mut inner, Some(Cause::Recovery))?;
        self.settle(inner);
        Ok(())
    }

    /// Off by an answer (MC-MG11 §1), logged once per reason until the next save.
    pub(super) fn answer_off(&self, inner: &mut Inner, reason: OffReason) {
        inner.answer_off = Some(reason);
        inner.pending = None;
        inner.applied = None;
        // What Manager holds is unknown: the first `set` after the next save names D.
        inner.last_built = None;
        if !inner.off_logged.contains(&reason) {
            inner.off_logged.push(reason);
            tracing::info!(target: "psm::work", "work.off reason={}", off_label(reason));
        }
    }

    /// A recovery `set` (`takeOver: false`) only if D is not nothing (MC-MG11 §7, 09D §6.4).
    fn recover(&self, inner: &mut Inner) -> Result<()> {
        let want = self.want(inner)?;
        match want {
            Some(w) if w.activity.is_some() => {
                inner.last_built = None;
                inner.causes.insert(Cause::Recovery);
            }
            other => inner.last_built = other,
        }
        Ok(())
    }

    /// 09D §6.4: one answer → the next step and what the indicator shows.
    fn answer(
        &self,
        inner: &mut Inner,
        send: &Send,
        result: std::result::Result<ActivityAnswer, WorkError>,
    ) -> Result<()> {
        let seq = send.req.sequence;
        let is_set = matches!(send.kind, Kind::Set | Kind::Launch);
        if send.kind == Kind::Set {
            let ours = inner
                .pending
                .as_ref()
                .is_some_and(|p| p.req.sequence == seq);
            if ours && result.is_ok() {
                inner.pending = None;
            }
        }
        let answer = match result {
            Ok(answer) => answer,
            Err(error) => {
                tracing::info!(target: "psm::work", "work.answer seq={seq} refusal={}", error_label(&error));
                return self.refused(inner, send, error);
            }
        };
        tracing::info!(target: "psm::work", "work.answer seq={seq} applied={:?}", answer.applied);
        inner.not_ready = false;
        if send.kind == Kind::Farewell {
            return Ok(());
        }
        inner.resumed = false;
        let ours =
            answer.state.owner_instance_id.as_deref() == Some(self.tracker.instance_id.as_str());
        let current = answer.state.current.as_ref();
        // MC-MG13 §1: accepted task work on the request's item (its session named back).
        if let (true, Some(c), Some(item_id)) = (ours, current, send.want.item_id)
            && c.kind == WorkKind::Task
            && c.session_ref.is_some()
            && c.session_ref == send.req.session_ref
        {
            self.store
                .record_task_work(item_id, self.clock.now_ms(), c.work_ref.as_deref())?;
        }
        if answer.applied == Applied::Ended {
            inner.applied = None;
            match answer.state.ended {
                Some(EndedReason::ChangedInManager) => {
                    inner.latch = Some(Latch::StoppedInManager);
                    inner.pending = None;
                }
                Some(EndedReason::Completed) => {
                    if let (Some(item_id), Some(item)) = (send.want.item_id, send.want.item.clone())
                    {
                        inner.fallbacks.insert(item_id, (item, Fallback::Completed));
                    }
                    inner.causes.insert(Cause::Recovery);
                }
                Some(EndedReason::ConnectionLost) => {
                    inner.resumed = true;
                    self.recover(inner)?;
                }
                None => self.recover(inner)?,
            }
            return Ok(());
        }
        if send.want.is(current) {
            inner.applied = (ours && current.is_some()).then(|| send.want.clone());
            return Ok(());
        }
        // The answer's `current` is not what this request named.
        inner.applied = None;
        if is_set && answer.applied == Applied::StaleIgnored {
            let want = self.want(inner)?;
            if want.as_ref().is_some_and(|w| w.is(current)) {
                inner.last_built = want;
                return Ok(());
            }
            inner.last_built = None;
            inner.causes.insert(Cause::Recovery);
            return Ok(());
        }
        self.recover(inner)
    }

    /// 09D §6.4's refusals and failures.
    fn refused(&self, inner: &mut Inner, send: &Send, error: WorkError) -> Result<()> {
        if send.kind == Kind::Farewell {
            return Ok(());
        }
        match error {
            WorkError::Refused => self.answer_off(inner, OffReason::KeyRefused),
            WorkError::Rejected { refusal, .. } => match refusal {
                Refusal::WorkerUnknown | Refusal::WorkerNotAllowed => {
                    self.answer_off(inner, OffReason::WorkerRefused)
                }
                Refusal::ReasonInvalid => self.answer_off(inner, OffReason::ReasonRefused),
                Refusal::InvalidRequest => {
                    tracing::info!(
                        target: "psm::work",
                        "work.request_shape intent,instance_id,sequence,take_over,session_ref,observed_at,activity{}",
                        activity_fields(send.req.activity.as_ref())
                    );
                    self.answer_off(inner, OffReason::InvalidRequest)
                }
                Refusal::Superseded => {
                    inner.latch = Some(Latch::Superseded);
                    inner.pending = None;
                    inner.applied = None;
                    inner.last_built = None;
                }
                Refusal::NoTask | Refusal::ItemUnknown
                    if send.kind != Kind::Heartbeat
                        && send
                            .want
                            .activity
                            .as_ref()
                            .is_some_and(|a| a.kind == WorkKind::Task) =>
                {
                    self.fall_back(inner, send, Fallback::NoTask);
                }
                Refusal::ItemUnclear
                    if send.kind != Kind::Heartbeat && send.want.item.is_some() =>
                {
                    if let Some(item_id) = send.want.item_id {
                        tracing::info!(target: "psm::work", "work.item_unclear item_id={item_id}");
                    }
                    self.fall_back(inner, send, Fallback::CannotTell);
                }
                _ => inner.pending = None,
            },
            WorkError::NotDeployed => {
                inner.not_ready = true;
                inner.pending = None;
            }
            WorkError::Asleep if send.kind == Kind::Set => self.set_asleep(inner, send),
            WorkError::Asleep if send.kind == Kind::Heartbeat => {
                // MC-MG15 §1: a heartbeat may wake (never after a bar: it is not sent then).
                let may_start = inner.wake.may_start(false);
                inner
                    .wake
                    .join(Joiner::Heartbeat, may_start, self.clock.mono());
            }
            WorkError::Server(_) if send.kind == Kind::Set => {
                // MC-MG11 §6; after a wake's re-sends it follows its own rule (MC-MG15 §3).
                let mono = self.clock.mono();
                if let Some(p) = inner
                    .pending
                    .as_mut()
                    .filter(|p| p.req.sequence == send.req.sequence)
                {
                    if matches!(p.hold, Hold::Resend(_)) {
                        p.hold = Hold::Woken;
                    }
                    p.attempt += 1;
                    p.retry_at =
                        mono + Duration::from_secs(u64::from(set_retry_delay_s(p.attempt)));
                }
            }
            _ => {
                if send.kind == Kind::Set {
                    inner.pending = None;
                }
            }
        }
        Ok(())
    }

    /// 09D §6.4's last row, MC-MG15: a `set` answered 502/503/504, a connection error or the
    /// 15 s time-out.
    fn set_asleep(&self, inner: &mut Inner, send: &Send) {
        let mono = self.clock.mono();
        let Some(p) = inner
            .pending
            .as_mut()
            .filter(|p| p.req.sequence == send.req.sequence)
        else {
            return;
        };
        match p.hold {
            // §3: after `READY`, up to 3 more re-sends 3 s apart…
            Hold::Resend(n) if n < RESENDS => {
                p.hold = Hold::Resend(n + 1);
                p.retry_at = mono + RESEND_EVERY;
            }
            // …then MC-MG11 §6, without a new wake.
            Hold::Resend(_) | Hold::Woken => {
                p.hold = Hold::Woken;
                p.attempt += 1;
                p.retry_at = mono + Duration::from_secs(u64::from(set_retry_delay_s(p.attempt)));
            }
            Hold::Free | Hold::Wake => {
                if send.want.activity.is_none() {
                    // WJ.4: done; a sleeping Manager has already stopped all time.
                    inner.pending = None;
                    inner.applied = None;
                } else {
                    self.wait_for_wake(inner, send.req.sequence, send.req.take_over);
                }
            }
        }
    }

    /// 09D §6.4: the refused item's fallback, remembered per item and item reference; the next
    /// `set` keeps the refused one's `takeOver`.
    fn fall_back(&self, inner: &mut Inner, send: &Send, fallback: Fallback) {
        inner.pending = None;
        if let (Some(item_id), Some(item)) = (send.want.item_id, send.want.item.clone()) {
            inner.fallbacks.insert(item_id, (item, fallback));
        }
        inner.carry_take_over = send.req.take_over;
    }

    /// One turn of the activity lane (master plan §5 TK.1): D is recomputed from the inputs now
    /// and at most one activity request leaves; then the wake flow's turn (MG4), and after its
    /// `READY` the re-sends of its joiners. Calls are one after the other, never two at once. A
    /// turn that finds the lane busy only recomputes D.
    pub fn tick(&self) -> Result<()> {
        let Ok(_lane) = self.tracker.lane.try_lock() else {
            let mut inner = self.inner();
            self.recompute(&mut inner, None)?;
            self.settle(inner);
            return Ok(());
        };
        self.tracker_turn()?;
        if self.wake_turn()? {
            self.tracker_turn()?;
        }
        self.test_turn()?;
        self.search_turn()?;
        self.correction_turn()
    }

    /// The tracker's part of a lane turn.
    fn tracker_turn(&self) -> Result<()> {
        let mut inner = self.inner();
        self.recompute(&mut inner, None)?;
        let step = self.next_step(&mut inner)?;
        self.settle(inner);
        match step {
            None => Ok(()),
            Some(Step::Launch) => self.launch(),
            Some(Step::Send(send)) => self.send(*send),
        }
    }

    /// MC-MG11 §10: the quit. Every retry and heartbeat is abandoned; if an activity is applied
    /// and no latch holds, one `set` nothing (`takeOver: false`, `user`) waits at most
    /// `deadline_ms`, never retried. Returns whether it was answered in time.
    pub fn quit(&self, deadline_ms: u64) -> bool {
        let started = self.clock.mono();
        let request = {
            let mut inner = self.inner();
            inner.quitting = true;
            inner.pending = None;
            inner.farewell = None;
            inner.wake.stop("nobody");
            inner.test_wait = false;
            inner.test_resend = None;
            inner.search = None;
            inner.corrections.clear();
            match inner.applied.clone().filter(|_| inner.latch.is_none()) {
                Some(applied) => {
                    let want = Want::nothing(applied.worker);
                    inner.applied = None;
                    Some(self.build(&mut inner, &want, Intent::Set, false))
                }
                None => None,
            }
        };
        let Some(req) = request else {
            tracing::info!(target: "psm::work", "work.quit sent=false ms=0");
            return false;
        };
        let (tx, rx) = mpsc::channel();
        let port = self.tracker_port.clone();
        let memory = self.tracker.clone();
        let spawned = std::thread::Builder::new()
            .name("psm-work-quit".into())
            .spawn(move || {
                // One request in flight (MC-MG11 §2): after the lane's call, if one runs.
                let _lane = memory.lane.lock().unwrap_or_else(|e| e.into_inner());
                let _ = tx.send(port.put_activity(&req, CallKind::User));
            });
        let answered =
            spawned.is_ok() && rx.recv_timeout(Duration::from_millis(deadline_ms)).is_ok();
        let ms = self
            .clock
            .mono()
            .saturating_duration_since(started)
            .as_millis();
        tracing::info!(target: "psm::work", "work.quit sent=true ms={ms}");
        answered
    }
}

fn error_label(error: &WorkError) -> String {
    match error {
        WorkError::Refused => "key_refused".into(),
        WorkError::NotDeployed => "not_deployed".into(),
        WorkError::Asleep => "asleep".into(),
        WorkError::Server(status) => format!("server_{status}"),
        WorkError::Rejected { status, refusal } => format!("{status}_{refusal:?}").to_lowercase(),
        WorkError::BadReply(_) => "bad_reply".into(),
        WorkError::NotConfigured => "not_configured".into(),
    }
}

fn off_label(reason: OffReason) -> &'static str {
    match reason {
        OffReason::Disabled => "disabled",
        OffReason::NotConfigured => "not_configured",
        OffReason::KeyRefused => "key_refused",
        OffReason::WorkerRefused => "worker_refused",
        OffReason::ReasonRefused => "reason_refused",
        OffReason::InvalidRequest => "invalid_request",
    }
}

/// The activity's field names (never its values) for `work.request_shape`.
fn activity_fields(activity: Option<&Activity>) -> String {
    let Some(activity) = activity else {
        return String::new();
    };
    let mut fields = vec!["kind"];
    if let Some(item) = &activity.item {
        fields.push("item");
        if item.supplier_id.is_some() {
            fields.push("item.supplier_id");
        }
        if item.barcode.is_some() {
            fields.push("item.barcode");
        }
        if item.sku.is_some() {
            fields.push("item.sku");
        }
    }
    if activity.description.is_some() {
        fields.push("description");
    }
    format!("({})", fields.join(","))
}
