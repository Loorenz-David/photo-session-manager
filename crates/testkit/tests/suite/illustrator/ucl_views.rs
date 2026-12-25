//! UCl·U1 (`docs/implementation/plans/UCl_views_never_wait.md`) rows C1–C5, C7: the per-view
//! scan (book 08D §30.2; master plan uc_1217 §6 VW.1–VW.3, VW.5). A view without a drawing whose
//! container holds a ready photo gets that photo's AI drawing re-placed (a `place` run, no style
//! call), or the photo's latest failure, or is left `ready` for Draw. The fixture is ID2's shape
//! (`id2_commands::ill`): item type "Chairs", a template with containers S1, S2, the Original
//! guide's Front (S1) and Side (S2) with the width and height lines; the illustrator's fakes.

use psm_core::{
    domain::attribute::{AttributeGroup, CoreType, Definition, Provenance},
    domain::{property_rule::TestKind, template::ShotMark},
    ports::{clock::Clock, secrets::SecretStore},
    services::{
        dimension_guide::DimensionGuideService,
        template_placement::{HandAction, drop_on_container, session_view},
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_research::{
    fakes::{FakeImageEdit, FakeModel},
    illustrator::api::IllustrationCard,
};
use psm_testkit::TestApp;
use serde_json::{Value as Json, json};

use super::{ic4_piece::logged, id2_commands::Ill};

pub(crate) const TYPE: &str = "Chairs";
const W: &str = "custom.width";
const H: &str = "custom.height";
/// The fixture photos of the two shots.
pub(crate) const FRONT: &str = "dchairA_main";
pub(crate) const SIDE: &str = "dchairA_side";

pub(crate) struct Fx {
    pub(crate) s: Ill,
    pub(crate) template: i64,
    pub(crate) shots: [i64; 2],
    quiet_ms: i64,
}

/// The milestone's fixture with the quiet time `quiet` seconds (`auto` on, local drawing off).
pub(crate) fn fixture(quiet: u32) -> Fx {
    let a = TestApp::with_research_fakes_only().unwrap();
    a.secrets
        .set(psm_research::service::MODEL_ACCOUNT, "sk-ucl-model-key")
        .unwrap();
    let mut settings = psm_infra::settings_file::Settings::open(&a.app.paths).unwrap();
    settings.illustrator = Some(json!({"quiet_seconds": quiet, "prices": [
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "input_token", "usd_per_million": "8"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "unit": "output_token", "usd_per_million": "30"},
        {"provider": FakeImageEdit::ID, "model": "gpt-image-2", "fallback_call_usd": "0.10"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "input_token", "usd_per_million": "1"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "unit": "output_token", "usd_per_million": "5"},
        {"provider": FakeModel::ID, "model": "gpt-6.1-terra", "fallback_call_usd": "0.001"},
    ]}));
    psm_infra::settings_file::Settings::set(&a.app.paths, &settings).unwrap();
    let definitions: Vec<Definition> = [(W, "Width"), (H, "Height")]
        .into_iter()
        .map(|(key, label)| Definition {
            integration: "shopify".into(),
            key: key.into(),
            label: label.into(),
            core_type: CoreType::Dimension,
            choices: vec![],
            validations: json!({"unit_lengths_dmm": {"CENTIMETERS": 100},
                                "unit_names": {"cm": "CENTIMETERS"}}),
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        })
        .collect();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &definitions))
        .unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    templates.container_add(t.id, None).unwrap();
    let containers: Vec<i64> = templates
        .container_add(t.id, None)
        .unwrap()
        .containers
        .iter()
        .map(|c| c.id)
        .collect();
    let guides = DimensionGuideService::new(a.store());
    guides.dimension_add(TYPE, W).unwrap();
    guides.dimension_add(TYPE, H).unwrap();
    let front = guides
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap()
        .views[0]
        .id;
    let side = guides
        .view_add(TYPE, "Side", Some(containers[1]), None)
        .unwrap()
        .views[1]
        .id;
    for view in [front, side] {
        crate::sheet::fixtures::confirm(&a, view, &[W], &[H]);
    }
    let (item, session) = a
        .items()
        .create_local("UCL-1", "Chair", TYPE, None)
        .unwrap();
    for (key, value) in [(W, "45"), (H, "80")] {
        a.attributes(Some("shopify"))
            .set_value(
                item.id,
                key,
                json!({"value": value, "unit": "CENTIMETERS"}),
                Provenance::Human,
            )
            .unwrap();
    }
    Fx {
        s: Ill {
            a,
            session: session.session.id,
            item: item.id,
            front,
            side,
        },
        template: t.id,
        shots: [containers[0], containers[1]],
        quiet_ms: i64::from(quiet) * 1_000,
    }
}

