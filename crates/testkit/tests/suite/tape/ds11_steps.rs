//! DS11 (book 10I MC-MT17, MC-MT18): the measuring list by field. What the sets depend on comes
//! first, the set is chosen again after every value, a step is addressed by its attribute key, and
//! no reading lands in a field the photographer did not mean.
use super::{definition, put, stored};
use psm_core::{
    domain::{
        attribute::CoreType,
        dimension_guide::GuideEntity,
        measuring::{NoticeCode, PhaseName, Position, RunView, View},
        property_rule::TestKind,
    },
    services::{
        dimension_guide::DimensionGuideService,
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::{TestApp, phone::TestPhone, tape::TestTape};
use serde_json::{Value as Json, json};

/// One set of the fixture: its number conditions, the guide fields it leaves out and adds.
#[derive(Default)]
struct Set<'a> {
    when: &'a [(&'a str, TestKind, &'a str)],
    without: &'a [&'a str],
    adds: &'a [&'a str],
}

/// The usual set: in use when Width is greater than 180.
fn wide<'a>(without: &'a [&'a str], adds: &'a [&'a str]) -> Set<'a> {
    Set {
        when: &[("width", TestKind::GreaterThan, "180")],
        without,
        adds,
    }
}

struct Rig {
    a: TestApp,
    t: TestTape,
    session: i64,
    item: i64,
    /// The sets' ids, in the order given.
    sets: Vec<i64>,
    id: u64,
}

impl Rig {
    /// A `table` whose guide is `guide` (in this order), with `sets`; the values stored first, then
    /// the run opened on Dimensions.
    fn new(guide: &[&str], sets: &[Set<'_>], values: &[(&str, Json)]) -> Self {
        Self::after(guide, sets, values, |_, _| {})
    }

    /// [`Self::new`] with one more change (given the sets' ids) before the run opens. The sets'
    /// own additions are made before the Original's guide, so a set may also define a field that
    /// the Original has.
    fn after(
        guide: &[&str],
        sets: &[Set<'_>],
        values: &[(&str, Json)],
        change: impl FnOnce(&TestApp, &[i64]),
    ) -> Self {
        let a = TestApp::new().unwrap();
        let mut defs: Vec<_> = [
            ("width", "Width"),
            ("depth", "Depth"),
            ("height", "Height"),
            ("seat", "Seat"),
            ("arm", "Arm"),
        ]
        .into_iter()
        .map(|(key, label)| definition(key, label, CoreType::Decimal))
        .collect();
        defs.push(definition("leaves", "Leaves", CoreType::DecimalList));
        defs.push(definition("leaf_count", "Leaf count", CoreType::Integer));
        defs.push(definition("material", "Material", CoreType::Text));
        a.attributes(Some("shopify"))
            .import_definitions("shopify", defs)
            .unwrap();
        let ids = Self::make_sets(&a, sets);
        let service = DimensionGuideService::new(a.store());
        for (set, id) in sets.iter().zip(&ids) {
            for key in set.adds {
                service.set_dimension_add(*id, key).unwrap();
            }
        }
        for key in guide {
            service.dimension_add("table", key).unwrap();
        }
        let original = service.get("table").unwrap().dimensions;
        for (set, id) in sets.iter().zip(&ids) {
            for key in set.without {
                let dimension = original.iter().find(|d| d.attribute_key == *key).unwrap();
                service
                    .set_leave_out(*id, GuideEntity::Dimension, dimension.id)
                    .unwrap();
            }
        }
        change(&a, &ids);
        let (item, session) = a
            .items()
            .create_local("T-1", "Table", "table", None)
            .unwrap();
        for (key, value) in values {
            put(&a, item.id, key, value.clone());
        }
        let session = session.session.id;
        a.store().set_active_session_id(Some(session)).unwrap();
        let t = TestTape::start(&a);
        let id = t
            .runtime
            .open(View::Mac, session)
            .unwrap()
            .run
            .unwrap()
            .run_id;
        t.runtime.continue_to_dimensions(id).unwrap();
        Self {
            a,
            t,
            session,
            item: item.id,
            sets: ids,
            id,
        }
    }

    fn make_sets(a: &TestApp, sets: &[Set<'_>]) -> Vec<i64> {
        let dir = a.app.paths.root.join("templates");
        let templates =
            TemplatesService::new(a.store(), a.clock.as_ref(), &ImageOpsImpl, dir.clone());
        let template = templates.create("table").unwrap();
        let template = templates.container_add(template.id, None).unwrap();
        let rules = TemplateRulesService::new(
            a.store(),
            a.clock.as_ref(),
            &ImageOpsImpl,
            dir,
            Some("shopify"),
        );
        sets.iter()
            .map(|set| {
                let id = rules.rule_add(template.id).unwrap().last().unwrap().id;
                let conditions = set
                    .when
                    .iter()
                    .map(|(key, test, value)| ConditionInput {
                        key: (*key).into(),
                        test: *test,
                        values: vec![(*value).into()],
                        unit: None,
                    })
                    .collect();
                rules.rule_conditions_set(id, conditions).unwrap();
                id
            })
            .collect()
    }

    fn run(&self) -> RunView {
        self.t.runtime.snapshot().run.unwrap()
    }
    fn choose(&self, key: &str) -> RunView {
        let answer = self.t.runtime.choose(self.id, key, None).unwrap();
        answer.run.unwrap()
    }
    fn wait(&mut self, ms: i64) {
        self.a.clock.advance(ms);
        self.t.wake();
    }
    /// A value written by the product form's own path (the write and its notice), then the run's
    /// worker takes what it was told. Nothing is announced by the test.
    fn form(&mut self, key: &str, value: Json) {
        put(&self.a, self.item, key, value);
        self.handles().kept.item_changed(self.item);
        self.t.pump();
    }
    fn handles(&self) -> psm_integrations::AppHandles {
        let mut handles = self.a.app.handles();
        handles.settings.integration = Some(json!({"kind": "shopify"}));
        handles
    }
    fn value(&self, key: &str) -> Option<Json> {
        stored(&self.a, self.item, key)
    }
    fn undo_label(&self) -> Option<String> {
        self.a.history().state(self.session).undo
    }
}

fn keys(run: &RunView) -> Vec<&str> {
    run.steps.iter().map(|s| s.key.as_str()).collect()
}
fn at(key: &str) -> Option<Position> {
    Some(Position {
        key: key.into(),
        entry: None,
    })
}
fn stands(run: &RunView) -> (Option<PhaseName>, Option<Position>) {
    (run.phase, run.position.clone())
}

#[test]
fn ds11_c1_one_step_per_field_also_for_a_condition_the_set_in_use_leaves_out() {
    // In use at 200: the wide set, which leaves Depth out. The deep set defines Width too.
    let deep = Set {
        when: &[("depth", TestKind::GreaterThan, "90")],
        adds: &["width"],
        ..Set::default()
    };
    let r = Rig::after(
        &["width", "depth", "height"],
        &[wide(&["depth"], &[]), deep],
        &[("width", json!("200"))],
        |a, _| {
            // Both fields have a line on the first view.
            let guide = DimensionGuideService::new(a.store());
            let container = guide_container(a);
            let view = guide
                .view_add("table", "Front", Some(container), None)
                .unwrap();
            let view_id = view.views[0].id;
            for dimension in &view.dimensions {
                let has_line = view.lines.iter().any(|l| l.dimension_id == dimension.id);
                if !has_line {
                    let _ = guide.line_add(view_id, dimension.id);
                }
            }
        },
    );
    let run = r.run();
    assert_eq!(run.rule_id, Some(r.sets[0]));
    assert_eq!(keys(&run), vec!["width", "depth", "height"]);
    let original = DimensionGuideService::new(r.a.store())
        .get("table")
        .unwrap()
        .dimensions;
    // Width as the effective guide defines it (the Original's), highlighted on its line.
    assert_eq!(run.steps[0].dimension_id, original[0].id);
    assert!(run.steps[0].drawing.is_some());
    // Depth, which the set in use leaves out, can be measured but has no highlight.
    assert!(run.steps[1].available);
    assert_eq!(run.steps[1].dimension_id, original[1].id);
    assert_eq!(run.steps[1].drawing, None);
    assert_eq!(
        run.steps.iter().map(|s| s.chooses_set).collect::<Vec<_>>(),
        vec![true, true, false]
    );
}

fn guide_container(a: &TestApp) -> i64 {
    psm_core::ports::store::Store::template_get(a.store(), "table")
        .unwrap()
        .unwrap()
        .containers[0]
        .id
}

#[test]
fn ds11_c2_what_the_sets_depend_on_comes_first_in_the_guides_order() {
    let sets = [
        Set {
            when: &[("depth", TestKind::GreaterThan, "90")],
            ..Set::default()
        },
        Set {
            when: &[
                ("arm", TestKind::GreaterThan, "10"),
                ("width", TestKind::GreaterThan, "180"),
            ],
            adds: &["arm"],
            ..Set::default()
        },
    ];
    let r = Rig::new(&["height", "width", "seat", "depth"], &sets, &[]);
    let run = r.run();
    assert_eq!(keys(&run), vec!["width", "depth", "arm", "height", "seat"]);
    assert_eq!(
        run.steps.iter().map(|s| s.index).collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 4]
    );
    assert_eq!(stands(&run), (Some(PhaseName::Ready), at("width")));
}

/// A paired phone's action; its status and answer.
fn post(phone: &TestPhone, token: &str, action: &str, body: Json) -> (u16, Json) {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                rt.block_on(async {
                    let answer = reqwest::Client::new()
                        .post(phone.url(&format!("/api/phone/v1/measuring/{action}")))
                        .bearer_auth(token)
                        .json(&body)
                        .send()
                        .await
                        .unwrap();
                    (answer.status().as_u16(), answer.json().await.unwrap())
                })
            })
            .join()
            .unwrap()
    })
}

