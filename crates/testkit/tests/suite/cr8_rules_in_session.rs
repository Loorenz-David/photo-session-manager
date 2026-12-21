//! CR8·U3 — the rule in use for a session (book 10G §11 rules 3–5; `master_plan_corrections.md` §5
//! RU): rows CR8·C16–C22. Fixtures as `cr8_template_rules.rs` (the plan's "Shared for all units"):
//! `table` (A "Front", B "Side" Square zoom 30, C "Detail"; shooting A, B, C), `r2` (rule
//! "Extensions is 2": B zoom 10, an added split shot T after A in final order and after C in
//! shooting order: final A1 T2 B3 C4, shooting A1 B2 C3 T4), `chair` (K1, K2; rule "Quantity
//! 7–12": K1 zoom 20). A 6000 × 4000 photo in B under the type is {4/15, 0.15, 7/15, 0.7}, under
//! r2 {0.2, 0.05, 0.6, 0.9}; in T (split, zoom 0) {0, 0.125, 1, 0.75}.
use psm_core::{
    domain::{
        attribute::{AiConfidence, AttributeGroup, CoreType, Definition, Provenance},
        composition::{
            CompositionKind, EditorGeometry, Fingerprint, Frame, FrameSource, Rect, Shape,
        },
        photo::{Classification as C, Photo},
        property_rule::TestKind,
        template::{
            Container, FramePosition, OrderKind, Presets, ShotMark, Template, TemplateView,
        },
    },
    events::AppEvent,
    mechanisms::template::RULE_SHOT_ID_BASE,
    ports::clock::Clock,
    services::{
        current_shot::Current,
        phone_view::phone_view,
        template_placement::{self, HandAction, back_to_template, shift_back},
        template_rules::{ConditionInput, ShotChangeInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::TestApp;
use serde_json::{Value, json};
use std::{
    io::Write,
    sync::{Arc, Mutex},
};

const SHOP: &str = "shopify";

fn app() -> TestApp {
    TestApp::with_camera().unwrap()
}
fn templates(a: &TestApp) -> TemplatesService<'_> {
    TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    )
}
fn rules(a: &TestApp) -> TemplateRulesService<'_> {
    TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some(SHOP),
    )
}
fn def(key: &str, label: &str, kind: CoreType, choices: &[&str]) -> Definition {
    Definition {
        integration: SHOP.into(),
        key: key.into(),
        label: label.into(),
        core_type: kind,
        choices: choices.iter().map(|c| (*c).to_owned()).collect(),
        validations: if kind == CoreType::Dimension {
            json!({"units": ["CENTIMETERS", "MILLIMETERS"], "unit_names": {"cm": "CENTIMETERS", "mm": "MILLIMETERS"}})
        } else {
            json!({})
        },
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    }
}
fn shop(a: &TestApp) {
    a.attributes(Some(SHOP))
        .import_definitions(
            SHOP,
            vec![
                def("custom.extensions", "Extensions", CoreType::Integer, &[]),
                def(
                    "custom.table_shape",
                    "Shape",
                    CoreType::Choice,
                    &["Round", "Square", "Oval"],
                ),
                def("custom.quantity", "Quantity", CoreType::Integer, &[]),
                def("custom.width", "Width", CoreType::Dimension, &[]),
                def("custom.folding", "Folding", CoreType::Boolean, &[]),
                def("custom.notes", "Notes", CoreType::Textarea, &[]),
            ],
        )
        .unwrap();
}
fn presets(split: bool, shape: Option<Shape>, zoom: u8) -> Presets {
    Presets {
        split,
        shape,
        zoom,
        frame_position: FramePosition::CENTRE,
        look: None,
        cleanup: None,
    }
}
fn table(a: &TestApp) -> Template {
    let s = templates(a);
    let t = s.create("Table").unwrap();
    for _ in 0..3 {
        s.container_add(t.id, None).unwrap();
    }
    let t = s.get("Table").unwrap().unwrap();
    for (c, name) in t.containers.iter().zip(["Front", "Side", "Detail"]) {
        s.container_label_set(c.id, name, "").unwrap();
    }
    s.container_presets_set(t.containers[1].id, presets(false, Some(Shape::Square), 30))
        .unwrap()
}
fn abc(t: &Template) -> (i64, i64, i64) {
    (t.containers[0].id, t.containers[1].id, t.containers[2].id)
}
fn cond(key: &str, test: TestKind, values: &[&str]) -> ConditionInput {
    ConditionInput {
        key: format!("custom.{key}"),
        test,
        values: values.iter().map(|v| (*v).to_owned()).collect(),
        unit: None,
    }
}
fn keep(presets: Presets) -> ShotChangeInput {
    ShotChangeInput {
        left_out: false,
        presets,
    }
}
/// A rule on `t` with `conditions` and nothing else; its id.
fn rule(a: &TestApp, t: &Template, conditions: Vec<ConditionInput>) -> i64 {
    let r = rules(a).rule_add(t.id).unwrap().last().unwrap().id;
    rules(a).rule_conditions_set(r, conditions).unwrap();
    r
}
/// The rule "Extensions is 2" (`r2`); (rule id, T's id).
fn r2(a: &TestApp, t: &Template) -> (i64, i64) {
    let (ca, cb, cc) = abc(t);
    let s = rules(a);
    let r = rule(a, t, vec![cond("extensions", TestKind::Is, &["2"])]);
    s.rule_shot_set(
        r,
        cb,
        keep(Presets {
            zoom: 10,
            ..t.containers[1].presets.clone()
        }),
    )
    .unwrap();
    let views = s.rule_shot_add(r, None).unwrap();
    let top = views
        .iter()
        .find(|v| v.id == r)
        .unwrap()
        .shots
        .iter()
        .find(|v| v.mark == ShotMark::Added)
        .unwrap()
        .container
        .id;
    s.rule_shot_presets_set(top, presets(true, None, 0))
        .unwrap();
    s.rule_shot_label_set(top, "Top view", "").unwrap();
    s.rule_shots_order_set(r, OrderKind::Final, &[ca, top, cb, cc])
        .unwrap();
    s.rule_shots_order_set(r, OrderKind::Shooting, &[ca, cb, cc, top])
        .unwrap();
    (r, top)
}
/// "Chair": K1, K2 (shooting K1, K2); rule "Quantity 7–12" with K1 zoom 20. (K1 id.)
fn chair(a: &TestApp) -> i64 {
    let s = templates(a);
    let t = s.create("Chair").unwrap();
    s.container_add(t.id, None).unwrap();
    let t = s.container_add(t.id, None).unwrap();
    let k1 = t.containers[0].id;
    let r = rule(
        a,
        &t,
        vec![cond("quantity", TestKind::Between, &["7", "12"])],
    );
    rules(a)
        .rule_shot_set(r, k1, keep(presets(false, None, 20)))
        .unwrap();
    k1
}
/// A new item of `kind` and its active session: (item, session).
fn session(a: &TestApp, sku: &str, kind: &str) -> (i64, i64) {
    let (item, opened) = a.items().create_local(sku, sku, kind, None).unwrap();
    a.sessions().activate(opened.session.id).unwrap();
    (item.id, opened.session.id)
}
fn value(a: &TestApp, item: i64, key: &str, json: Value) {
    a.attributes(Some(SHOP))
        .set_value(item, &format!("custom.{key}"), json, Provenance::Human)
        .unwrap();
}
fn view(a: &TestApp, s: i64) -> TemplateView {
    template_placement::session_view_with_current(
        a.store(),
        a.app.camera_runtime.current_shots().as_ref(),
        a.clock.now_ms(),
        s,
    )
    .unwrap()
}
fn phone(a: &TestApp, s: i64) -> Value {
    serde_json::to_value(
        phone_view(
            a.store(),
            a.app.camera_runtime.current_shots().as_ref(),
            Shape::Square,
            Some(s),
            a.clock.now_ms(),
        )
        .unwrap(),
    )
    .unwrap()
}
fn current(a: &TestApp, s: i64) -> Option<Current> {
    a.app
        .camera_runtime
        .current_shots()
        .current(a.store(), s, a.clock.now_ms())
        .unwrap()
}
fn arrive(a: &TestApp, s: i64, n: u32) -> Photo {
    let path = a.arrival_photo(s, &format!("DSC{n:05}.ARW")).unwrap();
    a.store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .find(|p| p.raw_path == path)
        .unwrap()
}
fn frame(a: &TestApp, p: &Photo) {
    a.store()
        .adopt_frame(
            &p.raw_path,
            Fingerprint {
                frame: Frame { w: 6000, h: 4000 },
                source: FrameSource::Camera,
                geometry: EditorGeometry::default(),
                native: None,
            },
        )
        .unwrap();
}
/// Photos `from..=to` arrive, each framed right after it arrives.
fn framed(a: &TestApp, s: i64, from: u32, to: u32) -> Vec<Photo> {
    (from..=to)
        .map(|n| {
            let p = arrive(a, s, n);
            frame(a, &p);
            p
        })
        .collect()
}
fn place(a: &TestApp, id: i64) -> (C, Option<i64>) {
    let p = a.store().photo(id).unwrap();
    let r = a.store().photo_place_row(id).unwrap();
    (p.classification, r.and_then(|r| r.slot))
}
fn main_order(a: &TestApp, s: i64) -> Vec<i64> {
    let mut main: Vec<Photo> = a
        .store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .filter(|p| p.classification == C::Main)
        .collect();
    main.sort_by_key(|p| p.position);
    main.into_iter().map(|p| p.id).collect()
}
fn hand(a: &TestApp) -> HandAction<'_> {
    HandAction {
        store: a.store(),
        clock: a.clock.as_ref(),
        events: a.events.as_ref(),
        history: a.app.history.as_ref(),
        shots: a.app.camera_runtime.current_shots(),
    }
}
fn rect(a: &TestApp, id: i64) -> Rect {
    a.composition(id).unwrap().rect.unwrap()
}
fn rect_eq(a: Rect, b: Rect) {
    for (x, y) in [(a.x, b.x), (a.y, b.y), (a.w, b.w), (a.h, b.h)] {
        assert!((x - y).abs() < 1e-9, "{a:?} != {b:?}");
    }
}
fn r(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}
fn b_type() -> Rect {
    r(4.0 / 15.0, 0.15, 7.0 / 15.0, 0.7)
}
fn b_rule() -> Rect {
    r(0.2, 0.05, 0.6, 0.9)
}
fn split_rect() -> Rect {
    r(0.0, 0.125, 1.0, 0.75)
}
/// `(id, final_no, shoot_no)` of each container in the view's order.
fn numbers(containers: &[Container]) -> Vec<(i64, i64, i64)> {
    containers
        .iter()
        .map(|c| (c.id, c.final_no, c.shoot_no))
        .collect()
}

