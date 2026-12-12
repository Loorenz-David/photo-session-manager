//! "Time on this item was wrong…" (book 09D §8; MC-MG13 §2, §4; MC-MG15; master plan §4.6, D10).
//!
//! Offered only when tracking is configured (a key, a photographer, a pause reason, the switch
//! on) and a work reference is stored for the session's item. Pressed, it sends one
//! `mark_inaccurate` (`user`): the current photographer, the item reference now, the stored
//! reference. The request is built once and kept, so every retry sends the same bytes. A 5xx is
//! retried on MC-MG11 §6's schedule while the dialog waits; asleep, it joins the one wake flow
//! (`Joiner::Correction`) and is re-sent after `READY`. Its answer is kept per session and told
//! with `work_changed`; the dialog reads it with `work_correction_get`. Closing the dialog stops it.
use super::{
    WorkService,
    wake::{Joiner, RESEND_EVERY, RESENDS},
};
use crate::{
    Result,
    domain::work::*,
    mechanisms::work::{item_ref, set_retry_delay_s},
};
use std::time::{Duration, Instant};

/// `work_item`'s answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkItemView {
    pub correctable: bool,
}

/// A correction's state (master plan §4.6 `CorrectionDto.state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorrectionState {
    /// `marked` / `already_marked`: "Manager will use the typical time".
    Done,
    /// `NO_RECORDED_TIME` / `NO_PHOTOGRAPHY_TASK`: "Manager has no time for this item".
    NoTime,
    /// Manager sleeps; the correction waits in the wake flow.
    Waking { phase: Option<WakePhase> },
    /// Any other answer (D10: "Manager unavailable", logged).
    Failed,
    /// No correction asked, or one not answered yet (retrying a 5xx).
    Idle,
}

/// One correction the dialog waits for.
#[derive(Debug, Clone)]
pub struct CorrectionMemory {
    pub item_id: i64,
    /// Built once; every retry sends it again (the same bytes).
    pub req: MarkRequest,
    /// Its final answer, once given.
    pub answer: Option<CorrectionState>,
    /// Waits in the wake flow (MC-MG15 §2).
    pub waiting: bool,
    /// The re-send after `READY`: when, and the re-sends answered asleep so far (MC-MG15 §3).
    pub resend: Option<(Instant, u32)>,
    /// A 5xx retry: when, and the attempts so far (MC-MG11 §6).
    pub retry: Option<(Instant, u32)>,
}

impl CorrectionMemory {
    fn state(&self, phase: Option<WakePhase>) -> CorrectionState {
        match self.answer {
            Some(answer) => answer,
            None if self.waiting || self.resend.is_some() => CorrectionState::Waking { phase },
            None => CorrectionState::Idle,
        }
    }
}

fn outcome_label(state: CorrectionState) -> &'static str {
    match state {
        CorrectionState::Done => "done",
        CorrectionState::NoTime => "no_time",
        CorrectionState::Waking { .. } => "waking",
        CorrectionState::Failed => "failed",
        CorrectionState::Idle => "retry",
    }
}

/// What one answer of Manager means for the correction.
enum Next {
    Final(CorrectionState, Option<String>),
    Retry,
    Asleep,
}

impl WorkService {
    /// Tracking is configured: a key, a photographer, a pause reason, the switch on (09D §8).
    fn tracking_configured(&self) -> Result<Option<String>> {
        let settings = self.config()?;
        let ready = settings.enabled && settings.pause_reason.is_some() && self.key_stored()?;
        Ok(settings.current.filter(|_| ready))
    }

    /// `work_item`: whether the session's item may be corrected (09D §8, MC-MG13 §2).
    pub fn work_item(&self, session_id: i64) -> Result<WorkItemView> {
        let item = self
            .store
            .work_facts(session_id)?
            .and_then(|f| f.item_id)
            .map(|id| self.store.work_item(id))
            .transpose()?
            .flatten();
        let stored = item.is_some_and(|i| i.work_ref.is_some());
        Ok(WorkItemView {
            correctable: stored && self.tracking_configured()?.is_some(),
        })
    }