fn phone_on(r: &Rig) -> (TestPhone, String) {
    let phone = TestPhone::start(&r.a);
    phone.server.set_measuring(r.t.runtime.clone());
    let token = phone.pair(&r.a);
    (phone, token)
}

#[test]
fn ds11_c3a_actions_name_their_field_and_a_kept_count_stays_with_it() {
    // Leaves has no count field, so its count is the run's own answer.
    let r = Rig::new(
        &["width", "height", "leaves"],
        &[wide(&["leaves"], &["seat"])],
        &[],
    );
    let (phone, token) = phone_on(&r);
    let same = |(status, answer): (u16, Json)| {
        assert_eq!(status, 200, "{answer}");
        assert_eq!(answer["measuring"], json!(r.t.runtime.snapshot()));
    };
    same(post(
        &phone,
        &token,
        "choose",
        json!({"run_id": r.id, "key": "leaves"}),
    ));
    assert_eq!(
        stands(&r.run()),
        (Some(PhaseName::AskingCount), at("leaves"))
    );
    same(post(
        &phone,
        &token,
        "count",
        json!({"run_id": r.id, "key": "leaves", "count": 2}),
    ));
    same(post(
        &phone,
        &token,
        "type",
        json!({"run_id": r.id, "key": "height", "text": "75"}),
    ));
    assert_eq!(r.value("height"), Some(json!("75")));
    // The Mac's own calls: 200 hides Leaves (and adds Seat), 100 brings it back with its count.
    let wide_run =
        r.t.runtime
            .type_value(r.id, "width", None, "200")
            .unwrap()
            .run
            .unwrap();
    assert_eq!(keys(&wide_run), vec!["width", "height", "seat"]);
    let back =
        r.t.runtime
            .type_value(r.id, "width", None, "100")
            .unwrap()
            .run
            .unwrap();
    assert_eq!(keys(&back), vec!["width", "height", "leaves"]);
    assert_eq!(back.steps[2].count, Some(2));
    let leaves = r.choose("leaves");
    assert_eq!(leaves.phase, Some(PhaseName::Ready));
    assert_eq!(leaves.position.unwrap().entry, Some(1));
}