#[derive(Clone)]
struct LogBytes(Arc<Mutex<Vec<u8>>>);
impl Write for LogBytes {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
/// Runs `f` with the log lines it writes collected (P70's thread-scoped capture).
fn logged<T>(f: impl FnOnce() -> T) -> (T, String) {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = LogBytes(buffer.clone());
    psm_testkit::logs::keep_log_sites_interested();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || output.clone())
        .without_time()
        .with_ansi(false)
        .finish();
    let value = tracing::subscriber::with_default(subscriber, f);
    let text = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    (value, text)
}
/// The `template.rule …` parts of the captured lines.
fn rule_lines(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.find("template.rule ").map(|at| l[at..].trim().to_owned()))
        .collect()
}

#[test]
fn cr8_c16a_a_matching_item_gets_the_rule_shots() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (_, top) = r2(&a, &t);
    let (item, s) = session(&a, "C16A", "Table");
    value(&a, item, "extensions", json!(2));
    let v = view(&a, s);
    assert_eq!(
        numbers(&v.containers),
        vec![(ca, 1, 1), (top, 2, 4), (cb, 3, 2), (cc, 4, 3)]
    );
    assert_eq!(
        v.containers[2].presets,
        presets(false, Some(Shape::Square), 10)
    );
    assert_eq!(v.containers[1].presets, presets(true, None, 0));
    assert_eq!(v.containers[0].presets, Presets::default());
    assert_eq!(v.rule_name.as_deref(), Some("Extensions is 2"));
    assert_eq!(v.item_type, "Table");
    assert_eq!(v.next_shot, Some(1));
}

