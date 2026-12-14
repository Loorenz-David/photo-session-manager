//! The wake flow (book 09D §6.7; MC-MG15; wake addendum §3; master plan §5 WJ): one value per app
//! ([`WakeFlow`], in the tracker's memory) that every call waiting for a sleeping Manager shares.
//!
//! A caller that got "asleep" and may wake joins it (WJ.1): a `set`, a heartbeat, Test connection,
//! a search and a correction (MG6). Never the launch, the quit, Settings' lists or the outbox.
//! Like the rest of the tracker it advances only in ticks: `POST /system/wake` once at start,
//! `GET /system/status` when `retry_after_seconds` has passed, `SLEEPING` → wake again, 429 / 5xx /
//! a time-out → the same call 5 s later, `READY` → every waiting joiner is re-sent with its same
//! bytes; `FAILED`, 403/404 from the wake service, an unknown body and 15 minutes of `mono` since
//! the first wake end it and bar the next one (MC-MG15 §4, R-MG6): after `FAILED` only Try again
//! wakes again, after the others only the photographer's next call.
use super::{TestResult, WorkService, WorkTest, outbox::OutboxMemory, tracker::Hold};
use crate::{
    Result,
    domain::work::*,
    ports::{
        clock::Clock,
        work::{ItemSupplier, WorkTracker},
    },
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

/// Wake §3.5: 429, a 5xx or a time-out from the wake service → the same call this much later.
pub const WAKE_WAIT: Duration = Duration::from_secs(5);
/// MC-MG15 §5: a flow without `READY` this long after its first `POST /system/wake` gives up.
pub const WAKE_LIMIT: Duration = Duration::from_secs(15 * 60);
/// MC-MG15 §3: after `READY`, a joiner answered 502/503/504 is re-sent this much later…
pub const RESEND_EVERY: Duration = Duration::from_secs(3);
/// …at most this many times after its first re-send.
pub const RESENDS: u32 = 3;

/// Test connection's detail after a failed wake (master plan §4.9).
pub const TEXT_COULD_NOT_START: &str = "Manager couldn't start";

/// Who waits in the flow (WJ.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Joiner {
    /// The `set` with this sequence.
    Set(u64),
    Heartbeat,
    Test,
    /// The item supplier's search for this query (MG6, MC-MG15 §2: while it is the box's).
    Search(String),
    /// The correction of this session (MG6, while its dialog waits).
    Correction(i64),
}

/// What holds the next flow after one ended without `READY` (MC-MG15 §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bar {
    /// `FAILED`: only Try again starts a flow.
    Failed,
    /// 15 minutes, a refused wake address, an unknown answer: the photographer's next call may.
    Other,
}

/// How a flow ended without `READY` (what the indicator shows while the bar holds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WakeEnd {
    Failed { needs_operator: bool },
    TooLong,
    Refused(u16),
    Unknown,
}

impl WakeEnd {
    fn outcome(self) -> &'static str {
        match self {
            WakeEnd::Failed { .. } => "failed",
            WakeEnd::TooLong => "too_long",
            WakeEnd::Refused(_) => "refused",
            WakeEnd::Unknown => "unknown",
        }
    }
}

/// The wake-service call a running flow makes next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WakeCall {
    #[default]
    Wake,
    Status,
}

/// What a flow that ended without `READY` owes its waiting callers.
#[derive(Debug, Default)]
pub(super) struct Ended {
    /// `work_changed` (Test connection's status, a correction's answer).
    pub changed: bool,
    /// `work_search_ready` for this query.
    pub search: Option<String>,
}

/// What one wake-service answer leads to (wake §3.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// The flow goes on; its next call is due at `next_at`.
    Continue,
    Ready,
    Ended(WakeEnd),
}

/// The one wake flow of the app (WJ.1).
#[derive(Debug, Default)]
pub struct WakeFlow {
    /// The running flow's first `POST /system/wake` (the 15 minutes count from it).
    pub started_mono: Option<Instant>,
    /// When the running flow's next call is due (`None`: no flow runs).
    pub next_at: Option<Instant>,
    pub next: WakeCall,
    /// The last `STARTING` answer's phase (what the indicator shows).
    pub phase: Option<WakePhase>,
    /// Who waits: in the running flow, or parked while a bar holds.
    pub joiners: Vec<Joiner>,
    pub barred: Option<Bar>,
    /// How the last flow ended without `READY` (while `barred`).
    pub ended: Option<WakeEnd>,
}

impl WakeFlow {
    pub fn running(&self) -> bool {
        self.next_at.is_some()
    }