/// Leaves counted by the field Leaf count, which a set asks for: over 2 the set leaves Leaves out.
fn folding() -> Rig {
    let folding = Set {
        when: &[("leaf_count", TestKind::GreaterThan, "2")],
        without: &["leaves"],
        ..Set::default()
    };
    let r = Rig::after(
        &["width", "leaves", "height"],
        &[folding],
        &[("width", json!("100"))],
        |a, _| {
            let guide = DimensionGuideService::new(a.store());
            let list = guide.get("table").unwrap().dimensions[1].id;
            guide
                .dimension_count_field(list, Some("leaf_count"), Some("shopify"))
                .unwrap();
        },
    );
    let asking = r.choose("leaves");
    assert_eq!(asking.phase, Some(PhaseName::AskingCount));
    assert!(
        asking
            .steps
            .iter()
            .any(|s| s.key == "leaves" && s.chooses_set)
    );
    r
}

#[test]
fn ds11_c3b_a_count_that_leaves_its_own_step_out_goes_on_from_its_place() {
    let r = folding();
    let run =
        r.t.runtime
            .answer_count(r.id, "leaves", 3)
            .unwrap()
            .run
            .unwrap();
    assert_eq!(r.value("leaf_count"), Some(json!(3)));
    assert_eq!(keys(&run), vec!["width", "height"]);
    assert_eq!(stands(&run), (Some(PhaseName::Ready), at("height")));
}

