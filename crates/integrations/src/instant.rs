//! IA (`master_plan_corrections.md` §5 IA, §4.21; book 11 "Instant actions, one standard"; CR21):
//! the Mac's instant commands. Every one goes through [`act`]: the request id (IA3: 1–64 of
//! `[A-Za-z0-9_-]`, remembered per origin, a repeat answers the first outcome and does nothing
//! again), the action, the session's revision read after it (IA4) and one `action.done` log line
//! (IA9). The Tauri commands call these functions and add nothing of their own.
use std::{collections::BTreeMap, time::Instant};

use psm_core::{
    Error,
    domain::{photo::Classification, session::SessionView, template::TemplateView},
    services::{
        history::{HistoryOutcome, HistoryService},
        requests::{Outcome, RequestOrigin, check_request_id},
        review::{ReviewResult, ReviewService},
        sessions::SessionsService,
        template_placement::{self, HandAction},
    },
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::AppHandles;

/// An instant command's answer: its value, the subject's revision read after the action (`None`
/// for subjects without revisions), and whether it was a remembered repeat.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered<T> {
    pub value: T,
    pub rev: Option<u64>,
    pub repeat: bool,
}

/// A refused instant command: the Mac's `CommandError {code, message, data}`; a remembered
/// refusal answers the same one again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Refusal {
    pub code: String,
    pub message: String,
    pub data: BTreeMap<String, String>,
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        let (code, data) = error.code_and_data();
        Self {
            code: code.into(),
            message: error.to_string(),
            data,
        }
    }
}

/// "Arranged" (book 11 decision 3): the session marked arranged and research queued (or not).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arranged {
    pub research_queued: bool,
}

/// IA9: `action.done kind=<command> subject=<subject> request=<id>|- ms=<integer>
/// outcome=ok|refused:<code>[ repeat=true]`.
fn log_done(
    kind: &str,
    subject: &str,
    request: Option<&str>,
    started: Instant,
    outcome: &str,
    repeat: bool,
) {
    tracing::info!(
        target: "psm::instant",
        "action.done kind={kind} subject={subject} request={} ms={} outcome={outcome}{}",
        request.unwrap_or("-"),
        started.elapsed().as_millis(),
        if repeat { " repeat=true" } else { "" },
    );
}

/// IA3, IA4, IA9: runs one Mac instant command of the subject `session:<session>` (`None`: the
/// session could not be told, logged `session:-`). With a `request_id`: an id of the wrong form is
/// `invalid_value` (nothing done); a remembered id answers its first outcome (a refusal too) with
/// the revision read now and does nothing again; otherwise `f` runs and its outcome is
/// remembered. The answer's `rev` is `of(session)` read after the action.
pub fn act<T, F>(
    h: &AppHandles,
    kind: &str,
    session: Option<i64>,
    request_id: Option<String>,
    f: F,
) -> Result<Answered<T>, Refusal>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> psm_core::Result<T>,
{
    let started = Instant::now();
    let subject = session.map_or_else(|| "session:-".to_owned(), |id| format!("session:{id}"));
    if let Some(id) = request_id.as_deref()
        && let Err(error) = check_request_id(id)
    {
        let refusal = Refusal::from(error);
        log_done(
            kind,
            &subject,
            None,
            started,
            &format!("refused:{}", refusal.code),
            false,
        );
        return Err(refusal);
    }
    let memory = h.requests();
    let turn = request_id.as_ref().map(|_| memory.mac_turn());
    let rev = || session.map(|id| h.revisions().of(id));
    let remembered = request_id
        .as_deref()
        .and_then(|id| memory.recall(RequestOrigin::Mac, id, h.clock.now_ms()));
    let (outcome, repeat) = match remembered {
        Some(outcome) => (outcome, true),
        None => {
            let outcome = match f().and_then(|value| {
                serde_json::to_value(value).map_err(|e| Error::InvalidData(e.to_string()))
            }) {
                Ok(value) => Outcome::Done(value),
                Err(error) => Outcome::Refused {
                    status: 0,
                    body: serde_json::to_value(Refusal::from(error)).unwrap_or_default(),
                },
            };
            if let Some(id) = request_id.as_deref() {
                memory.store(RequestOrigin::Mac, id, outcome.clone(), h.clock.now_ms());
            }
            (outcome, false)
        }
    };
    drop(turn);
    let answer = match outcome {
        Outcome::Done(value) => serde_json::from_value::<T>(value)
            .map(|value| Answered {
                value,
                rev: rev(),
                repeat,
            })
            .map_err(|e| Refusal::from(Error::InvalidData(e.to_string()))),
        Outcome::Refused { body, .. } => Err(serde_json::from_value::<Refusal>(body)
            .unwrap_or_else(|e| Refusal::from(Error::InvalidData(e.to_string())))),
    };
    let ended = match &answer {
        Ok(_) => "ok".to_owned(),
        Err(refusal) => format!("refused:{}", refusal.code),
    };
    log_done(
        kind,
        &subject,
        request_id.as_deref(),
        started,
        &ended,
        repeat,
    );
    answer
}

