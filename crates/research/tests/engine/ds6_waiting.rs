//! DS6 (book `08D` MC-DI12, §32 points 3 and 4, M-DI14): a view is drawn only when it can be sized
//! and its values are there; it starts by itself when they arrive, and nothing is paid before.
//! One test per criterion row of `plans/DS6_waiting_for_sizes.md` that needs no publishing and no
//! app command (those are the testkit's `illustrator/ds6_ready.rs` and `sheet/ds6_start.rs`).
//! "Zero calls" counts what the fake image edit and the fake model received.

use psm_core::{
    Error,
    domain::{
        attribute::{AiStatus, Provenance, Value},
        illustration::IllustrationState,
    },
    ports::store::Store,
    services::dimension_guide::DimensionGuideService,
};
use psm_research::{
    domain::{RunState, Stage},
    illustrator::{RunKind, api::IllustrationCard, trigger::job_of},
};
use serde_json::json;

use crate::id2_runs::{H, Ill, SEAT, TYPE, W, confirm, ill, run_photo};

fn guides(s: &Ill) -> DimensionGuideService<'_> {
    DimensionGuideService::new(s.h.app.store())
}

/// The view's "Drawn at" taken back: it is not set up.
fn unconfirm(s: &Ill, view: i64) {
    guides(s).view_drawn_at_set(view, None).unwrap();
}

fn value(s: &Ill, key: &str, cm: &str) -> Value {
    Value {
        item_id: s.h.item_id,
        key: key.into(),
        value: json!({"value": cm, "unit": "CENTIMETERS"}).to_string(),
        valid: true,
        provenance: Provenance::Human,
        ai_evidence: None,
        ai_confidence: None,
        ai_status: None,
        ai_reason: None,
        ai_sources: None,
        ai_prior: None,
        updated_at: s.h.now(),
    }
}

fn put(s: &Ill, key: &str, cm: &str) {
    s.h.put(&value(s, key, cm));
}

/// The field is empty: its row says it was cleared.
fn clear(s: &Ill, key: &str) {
    s.h.put(&Value {
        ai_status: Some(AiStatus::Cleared),
        ..value(s, key, "0")
    });
}

/// The session is noted (a value or the guide changed) and the quiet time passes.
fn changed(s: &Ill) {
    s.h.service.illustrator_noted(s.h.session_id);
    s.draw();
}

fn card(s: &Ill, view: i64) -> IllustrationCard {
    s.h.service
        .illustrations_list(s.h.session_id)
        .unwrap()
        .cards
        .into_iter()
        .find(|c| c.view_id == view)
        .unwrap()
}

/// (state, reason) of the view's card.
fn says(s: &Ill, view: i64) -> (String, Option<String>) {
    let card = card(s, view);
    (card.state, card.reason)
}

fn waits_for(names: &str) -> (String, Option<String>) {
    ("waiting_values".into(), Some(names.into()))
}

/// Every paid call the fakes received: (image edits, model calls).
fn calls(s: &Ill) -> (usize, usize) {
    (s.h.ill.image.requests().len(), s.h.model.requests().len())
}

// ---- C1: the card list ---------------------------------------------------------------------------

#[test]
fn ds6_c1_card_says_why_a_view_is_not_drawn() {
    let s = ill();
    let depth = guides(&s)
        .get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == SEAT)
        .unwrap()
        .id;
    guides(&s)
        .dimension_update(depth, Some("Depth".into()), None, false)
        .unwrap();
    // Drawn at depth × height; the guide lists the height before the depth.
    confirm(&guides(&s), s.side, &[SEAT], &[H]);
    unconfirm(&s, s.front);
    s.shoot(1, "sideboard_front");
    clear(&s, SEAT);
    clear(&s, H);

    assert_eq!(says(&s, s.front), ("not_set_up".into(), None));
    assert_eq!(says(&s, s.side), ("waiting".into(), None));
    assert_eq!(card(&s, s.side).shot, Some(2));

    s.styled(2, "dchairA_side");
    assert_eq!(says(&s, s.side), waits_for("Height, Depth"));

    put(&s, H, "80");
    put(&s, SEAT, "45.5");
    s.h.model
        .reply(Stage::Spots, "spots", crate::id2_runs::seat_answer(true));
    changed(&s);
    assert_eq!(says(&s, s.side).0, "to_check", "today's state");
}