#[test]
fn cr8_c16b_other_or_empty_values_get_the_type_template() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    r2(&a, &t);
    let (one, s1) = session(&a, "C16B-1", "Table");
    value(&a, one, "extensions", json!(1));
    let (_, s2) = session(&a, "C16B-2", "Table");
    for s in [s1, s2] {
        let v = view(&a, s);
        assert_eq!(
            numbers(&v.containers),
            vec![(ca, 1, 1), (cb, 2, 2), (cc, 3, 3)]
        );
        assert_eq!(v.containers[1].presets.zoom, 30);
        assert_eq!(v.rule_name, None);
    }
}

#[test]
fn cr8_c16c_the_phone_shows_the_rule_shots() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (_, top) = r2(&a, &t);
    let (item, s) = session(&a, "C16C", "Table");
    value(&a, item, "extensions", json!(2));
    let p = phone(&a, s);
    let session = &p["session"];
    assert_eq!(session["rule"], json!("Extensions is 2"));
    assert_eq!(session["item"]["item_type"], json!("Table"));
    let shots = session["shots"].as_array().unwrap();
    let ids: Vec<i64> = shots
        .iter()
        .map(|s| s["container_id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![ca, cb, cc, top]);
    assert!(top >= RULE_SHOT_ID_BASE);
    assert_eq!(shots[1]["zoom"], json!(10));
    assert_eq!(shots[3]["split"], json!(true));
}

#[test]
fn cr8_c17a_the_narrower_rule_wins() {
    let a = app();
    shop(&a);
    let t = table(&a);
    rule(&a, &t, vec![cond("extensions", TestKind::Is, &["2"])]);
    rule(
        &a,
        &t,
        vec![
            cond("extensions", TestKind::Is, &["2"]),
            cond("table_shape", TestKind::AnyOf, &["Round"]),
        ],
    );
    let (round, s1) = session(&a, "C17A-1", "Table");
    value(&a, round, "extensions", json!(2));
    value(&a, round, "table_shape", json!("Round"));
    let (square, s2) = session(&a, "C17A-2", "Table");
    value(&a, square, "extensions", json!(2));
    value(&a, square, "table_shape", json!("Square"));
    assert_eq!(
        view(&a, s1).rule_name.as_deref(),
        Some("Extensions is 2 and Shape is Round")
    );
    assert_eq!(view(&a, s2).rule_name.as_deref(), Some("Extensions is 2"));
}

#[test]
fn cr8_c17b_a_tie_goes_to_the_higher_rule() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let round = rule(
        &a,
        &t,
        vec![cond("table_shape", TestKind::AnyOf, &["Round"])],
    );
    let two = rule(&a, &t, vec![cond("extensions", TestKind::Is, &["2"])]);
    let (item, s) = session(&a, "C17B", "Table");
    value(&a, item, "extensions", json!(2));
    value(&a, item, "table_shape", json!("Round"));
    assert_eq!(view(&a, s).rule_name.as_deref(), Some("Shape is Round"));
    rules(&a).rules_reorder(t.id, &[two, round]).unwrap();
    assert_eq!(view(&a, s).rule_name.as_deref(), Some("Extensions is 2"));
}

