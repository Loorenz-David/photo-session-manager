//! UCa unit 1 (book 08D §27.1–§27.3, §27.7; master plan uc_illustrator §6 LF, CD, FP): no local
//! drawing unless asked for, code drawings count as not drawn, the view follows its current photo.
//! Rows `UCa·C2`, `C3`, `C4`, `C6`; the fixture is ID2's (`id2_runs::ill`).

use psm_core::{
    domain::illustration::{DrawingSource, IllustrationState},
    ports::secrets::SecretStore,
    services::template_placement::drop_on_container,
};
use psm_research::{
    domain::RunState,
    fakes,
    illustrator::{RunKind, trigger::job_of},
    store as rstore,
};
use serde_json::json;

use crate::id2_runs::{Ill, drawing, ill, prices};

/// The local drawing switched on (LF.1 "on").
fn local_fallback(s: &Ill) {
    *s.h.ill.settings.lock().unwrap() =
        Some(json!({"local_fallback": true, "quiet_seconds": 1, "prices": prices()}));
}

/// The local drawing switched off again (the default).
fn no_local_fallback(s: &Ill) {
    *s.h.ill.settings.lock().unwrap() = Some(json!({"quiet_seconds": 1, "prices": prices()}));
}

/// The OpenAI key is set again.
fn model_key(s: &Ill) {
    s.h.app
        .secrets
        .set("research-model-key", "sk-test")
        .unwrap();
}

/// (photo, kind, state) of every illustrate run of the session, in order.
fn jobs(s: &Ill) -> Vec<(i64, RunKind, RunState)> {
    s.runs()
        .iter()
        .map(|r| {
            let job = job_of(r).unwrap();
            (job.photo_id, job.kind, r.state)
        })
        .collect()
}

/// The session is noted and its quiet time passes, `n` times.
fn scans(s: &Ill, n: usize) {
    for _ in 0..n {
        s.h.service.session_changed(s.h.session_id);
        s.h.tick(1_100);
    }
}

// ---- C2: the local drawing off (default) ---------------------------------------------------