/// One `illustrate` run of the session: (id, photo, kind, state).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Run {
    pub(crate) id: i64,
    pub(crate) photo: i64,
    pub(crate) kind: String,
    pub(crate) state: String,
}

/// A view's illustration row: (drawing id, state, approved, source photo, reason, WebP).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) drawing_id: Option<i64>,
    pub(crate) state: String,
    pub(crate) approved: bool,
    pub(crate) photo: Option<i64>,
    pub(crate) reason: Option<String>,
    pub(crate) webp: Option<String>,
}

impl Fx {
    pub(crate) fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.s.a.app.paths.db()).unwrap()
    }
    /// One runner turn after `ms`.
    pub(crate) fn turn(&self, ms: i64) {
        self.s.a.clock.advance(ms);
        self.s.a.app.research_tick(self.s.a.clock.now_ms()).unwrap();
    }
    /// "Turns until idle": each turn lets the quiet time pass, queues, starts and runs a run.
    pub(crate) fn idle(&self) {
        for _ in 0..6 {
            self.turn(self.quiet_ms + 100);
        }
    }
    /// The photo `name` shot into container `n` with its adjusted preview.
    pub(crate) fn shoot(&self, n: i64, name: &str) -> i64 {
        self.s.shoot(n, name)
    }
    /// P2 drawn: its styled pass, shot into S2, turns until idle.
    pub(crate) fn side_drawn(&self) -> i64 {
        self.s.styled(SIDE);
        let p2 = self.shoot(2, SIDE);
        self.idle();
        p2
    }
    pub(crate) fn runs(&self) -> Vec<Run> {
        let conn = self.db();
        let mut stmt = conn
            .prepare(
                "SELECT id, settings_snapshot, state FROM research_runs \
                 WHERE session_id=?1 AND trigger='illustrate' ORDER BY id",
            )
            .unwrap();
        stmt.query_map([self.s.session], |r| {
            let snapshot: Option<String> = r.get(1)?;
            let job = snapshot
                .and_then(|s| serde_json::from_str::<Json>(&s).ok())
                .map(|s| s["illustrator"].clone())
                .unwrap_or(Json::Null);
            Ok(Run {
                id: r.get(0)?,
                photo: job["photo_id"].as_i64().unwrap_or(0),
                kind: job["kind"].as_str().unwrap_or_default().to_owned(),
                state: r.get(2)?,
            })
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
    }
    /// The runs after the first `before`.
    pub(crate) fn new_runs(&self, before: usize) -> Vec<Run> {
        self.runs().into_iter().skip(before).collect()
    }
    pub(crate) fn row(&self, view: i64) -> Option<Row> {
        use rusqlite::OptionalExtension;
        self.db()
            .query_row(
                "SELECT drawing_id, state, approved, source_photo_id, reason, webp_sha \
                 FROM illustrations WHERE session_id=?1 AND view_id=?2",
                [self.s.session, view],
                |r| {
                    Ok(Row {
                        drawing_id: r.get(0)?,
                        state: r.get(1)?,
                        approved: r.get(2)?,
                        photo: r.get(3)?,
                        reason: r.get(4)?,
                        webp: r.get(5)?,
                    })
                },
            )
            .optional()
            .unwrap()
    }
    pub(crate) fn card(&self, view: i64) -> IllustrationCard {
        self.s
            .api()
            .list(self.s.session)
            .unwrap()
            .cards
            .into_iter()
            .find(|c| c.view_id == view)
            .expect("the view's card")
    }
    /// Style calls the fake image edit received.
    pub(crate) fn style_calls(&self) -> usize {
        self.s.a.research_fakes().image.requests().len()
    }
    /// A new view of the Original guide on S2.
    pub(crate) fn view_add(&self, name: &str) -> i64 {
        let view = DimensionGuideService::new(self.s.a.store())
            .view_add(TYPE, name, Some(self.shots[1]), None)
            .unwrap()
            .views
            .iter()
            .find(|v| v.name == name)
            .unwrap()
            .id;
        crate::sheet::fixtures::confirm(&self.s.a, view, &[W], &[H]);
        view
    }
    /// The guide-saved note (LN2), as the Settings commands give it.
    pub(crate) fn guide_saved(&self) {
        self.s.api().guide_saved(TYPE);
    }
    /// Writes `patch` over the illustrator settings slot (read live by the engine).
    pub(crate) fn illustrator_set(&self, patch: Json) {
        let paths = &self.s.a.app.paths;
        let mut settings = psm_infra::settings_file::Settings::open(paths).unwrap();
        let mut slot = settings.illustrator.take().unwrap_or_else(|| json!({}));
        for (key, value) in patch.as_object().unwrap() {
            slot[key] = value.clone();
        }
        settings.illustrator = Some(slot);
        psm_infra::settings_file::Settings::set(paths, &settings).unwrap();
    }
    /// P4: another photo's run left `running`, so a turn starts nothing.
    pub(crate) fn hold_runner(&self) {
        let now = self.s.a.clock.now_ms();
        self.db()
            .execute(
                "INSERT INTO research_runs(item_id, session_id, trigger, state, queued_at, \
                 started_at, settings_snapshot) VALUES (?1, ?2, 'illustrate', 'running', ?3, ?3, \
                 '{\"illustrator\":{\"photo_id\":-7,\"kind\":\"draw\",\"note\":null}}')",
                [self.s.item, self.s.session, now],
            )
            .unwrap();
    }
    /// A rule (set) of the template that matches the item (width at least 40 cm; the item's is
    /// 45): the session takes it at its next read. A rule needs a condition to match
    /// (`property_rules::matches`).
    pub(crate) fn matching_rule(&self) -> i64 {
        let rule = self.rules().rule_add(self.template).unwrap()[0].id;
        self.rules()
            .rule_conditions_set(
                rule,
                vec![ConditionInput {
                    key: W.into(),
                    test: TestKind::AtLeast,
                    values: vec!["40".into()],
                    unit: Some("CENTIMETERS".into()),
                }],
            )
            .unwrap();
        rule
    }
    pub(crate) fn rules(&self) -> TemplateRulesService<'_> {
        TemplateRulesService::new(
            self.s.a.store(),
            self.s.a.clock.as_ref(),
            &ImageOpsImpl,
            self.s.a.app.paths.root.join("templates"),
            Some("shopify"),
        )
    }
}

