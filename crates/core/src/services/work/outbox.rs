//! The completion outbox (book 09D §7; MC-MG12, MC-MG13 §3; master plan §4.1, §4.4, §5 TK).
//!
//! The row: `PublishService` freezes the photographer chosen on this Mac into each confirmed
//! publish item ([`PublishWork::frozen_worker`]) and, at the item's success commit, asks
//! [`new_completion`] for the row the store inserts in that same transaction: only when tracking
//! is switched on, a key is stored and a photographer was frozen (MC-MG12 §2).
use super::WorkService;
use crate::{
    Error, Result,
    domain::work::{
        CallKind, Completion, CompletionAnswer, CompletionRequest, CompletionState, NewCompletion,
        Refusal, StepStatus, WorkError,
    },
    mechanisms::work::{item_ref, mark_wanted, outbox_backoff_ms},
    ports::work::{CompletionRow, PublishWork},
};

impl WorkService {
    /// Whether a key is stored, read once with the settings' memory (cleared by every save).
    pub(super) fn key_known(&self, inner: &mut super::tracker::Inner) -> Result<bool> {
        if let Some(key) = self.cached(inner)?.key {
            return Ok(key);
        }
        let key = self.key_stored()?;
        if let Some(cached) = inner.cached.as_mut() {
            cached.key = Some(key);
        }
        Ok(key)
    }
}

impl PublishWork for WorkService {
    /// R-MG8: the photographer chosen on this Mac now (the confirming transaction freezes it).
    fn frozen_worker(&self) -> Option<String> {
        let mut inner = self.inner();
        self.cached(&mut inner).ok()?.settings.current
    }

    /// MC-MG12 §2: the switch is on and a key is stored (whatever Manager last answered). The
    /// key is read at the commit itself, not from memory.
    fn completion_wanted(&self) -> bool {
        let enabled = {
            let mut inner = self.inner();
            self.cached(&mut inner)
                .map(|c| c.settings.enabled)
                .unwrap_or(false)
        };
        enabled && self.key_stored().unwrap_or(false)
    }

    /// MC-MG14 §1 and MC-MG13 §3: the item reference, the stored work reference and whether no
    /// task work on the item was accepted from this Mac, as they are at the commit.
    fn completion_ref(&self, item_id: i64) -> Result<CompletionRow> {
        let session = self
            .store
            .session_for_item(item_id)?
            .ok_or_else(|| Error::NotFound(format!("session of item {item_id}")))?;
        let facts = self
            .store
            .work_facts(session)?
            .ok_or_else(|| Error::NotFound(format!("session {session}")))?;
        let work = self.store.work_item(item_id)?;
        Ok(CompletionRow {
            item: item_ref(
                &facts.sku,
                facts.barcode.as_deref(),
                facts.supplier_id.as_deref(),
            ),
            work_ref: work.as_ref().and_then(|w| w.work_ref.clone()),
            untracked: work.as_ref().is_none_or(|w| w.task_first_at.is_none()),
        })
    }
}

/// MC-MG12 §1–§3: the completion row a publish item's success commit carries, or `None` (no
/// photographer frozen at confirmation, tracking off or no key at the commit).
pub fn new_completion(
    work: &dyn PublishWork,
    frozen_worker: Option<&str>,
    session_id: i64,
    item_id: i64,
) -> Result<Option<NewCompletion>> {
    let Some(worker) = frozen_worker.filter(|w| !w.is_empty()) else {
        return Ok(None);
    };
    if !work.completion_wanted() {
        return Ok(None);
    }
    let row = work.completion_ref(item_id)?;
    Ok(Some(NewCompletion {
        session_id,
        item_id,
        session_ref: session_id.to_string(),
        worker_id: worker.to_owned(),
        item: row.item,
        work_ref: row.work_ref,
        untracked: row.untracked,
    }))
}

// ---------------------------------------------------------------------------------------------
// The sender (MC-MG12 §4–§9, MC-MG13 §3; master plan §5 TK)

/// MC-MG12 §9: final rows are kept this long after their final answer.
pub const RETENTION_MS: i64 = 30 * 24 * 60 * 60 * 1_000;
/// D9 (master plan §4.9): the Health item of held completions.
pub const HEALTH_HELD: &str = "work_completions_held";

/// The outbox's memory for the process (master plan §5 TK.4: kept across `App::build`
/// rebuilds, in `WorkRuntime`).
#[derive(Debug, Default)]
pub struct OutboxMemory {
    /// The outbox lane (TK.2): one delivery at a time, even across two apps' threads.
    lane: std::sync::Mutex<()>,
    state: std::sync::Mutex<OutboxState>,
}

#[derive(Debug, Default)]
struct OutboxState {
    /// The launch's clean-up ran (MC-MG12 §9).
    launched: bool,
    /// MC-MG12 §6: a delivery found Manager asleep outside the always-awake hours at this
    /// instant; the head row waits for a later non-asleep answer or `READY` (or its `next_at`).
    asleep_since: Option<std::time::Instant>,
    /// WJ.3: the last non-asleep answer to any Manager call of this app, or a wake's `READY`.
    last_awake: Option<std::time::Instant>,
}