    /// MC-MG15 §4: whether a call may start a flow now (`photographer`: the photographer caused it).
    pub fn may_start(&self, photographer: bool) -> bool {
        match self.barred {
            None => true,
            Some(Bar::Failed) => false,
            Some(Bar::Other) => photographer,
        }
    }

    /// WJ.1: `joiner` waits for Manager. It joins the running flow, or starts one when `may_start`;
    /// otherwise it is parked until a bar is lifted. Returns whether a flow runs.
    pub fn join(&mut self, joiner: Joiner, may_start: bool, mono: Instant) -> bool {
        if !self.joiners.contains(&joiner) {
            self.joiners.push(joiner);
        }
        if self.running() {
            return true;
        }
        if may_start {
            self.start(mono);
        }
        self.running()
    }

    /// A new flow: its first call, `POST /system/wake`, is due now.
    fn start(&mut self, mono: Instant) {
        self.started_mono = None;
        self.next_at = Some(mono);
        self.next = WakeCall::Wake;
        self.phase = None;
        self.barred = None;
        self.ended = None;
        tracing::info!(target: "psm::work", "work.wake start");
    }

    /// Try again (MC-MG15 §4): only after `FAILED`. Returns whether a flow started.
    pub fn retry(&mut self, mono: Instant) -> bool {
        if self.barred != Some(Bar::Failed) {
            return false;
        }
        self.start(mono);
        true
    }

    /// The photographer's call lifts a bar other than `FAILED`, as does any answer from Manager.
    pub fn lift(&mut self) {
        if self.barred == Some(Bar::Other) {
            self.barred = None;
            self.ended = None;
        }
    }

    /// The flow stops (nobody waits, or the app quits).
    pub fn stop(&mut self, outcome: &str) {
        if self.running() {
            tracing::info!(target: "psm::work", "work.wake end outcome={outcome}");
        }
        self.next_at = None;
        self.started_mono = None;
        self.joiners.clear();
    }

    /// The call due at `mono`, if any. Marks the first wake's instant.
    pub fn due(&mut self, mono: Instant) -> Option<WakeCall> {
        let next_at = self.next_at?;
        if mono < next_at {
            return None;
        }
        if self.started_mono.is_none() {
            self.started_mono = Some(mono);
        }
        Some(self.next)
    }

    /// MC-MG15 §5: 15 minutes of `mono` since the first wake.
    pub fn too_long(&self, mono: Instant) -> bool {
        self.started_mono
            .is_some_and(|at| mono.saturating_duration_since(at) >= WAKE_LIMIT)
    }

    /// The status machine (wake §3.5): one answer of the wake service at `mono` → what follows.
    pub fn answer(
        &mut self,
        answer: &std::result::Result<WakeStatus, WakeError>,
        mono: Instant,
    ) -> Turn {
        let turn = match answer {
            Ok(WakeStatus::Ready) => Turn::Ready,
            Ok(WakeStatus::Starting {
                phase,
                retry_after_s,
            }) => {
                self.phase = *phase;
                self.next = WakeCall::Status;
                self.next_at = Some(mono + Duration::from_secs(u64::from(*retry_after_s)));
                Turn::Continue
            }
            Ok(WakeStatus::Sleeping) => {
                self.next = WakeCall::Wake;
                self.next_at = Some(mono);
                Turn::Continue
            }
            Ok(WakeStatus::Failed { needs_operator }) => Turn::Ended(WakeEnd::Failed {
                needs_operator: *needs_operator,
            }),
            Ok(WakeStatus::Unknown) | Err(WakeError::Unavailable) => Turn::Ended(WakeEnd::Unknown),
            Err(WakeError::RateLimited) => {
                self.next_at = Some(mono + WAKE_WAIT);
                Turn::Continue
            }
            Err(WakeError::Refused(status)) => Turn::Ended(WakeEnd::Refused(*status)),
        };
        match turn {
            Turn::Continue => {}
            Turn::Ready => {
                tracing::info!(target: "psm::work", "work.wake end outcome=ready");
                self.next_at = None;
                self.started_mono = None;
                self.joiners.clear();
                self.barred = None;
                self.ended = None;
            }
            Turn::Ended(end) => self.bar(end),
        }
        turn
    }

    /// The flow ended without `READY`: the bar its end sets (MC-MG15 §4). Joiners stay parked.
    pub fn bar(&mut self, end: WakeEnd) {
        tracing::info!(target: "psm::work", "work.wake end outcome={}", end.outcome());
        self.next_at = None;
        self.started_mono = None;
        self.barred = Some(match end {
            WakeEnd::Failed { .. } => Bar::Failed,
            _ => Bar::Other,
        });
        self.ended = Some(end);
    }

