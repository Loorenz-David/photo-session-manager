//! UCm·U1 (`docs/implementation/plans/UCm_use_another_shot.md`) rows C1–C5: the owner's shot
//! choice per (session, view) (book 08D §30.4; master plan uc_1217 §6 SC.1–SC.4). The fixture is
//! UCl's (`ucl_views::fixture`: Chairs; S1 Front, S2 Side; P1 in S1, P2 in S2), plus P3 a
//! `condition` photo with an adjusted preview in no container and P4 an `unreviewed` one; P1 and
//! P2 drawn (styled); `auto` on.

use std::collections::HashMap;

use psm_core::{
    Error,
    domain::photo::Classification,
    events::AppEvent,
    ports::{clock::Clock, secrets::SecretStore},
    services::template_placement::{HandAction, classify, drop_on_container},
};
use psm_integrations::photo_files;
use serde_json::json;

use super::{
    ic4_piece::logged,
    ucl_views::{FRONT, Fx, Run, SIDE, fixture as ucl_fixture, lines_with},
};

struct Ux {
    f: Fx,
    p1: i64,
    p2: i64,
    p3: i64,
    p4: i64,
}

fn fx_bytes(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../illustrate/fixtures")
            .join(path),
    )
    .unwrap()
}

/// A photo of the session in no container, with the fixture photo `name` as its adjusted
/// preview, classified `class` (`None`: left `unreviewed`).
fn loose(f: &Fx, raw: &str, name: &str, class: Option<Classification>) -> i64 {
    let a = &f.s.a;
    let photo = a.add_photo(f.s.session, &format!("IMG_{raw}.ARW")).unwrap();
    let store = a.store();
    store.adjusted_event(&photo.raw_path, false).unwrap();
    let generation = store.adjusted_gen(&photo.raw_path).unwrap();
    let path = a
        .dir
        .path()
        .join(format!("adjusted-{}-g{generation}.jpg", photo.id));
    std::fs::write(&path, fx_bytes(&format!("photos/{name}.jpg"))).unwrap();
    store
        .complete_preview(
            &photo.raw_path,
            generation,
            path.to_str().unwrap(),
            None,
            None,
        )
        .unwrap();
    if let Some(class) = class {
        a.review().classify(photo.id, class).unwrap();
    }
    photo.id
}

fn hand(f: &Fx) -> HandAction<'_> {
    let a = &f.s.a;
    HandAction {
        store: a.store(),
        clock: a.clock.as_ref(),
        events: a.app.events.as_ref(),
        history: a.app.history.as_ref(),
        shots: a.app.camera_runtime.current_shots(),
    }
}

/// The milestone's fixture: P1 and P2 drawn, P3 (`condition`) and P4 (`unreviewed`) loose.
fn fixture() -> Ux {
    let f = ucl_fixture(0);
    f.s.styled(FRONT);
    let p1 = f.shoot(1, FRONT);
    f.idle();
    let p2 = f.side_drawn();
    let p3 = loose(&f, "cond", FRONT, Some(Classification::Condition));
    let p4 = loose(&f, "unrev", SIDE, None);
    f.idle();
    assert_eq!(f.card(f.s.front).state, "to_check", "P1 drawn");
    assert_eq!(f.card(f.s.side).state, "to_check", "P2 drawn");
    Ux { f, p1, p2, p3, p4 }
}

impl Ux {
    fn choices(&self) -> HashMap<i64, i64> {
        psm_research::store::shot_choices(&self.f.db(), self.f.s.session).unwrap()
    }
    fn choose(&self, view: i64, photo: i64) -> psm_core::Result<()> {
        self.f.s.api().shot_choose(self.f.s.session, view, photo)
    }
    fn follow(&self, view: i64) -> psm_core::Result<()> {
        self.f.s.api().shot_follow(self.f.s.session, view)
    }
    fn changed_events(&self) -> usize {
        let session = self.f.s.session;
        self.f
            .s
            .a
            .events
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|e| matches!(e, AppEvent::IllustrationsChanged { session_id } if *session_id == session))
            .count()
    }
    /// C1(a) delivered: Side chosen on P3 (styled) and drawn.
    fn side_on_p3(&self) {
        self.f.s.styled(FRONT);
        self.choose(self.f.s.side, self.p3).unwrap();
        self.f.idle();
        let row = self.f.row(self.f.s.side).unwrap();
        assert_eq!(
            (row.photo, row.state.as_str()),
            (Some(self.p3), "to_check"),
            "Side drawn from P3"
        );
    }
}