    /// `work_correct`: the correction pressed (MC-MG13 §4). Not offered → `Failed`, nothing sent.
    pub fn correct(&self, session_id: i64) -> Result<CorrectionState> {
        {
            let inner = self.inner();
            if let Some(kept) = inner.corrections.get(&session_id)
                && kept.answer.is_none()
            {
                // Still on its way: nothing new is sent.
                return Ok(kept.state(inner.wake.phase));
            }
        }
        let Some(worker) = self.tracking_configured()? else {
            return Ok(CorrectionState::Failed);
        };
        let Some(facts) = self.store.work_facts(session_id)? else {
            return Ok(CorrectionState::Failed);
        };
        let Some(item_id) = facts.item_id else {
            return Ok(CorrectionState::Failed);
        };
        let Some(work_ref) = self.store.work_item(item_id)?.and_then(|w| w.work_ref) else {
            return Ok(CorrectionState::Failed);
        };
        let req = MarkRequest {
            worker_id: worker,
            item: item_ref(
                &facts.sku,
                facts.barcode.as_deref(),
                facts.supplier_id.as_deref(),
            ),
            work_ref: Some(work_ref),
        };
        {
            let mut inner = self.inner();
            inner.corrections.insert(
                session_id,
                CorrectionMemory {
                    item_id,
                    req: req.clone(),
                    answer: None,
                    waiting: false,
                    resend: None,
                    retry: None,
                },
            );
            // The photographer's call may wake again after a flow that did not end `FAILED`.
            inner.wake.lift();
        }
        let answer = self.tracker_port.mark_inaccurate(&req, CallKind::User);
        let next = self.next_of(answer);
        let mut inner = self.inner();
        let mono = self.clock.mono();
        let phase = inner.wake.phase;
        let state = match next {
            Next::Asleep => {
                let may_start = inner.wake.may_start(true);
                let joiner = Joiner::Correction(session_id);
                if inner.wake.join(joiner.clone(), may_start, mono) {
                    if let Some(kept) = inner.corrections.get_mut(&session_id) {
                        kept.waiting = true;
                    }
                    CorrectionState::Waking { phase }
                } else {
                    // A `FAILED` wake bars it: only Try again wakes (MC-MG15 §4).
                    inner.wake.joiners.retain(|j| *j != joiner);
                    self.finish(&mut inner, session_id, CorrectionState::Failed, None)?
                }
            }
            Next::Retry => {
                inner.wake.lift();
                if let Some(kept) = inner.corrections.get_mut(&session_id) {
                    kept.retry = Some((
                        mono + Duration::from_secs(u64::from(set_retry_delay_s(1))),
                        1,
                    ));
                }
                CorrectionState::Idle
            }
            Next::Final(state, work_ref) => {
                inner.wake.lift();
                self.finish(&mut inner, session_id, state, work_ref.as_deref())?
            }
        };
        tracing::info!(target: "psm::work", "work.correction outcome={}", outcome_label(state));
        self.settle(inner);
        Ok(state)
    }

    /// `work_correction_get`: the correction's state (`Idle` when none was asked).
    pub fn correction_get(&self, session_id: i64) -> Result<CorrectionState> {
        let inner = self.inner();
        Ok(inner
            .corrections
            .get(&session_id)
            .map_or(CorrectionState::Idle, |c| c.state(inner.wake.phase)))
    }

    /// `work_correction_stop`: the dialog closed; nothing more is sent for it (MC-MG15 §2).
    pub fn correction_stop(&self, session_id: i64) -> Result<()> {
        let mut inner = self.inner();
        inner.corrections.remove(&session_id);
        self.settle(inner);
        Ok(())
    }