#[test]
fn ds11_c3b_a_count_that_keeps_its_step_opens_the_first_missing_entry() {
    let r = folding();
    let run =
        r.t.runtime
            .answer_count(r.id, "leaves", 2)
            .unwrap()
            .run
            .unwrap();
    assert_eq!(r.value("leaf_count"), Some(json!(2)));
    let first = Position {
        key: "leaves".into(),
        entry: Some(1),
    };
    assert_eq!(stands(&run), (Some(PhaseName::Ready), Some(first)));
}

#[test]
fn ds11_c4_a_field_that_is_not_listed_is_refused_and_nothing_is_written() {
    let r = Rig::new(&["width", "height"], &[], &[]);
    let (phone, token) = phone_on(&r);
    let undo = r.undo_label();
    let before = r.t.runtime.snapshot();
    let mac = [
        r.t.runtime.choose(r.id, "seat", None),
        r.t.runtime.type_value(r.id, "seat", None, "40"),
        r.t.runtime.answer_count(r.id, "seat", 2),
    ];
    for answer in mac {
        assert_eq!(answer.unwrap_err().code(), "step_gone");
    }
    // The phone: a field that is not listed, and an old page's message with only the number.
    for (action, body) in [
        ("choose", json!({"run_id": r.id, "key": "seat"})),
        ("choose", json!({"run_id": r.id, "step": 1})),
        ("type", json!({"run_id": r.id, "key": "seat", "text": "40"})),
        ("type", json!({"run_id": r.id, "step": 1, "text": "40"})),
        ("count", json!({"run_id": r.id, "step": 1, "count": 2})),
    ] {
        let (status, answer) = post(&phone, &token, action, body.clone());
        assert_eq!(
            (status, answer["error"]["code"].as_str()),
            (409, Some("step_gone")),
            "{action} {body}"
        );
    }
    assert_eq!(r.t.runtime.snapshot(), before);
    for key in ["width", "height", "seat"] {
        assert_eq!(r.value(key), None, "{key}");
    }
    assert_eq!(r.undo_label(), undo);
}

#[test]
fn ds11_c5a_a_reading_changes_the_list_the_rule_and_the_drawings_together() {
    let mut r = Rig::new(
        &["width", "depth", "height"],
        &[wide(&["height"], &["seat"])],
        &[("height", json!("75"))],
    );
    let before = r.run();
    assert_eq!((before.rule_id, before.drawings_rev), (None, 0));
    let sent = snapshots(&r).len();
    r.t.press(1, 1_820_000);
    let run = r.run();
    assert_eq!(keys(&run), vec!["width", "depth", "seat"]);
    assert_eq!(run.rule_id, Some(r.sets[0]));
    assert_eq!(run.drawings_rev, 1);
    // Depth is still what comes next, so Width stays in its review pause.
    assert_eq!(stands(&run), (Some(PhaseName::Reviewing), at("width")));
    assert_eq!(run.steps[0].value.as_deref(), Some("182"));
    assert_eq!(r.value("height"), Some(json!("75")));
    // One message carried all of it.
    let all = snapshots(&r);
    assert_eq!(all.len(), sent + 1);
    assert_eq!(all.last().unwrap().run.as_ref(), Some(&run));
}

