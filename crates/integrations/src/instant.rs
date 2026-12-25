//! IA (`master_plan_corrections.md` §5 IA, §4.21; book 11 "Instant actions, one standard"; CR21):
//! the Mac's instant commands. Every one goes through [`act`]: the request id (IA3: 1–64 of
//! `[A-Za-z0-9_-]`, remembered per origin, a repeat answers the first outcome and does nothing
//! again), the action, the session's revision read after it (IA4) and one `action.done` log line
//! (IA9). The Tauri commands call these functions and add nothing of their own.
use std::{collections::BTreeMap, time::Instant};

use psm_core::{
    Error,
    domain::{
        composition::{Composition, CompositionValues, Frame},
        photo::Classification,
        session::SessionView,
        template::TemplateView,
    },
    services::{
        history::{HistoryOutcome, HistoryService},
        quick_framing::QuickFraming,
        requests::{Outcome, RequestOrigin, check_request_id},
        review::{ReviewResult, ReviewService},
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

/// IA1: the subject an instant command acts on (its lane's key and the log's `subject=`), and the
/// session whose revision its answer carries (`template:` and `form:` have none, IA4).
#[derive(Debug, Clone, PartialEq)]
pub struct Subject {
    pub name: String,
    pub session: Option<i64>,
}

impl Subject {
    /// `session:<id>` (`None`: the session could not be told, logged `session:-`).
    pub fn session(session: Option<i64>) -> Self {
        Self {
            name: session.map_or_else(|| "session:-".to_owned(), |id| format!("session:{id}")),
            session,
        }
    }
    /// `template:<id>` (the template editor, the Original and its sets; no revision).
    pub fn template(template: Option<i64>) -> Self {
        Self {
            name: template.map_or_else(|| "template:-".to_owned(), |id| format!("template:{id}")),
            session: None,
        }
    }
    /// `form:<item id>` (the AI review page; no revision).
    pub fn form(item_id: i64) -> Self {
        Self {
            name: format!("form:{item_id}"),
            session: None,
        }
    }
}

/// IA3, IA4, IA9: runs one Mac instant command of the subject `session:<session>` (`None`: the
/// session could not be told, logged `session:-`). See [`act_on`].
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
    act_on(h, kind, &Subject::session(session), request_id, f)
}

/// IA3, IA4, IA9: runs one Mac instant command of `subject`. With a `request_id`: an id of the
/// wrong form is `invalid_value` (nothing done); a remembered id answers its first outcome (a
/// refusal too) with the revision read now and does nothing again; otherwise `f` runs and its
/// outcome is remembered. The answer's `rev` is `of(session)` read after the action (none for a
/// subject without revisions).
pub fn act_on<T, F>(
    h: &AppHandles,
    kind: &str,
    subject: &Subject,
    request_id: Option<String>,
    f: F,
) -> Result<Answered<T>, Refusal>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> psm_core::Result<T>,
{
    let started = Instant::now();
    let session = subject.session;
    let subject = subject.name.as_str();
    if let Some(id) = request_id.as_deref()
        && let Err(error) = check_request_id(id)
    {
        let refusal = Refusal::from(error);
        log_done(
            kind,
            subject,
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
        subject,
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
/// reading rule: the view holds every change announced up to it). KV4 (CR28): the kept view when
/// it is fresh at that revision (`from=kept`, no store), else built from the store.
pub fn session_view(h: &AppHandles, session_id: i64) -> psm_core::Result<(SessionView, u64)> {
    session_open_view(h, session_id).map(|(view, _, rev)| (view, rev))
}

/// [`session_view`] with the labels of the dimensions still to take (10I MC-MT20), which the
/// session's page shows on its header.
pub fn session_open_view(
    h: &AppHandles,
    session_id: i64,
) -> psm_core::Result<(SessionView, Vec<String>, u64)> {
    crate::views::read_kept("session", Some(session_id), || {
        crate::kept::session_view(h, session_id)
            .map(|(part, rev, kept)| ((part.view, part.dimensions_to_take, rev), kept))
    })
}

/// `template_session_view`: the session's template view (with its examples' paths) and its
/// revision, read before it is built; KV4: kept when fresh and nothing is on its way.
pub fn template_view(h: &AppHandles, session_id: i64) -> psm_core::Result<(TemplateView, u64)> {
    crate::views::read_kept("template", Some(session_id), || {
        crate::kept::template_view(h, session_id).map(|(view, rev, kept)| ((view, rev), kept))
    })
}

// ---- CR22·U1: the remaining commands of the photographer's flow ----

/// The session a photo list acts on (the first photo's; a move or copy goes on its source's
/// subject, IA1).
fn session_of_photos(h: &AppHandles, photo_ids: &[i64]) -> Option<i64> {
    photo_ids.first().and_then(|id| session_of_photo(h, *id))
}

/// `photos_reorder` (IA3, IA4): `ReviewService::reorder`, answered with the session's revision.
pub fn reorder(
    h: &AppHandles,
    request_id: Option<String>,
    photo_id: i64,
    position: i64,
) -> Result<Answered<ReviewResult>, Refusal> {
    act(
        h,
        "photos_reorder",
        session_of_photo(h, photo_id),
        request_id,
        || {
            ReviewService::new(h.store.as_ref(), h.clock.as_ref(), h.history.as_ref())
                .reorder(photo_id, position)
        },
    )
}

/// `photos_move` (A21: the files follow, `photo_files::move_photos`); the subject and the answer's
/// `rev` are the source session's (IA1).
pub fn move_photos(
    h: &AppHandles,
    request_id: Option<String>,
    photo_ids: &[i64],
    target_session_id: i64,
) -> Result<Answered<ReviewResult>, Refusal> {
    act(
        h,
        "photos_move",
        session_of_photos(h, photo_ids),
        request_id,
        || crate::photo_files::move_photos(h, photo_ids, target_session_id),
    )
}

/// `photos_copy` (`ReviewService::copy_photos`); the source session's subject and revision.
pub fn copy_photos(
    h: &AppHandles,
    request_id: Option<String>,
    photo_ids: &[i64],
    target_session_id: i64,
) -> Result<Answered<ReviewResult>, Refusal> {
    act(
        h,
        "photos_copy",
        session_of_photos(h, photo_ids),
        request_id,
        || {
            ReviewService::new(h.store.as_ref(), h.clock.as_ref(), h.history.as_ref())
                .copy_photos(photo_ids, target_session_id)
        },
    )
}

/// `template_drop` (T3: a photo onto the container of final number `container_no`).
pub fn template_drop(
    h: &AppHandles,
    request_id: Option<String>,
    photo_id: i64,
    container_no: i64,
) -> Result<Answered<ReviewResult>, Refusal> {
    act(
        h,
        "template_drop",
        session_of_photo(h, photo_id),
        request_id,
        || template_placement::drop_on_container(&hand(h), photo_id, container_no),
    )
}

/// `composition_set` (10D MC-27): the stored row (`revision + 1` when it changed). `made_on`
/// (FM1, CR25): the frame the values were made on; fitted to the stored frame when it differs.
pub fn composition_set(
    h: &AppHandles,
    request_id: Option<String>,
    photo_id: i64,
    values: CompositionValues,
    made_on: Option<Frame>,
) -> Result<Answered<Composition>, Refusal> {
    act(
        h,
        "composition_set",
        session_of_photo(h, photo_id),
        request_id,
        || h.compositions.set_made_on(photo_id, values, made_on),
    )
}

/// `composition_reset`: the default framing of the photo's frame.
pub fn composition_reset(
    h: &AppHandles,
    request_id: Option<String>,
    photo_id: i64,
) -> Result<Answered<Composition>, Refusal> {
    act(
        h,
        "composition_reset",
        session_of_photo(h, photo_id),
        request_id,
        || h.compositions.reset(photo_id),
    )
}

/// NE16 (book `10M` MC-ND13 §7–§8): a four-point change is one instant action (one history
/// step in the service).
pub fn perspective_set(
    h: &AppHandles,
    request_id: Option<String>,
    photo_id: i64,
    points: [[f64; 2]; 4],
    aspect: f64,
    revision: i64,
) -> Result<Answered<Composition>, Refusal> {
    act(
        h,
        "perspective_set",
        session_of_photo(h, photo_id),
        request_id,
        || {
            h.compositions
                .set_perspective(photo_id, points, aspect, revision)
        },
    )
}
/// NE16: removing a photo's perspective, as [`perspective_set`].
pub fn perspective_clear(
    h: &AppHandles,
    request_id: Option<String>,
    photo_id: i64,
    revision: i64,
) -> Result<Answered<Composition>, Refusal> {
    act(
        h,
        "perspective_clear",
        session_of_photo(h, photo_id),
        request_id,
        || h.compositions.clear_perspective(photo_id, revision),
    )
}

/// One photo `composition_apply` refused, with the reason.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplyRefused {
    pub photo_id: i64,
    pub reason: String,
}

/// `composition_apply`'s answer: the photos framed and the ones refused (one history step).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Applied {
    pub applied: Vec<i64>,
    pub refused: Vec<ApplyRefused>,
}

/// `composition_apply` ("Apply framing" to the selected photos): `items` whose values did not
/// parse are `refused` before (they count as refused, nothing done for them).
pub fn composition_apply(
    h: &AppHandles,
    request_id: Option<String>,
    items: Vec<(i64, CompositionValues, Option<Frame>)>,
    refused: Vec<ApplyRefused>,
) -> Result<Answered<Applied>, Refusal> {
    let ids: Vec<i64> = items
        .iter()
        .map(|(id, _, _)| *id)
        .chain(refused.iter().map(|r| r.photo_id))
        .collect();
    act(
        h,
        "composition_apply",
        session_of_photos(h, &ids),
        request_id,
        || {
            let result = h.compositions.apply_made_on(items);
            Ok(Applied {
                applied: result.applied,
                refused: refused
                    .into_iter()
                    .chain(result.refused.into_iter().map(|r| ApplyRefused {
                        photo_id: r.photo_id,
                        reason: r.reason,
                    }))
                    .collect(),
            })
        },
    )
}

/// The active session (a quick picture's framing is always on it, QF4 (a)).
fn active_session(h: &AppHandles) -> Option<i64> {
    psm_core::ports::store::Store::active_session_id(h.store.as_ref())
        .ok()
        .flatten()
}

/// `exposure_composition_set` (QF4, QF8): the new revision of the quick picture's framing.
pub fn exposure_composition_set(
    h: &AppHandles,
    request_id: Option<String>,
    exposure_id: i64,
    revision: i64,
    values: CompositionValues,
) -> Result<Answered<i64>, Refusal> {
    act(
        h,
        "exposure_composition_set",
        active_session(h),
        request_id,
        || QuickFraming::new(&h.compositions).save(exposure_id, revision, values),
    )
}

/// `exposure_composition_reset` (QF4).
pub fn exposure_composition_reset(
    h: &AppHandles,
    request_id: Option<String>,
    exposure_id: i64,
    revision: i64,
) -> Result<Answered<i64>, Refusal> {
    act(
        h,
        "exposure_composition_reset",
        active_session(h),
        request_id,
        || QuickFraming::new(&h.compositions).reset(exposure_id, revision),
    )
}

/// What a template editor command names: the template, one of its containers (the Original's
/// shots), one of its sets (rules) or a shot a set added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorTarget {
    Template(i64),
    Container(i64),
    Rule(i64),
    Shot(i64),
}

/// The template `target` belongs to (`None` when there is no such row: the command refuses).
pub fn template_of(h: &AppHandles, target: EditorTarget) -> Option<i64> {
    use psm_core::ports::store::Store;
    let store = h.store.as_ref();
    let mut rule = None;
    match target {
        EditorTarget::Template(id) => return Some(id),
        EditorTarget::Container(id) => {
            return store.template_list().ok()?.into_iter().find_map(|t| {
                store
                    .template_get_by_id(t.id)
                    .ok()
                    .filter(|template| template.containers.iter().any(|c| c.id == id))
                    .map(|template| template.id)
            });
        }
        EditorTarget::Rule(id) => rule = Some(id),
        EditorTarget::Shot(_) => {}
    }
    let mut owner = None;
    store
        .transaction(&mut |tx| {
            let rule_id = match (rule, target) {
                (Some(id), _) => Some(id),
                (None, EditorTarget::Shot(shot)) => tx.template_rule_shot_owner(shot)?,
                _ => None,
            };
            owner = match rule_id {
                Some(id) => tx.template_rule_owner(id)?,
                None => None,
            };
            Ok(())
        })
        .ok()?;
    owner
}

/// IA1, IA3, IA9 (CR22): a predicted command of the template editor (§4.21's list) on the
/// subject `template:<id>`: its request id and `action.done`; it answers its view (the template or
/// the rules, IA5 (a) by answer), no revision.
pub fn editor<T, F>(
    h: &AppHandles,
    kind: &str,
    target: EditorTarget,
    request_id: Option<String>,
    f: F,
) -> Result<Answered<T>, Refusal>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> psm_core::Result<T>,
{
    act_on(
        h,
        kind,
        &Subject::template(template_of(h, target)),
        request_id,
        f,
    )
}

/// IA1, IA3, IA9 (CR22): an AI review decision on the subject `form:<item id>`; it answers the
/// decided row (IA5 (a) by answer), no revision.
pub fn decision<T, F>(
    h: &AppHandles,
    kind: &str,
    item_id: i64,
    request_id: Option<String>,
    f: F,
) -> Result<Answered<T>, Refusal>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> psm_core::Result<T>,
{
    act_on(h, kind, &Subject::form(item_id), request_id, f)
}