#[test]
fn cr8_c17c_a_quantity_range_applies_at_12_not_at_6() {
    let a = app();
    shop(&a);
    let k1 = chair(&a);
    let (twelve, s12) = session(&a, "C17C-12", "Chair");
    value(&a, twelve, "quantity", json!(12));
    let (six, s6) = session(&a, "C17C-6", "Chair");
    value(&a, six, "quantity", json!(6));
    let zoom = |v: &TemplateView| {
        v.containers
            .iter()
            .find(|c| c.id == k1)
            .unwrap()
            .presets
            .zoom
    };
    let v12 = view(&a, s12);
    assert_eq!(v12.rule_name.as_deref(), Some("Quantity 7–12"));
    assert_eq!(zoom(&v12), 20);
    let v6 = view(&a, s6);
    assert_eq!(v6.rule_name, None);
    assert_eq!(zoom(&v6), 0);
}

#[test]
fn cr8_c18a_placement_follows_the_rule() {
    let a = app();
    shop(&a);
    let t = table(&a);
    r2(&a, &t);
    let (item, s) = session(&a, "C18A", "Table");
    value(&a, item, "extensions", json!(2));
    let f = framed(&a, s, 1, 4);
    assert_eq!(place(&a, f[0].id), (C::Main, Some(1)));
    assert_eq!(place(&a, f[1].id), (C::Main, Some(3)));
    assert_eq!(place(&a, f[2].id), (C::Main, Some(4)));
    assert_eq!(place(&a, f[3].id), (C::Main, Some(2)));
    rect_eq(rect(&a, f[1].id), b_rule());
    assert_eq!(a.composition(f[3].id).unwrap().kind, CompositionKind::Split);
    rect_eq(rect(&a, f[3].id), split_rect());
    assert_eq!(main_order(&a, s), vec![f[0].id, f[3].id, f[1].id, f[2].id]);
    assert_eq!(view(&a, s).next_shot, None);
}