    /// What the indicator shows while a bar holds.
    pub fn barred_state(&self) -> Option<TrackerState> {
        self.barred?;
        Some(match self.ended? {
            WakeEnd::Failed { needs_operator } => TrackerState::WakeFailed { needs_operator },
            WakeEnd::TooLong => TrackerState::WakeTooLong,
            WakeEnd::Refused(_) => TrackerState::WakeRefused,
            WakeEnd::Unknown => TrackerState::Unavailable,
        })
    }

    /// The refused wake address's status, while that bar holds (Settings' `wake_refused`).
    pub fn refused(&self) -> Option<u16> {
        match (self.barred, self.ended) {
            (Some(Bar::Other), Some(WakeEnd::Refused(status))) => Some(status),
            _ => None,
        }
    }
}

fn status_label(answer: &std::result::Result<WakeStatus, WakeError>) -> (String, String) {
    let phase = |p: &Option<WakePhase>| match p {
        Some(WakePhase::Database) => "database",
        Some(WakePhase::Server) => "server",
        Some(WakePhase::Application) => "application",
        Some(WakePhase::HealthCheck) => "health_check",
        None => "none",
    };
    match answer {
        Ok(WakeStatus::Ready) => ("ready".into(), "none".into()),
        Ok(WakeStatus::Starting { phase: p, .. }) => ("starting".into(), phase(p).into()),
        Ok(WakeStatus::Sleeping) => ("sleeping".into(), "none".into()),
        Ok(WakeStatus::Failed { .. }) => ("failed".into(), "none".into()),
        Ok(WakeStatus::Unknown) => ("unknown".into(), "none".into()),
        Err(WakeError::RateLimited) => ("rate_limited".into(), "none".into()),
        Err(WakeError::Unavailable) => ("unavailable".into(), "none".into()),
        Err(WakeError::Refused(status)) => (format!("refused_{status}"), "none".into()),
    }
}

impl WorkService {
    /// MC-MG15 §2: whether `joiner` still waits.
    pub(super) fn still_waiting(inner: &super::tracker::Inner, joiner: &Joiner) -> bool {
        match joiner {
            Joiner::Set(seq) => {
                !matches!(inner.desired, Desired::Off(_))
                    && inner
                        .pending
                        .as_ref()
                        .is_some_and(|p| p.req.sequence == *seq && p.hold == Hold::Wake)
            }
            Joiner::Heartbeat => inner.applied.is_some(),
            Joiner::Test => inner.test_wait,
            Joiner::Search(query) => inner
                .search
                .as_ref()
                .is_some_and(|s| s.waiting && &s.query == query),
            Joiner::Correction(session_id) => {
                inner.corrections.get(session_id).is_some_and(|c| c.waiting)
            }
        }
    }

    /// One turn of the wake flow (WJ.2): the joiners no longer waiting leave (none left → the
    /// flow ends `nobody`), then at most one wake-service call when it is due. Returns whether
    /// the flow reached `READY` (its joiners are released for their re-send).
    pub(super) fn wake_turn(&self) -> Result<bool> {
        let call = {
            let mut inner = self.inner();
            if !inner.wake.running() {
                return Ok(false);
            }
            let mono = self.clock.mono();
            // A phone's search waits only while it is asked again (master plan §11).
            Self::expire_search(&mut inner, mono);
            let joiners = std::mem::take(&mut inner.wake.joiners);
            inner.wake.joiners = joiners
                .into_iter()
                .filter(|j| Self::still_waiting(&inner, j))
                .collect();
            // A started flow sends its first wake even if its joiner left meanwhile.
            if inner.wake.joiners.is_empty() && inner.wake.started_mono.is_some() {
                inner.wake.stop("nobody");
                self.settle(inner);
                return Ok(false);
            }
            if inner.wake.too_long(mono) {
                inner.wake.bar(WakeEnd::TooLong);
                let ended = self.ended_waits(&mut inner, WakeEnd::TooLong);
                self.settle(inner);
                self.tell(ended);
                return Ok(false);
            }
            match inner.wake.due(mono) {
                Some(call) => call,
                None => return Ok(false),
            }
        };
        let answer = match call {
            WakeCall::Wake => self.tracker_port.wake(),
            WakeCall::Status => self.tracker_port.wake_status(),
        };
        let (state, phase) = status_label(&answer);
        tracing::info!(target: "psm::work", "work.wake status state={state} phase={phase}");
        let mut inner = self.inner();
        if !inner.wake.running() {
            // The quit stopped it meanwhile.
            return Ok(false);
        }
        let mono = self.clock.mono();
        let (ready, mut ended) = match inner.wake.answer(&answer, mono) {
            Turn::Continue => (false, Ended::default()),
            Turn::Ready => {
                self.release(&mut inner, mono);
                // WJ.3: `READY` also ends the outbox's asleep wait (MC-MG12 §6 (a)).
                self.outbox.awake(mono);
                (true, Ended::default())
            }
            Turn::Ended(end) => (false, self.ended_waits(&mut inner, end)),
        };
        self.settle(inner);
        ended.changed |= matches!(answer, Err(WakeError::Refused(_)));
        self.tell(ended);
        Ok(ready)
    }