/// `log`'s lines holding every one of `parts`.
pub(crate) fn lines_with(log: &str, parts: &[&str]) -> usize {
    log.lines()
        .filter(|l| parts.iter().all(|p| l.contains(p)))
        .count()
}

/// C1(a)'s setup up to the measured step: P2 drawn, Side approved by hand.
fn side_approved(f: &Fx) -> (i64, i64) {
    let p2 = f.side_drawn();
    let side = f.card(f.s.side);
    assert_eq!(side.state, "to_check", "Side drawn");
    let id = side.illustration_id.unwrap();
    f.s.api().approve(id).unwrap();
    let drawing = f.row(f.s.side).unwrap().drawing_id.expect("Side's drawing");
    (p2, drawing)
}

/// The placing outcome of C1: one `place` run for P2, no style call, the new view on P2's drawing
/// (`to_check`), Side unchanged and still approved, one `view_placed` line.
fn assert_placed(f: &Fx, p2: i64, drawing: i64, view: i64, before: usize, calls: usize, log: &str) {
    let new = f.new_runs(before);
    assert_eq!(new.len(), 1, "{new:?}");
    assert_eq!((new[0].photo, new[0].kind.as_str()), (p2, "place"));
    assert_eq!(f.style_calls(), calls, "no style call");
    let row = f.row(view).expect("the new view's row");
    assert_eq!(
        (row.drawing_id, row.state.as_str(), row.photo),
        (Some(drawing), "to_check", Some(p2))
    );
    let side = f.row(f.s.side).unwrap();
    assert_eq!((side.drawing_id, side.approved), (Some(drawing), true));
    assert_eq!(
        lines_with(
            log,
            &[
                "illustrator.view_placed",
                &format!("view={view} "),
                &format!("photo={p2} ")
            ]
        ),
        1,
        "{log}"
    );
}

#[test]
fn ucl_c1a_a_guide_view_added_on_a_drawn_photo_is_placed() {
    let f = fixture(0);
    let (p2, drawing) = side_approved(&f);
    let (before, calls) = (f.runs().len(), f.style_calls());
    let mut flat = 0;
    let log = logged(|| {
        flat = f.view_add("Side flat");
        f.guide_saved();
        f.idle();
    });
    assert_placed(&f, p2, drawing, flat, before, calls, &log);
}