#[test]
fn cr8_c18b_back_to_template_uses_the_rule() {
    let a = app();
    shop(&a);
    let t = table(&a);
    r2(&a, &t);
    let (item, s) = session(&a, "C18B", "Table");
    value(&a, item, "extensions", json!(2));
    let f = framed(&a, s, 1, 4);
    a.review().classify(f[1].id, C::Condition).unwrap();
    back_to_template(&hand(&a), s).unwrap();
    assert_eq!(place(&a, f[1].id), (C::Main, Some(3)));
    rect_eq(rect(&a, f[1].id), b_rule());
}

#[test]
fn cr8_c18c_shift_the_rest_back_in_the_rule_shooting_order() {
    let a = app();
    shop(&a);
    let t = table(&a);
    r2(&a, &t);
    let (item, s) = session(&a, "C18C", "Table");
    value(&a, item, "extensions", json!(2));
    let f = framed(&a, s, 1, 3);
    a.review().delete(f[1].id).unwrap();
    shift_back(&hand(&a), s).unwrap();
    assert_eq!(place(&a, f[2].id), (C::Main, Some(3)));
    let holds_4 = a
        .store()
        .photos_in_session(s)
        .unwrap()
        .into_iter()
        .any(|p| place(&a, p.id).1 == Some(4));
    assert!(!holds_4);
}

/// C19(a)'s set-up: `r2`, an item without extensions, f1 and f2 placed (A, B) under the type.
fn mid_session(a: &TestApp, sku: &str) -> (i64, i64, Vec<Photo>, i64) {
    shop(a);
    let t = table(a);
    let (r, _) = r2(a, &t);
    let (item, s) = session(a, sku, "Table");
    let f = framed(a, s, 1, 2);
    assert_eq!(place(a, f[1].id), (C::Main, Some(2)));
    rect_eq(rect(a, f[1].id), b_type());
    (item, s, f, r)
}