    /// A flow ended without `READY`: Test connection, a waiting search and a waiting correction
    /// get it as their answer (each told once the memory is released, [`Self::tell`]).
    fn ended_waits(&self, inner: &mut super::tracker::Inner, end: WakeEnd) -> Ended {
        Ended {
            changed: self.ended_test(inner, end) | Self::ended_corrections(inner),
            search: Self::ended_search(inner),
        }
    }

    /// The events a flow's end owes (after the memory is released).
    fn tell(&self, ended: Ended) {
        if ended.changed {
            self.changed();
        }
        if let Some(query) = ended.search {
            self.search_ready(query);
        }
    }

    /// Test connection, if it waited, gets the failed wake as its answer (stored; the caller
    /// emits `work_changed` once the memory is released). Returns whether it waited.
    fn ended_test(&self, inner: &mut super::tracker::Inner, end: WakeEnd) -> bool {
        if !inner.test_wait {
            return false;
        }
        inner.test_wait = false;
        inner.test_resend = None;
        let detail = match end {
            WakeEnd::Failed { .. } => TEXT_COULD_NOT_START.to_owned(),
            WakeEnd::TooLong => "Manager is taking too long to start".to_owned(),
            WakeEnd::Refused(status) => refused_text(status),
            WakeEnd::Unknown => "Manager unavailable".to_owned(),
        };
        self.set_tested(WorkTest {
            result: TestResult::Network,
            detail: Some(detail),
        });
        true
    }

    /// WJ.2 `READY`: each waiting joiner is re-sent with its same bytes (a heartbeat is not: the
    /// next one goes on rhythm, MC-MG15 §2).
    fn release(&self, inner: &mut super::tracker::Inner, mono: Instant) {
        if let Some(p) = inner.pending.as_mut().filter(|p| p.hold == Hold::Wake) {
            p.hold = Hold::Resend(0);
            p.retry_at = mono;
        }
        if inner.test_wait {
            inner.test_resend = Some((mono, 0));
        }
        if let Some(search) = inner.search.as_mut().filter(|s| s.waiting) {
            search.resend = Some((mono, 0));
        }
        for correction in inner.corrections.values_mut().filter(|c| c.waiting) {
            correction.waiting = false;
            correction.resend = Some((mono, 0));
        }
    }

    /// `work_wake_retry` (Try again, MC-MG15 §4): only a flow that ended `FAILED` is started
    /// again, with whoever still waits; the lane's next tick sends its `POST /system/wake`.
    pub fn wake_retry(&self) -> Result<()> {
        let mut inner = self.inner();
        let mono = self.clock.mono();
        inner.wake.retry(mono);
        self.settle(inner);
        Ok(())
    }

    /// `work_test_stop`: Test connection's page closed; it no longer waits (MC-MG15 §2).
    pub fn test_stop(&self) -> Result<()> {
        let mut inner = self.inner();
        let waited = inner.test_wait;
        inner.test_wait = false;
        inner.test_resend = None;
        self.settle(inner);
        if waited {
            let mut tested = self.tested.lock().unwrap_or_else(|e| e.into_inner());
            if tested
                .as_ref()
                .is_some_and(|t| t.result == TestResult::Waking)
            {
                *tested = None;
            }
        }
        Ok(())
    }