// ---- C2: nothing is paid while a view waits --------------------------------------------------------

#[test]
fn ds6_c2a_unconfirmed_view_costs_nothing() {
    let s = ill();
    unconfirm(&s, s.front);
    s.styled(1, "sideboard_front");
    for _ in 0..3 {
        changed(&s);
    }
    assert!(s.runs().is_empty());
    assert_eq!(calls(&s), (0, 0));
}

#[test]
fn ds6_c2b_view_without_a_value_costs_nothing() {
    let s = ill();
    clear(&s, H);
    s.styled(1, "sideboard_front");
    for _ in 0..3 {
        changed(&s);
    }
    assert!(s.runs().is_empty());
    assert_eq!(calls(&s), (0, 0));
}

// ---- C3, C4: it starts by itself --------------------------------------------------------------------

#[test]
fn ds6_c3a_last_value_starts_exactly_one_run() {
    let s = ill();
    clear(&s, W);
    clear(&s, H);
    s.styled(1, "sideboard_front");
    changed(&s);
    put(&s, W, "180");
    changed(&s);
    assert!(s.runs().is_empty(), "the height is still missing");
    assert_eq!(calls(&s), (0, 0));

    put(&s, H, "75");
    changed(&s);
    assert_eq!(s.run().state, RunState::Finished);
    assert!(s.view(s.front).webp_sha.is_some());
    let paid = calls(&s);
    assert_eq!(paid.0, 1, "drawn once");
    changed(&s);
    assert_eq!(s.runs().len(), 1);
    assert_eq!(calls(&s), paid);
}

#[test]
fn ds6_c4_view_that_waited_through_scans_still_starts_once() {
    let s = ill();
    unconfirm(&s, s.front);
    s.styled(1, "sideboard_front");
    changed(&s);
    changed(&s);
    assert!(s.runs().is_empty());

    confirm(&guides(&s), s.front, &[W], &[H]);
    // The turn after the save notes the type's sessions; the next one is past the quiet time.
    s.h.service.illustrator_guide_saved(TYPE);
    s.draw();
    s.draw();
    assert_eq!(s.run().state, RunState::Finished);
    // The turn after the save notes the type's sessions; the next one is past the quiet time.
    s.h.service.illustrator_guide_saved(TYPE);
    s.draw();
    s.draw();
    assert_eq!(s.runs().len(), 1, "a second scan queues nothing more");
}

/// MC-DI5 note 2026-12-24: a run already in the line whose view loses its size does not start; it
/// starts when the size is back.
#[test]
fn ds6_c4_queued_run_waits_with_its_view() {
    let s = ill();
    let busy =
        s.h.insert_run_for(s.h.item_id, s.other_session, RunState::Running, None, None);
    s.styled(1, "sideboard_front");
    changed(&s);
    assert_eq!(s.run().state, RunState::Queued);
    clear(&s, H);
    s.h.query(|c| {
        c.execute(
            "UPDATE research_runs SET state='finished' WHERE id=?1",
            [busy],
        )
        .unwrap()
    });
    changed(&s);
    assert_eq!(s.run().state, RunState::Queued);
    assert_eq!(calls(&s), (0, 0));
    assert_eq!(says(&s, s.front), waits_for("Height"));

    put(&s, H, "75");
    changed(&s);
    assert_eq!(s.run().state, RunState::Finished, "the same run, once");
    assert!(s.view(s.front).webp_sha.is_some());
}

// ---- C5: one photo, one drawing -----------------------------------------------------------------------

/// A second exported view of shot 1, drawn at width × seat height (every line an extent line).
fn wide(s: &Ill) -> i64 {
    let shot = guides(s)
        .get(TYPE)
        .unwrap()
        .views
        .iter()
        .find(|v| v.id == s.front)
        .unwrap()
        .container_id;
    let view = guides(s)
        .view_add(TYPE, "Wide", shot, None)
        .unwrap()
        .views
        .last()
        .unwrap()
        .id;
    confirm(&guides(s), view, &[W], &[SEAT]);
    view
}