#[test]
fn uca_c2a_no_key_fails_without_a_drawing() {
    let s = ill();
    s.no_model_key();
    s.cut("sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(run.state, RunState::Failed);
    assert_eq!(run.error.as_deref(), Some("No AI key is set"));
    assert_eq!(s.drawing_count(), 0);
    let view = s.view(s.front);
    assert_eq!(view.state, IllustrationState::Failed);
    assert_eq!(view.reason.as_deref(), Some("No AI key is set"));
    assert_eq!(view.webp_sha, None);
    let code =
        s.h.query(|c| rstore::output(c, run.id, "style", "code").unwrap());
    assert!(code.is_none(), "no code unit output");
    assert!(s.calls(run.id).is_empty(), "zero gateway calls");
}

#[test]
fn uca_c2b_out_of_credit_is_plain_failure() {
    let s = ill();
    // MC-A9: a 429 is retried; each of the call's three attempts gets the provider's answer.
    for _ in 0..3 {
        s.h.ill.image.fault(fakes::status(
            429,
            "You have no credits remaining. Add credits …",
        ));
    }
    s.cut("sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    let run = s.run();
    assert_eq!(run.state, RunState::Failed);
    let view = s.view(s.front);
    assert_eq!(view.state, IllustrationState::Failed);
    assert_eq!(view.reason.as_deref(), Some("No AI credit left"));
    assert_eq!(s.drawing_count(), 0);
    let failed = (
        "style".to_owned(),
        "style:1".to_owned(),
        "failed".to_owned(),
    );
    assert_eq!(
        s.calls(run.id),
        vec![failed.clone(), failed.clone(), failed],
        "the one style call (its attempts), failed; no check call"
    );
}

#[test]
fn uca_c2c_offline_is_plain_failure() {
    let s = ill();
    s.h.ill.image.fault(fakes::offline());
    s.cut("sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    let view = s.view(s.front);
    assert_eq!(view.state, IllustrationState::Failed);
    assert_eq!(view.reason.as_deref(), Some("Offline"));
}

#[test]
fn uca_c2d_failure_waits_for_redraw() {
    let s = ill();
    for _ in 0..3 {
        s.h.ill.image.fault(fakes::status(
            429,
            "You have no credits remaining. Add credits …",
        ));
    }
    s.cut("sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    assert_eq!(s.run().state, RunState::Failed);
    scans(&s, 3);
    assert_eq!(s.runs().len(), 1, "nothing retries by itself");
    s.h.service.illustration_redraw(s.view(s.front).id).unwrap();
    assert_eq!(
        jobs(&s)[1..],
        [(photo, RunKind::Draw, RunState::Queued)],
        "Redraw queues one draw run"
    );
}

// ---- C3: the local drawing on -------------------------------------------------------------

#[test]
fn uca_c3_local_fallback_keeps_the_code_drawing() {
    let s = ill();
    local_fallback(&s);
    s.no_model_key();
    s.cut("sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    assert_eq!(s.drawing_of(photo).source, DrawingSource::Code);
    let view = s.view(s.front);
    assert_eq!(view.state, IllustrationState::ToCheck);
    assert_eq!(view.reason.as_deref(), Some("Drawn without style — no key"));
}

// ---- C4: a code drawing counts as not drawn -----------------------------------------------

#[test]
fn uca_c4a_code_drawing_draws_again() {
    let s = ill();
    local_fallback(&s);
    s.no_model_key();
    s.cut("sideboard_front");
    let photo = s.shoot(1, "sideboard_front");
    s.draw();
    assert_eq!(s.drawing_of(photo).source, DrawingSource::Code);
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    assert_eq!(jobs(&s)[1..], [(photo, RunKind::Draw, RunState::Queued)]);
}

#[test]
fn uca_c4b_styled_drawing_places_again() {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.draw();
    assert_eq!(s.drawing_of(photo).source, DrawingSource::Styled);
    s.h.service
        .illustration_draw(s.h.session_id, s.front)
        .unwrap();
    assert_eq!(jobs(&s)[1..], [(photo, RunKind::Place, RunState::Queued)]);
}

#[test]
fn uca_c4c_code_drawing_stays_visible_until_replaced() {
    let s = ill();
    local_fallback(&s);
    s.no_model_key();
    s.cut("sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    let card =
        s.h.service
            .illustrations_list(s.h.session_id)
            .unwrap()
            .cards[0]
            .clone();
    assert!(card.webp_path.is_some());
    assert_eq!(
        card.style_note.as_deref(),
        Some("Drawn without style — no key")
    );
}

// ---- C6: the view follows its current photo ------------------------------------------------

#[test]
fn uca_c6a_redraw_uses_the_photo_now_in_the_slot() {
    let s = ill();
    let a = s.styled(1, "sideboard_front");
    s.draw();
    let v = s.view(s.front);
    let b = s.shoot(2, "dchairA_side");
    drop_on_container(&s.hand(), b, 1).unwrap();
    s.h.service.session_changed(s.h.session_id);
    s.h.tick(100);
    let marked = s.view(s.front);
    assert_eq!(marked.state, IllustrationState::OutOfDate);
    assert_eq!(marked.source_photo_id, Some(a));
    s.h.service.illustration_redraw(v.id).unwrap();
    assert_eq!(
        jobs(&s)[1..],
        [(b, RunKind::Draw, RunState::Queued)],
        "Redraw draws B, not A"
    );
}

/// C6(b)'s state: the Front view drawn from A (styled); B drawn earlier on the Side shot by
/// code (a finished run, local drawing on, no key); then the key is back, the local drawing off,
/// and B moved onto the Front shot; one scan marks Front out of date. Returns (A's WebP, B).
fn moved_after_a_finished_run(s: &Ill) -> (Option<String>, i64) {
    s.styled(1, "sideboard_front");
    s.draw();
    let old_webp = s.view(s.front).webp_sha.clone();
    local_fallback(s);
    s.no_model_key();
    s.cut("dchairA_side");
    let b = s.shoot(2, "dchairA_side");
    s.draw();
    assert_eq!(s.drawing_of(b).source, DrawingSource::Code);
    assert_eq!(jobs(s)[1], (b, RunKind::Draw, RunState::Finished));
    no_local_fallback(s);
    drop_on_container(&s.hand(), b, 1).unwrap();
    s.h.service.session_changed(s.h.session_id);
    s.h.tick(100);
    assert_eq!(s.view(s.front).state, IllustrationState::OutOfDate);
    (old_webp, b)
}

/// The Front card as the strip shows it.
fn front_card(s: &Ill) -> psm_research::illustrator::api::IllustrationCard {
    s.h.service
        .illustrations_list(s.h.session_id)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == s.front)
        .unwrap()
}

#[test]
fn uca_c6b_follow_queues_one_draw_for_the_new_photo() {
    let s = ill();
    let (old_webp, b) = moved_after_a_finished_run(&s);
    model_key(&s);
    s.cut("dchairA_side");
    s.style(drawing("dchairA_side"));
    s.check("check:1", "dchairA_side");
    s.h.app.clock.advance(1_100);
    s.h.service.illustrator_scan().unwrap();
    assert_eq!(
        jobs(&s)[2..],
        [(b, RunKind::Draw, RunState::Queued)],
        "exactly one draw run for B, queued by the scan"
    );
    let card = front_card(&s);
    assert_eq!(card.state, "out_of_date");
    assert_eq!(s.view(s.front).webp_sha, old_webp, "A's drawing kept");
    assert!(card.webp_path.is_some());
    s.h.tick(0);
    let front = s.view(s.front);
    assert_eq!(jobs(&s)[2].2, RunState::Finished);
    assert_eq!(front.source_photo_id, Some(b));
    assert_eq!(front.state, IllustrationState::ToCheck);
    assert_ne!(front.webp_sha, old_webp, "B's result replaces it");
}

#[test]
fn uca_c6c_finished_follow_run_is_not_queued_again() {
    let s = ill();
    let (_, b) = moved_after_a_finished_run(&s);
    model_key(&s);
    s.cut("dchairA_side");
    s.style(drawing("dchairA_side"));
    s.check("check:1", "dchairA_side");
    s.draw();
    assert_eq!(jobs(&s)[2..], [(b, RunKind::Draw, RunState::Finished)]);
    scans(&s, 3);
    assert_eq!(s.runs().len(), 3, "no further run for B");
}

#[test]
fn uca_c6d_styled_new_photo_needs_no_follow_run() {
    let s = ill();
    s.styled(1, "sideboard_front");
    s.draw();
    let b = s.styled(2, "dchairA_side");
    s.draw();
    assert_eq!(s.drawing_of(b).source, DrawingSource::Styled);
    drop_on_container(&s.hand(), b, 1).unwrap();
    s.h.service.session_changed(s.h.session_id);
    s.h.tick(100);
    assert_eq!(s.view(s.front).state, IllustrationState::OutOfDate);
    scans(&s, 1);
    assert_eq!(s.runs().len(), 2, "nothing queued by the scan");
}

#[test]
fn uca_c6e_failed_follow_waits_for_a_manual_redraw() {
    let s = ill();
    let (_, b) = moved_after_a_finished_run(&s);
    // The key stays missing and the local drawing is off: B's follow run fails.
    s.cut("dchairA_side");
    s.draw();
    assert_eq!(jobs(&s)[2..], [(b, RunKind::Draw, RunState::Failed)]);
    scans(&s, 3);
    assert_eq!(s.runs().len(), 3, "a failed follow is not retried");
}