fn hand(h: &AppHandles) -> HandAction<'_> {
    HandAction {
        store: h.store.as_ref(),
        clock: h.clock.as_ref(),
        events: h.events.as_ref(),
        history: h.history.as_ref(),
        shots: h.camera_runtime.current_shots(),
    }
}

/// The session a photo belongs to (the subject of an action on it).
fn session_of_photo(h: &AppHandles, photo_id: i64) -> Option<i64> {
    psm_core::ports::store::Store::photo(h.store.as_ref(), photo_id)
        .ok()
        .map(|p| p.session_id)
}

/// `photos_classify` (IA7: the one classify rule, `template_placement::classify`).
pub fn classify(
    h: &AppHandles,
    request_id: Option<String>,
    photo_id: i64,
    to: Classification,
) -> Result<Answered<ReviewResult>, Refusal> {
    act(
        h,
        "photos_classify",
        session_of_photo(h, photo_id),
        request_id,
        || template_placement::classify(&hand(h), photo_id, to),
    )
}

/// `photos_delete` (`ReviewService::delete`, as the phone's).
pub fn delete(
    h: &AppHandles,
    request_id: Option<String>,
    photo_id: i64,
) -> Result<Answered<ReviewResult>, Refusal> {
    act(
        h,
        "photos_delete",
        session_of_photo(h, photo_id),
        request_id,
        || {
            ReviewService::new(h.store.as_ref(), h.clock.as_ref(), h.history.as_ref())
                .delete(photo_id)
        },
    )
}

/// A21: after an undo or redo (of a move, for one), the photos' files follow their sessions.
fn follow_files(h: &AppHandles, outcome: HistoryOutcome) -> HistoryOutcome {
    let sessions: Vec<i64> = outcome.sessions.iter().map(|s| s.session.id).collect();
    crate::photo_files::after_history(h, &sessions);
    outcome
}

/// `history_undo` (IA11: an action of the session's lane, answered by revision).
pub fn undo(
    h: &AppHandles,
    request_id: Option<String>,
    session_id: i64,
) -> Result<Answered<HistoryOutcome>, Refusal> {
    act(h, "history_undo", Some(session_id), request_id, || {
        HistoryService::new(h.store.as_ref(), h.clock.as_ref(), h.history.as_ref())
            .undo(session_id)
            .map(|outcome| follow_files(h, outcome))
    })
}

/// `history_redo` (IA11).
pub fn redo(
    h: &AppHandles,
    request_id: Option<String>,
    session_id: i64,
) -> Result<Answered<HistoryOutcome>, Refusal> {
    act(h, "history_redo", Some(session_id), request_id, || {
        HistoryService::new(h.store.as_ref(), h.clock.as_ref(), h.history.as_ref())
            .redo(session_id)
            .map(|outcome| follow_files(h, outcome))
    })
}

/// `session_arrange_next` (book 11 decision 3): the session marked arranged and research queued;
/// no next session is looked for (the Sessions page opens at the tap).
pub fn arrange(
    h: &AppHandles,
    request_id: Option<String>,
    session_id: i64,
) -> Result<Answered<Arranged>, Refusal> {
    act(
        h,
        "session_arrange_next",
        Some(session_id),
        request_id,
        || {
            crate::arranged::arrange(h, session_id)
                .map(|research_queued| Arranged { research_queued })
        },
    )
}

/// `session_get`: the session's view and its revision, read **before** the view is built (SY1's
/// reading rule: the view holds every change announced up to it).
pub fn session_view(h: &AppHandles, session_id: i64) -> psm_core::Result<(SessionView, u64)> {
    let rev = h.revisions().of(session_id);
    let view = SessionsService::new(h.store.as_ref(), h.clock.as_ref())
        .with_commerce(h.commerce.as_deref())
        .view(session_id)?;
    Ok((view, rev))
}

/// `template_session_view`: the session's template view (with its examples' paths) and its
/// revision, read before it is built.
pub fn template_view(h: &AppHandles, session_id: i64) -> psm_core::Result<(TemplateView, u64)> {
    let rev = h.revisions().of(session_id);
    let mut view = template_placement::session_view_with_current(
        h.store.as_ref(),
        h.camera_runtime.current_shots().as_ref(),
        h.clock.now_ms(),
        session_id,
    )?;
    if let Some(template_id) = view.template_id {
        for c in &mut view.containers {
            c.example_path = c.example_file.as_ref().map(|file| {
                h.paths
                    .root
                    .join("templates")
                    .join(template_id.to_string())
                    .join(file)
                    .to_string_lossy()
                    .into_owned()
            });
        }
    }
    Ok((view, rev))
}