#[test]
fn ucl_c1b_a_set_view_added_on_a_drawn_photo_is_placed() {
    let f = fixture(0);
    // P9: a rule the session takes at its next read (with a condition the item meets).
    let set = f.matching_rule();
    let (p2, drawing) = side_approved(&f);
    let (before, calls) = (f.runs().len(), f.style_calls());
    let mut flat = 0;
    let log = logged(|| {
        flat = DimensionGuideService::new(f.s.a.store())
            .set_view_add(set, "Side flat", Some(f.shots[1]), None)
            .unwrap()
            .guide
            .views
            .iter()
            .find(|v| v.name == "Side flat")
            .unwrap()
            .id;
        crate::sheet::fixtures::confirm_in_set(&f.s.a, set, flat, &[W], &[H]);
        f.guide_saved();
        f.idle();
    });
    assert_placed(&f, p2, drawing, flat, before, calls, &log);
}

#[test]
fn ucl_c2_a_view_added_on_a_failed_photo_shows_the_failure() {
    let f = fixture(0);
    f.s.a
        .secrets
        .delete(psm_research::service::MODEL_ACCOUNT)
        .unwrap();
    f.s.styled(SIDE);
    let p2 = f.shoot(2, SIDE);
    f.idle();
    let runs = f.runs();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].state, "failed", "{runs:?}");
    let failed_run = runs[0].id;
    let mut flat = 0;
    let log = logged(|| {
        flat = f.view_add("Side flat");
        f.guide_saved();
        f.idle();
    });
    assert_eq!(f.runs().len(), 1, "no run added");
    let row = f.row(flat).expect("the new view's failed row");
    assert_eq!(
        row,
        Row {
            drawing_id: None,
            state: "failed".into(),
            approved: false,
            photo: Some(p2),
            reason: Some("No AI key is set".into()),
            webp: None,
        }
    );
    assert_eq!(
        lines_with(
            &log,
            &[
                "illustrator.view_failed",
                &format!("view={flat} "),
                &format!("photo={p2} "),
                &format!("run={failed_run}")
            ]
        ),
        1,
        "{log}"
    );
    for _ in 0..3 {
        f.s.api().noted(f.s.session);
        f.turn(100);
    }
    assert_eq!(f.runs().len(), 1, "nothing retries it");
    let id = f.card(flat).illustration_id.expect("its id");
    f.s.api().redraw(id).unwrap();
    let new = f.new_runs(1);
    assert_eq!(new.len(), 1);
    assert_eq!((new[0].photo, new[0].kind.as_str()), (p2, "draw"));
}

#[test]
fn ucl_c3_a_rule_view_gets_the_dropped_photos_drawing() {
    let f = fixture(0);
    f.s.styled(FRONT);
    let p1 = f.shoot(1, FRONT);
    f.idle();
    let drawing = f.row(f.s.front).unwrap().drawing_id.expect("P1 drawn");
    let (before, calls) = (f.runs().len(), f.style_calls());
    // A rule R matching the item with an added shot R1 and its view "Seat".
    let rule = f.matching_rule();
    let r1 = f.rules().rule_shot_add(rule, None).unwrap()[0]
        .shots
        .iter()
        .find(|s| s.mark == ShotMark::Added)
        .unwrap()
        .container
        .id;
    let seat = DimensionGuideService::new(f.s.a.store())
        .set_view_add(rule, "Seat", Some(r1), None)
        .unwrap()
        .guide
        .views
        .iter()
        .find(|v| v.name == "Seat")
        .unwrap()
        .id;
    crate::sheet::fixtures::confirm_in_set(&f.s.a, rule, seat, &[W], &[H]);
    // The session takes R on its next read; P1 dropped into R1.
    let n = session_view(f.s.a.store(), f.s.session)
        .unwrap()
        .containers
        .iter()
        .find(|c| c.id == r1)
        .expect("R1 in the session's template")
        .final_no;
    let hand = HandAction {
        store: f.s.a.store(),
        clock: f.s.a.clock.as_ref(),
        events: f.s.a.app.events.as_ref(),
        history: f.s.a.app.history.as_ref(),
        shots: f.s.a.app.camera_runtime.current_shots(),
    };
    drop_on_container(&hand, p1, n).unwrap();
    f.idle();
    let new = f.new_runs(before);
    assert_eq!(new.len(), 1, "{new:?}");
    assert_eq!((new[0].photo, new[0].kind.as_str()), (p1, "place"));
    assert_eq!(f.style_calls(), calls, "no style call");
    let row = f.row(seat).expect("Seat's row");
    assert_eq!((row.drawing_id, row.photo), (Some(drawing), Some(p1)));
}