fn snapshots(r: &Rig) -> Vec<psm_core::domain::measuring::MeasuringSnapshot> {
    r.t.events()
        .into_iter()
        .filter_map(|e| match e {
            psm_core::events::AppEvent::MeasuringChanged { snapshot } => Some(*snapshot),
            _ => None,
        })
        .collect()
}

#[test]
fn ds11_c5b_a_property_that_changes_the_set_shows_on_the_properties_page() {
    // DS12 (10I MC-MT16): a dimension is no property any more, so the set asks for the material.
    let oak = Set {
        when: &[("material", TestKind::AnyOf, "oak")],
        ..wide(&["height"], &["seat"])
    };
    let r = Rig::new(&["width", "height"], &[oak], &[("width", json!("200"))]);
    r.t.runtime.back_to_properties(r.id).unwrap();
    assert_eq!(r.run().drawings_rev, 0);
    r.t.runtime
        .field_set(r.id, "material", Some(json!("oak")))
        .unwrap();
    let run = r.run();
    assert_eq!(keys(&run), vec!["width", "seat"]);
    assert_eq!((run.rule_id, run.drawings_rev), (Some(r.sets[0]), 1));
    // Continue without a change is not another set of drawings.
    let run =
        r.t.runtime
            .continue_to_dimensions(r.id)
            .unwrap()
            .run
            .unwrap();
    assert_eq!(run.drawings_rev, 1);
    assert_eq!(stands(&run), (Some(PhaseName::Ready), at("seat")));
}

#[test]
fn ds11_c6a_a_step_that_joined_above_is_visited_last_and_a_skipped_one_is_not() {
    let mut r = Rig::new(
        &["width", "height", "seat", "depth"],
        &[wide(&["height"], &[])],
        &[("width", json!("182"))],
    );
    assert_eq!(keys(&r.run()), vec!["width", "seat", "depth"]);
    // Seat is skipped on purpose; then the form's 170 brings Height in above the run.
    r.choose("depth");
    r.form("width", json!("170"));
    let run = r.run();
    assert_eq!(keys(&run), vec!["width", "height", "seat", "depth"]);
    assert_eq!(stands(&run), (Some(PhaseName::Ready), at("depth")));
    r.t.press(1, 800_000);
    r.wait(500);
    assert_eq!(stands(&r.run()), (Some(PhaseName::Ready), at("height")));
    r.t.press(2, 750_000);
    r.wait(500);
    assert_eq!(stands(&r.run()), (Some(PhaseName::AtDone), None));
    assert_eq!(r.value("height"), Some(json!("75")));
    assert_eq!(r.value("seat"), None);
}

#[test]
fn ds11_c6b_a_step_still_ahead_that_moves_above_is_visited() {
    // Width and Depth choose the set; the wide set leaves Width out, so Depth comes before it.
    let deep = Set {
        when: &[("depth", TestKind::GreaterThan, "90")],
        ..Set::default()
    };
    let mut r = Rig::new(&["width", "depth"], &[wide(&["width"], &[]), deep], &[]);
    assert_eq!(keys(&r.run()), vec!["width", "depth"]);
    r.t.press(1, 1_820_000);
    assert_eq!(keys(&r.run()), vec!["depth", "width"]);
    r.wait(500);
    assert_eq!(stands(&r.run()), (Some(PhaseName::Ready), at("depth")));
}

#[test]
fn ds11_c6c_when_the_current_step_leaves_the_run_goes_on_from_its_place() {
    let mut r = Rig::new(
        &["width", "height", "seat", "depth"],
        &[wide(&["height"], &[])],
        &[("width", json!("170"))],
    );
    assert_eq!(stands(&r.run()), (Some(PhaseName::Ready), at("height")));
    r.form("width", json!("182"));
    let run = r.run();
    assert_eq!(keys(&run), vec!["width", "seat", "depth"]);
    assert_eq!(stands(&run), (Some(PhaseName::Ready), at("seat")));
    // The press meant for Height is not written into Seat.
    r.a.clock.advance(100);
    r.t.press(1, 750_000);
    assert_eq!(r.value("seat"), None);
    assert_eq!(r.run().notice.unwrap().code, NoticeCode::StepsChanged);
}