#[test]
fn ds6_c5a_waiting_view_shares_the_drawing_and_gets_its_file_for_free() {
    let s = ill();
    let wide = wide(&s);
    clear(&s, SEAT);
    s.styled(1, "sideboard_front");
    changed(&s);
    assert_eq!(s.run().state, RunState::Finished);
    let paid = calls(&s);
    assert_eq!(paid.0, 1, "one style call");
    assert!(s.view(s.front).webp_sha.is_some());
    let waiting = s.view(wide);
    assert_eq!(waiting.webp_sha, None);
    assert_eq!(waiting.drawing_id, s.view(s.front).drawing_id);
    assert_eq!(says(&s, wide), waits_for("Seat height"));

    put(&s, SEAT, "45.5");
    changed(&s);
    assert!(s.view(wide).webp_sha.is_some());
    assert_eq!(says(&s, wide).0, "to_check");
    assert_eq!(s.runs().len(), 1);
    assert_eq!(calls(&s), paid, "its file costs no call");
}

#[test]
fn ds6_c5b_size_cleared_during_the_run_leaves_the_view_waiting() {
    let s = ill();
    let store = s.h.store().clone();
    let cleared = Value {
        ai_status: Some(AiStatus::Cleared),
        ..value(&s, H, "0")
    };
    s.h.model.before_call(move |call| {
        if call.stage == Some(Stage::Check) {
            store
                .transaction(&mut |tx| tx.put_attribute_value(&cleared))
                .unwrap();
        }
    });
    let photo = s.styled(1, "sideboard_front");
    changed(&s);
    assert_eq!(s.run().state, RunState::Finished);
    let row = s.view(s.front);
    assert_eq!(row.drawing_id, Some(s.drawing_of(photo).id));
    assert_eq!(row.webp_sha, None);
    assert_eq!(says(&s, s.front), waits_for("Height"));

    s.h.model.clear_before_call();
    let paid = calls(&s);
    put(&s, H, "75");
    changed(&s);
    assert!(s.view(s.front).webp_sha.is_some());
    assert_eq!((s.runs().len(), calls(&s)), (1, paid));
}

// ---- C6: by hand -----------------------------------------------------------------------------------------

/// The front drawn from shot 1, a second photo in the session, then `lose` takes its size away.
fn delivered_then(lose: impl Fn(&Ill)) -> (Ill, i64) {
    let s = ill();
    s.styled(1, "sideboard_front");
    changed(&s);
    assert!(s.view(s.front).webp_sha.is_some());
    let other = s.shoot(2, "dchairA_side");
    unconfirm(&s, s.side);
    lose(&s);
    changed(&s);
    (s, other)
}

/// Every action that would queue a run answers `state` and `names`, and stores and queues nothing.
fn refused_by_hand(s: &Ill, other: i64, state: &str, names: &str) {
    let svc = &s.h.service;
    let row = s.view(s.front);
    let before = (s.runs().len(), calls(s));
    let session = s.h.session_id;
    for (action, answer) in [
        ("draw", svc.illustration_draw(session, s.front)),
        ("redraw", svc.illustration_redraw(row.id)),
        ("send back", svc.illustration_send_back(row.id, "the leg")),
        (
            "use another shot",
            svc.illustration_shot_choose(session, s.front, other),
        ),
        (
            "tap the piece",
            svc.illustration_tap_piece(row.id, 0.5, 0.5, None),
        ),
    ] {
        let error = answer.expect_err(action);
        let (code, data) = error.code_and_data();
        assert_eq!(code, "view_not_ready", "{action}: {error:?}");
        assert_eq!(data["state"], state, "{action}");
        assert_eq!(data["names"], names, "{action}");
    }
    s.h.tick(5_000);
    assert_eq!((s.runs().len(), calls(s)), before);
    assert_eq!(s.view(s.front), row, "nothing stored");
    assert_eq!(card(s, s.front).source_photo_id, row.source_photo_id);
}

#[test]
fn ds6_c6a_hand_actions_refuse_a_view_not_set_up() {
    let (s, other) = delivered_then(|s| unconfirm(s, s.front));
    refused_by_hand(&s, other, "not_set_up", "");
}

#[test]
fn ds6_c6b_hand_actions_refuse_a_view_without_its_height() {
    let (s, other) = delivered_then(|s| clear(s, H));
    refused_by_hand(&s, other, "waiting_values", "Height");
}

/// A view with a size but no photo is still offered another shot (§30.4).
#[test]
fn ds6_c6c_sized_view_without_a_photo_takes_another_shot() {
    let s = ill();
    let photo = s.styled(1, "sideboard_front");
    s.h.service
        .illustration_shot_choose(s.h.session_id, s.side, photo)
        .unwrap();
    assert_eq!(run_photo(&s.run()), photo);
}