impl OutboxMemory {
    pub fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> std::sync::MutexGuard<'_, OutboxState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// WJ.3: Manager answered (anything but "asleep"), or a wake reached `READY`, at `mono`.
    pub fn awake(&self, mono: std::time::Instant) {
        let mut state = self.state();
        if state.last_awake.is_none_or(|last| last < mono) {
            state.last_awake = Some(mono);
        }
    }

    /// Whether an asleep wait is over because Manager answered since.
    fn released(&self) -> bool {
        let state = self.state();
        matches!((state.asleep_since, state.last_awake), (Some(since), Some(awake)) if awake > since)
    }
}

/// What one delivery attempt leads to (MC-MG12 §5–§8).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Outcome {
    /// 200: `completed` / `already_completed` (the answer's reference stored for the item).
    Done {
        result: &'static str,
        work_ref: Option<String>,
    },
    /// Nothing to complete: `no_task`, `step_not_open`, `item_unknown`.
    Final(&'static str),
    /// Kept for the owner with this reason until the next save of Settings → Manager.
    Held(&'static str),
    /// A 5xx that is not "asleep", or an answer that could not be read: the backoff.
    Retry,
    /// 502/503/504, a connection error or the time-out (MC-MG12 §6).
    Asleep,
    /// No key or no usable server address any more: the row stays as it is.
    Idle,
}

/// MC-MG12 §7: a failed call's outcome. The codes are the hold reasons (master plan §4.9).
fn failed(error: &WorkError) -> Outcome {
    match error {
        WorkError::Asleep => Outcome::Asleep,
        WorkError::Server(_) | WorkError::BadReply(_) => Outcome::Retry,
        WorkError::NotConfigured => Outcome::Idle,
        WorkError::Refused => Outcome::Held("key_refused"),
        WorkError::NotDeployed => Outcome::Held("not_deployed"),
        WorkError::Rejected { refusal, .. } => match refusal {
            Refusal::NoTask => Outcome::Final("no_task"),
            Refusal::StepNotOpen => Outcome::Final("step_not_open"),
            Refusal::ItemUnknown => Outcome::Final("item_unknown"),
            Refusal::WorkerNotAllowed => Outcome::Held("worker_not_allowed"),
            Refusal::WorkerUnknown => Outcome::Held("worker_unknown"),
            Refusal::ItemUnclear => Outcome::Held("item_unclear"),
            // Any 422, a second reference mismatch and any code the contract does not list.
            _ => Outcome::Held("invalid_request"),
        },
    }
}

fn outcome_label(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Done { result, .. } => result,
        Outcome::Final(result) => result,
        Outcome::Held(_) => "held",
        Outcome::Retry => "retry",
        Outcome::Asleep => "asleep",
        Outcome::Idle => "idle",
    }
}