fn kinds(runs: &[Run]) -> Vec<(i64, &str, &str)> {
    runs.iter()
        .map(|r| (r.photo, r.kind.as_str(), r.state.as_str()))
        .collect()
}

#[test]
fn ucm_c1a_a_chosen_photo_never_drawn_is_drawn_at_once() {
    let u = fixture();
    let (f, side) = (&u.f, u.f.s.side);
    let before = f.runs().len();
    let mut answer = Ok(());
    let log = logged(|| answer = u.choose(side, u.p3));
    assert!(answer.is_ok(), "{answer:?}");
    assert_eq!(kinds(&f.new_runs(before)), vec![(u.p3, "draw", "queued")]);
    assert_eq!(u.choices(), HashMap::from([(side, u.p3)]));
    assert_eq!(
        lines_with(
            &log,
            &[
                "illustrator.shot_chosen",
                &format!("session={} ", f.s.session),
                &format!("view={side} "),
                &format!("photo={}", u.p3)
            ]
        ),
        1,
        "{log}"
    );
}

#[test]
fn ucm_c1b_a_chosen_photo_already_drawn_is_placed_without_a_style_call() {
    let u = fixture();
    let (f, side) = (&u.f, u.f.s.side);
    let p1_drawing = f.row(f.s.front).unwrap().drawing_id.expect("P1's drawing");
    let (before, calls) = (f.runs().len(), f.style_calls());
    u.choose(side, u.p1).unwrap();
    assert_eq!(kinds(&f.new_runs(before)), vec![(u.p1, "place", "queued")]);
    f.idle();
    assert_eq!(f.style_calls(), calls, "no style call");
    let row = f.row(side).unwrap();
    assert_eq!((row.drawing_id, row.photo), (Some(p1_drawing), Some(u.p1)));
}

#[test]
fn ucm_c1c_chosen_shots_draw_with_auto_off_and_when_published() {
    let u = fixture();
    u.f.illustrator_set(json!({"auto": false}));
    let before = u.f.runs().len();
    u.choose(u.f.s.side, u.p3).unwrap();
    assert_eq!(
        kinds(&u.f.new_runs(before)),
        vec![(u.p3, "draw", "queued")],
        "auto off"
    );

    let u = fixture();
    u.f.db()
        .execute(
            "UPDATE sessions SET published_at=?1 WHERE id=?2",
            [u.f.s.a.clock.now_ms(), u.f.s.session],
        )
        .unwrap();
    let before = u.f.runs().len();
    u.choose(u.f.s.side, u.p3).unwrap();
    assert_eq!(
        kinds(&u.f.new_runs(before)),
        vec![(u.p3, "draw", "queued")],
        "published"
    );
}

#[test]
fn ucm_c1d_other_sessions_deleted_photos_and_unknown_views_are_refused() {
    let u = fixture();
    let f = &u.f;
    let other_session =
        f.s.a
            .items()
            .create_local("UCM-2", "Chair", "Chairs", None)
            .unwrap()
            .1
            .session
            .id;
    let foreign =
        f.s.a
            .add_photo(other_session, "IMG_foreign.ARW")
            .unwrap()
            .id;
    let deleted = loose(f, "gone", FRONT, Some(Classification::Deleted));
    let before = f.runs().len();
    for (view, photo) in [(f.s.side, foreign), (f.s.side, deleted), (999_999, u.p3)] {
        let answer = u.choose(view, photo);
        assert!(
            matches!(answer, Err(Error::IllustrationActionRefused)),
            "({view}, {photo}): {answer:?}"
        );
    }
    assert_eq!(u.choices(), HashMap::new(), "nothing stored");
    assert_eq!(f.new_runs(before), vec![], "nothing queued");
}