#[test]
fn cr8_c19a_a_property_set_mid_session_moves_no_placed_photo() {
    let a = app();
    let (item, s, f, _) = mid_session(&a, "C19A");
    value(&a, item, "extensions", json!(2));
    let v = view(&a, s);
    assert_eq!(place(&a, f[0].id), (C::Main, Some(1)));
    assert_eq!(place(&a, f[1].id), (C::Main, Some(3)));
    rect_eq(rect(&a, f[1].id), b_type());
    assert_eq!(v.rule_name.as_deref(), Some("Extensions is 2"));
    assert_eq!(v.differs, 0);
    let more = framed(&a, s, 3, 4);
    assert_eq!(place(&a, more[0].id), (C::Main, Some(4)));
    assert_eq!(place(&a, more[1].id), (C::Main, Some(2)));
    assert_eq!(
        a.composition(more[1].id).unwrap().kind,
        CompositionKind::Split
    );
    assert_eq!(
        main_order(&a, s),
        vec![f[0].id, more[1].id, f[1].id, more[0].id]
    );
}

#[test]
fn cr8_c19b_the_rule_changes_back() {
    let a = app();
    let (item, s, f, _) = mid_session(&a, "C19B");
    value(&a, item, "extensions", json!(2));
    view(&a, s);
    let f3 = framed(&a, s, 3, 3).remove(0);
    a.attributes(Some(SHOP))
        .clear(item, "custom.extensions")
        .unwrap();
    let v = view(&a, s);
    assert_eq!(v.rule_name, None);
    assert_eq!(place(&a, f[0].id), (C::Main, Some(1)));
    assert_eq!(place(&a, f[1].id), (C::Main, Some(2)));
    assert_eq!(place(&a, f3.id), (C::Main, Some(3)));
    assert_eq!(v.differs, 0);
}

/// C20's set-up: rule "round" (`shape any_of Round`) leaving out C; an item without shape; f1–f3
/// placed (A, B, C); then shape Round and a read. (session, f3, the view, C's id)
fn left_out_session(a: &TestApp, sku: &str) -> (i64, Photo, TemplateView, (i64, i64, i64)) {
    shop(a);
    let t = table(a);
    let abc = abc(&t);
    let r = rule(
        a,
        &t,
        vec![cond("table_shape", TestKind::AnyOf, &["Round"])],
    );
    rules(a)
        .rule_shot_set(
            r,
            abc.2,
            ShotChangeInput {
                left_out: true,
                presets: t.containers[2].presets.clone(),
            },
        )
        .unwrap();
    let (item, s) = session(a, sku, "Table");
    let f = framed(a, s, 1, 3);
    assert_eq!(place(a, f[2].id), (C::Main, Some(3)));
    value(a, item, "table_shape", json!("Round"));
    let v = view(a, s);
    (s, f[2].clone(), v, abc)
}

#[test]
fn cr8_c20a_a_shot_the_new_rule_leaves_out_keeps_its_photo() {
    let a = app();
    let (s, f3, v, (ca, cb, _)) = left_out_session(&a, "C20A");
    let p = v.photos.iter().find(|p| p.photo_id == f3.id).unwrap();
    assert_eq!(a.store().photo(f3.id).unwrap().classification, C::Main);
    assert_eq!((p.slot, p.by_hand, p.differs), (None, true, true));
    assert_eq!(v.differs, 1);
    let ids: Vec<i64> = v.containers.iter().map(|c| c.id).collect();
    assert_eq!(ids, vec![ca, cb]);
    let f4 = arrive(&a, s, 4);
    assert_eq!(place(&a, f4.id).0, C::Condition);
}

#[test]
fn cr8_c20b_back_to_template_moves_it() {
    let a = app();
    let (s, f3, _, _) = left_out_session(&a, "C20B");
    back_to_template(&hand(&a), s).unwrap();
    assert_eq!(place(&a, f3.id).0, C::Condition);
}