#[test]
fn ucl_c4a_automatic_drawing_off_queues_nothing() {
    let f = fixture(0);
    side_approved(&f);
    f.illustrator_set(json!({"auto": false}));
    let before = f.runs().len();
    let flat = f.view_add("Side flat");
    f.guide_saved();
    f.idle();
    assert_eq!(f.new_runs(before), vec![], "no run queued");
    assert_eq!(f.card(flat).state, "ready");
}

#[test]
fn ucl_c4b_a_published_session_queues_nothing() {
    let f = fixture(0);
    side_approved(&f);
    f.db()
        .execute(
            "UPDATE sessions SET published_at=?1 WHERE id=?2",
            [f.s.a.clock.now_ms(), f.s.session],
        )
        .unwrap();
    let before = f.runs().len();
    let mut flat = 0;
    let log = logged(|| {
        flat = f.view_add("Side flat");
        f.guide_saved();
        f.idle();
    });
    assert_eq!(f.new_runs(before), vec![], "no run queued");
    assert_eq!(
        lines_with(
            &log,
            &[&format!(
                "illustrator.skipped session={} reason=published",
                f.s.session
            )]
        ),
        1,
        "{log}"
    );
    assert_eq!(f.card(flat).state, "ready");
}

#[test]
fn ucl_c4c_the_quiet_time_holds_the_placing_run() {
    let f = fixture(30);
    let (p2, _) = side_approved(&f);
    let before = f.runs().len();
    f.view_add("Side flat");
    f.guide_saved();
    f.turn(0);
    f.turn(29_000);
    assert_eq!(f.new_runs(before), vec![], "nothing before 30 s");
    f.turn(2_000);
    let new = f.new_runs(before);
    assert_eq!(new.len(), 1, "{new:?}");
    assert_eq!((new[0].photo, new[0].kind.as_str()), (p2, "place"));
}

#[test]
fn ucl_c4d_a_cancelled_placing_run_is_not_queued_again() {
    let f = fixture(0);
    let (p2, _) = side_approved(&f);
    f.hold_runner();
    let before = f.runs().len();
    let flat = f.view_add("Side flat");
    f.guide_saved();
    f.turn(100);
    let new = f.new_runs(before);
    assert_eq!(new.len(), 1, "{new:?}");
    assert_eq!(
        (new[0].photo, new[0].kind.as_str(), new[0].state.as_str()),
        (p2, "place", "queued")
    );
    f.s.api().cancel_source(f.s.session, p2).unwrap();
    for _ in 0..3 {
        f.s.api().noted(f.s.session);
        f.turn(100);
    }
    let after: Vec<Run> = f
        .new_runs(before)
        .into_iter()
        .filter(|r| r.photo == p2)
        .collect();
    assert_eq!(after.len(), 1, "no further run for P2: {after:?}");
    assert_eq!(after[0].state, "cancelled");
    assert_eq!(f.card(flat).state, "ready");
}

#[test]
fn ucl_c5_the_first_scan_after_a_reopen_places_a_waiting_view() {
    let mut f = fixture(0);
    let (p2, drawing) = side_approved(&f);
    // The 12-17 state: the view added with no note and no turn.
    let flat = f.view_add("Side flat");
    let before = f.runs().len();
    f.s.a.kill_and_restart().unwrap();
    f.turn(100);
    let new = f.new_runs(before);
    assert_eq!(new.len(), 1, "{new:?}");
    assert_eq!((new[0].photo, new[0].kind.as_str()), (p2, "place"));
    f.idle();
    let row = f.row(flat).expect("Side flat's row");
    assert_eq!((row.drawing_id, row.photo), (Some(drawing), Some(p2)));
}

#[test]
fn ucl_c7_a_photo_whose_draw_was_cancelled_waits_for_draw() {
    let f = fixture(0);
    f.hold_runner();
    f.s.styled(SIDE);
    let p2 = f.shoot(2, SIDE);
    f.turn(100);
    let queued = f.runs();
    assert_eq!(queued.len(), 2, "the hold and P2's draw: {queued:?}");
    f.s.api().cancel_source(f.s.session, p2).unwrap();
    let before = f.runs().len();
    let flat = f.view_add("Side flat");
    f.guide_saved();
    for _ in 0..3 {
        f.turn(100);
    }
    assert_eq!(f.new_runs(before), vec![], "no run queued");
    assert_eq!(f.card(flat).state, "ready");
    f.s.api().draw(f.s.session, flat).unwrap();
    let new = f.new_runs(before);
    assert_eq!(new.len(), 1, "{new:?}");
    assert_eq!((new[0].photo, new[0].kind.as_str()), (p2, "draw"));
}