#[test]
fn ucm_c1e_a_busy_photo_answers_busy_and_keeps_the_choice() {
    let u = fixture();
    let f = &u.f;
    f.hold_runner();
    u.choose(f.s.front, u.p3).unwrap();
    let before = f.runs().len();
    let answer = u.choose(f.s.side, u.p3);
    assert!(
        matches!(&answer, Err(Error::IllustrationBusy { state }) if state == "waiting"),
        "{answer:?}"
    );
    assert_eq!(
        u.choices().get(&f.s.side),
        Some(&u.p3),
        "the choice is stored"
    );
    assert_eq!(f.new_runs(before), vec![], "nothing more queued");
}

#[test]
fn ucm_c2a_the_choice_wins_over_a_reordered_container() {
    let u = fixture();
    let f = &u.f;
    u.side_on_p3();
    drop_on_container(&hand(f), u.p4, 2).unwrap();
    f.idle();
    let card = f.card(f.s.side);
    assert_eq!(card.source_photo_id, Some(u.p3));
    assert_eq!(card.chosen_photo_id, Some(u.p3));
    assert_ne!(card.state, "out_of_date");
    assert_eq!(
        f.runs().iter().filter(|r| r.photo == u.p4).count(),
        0,
        "no run for P4"
    );
}

#[test]
fn ucm_c2b_another_view_of_the_container_follows_it() {
    let u = fixture();
    let f = &u.f;
    let detail = f.view_add("Side detail");
    f.guide_saved();
    f.idle();
    u.side_on_p3();
    f.s.styled(SIDE);
    drop_on_container(&hand(f), u.p4, 2).unwrap();
    f.idle();
    assert_eq!(f.card(detail).source_photo_id, Some(u.p4));
    assert_eq!(f.card(detail).chosen_photo_id, None);
    assert_eq!(f.card(f.s.side).source_photo_id, Some(u.p3));
}

#[test]
fn ucm_c3a_back_to_shot_follows_the_container_again() {
    let u = fixture();
    let f = &u.f;
    u.side_on_p3();
    let before = f.runs().len();
    let mut answer = Ok(());
    let log = logged(|| answer = u.follow(f.s.side));
    assert!(answer.is_ok(), "{answer:?}");
    assert_eq!(u.choices(), HashMap::new(), "the choice is gone");
    assert_eq!(kinds(&f.new_runs(before)), vec![(u.p2, "place", "queued")]);
    f.idle();
    assert_eq!(f.row(f.s.side).unwrap().photo, Some(u.p2));
    assert_eq!(f.card(f.s.side).chosen_photo_id, None);
    assert_eq!(
        lines_with(
            &log,
            &[
                "illustrator.shot_followed",
                &format!("session={} ", f.s.session),
                &format!("view={}", f.s.side)
            ]
        ),
        1,
        "{log}"
    );
}

#[test]
fn ucm_c3b_back_to_an_empty_container_queues_nothing() {
    let u = fixture();
    let f = &u.f;
    u.side_on_p3();
    classify(&hand(f), u.p2, Classification::Deleted).unwrap();
    f.idle();
    let before = f.runs().len();
    u.follow(f.s.side).unwrap();
    assert_eq!(u.choices(), HashMap::new(), "the choice is gone");
    assert_eq!(f.new_runs(before), vec![], "nothing queued");
    f.turn(100);
    let card = f.card(f.s.side);
    // Re-derived by DS6 (MC-DI12, first match): "Waiting for shot 2" before today's out of date.
    assert_eq!((card.state.as_str(), card.shot), ("waiting", Some(2)));
    assert!(card.webp_path.is_some(), "its last drawing stays");
}