#[test]
fn cr8_c21a_an_unaccepted_suggestion_is_not_a_property() {
    let a = app();
    shop(&a);
    let t = table(&a);
    r2(&a, &t);
    let (item, s) = session(&a, "C21A", "Table");
    a.attributes(Some(SHOP))
        .ai_suggest(
            item,
            "custom.extensions",
            json!(2),
            AiConfidence::High,
            None,
            vec![],
        )
        .unwrap();
    assert_eq!(view(&a, s).rule_name, None);
    a.attributes(Some(SHOP))
        .accept(item, "custom.extensions")
        .unwrap();
    assert_eq!(view(&a, s).rule_name.as_deref(), Some("Extensions is 2"));
}

#[test]
fn cr8_c21b_an_invalid_value_is_empty() {
    let a = app();
    shop(&a);
    let t = table(&a);
    r2(&a, &t);
    let (item, s) = session(&a, "C21B", "Table");
    value(&a, item, "extensions", json!("two"));
    assert_eq!(view(&a, s).rule_name, None);
}

#[test]
fn cr8_c21c_a_property_change_announces_the_session() {
    let a = app();
    shop(&a);
    let t = table(&a);
    r2(&a, &t);
    let (item, s) = session(&a, "C21C", "Table");
    value(&a, item, "extensions", json!(2));
    a.events.0.lock().unwrap().clear();
    value(&a, item, "extensions", json!(1));
    let announced = a
        .events
        .0
        .lock()
        .unwrap()
        .iter()
        .any(|e| matches!(e, AppEvent::SessionChanged { session_id } if *session_id == s));
    assert!(announced);
}

#[test]
fn cr8_c22a_one_log_line_per_change_of_rule() {
    let a = app();
    let (item, s, _, r) = mid_session(&a, "C22A");
    value(&a, item, "extensions", json!(2));
    let (_, first) = logged(|| view(&a, s));
    assert_eq!(
        rule_lines(&first),
        vec![format!("template.rule session={s} rule={r} reason=first")]
    );
    let (_, second) = logged(|| view(&a, s));
    assert_eq!(rule_lines(&second), Vec::<String>::new());
    a.attributes(Some(SHOP))
        .clear(item, "custom.extensions")
        .unwrap();
    let (_, cleared) = logged(|| view(&a, s));
    assert_eq!(
        rule_lines(&cleared),
        vec![format!(
            "template.rule session={s} rule=none reason=changed"
        )]
    );
}

#[test]
fn cr8_c22b_a_rule_deleted_while_in_use() {
    let a = app();
    let (item, s, f, r) = mid_session(&a, "C22B");
    value(&a, item, "extensions", json!(2));
    view(&a, s);
    let f3 = framed(&a, s, 3, 3).remove(0);
    assert_eq!(place(&a, f3.id), (C::Main, Some(4)));
    rules(&a).rule_delete(r).unwrap();
    let v = view(&a, s);
    assert_eq!(v.rule_name, None);
    assert_eq!(place(&a, f[0].id), (C::Main, Some(1)));
    assert_eq!(place(&a, f[1].id), (C::Main, Some(2)));
    assert_eq!(place(&a, f3.id), (C::Main, Some(3)));
    assert_eq!(v.differs, 0);
}

#[test]
fn cr8_c22c_the_current_shot_after_a_switch() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (_, cb, cc) = abc(&t);
    r2(&a, &t);
    let (item, s) = session(&a, "C22C", "Table");
    framed(&a, s, 1, 1);
    assert_eq!(current(&a, s), Some(Current::Shot(cb)));
    value(&a, item, "extensions", json!(2));
    assert_eq!(current(&a, s), Some(Current::Shot(cb)));
    let f2 = framed(&a, s, 2, 2).remove(0);
    assert_eq!(place(&a, f2.id), (C::Main, Some(3)));
    assert_eq!(current(&a, s), Some(Current::Shot(cc)));
}