    /// Test connection's re-send after `READY` (MC-MG15 §3): its answer lands in the settings
    /// status (`work_changed`); asleep again → up to 3 more times, 3 s apart.
    pub(super) fn test_turn(&self) -> Result<()> {
        {
            let inner = self.inner();
            let mono = self.clock.mono();
            if !inner.test_resend.is_some_and(|(at, _)| mono >= at) {
                return Ok(());
            }
        }
        let answer = self.tracker_port.workers(CallKind::Background);
        let mut inner = self.inner();
        let Some((_, sent)) = inner.test_resend else {
            // The page closed meanwhile.
            return Ok(());
        };
        let test = match answer {
            Err(WorkError::Asleep) if sent < RESENDS => {
                inner.test_resend = Some((self.clock.mono() + RESEND_EVERY, sent + 1));
                return Ok(());
            }
            other => super::test_answer(other),
        };
        inner.test_wait = false;
        inner.test_resend = None;
        if test.result != TestResult::Network {
            inner.wake.lift();
        }
        self.settle(inner);
        self.set_tested(test);
        self.changed();
        Ok(())
    }
}

/// Settings' status when the wake address was refused (master plan §4.9).
pub fn refused_text(status: u16) -> String {
    format!("The wake address was refused ({status})")
}

/// WJ.3 (`last_awake_mono`): every Manager call of this app goes through this port; an answer
/// that is not "asleep" (any status Manager sent, even a refusal) is noted, at the monotonic
/// instant it came, for the outbox's asleep wait (MC-MG12 §6 (a)). The wake service and the
/// preview images are not Manager's API: they are passed through unnoted.
pub(super) struct AwakeWatch {
    pub tracker: Arc<dyn WorkTracker>,
    pub supplier: Arc<dyn ItemSupplier>,
    pub memory: Arc<OutboxMemory>,
    pub clock: Arc<dyn Clock>,
}

impl AwakeWatch {
    fn seen<T>(
        &self,
        answer: std::result::Result<T, WorkError>,
    ) -> std::result::Result<T, WorkError> {
        let answered = match &answer {
            Ok(_) => true,
            Err(WorkError::Asleep | WorkError::NotConfigured) => false,
            // A transport failure is no answer from Manager.
            Err(WorkError::BadReply(why)) => why != "transport",
            Err(_) => true,
        };
        if answered {
            self.memory.awake(self.clock.mono());
        }
        answer
    }
}

impl WorkTracker for AwakeWatch {
    fn put_activity(
        &self,
        req: &ActivityRequest,
        kind: CallKind,
    ) -> std::result::Result<ActivityAnswer, WorkError> {
        self.seen(self.tracker.put_activity(req, kind))
    }
    fn read_activity(
        &self,
        worker_id: &str,
        kind: CallKind,
    ) -> std::result::Result<ActivityState, WorkError> {
        self.seen(self.tracker.read_activity(worker_id, kind))
    }
    fn complete(
        &self,
        req: &CompletionRequest,
    ) -> std::result::Result<CompletionAnswer, WorkError> {
        self.seen(self.tracker.complete(req))
    }
    fn mark_inaccurate(
        &self,
        req: &MarkRequest,
        kind: CallKind,
    ) -> std::result::Result<MarkAnswer, WorkError> {
        self.seen(self.tracker.mark_inaccurate(req, kind))
    }
    fn item_status(
        &self,
        item: &ItemRef,
        kind: CallKind,
    ) -> std::result::Result<ItemStatus, WorkError> {
        self.seen(self.tracker.item_status(item, kind))
    }
    fn workers(&self, kind: CallKind) -> std::result::Result<Vec<Photographer>, WorkError> {
        self.seen(self.tracker.workers(kind))
    }
    fn pause_reasons(
        &self,
        worker_id: &str,
        kind: CallKind,
    ) -> std::result::Result<Vec<PauseReasonChoice>, WorkError> {
        self.seen(self.tracker.pause_reasons(worker_id, kind))
    }
    fn wake(&self) -> std::result::Result<WakeStatus, WakeError> {
        self.tracker.wake()
    }
    fn wake_status(&self) -> std::result::Result<WakeStatus, WakeError> {
        self.tracker.wake_status()
    }
    fn awake_hours(&self, now_ms: i64) -> AwakeHours {
        self.tracker.awake_hours(now_ms)
    }
}

impl ItemSupplier for AwakeWatch {
    fn search(&self, text: &str) -> std::result::Result<SupplierPage, WorkError> {
        self.seen(self.supplier.search(text))
    }
    fn find_sku(&self, sku: &str) -> std::result::Result<bool, WorkError> {
        self.seen(self.supplier.find_sku(sku))
    }
    fn preview(&self, preview: &PreviewRef) -> std::result::Result<Vec<u8>, WorkError> {
        self.supplier.preview(preview)
    }
}