#[test]
fn ucm_c3c_back_to_shot_without_a_choice_is_refused() {
    let u = fixture();
    let answer = u.follow(u.f.s.front);
    assert!(
        matches!(answer, Err(Error::IllustrationActionRefused)),
        "{answer:?}"
    );
}

/// C4(a), C4(b): after one turn the choice is gone, one `shot_dropped` line with `reason`, Side
/// out of date, `IllustrationsChanged` emitted.
fn assert_dropped(u: &Ux, reason: &str, out: impl FnOnce()) {
    let f = &u.f;
    out();
    let events = u.changed_events();
    let log = logged(|| f.turn(100));
    assert_eq!(u.choices(), HashMap::new(), "the choice row is gone");
    assert_eq!(
        lines_with(
            &log,
            &[
                "illustrator.shot_dropped",
                &format!("view={} ", f.s.side),
                &format!("photo={} ", u.p3),
                &format!("reason={reason}")
            ]
        ),
        1,
        "{log}"
    );
    assert_eq!(f.row(f.s.side).unwrap().state, "out_of_date");
    assert!(u.changed_events() > events, "IllustrationsChanged emitted");
}

#[test]
fn ucm_c4a_a_deleted_chosen_photo_drops_the_choice() {
    let u = fixture();
    u.side_on_p3();
    assert_dropped(&u, "deleted", || {
        classify(&hand(&u.f), u.p3, Classification::Deleted).unwrap();
    });
}

#[test]
fn ucm_c4b_a_moved_chosen_photo_drops_the_choice() {
    let u = fixture();
    u.side_on_p3();
    let other_session =
        u.f.s
            .a
            .items()
            .create_local("UCM-3", "Chair", "Chairs", None)
            .unwrap()
            .1
            .session
            .id;
    assert_dropped(&u, "moved", || {
        photo_files::move_photos(&u.f.s.a.app.handles(), &[u.p3], other_session).unwrap();
    });
}

#[test]
fn ucm_c4c_a_deleted_choice_is_ignored_before_any_turn() {
    let u = fixture();
    u.side_on_p3();
    classify(&hand(&u.f), u.p3, Classification::Deleted).unwrap();
    assert_eq!(u.f.card(u.f.s.side).chosen_photo_id, None);
}

#[test]
fn ucm_c5_a_chosen_photo_whose_run_failed_shows_the_failure() {
    // Side without a row (P2 never drawn): the scan writes the chosen photo's failure (VW.2).
    let f = ucl_fixture(0);
    f.s.a
        .secrets
        .delete(psm_research::service::MODEL_ACCOUNT)
        .unwrap();
    let p4 = loose(&f, "unrev", SIDE, None);
    choose_and_fail(&f, p4);
    let row = f.row(f.s.side).expect("Side's failed row");
    assert_eq!(
        (row.state.as_str(), row.photo, row.reason.as_deref()),
        ("failed", Some(p4), Some("No AI key is set"))
    );
    assert_eq!(row.drawing_id, None);
}

/// P4's latest run failed with no drawing, then the choice (Side, P4) is stored and one turn
/// scans the session.
fn choose_and_fail(f: &Fx, photo: i64) {
    let now = f.s.a.clock.now_ms();
    let conn = f.db();
    conn.execute(
        "INSERT INTO research_runs(item_id, session_id, trigger, state, queued_at, \
         started_at, settings_snapshot, error) VALUES (?1, ?2, 'illustrate', 'failed', ?3, ?3, \
         ?4, 'No AI key is set')",
        rusqlite::params![
            f.s.item,
            f.s.session,
            now,
            format!("{{\"illustrator\":{{\"photo_id\":{photo},\"kind\":\"draw\",\"note\":null}}}}")
        ],
    )
    .unwrap();
    psm_research::store::shot_choice_set(&conn, f.s.session, f.s.side, photo, now).unwrap();
    f.s.api().noted(f.s.session);
    f.turn(100);
}