impl WorkService {
    /// One turn of the outbox lane (master plan §5 TK.1–TK.2): at most one row, its status read
    /// and its completion, one call at a time. The first turn of the process prunes the final
    /// rows older than 30 days (MC-MG12 §9). With no key stored the sender is idle (§7). The
    /// head `pending` row is delivered when its `next_at` has come, or when Manager answered
    /// since it was found asleep (§6 (a)). Never wakes Manager, never joins a wake (§4).
    pub fn outbox_tick(&self) -> Result<()> {
        let Ok(_lane) = self.outbox.lane.try_lock() else {
            return Ok(());
        };
        let now = self.clock.now_ms();
        let first = !std::mem::replace(&mut self.outbox.state().launched, true);
        if first {
            self.prune(now)?;
        }
        if !self
            .held_synced
            .swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            self.held_changed(false)?;
        }
        let due_by = if self.outbox.released() {
            i64::MAX
        } else {
            now
        };
        // The due row first: with nothing owed the keychain is never read (p50 c5e).
        let Some(row) = self.store.work_completion_due(due_by)? else {
            return Ok(());
        };
        let key = {
            let mut inner = self.inner();
            self.key_known(&mut inner)?
        };
        if !key {
            return Ok(());
        }
        self.outbox.state().asleep_since = None;
        self.deliver(row)
    }

    /// MC-MG13 §3 then MC-MG12 §4: the status read decides the mark and the reference, then the
    /// completion; a reference mismatch is resent at once without the reference, once.
    fn deliver(&self, mut row: Completion) -> Result<()> {
        let status = self
            .tracker_port
            .item_status(&row.item, CallKind::Background);
        let status = match status {
            Ok(status) => status,
            Err(error) => return self.apply(row, failed(&error), false),
        };
        if status.status == StepStatus::Open
            && let (Some(item_id), Some(work_ref)) = (row.item_id, status.work_ref.as_deref())
        {
            self.store
                .set_work_ref(item_id, work_ref, self.clock.now_ms())?;
        }
        let mark = mark_wanted(&status, row.untracked);
        let work_ref = if status.status == StepStatus::Open {
            status.work_ref.clone()
        } else {
            row.work_ref.clone()
        };
        let mut req = CompletionRequest {
            worker_id: row.worker_id.clone(),
            item: row.item.clone(),
            work_ref,
            mark_inaccurate: mark,
            instance_id: self.tracker.instance_id().to_owned(),
            session_ref: row.session_ref.clone(),
        };
        let mut answer = self.tracker_port.complete(&req);
        if is_mismatch(&answer) {
            // MC-MG12 §7: the reference is removed from the row and the row resent at once.
            row.work_ref = None;
            self.store.work_completion_update(&row)?;
            req.work_ref = None;
            answer = self.tracker_port.complete(&req);
        }
        let outcome = match answer {
            Ok(answer) => Outcome::Done {
                result: if answer.already {
                    "already_completed"
                } else {
                    "completed"
                },
                work_ref: answer.work_ref,
            },
            Err(error) => failed(&error),
        };
        self.apply(row, outcome, mark)
    }

    /// Stores what a delivery attempt led to (MC-MG12 §5–§9).
    fn apply(&self, mut row: Completion, outcome: Outcome, mark: bool) -> Result<()> {
        let now = self.clock.now_ms();
        let attempt = row.attempts + 1;
        tracing::info!(
            target: "psm::work",
            "work.outbox row={} attempt={attempt} outcome={} mark={mark}",
            row.id,
            outcome_label(&outcome)
        );
        match outcome {
            Outcome::Idle => return Ok(()),
            Outcome::Done { result, work_ref } => {
                // MC-MG12 §8: the answer's reference is stored for the item (none once the
                // item's session was deleted, ST.3).
                if let (Some(item_id), Some(work_ref)) = (row.item_id, work_ref.as_deref()) {
                    self.store.set_work_ref(item_id, work_ref, now)?;
                }
                row.state = CompletionState::Final;
                row.result = Some(result.into());
                row.final_at = Some(now);
            }
            Outcome::Final(result) => {
                row.state = CompletionState::Final;
                row.result = Some(result.into());
                row.final_at = Some(now);
            }
            Outcome::Held(reason) => {
                tracing::info!(target: "psm::work", "work.outbox held row={} reason={reason}", row.id);
                row.state = CompletionState::Held;
                row.held_reason = Some(reason.into());
            }
            Outcome::Retry => {
                row.attempts = attempt;
                row.next_at = now + outbox_backoff_ms(attempt);
            }
            Outcome::Asleep => {
                row.attempts = attempt;
                // MC-MG12 §6: inside the always-awake hours the backoff; outside them the next
                // start of the hours, or Manager's next answer, whichever comes first.
                let hours = self.tracker_port.awake_hours(now);
                if hours.inside {
                    row.next_at = now + outbox_backoff_ms(attempt);
                } else {
                    row.next_at = hours.next_start_ms;
                    self.outbox.state().asleep_since = Some(self.clock.mono());
                }
            }
        }
        let held = row.state == CompletionState::Held;
        let finished = row.state == CompletionState::Final;
        self.store.work_completion_update(&row)?;
        if held {
            self.held_changed(true)?;
        }
        if finished {
            self.prune(now)?;
        }
        Ok(())
    }

    /// MC-MG12 §9: the final rows answered more than 30 days before `now` are deleted.
    fn prune(&self, now: i64) -> Result<()> {
        self.store.work_completions_prune(now - RETENTION_MS)?;
        Ok(())
    }

    /// The held rows changed (or are read for the first time by this service): the Health item
    /// follows them (D9) and, when `tell`, the window is told.
    pub(super) fn held_changed(&self, tell: bool) -> Result<()> {
        let held = self.store.work_completions_held()?.len();
        if held > 0 {
            self.health.set(
                HEALTH_HELD,
                format!("{held} completion(s) to Manager waiting · Settings → Manager"),
            );
        } else {
            self.health.clear(HEALTH_HELD);
        }
        if tell {
            self.changed();
        }
        Ok(())
    }

    /// MC-MG12 §7 (D7): a save of Settings → Manager (the photographer picker included) moves
    /// every held row back to `pending`, due now, once per save.
    pub(super) fn release_held(&self) -> Result<()> {
        let released = self
            .store
            .work_completions_release_held(self.clock.now_ms())?;
        if released > 0 {
            self.held_changed(true)?;
        }
        Ok(())
    }

    /// The held rows as Settings → Manager lists them (the SKU of the row's item reference).
    pub(super) fn held_rows(&self) -> Result<Vec<super::HeldRow>> {
        Ok(self
            .store
            .work_completions_held()?
            .into_iter()
            .map(|row| super::HeldRow {
                sku: row.item.sku.unwrap_or_default(),
                reason: row.held_reason.unwrap_or_default(),
            })
            .collect())
    }
}

fn is_mismatch(answer: &std::result::Result<CompletionAnswer, WorkError>) -> bool {
    matches!(
        answer,
        Err(WorkError::Rejected {
            refusal: Refusal::RefMismatch,
            ..
        })
    )
}