/// "Back to shot 1" on a view that waits: the choice is dropped, nothing is queued, and the scan
/// starts the shot when the value comes.
#[test]
fn ds6_c6d_back_to_the_shot_waits_for_the_value() {
    let s = ill();
    let shot = s.styled(1, "sideboard_front");
    changed(&s);
    let other = s.shoot(2, "sideboard_front");
    unconfirm(&s, s.side);
    s.h.service
        .illustration_shot_choose(s.h.session_id, s.front, other)
        .unwrap();
    changed(&s);
    assert_eq!(s.view(s.front).source_photo_id, Some(other));
    clear(&s, H);
    changed(&s);
    let before = (s.runs().len(), calls(&s));

    s.h.service
        .illustration_shot_follow(s.h.session_id, s.front)
        .unwrap();
    changed(&s);
    changed(&s);
    assert_eq!((s.runs().len(), calls(&s)), before);
    assert_eq!(says(&s, s.front), waits_for("Height"));

    put(&s, H, "80");
    changed(&s);
    let runs = s.runs();
    assert_eq!(runs.len(), before.0 + 1, "one run when the value comes");
    let job = job_of(runs.last().unwrap()).unwrap();
    assert_eq!((job.photo_id, job.kind), (shot, RunKind::Place));
    let row = s.view(s.front);
    assert_eq!(row.source_photo_id, Some(shot));
    assert!(row.webp_sha.is_some());
    changed(&s);
    assert_eq!(s.runs().len(), before.0 + 1);
}

/// "Use the other attempt" queues a run too: refused, and the attempts are not swapped.
#[test]
fn ds6_c6e_other_attempt_is_refused_while_the_view_waits() {
    let s = ill();
    s.cut("sideboard_front");
    s.style_for("style:1", crate::id2_runs::tampered());
    s.style_for("style:2", crate::id2_runs::tampered());
    s.check("check:1", "sideboard_front_TAMPERED");
    s.check("check:2", "sideboard_front_TAMPERED");
    let photo = s.shoot(1, "sideboard_front");
    changed(&s);
    let drawing = s.drawing_of(photo);
    assert!(drawing.other_sha.is_some());
    clear(&s, H);
    let row = s.view(s.front);
    let error = s.h.service.illustration_use_other(row.id).unwrap_err();
    assert!(matches!(error, Error::ViewNotReady { .. }), "{error:?}");
    assert_eq!(s.drawing_of(photo).drawing_sha, drawing.drawing_sha);
    assert_eq!(s.runs().len(), 1);
}

// ---- C7: a delivered drawing that loses a value ------------------------------------------------------------

#[test]
fn ds6_c7_cleared_value_keeps_the_drawing_and_the_same_value_brings_it_back() {
    let s = ill();
    s.styled(1, "sideboard_front");
    changed(&s);
    s.h.service
        .illustration_approve(s.view(s.front).id)
        .unwrap();
    let delivered = s.view(s.front);
    let before = (s.runs().len(), calls(&s));

    clear(&s, H);
    changed(&s);
    assert_eq!(says(&s, s.front), waits_for("Height"));
    assert_eq!(s.view(s.front), delivered, "file, points and approval kept");

    put(&s, H, "80");
    changed(&s);
    assert_eq!(says(&s, s.front).0, "to_check");
    assert_eq!(s.view(s.front), delivered, "not composed again");
    assert!(delivered.approved && delivered.webp_sha.is_some());
    assert_eq!(delivered.state, IllustrationState::ToCheck);
    assert_eq!((s.runs().len(), calls(&s)), before);
}

/// A drawing the owner removed waits for nothing: it stays removed, and no value starts it again.
#[test]
fn ds6_c7_removed_drawing_stays_removed() {
    let s = ill();
    s.styled(1, "sideboard_front");
    changed(&s);
    s.h.service.illustration_remove(s.view(s.front).id).unwrap();
    let before = (s.runs().len(), calls(&s));
    clear(&s, H);
    changed(&s);
    assert_eq!(says(&s, s.front).0, "removed");
    put(&s, H, "80");
    changed(&s);
    assert_eq!(says(&s, s.front).0, "removed");
    assert_eq!((s.runs().len(), calls(&s)), before);
}