#[test]
fn ds11_c7a_a_quick_press_right_after_the_list_changed_writes_nothing() {
    let mut r = Rig::new(&["width", "depth", "seat"], &[wide(&["depth"], &[])], &[]);
    r.t.press(1, 1_820_000);
    // Depth was next and is gone.
    assert_eq!(stands(&r.run()), (Some(PhaseName::Ready), at("seat")));
    assert_eq!(r.run().notice, None);
    r.wait(300);
    r.t.press(2, 450_000);
    let run = r.run();
    let notice = run.notice.clone().unwrap();
    assert_eq!(notice.code, NoticeCode::StepsChanged);
    assert_eq!(notice.text, "The list changed — press again");
    assert_eq!(stands(&run), (Some(PhaseName::Ready), at("seat")));
    assert_eq!((r.value("seat"), r.value("depth")), (None, None));
    assert_eq!(r.value("width"), Some(json!("182")));
    r.wait(300);
    r.t.press(3, 460_000);
    assert_eq!(r.value("seat"), Some(json!("46")));
    assert_eq!(r.value("depth"), None);
}

#[test]
fn ds11_c7b_an_added_step_that_is_the_only_one_left_waits_half_a_second_too() {
    let mut r = Rig::new(
        &["width", "depth"],
        &[wide(&[], &["seat"])],
        &[("depth", json!("80"))],
    );
    r.t.press(1, 1_820_000);
    assert_eq!(stands(&r.run()), (Some(PhaseName::Ready), at("seat")));
    r.a.clock.advance(499);
    r.t.press(2, 450_000);
    assert_eq!(r.value("seat"), None);
    // At exactly 500 ms the press counts; the ignored one did not make it wait longer.
    r.a.clock.advance(1);
    r.t.press(3, 460_000);
    assert_eq!(r.value("seat"), Some(json!("46")));
}

#[test]
fn ds11_c7c_with_the_same_next_step_a_quick_second_press_is_used() {
    let mut r = Rig::new(
        &["width", "depth", "height"],
        &[wide(&["height"], &[])],
        &[],
    );
    r.t.press(1, 1_820_000);
    r.a.clock.advance(300);
    r.t.press(2, 800_000);
    assert_eq!(keys(&r.run()), vec!["width", "depth"]);
    assert_eq!(r.value("width"), Some(json!("182")));
    assert_eq!(r.value("depth"), Some(json!("80")));
}

#[test]
fn ds11_c8_start_over_clears_what_is_listed_as_one_step() {
    let mut r = Rig::new(
        &["width", "depth", "height"],
        &[wide(&["height"], &[])],
        &[
            ("width", json!("182")),
            ("depth", json!("80")),
            ("height", json!("75")),
        ],
    );
    assert_eq!(keys(&r.run()), vec!["width", "depth"]);
    let run = r.t.runtime.start_over(r.id).unwrap().run.unwrap();
    assert_eq!((r.value("width"), r.value("depth")), (None, None));
    assert_eq!(r.value("height"), Some(json!("75")));
    assert_eq!(r.undo_label().as_deref(), Some("Start over"));
    // Without a width the type's own guide is in use again; the run starts at its first empty step.
    assert_eq!(keys(&run), vec!["width", "depth", "height"]);
    assert_eq!(stands(&run), (Some(PhaseName::Ready), at("width")));
    assert_eq!(run.drawings_rev, 1);
    // One undo brings all back and moves nothing.
    r.a.history().undo(r.session).unwrap();
    r.t.pump();
    let run = r.run();
    assert_eq!(r.value("width"), Some(json!("182")));
    assert_eq!(r.value("depth"), Some(json!("80")));
    assert_eq!(keys(&run), vec!["width", "depth"]);
    assert_eq!(run.drawings_rev, 2);
    assert_eq!(stands(&run), (Some(PhaseName::Ready), at("width")));
    // What is left to undo is the value entered before the run.
    assert_eq!(r.undo_label().as_deref(), Some("Edit Height"));
}