    /// One answer of Manager → what follows (09D §8, D10). A 401 also turns tracking off.
    fn next_of(&self, answer: std::result::Result<MarkAnswer, WorkError>) -> Next {
        match answer {
            Ok(answer) => Next::Final(CorrectionState::Done, answer.work_ref),
            Err(WorkError::Rejected {
                refusal: Refusal::NoRecordedTime | Refusal::NoTask,
                ..
            }) => Next::Final(CorrectionState::NoTime, None),
            Err(WorkError::Server(_)) => Next::Retry,
            Err(WorkError::Asleep) => Next::Asleep,
            Err(error) => {
                tracing::info!(
                    target: "psm::work",
                    "work.correction refused={}",
                    match &error {
                        WorkError::Rejected { status, refusal } =>
                            format!("{status}_{refusal:?}").to_lowercase(),
                        WorkError::Refused => "key_refused".into(),
                        WorkError::NotDeployed => "not_deployed".into(),
                        _ => "bad_reply".into(),
                    }
                );
                if error == WorkError::Refused {
                    // 09D §4: a 401 at any time turns tracking off.
                    let mut inner = self.inner();
                    self.answer_off(&mut inner, OffReason::KeyRefused);
                    let _ = self.recompute(&mut inner, None);
                    self.settle(inner);
                }
                Next::Final(CorrectionState::Failed, None)
            }
        }
    }

    /// A final answer is kept for the dialog; a reference Manager gave is stored (MC-MG13 §2).
    fn finish(
        &self,
        inner: &mut super::tracker::Inner,
        session_id: i64,
        state: CorrectionState,
        work_ref: Option<&str>,
    ) -> Result<CorrectionState> {
        if let Some(kept) = inner.corrections.get_mut(&session_id) {
            kept.answer = Some(state);
            kept.waiting = false;
            kept.resend = None;
            kept.retry = None;
            if let Some(work_ref) = work_ref {
                self.store
                    .set_work_ref(kept.item_id, work_ref, self.clock.now_ms())?;
            }
        }
        Ok(state)
    }

    /// The flow ended without `READY`: a waiting correction fails. Returns whether one did.
    pub(super) fn ended_corrections(inner: &mut super::tracker::Inner) -> bool {
        let mut any = false;
        for kept in inner.corrections.values_mut().filter(|c| c.waiting) {
            kept.waiting = false;
            kept.resend = None;
            kept.answer = Some(CorrectionState::Failed);
            any = true;
        }
        any
    }

    /// The corrections' re-sends after `READY` and their 5xx retries (one call per turn).
    pub(super) fn correction_turn(&self) -> Result<()> {
        let due = {
            let inner = self.inner();
            let mono = self.clock.mono();
            inner
                .corrections
                .iter()
                .filter(|(_, c)| c.answer.is_none())
                .find(|(_, c)| {
                    c.resend.is_some_and(|(at, _)| mono >= at)
                        || c.retry.is_some_and(|(at, _)| mono >= at)
                })
                .map(|(id, c)| (*id, c.req.clone()))
        };
        let Some((session_id, req)) = due else {
            return Ok(());
        };
        let answer = self.tracker_port.mark_inaccurate(&req, CallKind::User);
        let next = self.next_of(answer);
        let mut inner = self.inner();
        let mono = self.clock.mono();
        let Some(kept) = inner
            .corrections
            .get_mut(&session_id)
            .filter(|c| c.answer.is_none())
        else {
            // The dialog closed meanwhile.
            return Ok(());
        };
        let state = match next {
            Next::Final(state, work_ref) => {
                inner.wake.lift();
                self.finish(&mut inner, session_id, state, work_ref.as_deref())?
            }
            Next::Asleep if kept.resend.is_some_and(|(_, n)| n < RESENDS) => {
                let sent = kept.resend.map_or(0, |(_, n)| n);
                kept.resend = Some((mono + RESEND_EVERY, sent + 1));
                return Ok(());
            }
            Next::Asleep | Next::Retry => {
                // MC-MG11 §6 while the dialog waits (after a wake's re-sends: without a new wake).
                kept.resend = None;
                let attempt = kept.retry.map_or(0, |(_, n)| n) + 1;
                kept.retry = Some((
                    mono + Duration::from_secs(u64::from(set_retry_delay_s(attempt))),
                    attempt,
                ));
                return Ok(());
            }
        };
        tracing::info!(target: "psm::work", "work.correction outcome={}", outcome_label(state));
        self.settle(inner);
        self.changed();
        Ok(())
    }
}
