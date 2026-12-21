//! CR10·U1 — order per set and the service side (book 10G §12 rule 4; `master_plan_corrections.md`
//! §5 ET6, ET4 amended, RE1 amended, RU5 amended, PR6 amended): rows CR10·C2–C7. Fixtures copy
//! `cr8_rules_in_session.rs`: `table` (A "Front", B "Side" Square zoom 30, C "Detail", ids
//! ascending), `r2` (set "Extensions is 2": B zoom 10, an added split shot T "Top view" after A in
//! final order and after C in shooting order: final A1 T2 B3 C4, shooting A1 B2 C3 T4), and
//! `own` = `r2` with the own orders final [C, A, T, B] and shooting [T, C, B, A]: `(id, final_no,
//! shoot_no)` = C(1,2), A(2,4), T(3,1), B(4,3).
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        composition::{EditorGeometry, Fingerprint, Frame, FrameSource, Rect, Shape},
        photo::{Classification as C, Photo},
        property_rule::TestKind,
        template::{
            Container, FramePosition, OrderKind, Presets, RuleView, ShotMark, Template,
            TemplateView,
        },
    },
    ports::clock::Clock,
    services::{
        current_shot::Current,
        phone_view::phone_view,
        template_placement::{self, HandAction, drop_on_container},
        template_rules::{ConditionInput, ShotChangeInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::TestApp;
use rusqlite::Connection;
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
fn def(key: &str, label: &str, kind: CoreType) -> Definition {
    Definition {
        integration: SHOP.into(),
        key: key.into(),
        label: label.into(),
        core_type: kind,
        choices: Vec::new(),
        validations: json!({}),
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
                def("custom.extensions", "Extensions", CoreType::Integer),
                def("custom.quantity", "Quantity", CoreType::Integer),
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
/// A set on `t` with `conditions` and nothing else; its id.
fn rule(a: &TestApp, t: &Template, conditions: Vec<ConditionInput>) -> i64 {
    let r = rules(a).rule_add(t.id).unwrap().last().unwrap().id;
    rules(a).rule_conditions_set(r, conditions).unwrap();
    r
}
/// The set "Extensions is 2" (`r2`); (set id, T's id).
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
/// `r2` with its own orders: final [C, A, T, B], shooting [T, C, B, A] (what the editor sends).
fn own(a: &TestApp, t: &Template) -> (i64, i64) {
    let (ca, cb, cc) = abc(t);
    let (r, top) = r2(a, t);
    let s = rules(a);
    s.rule_shots_order_set(r, OrderKind::Final, &[cc, ca, top, cb])
        .unwrap();
    s.rule_shots_order_set(r, OrderKind::Shooting, &[top, cc, cb, ca])
        .unwrap();
    (r, top)
}
fn set_view(views: Vec<RuleView>, r: i64) -> RuleView {
    views.into_iter().find(|v| v.id == r).unwrap()
}
/// The set's shot ids by `final_index`.
fn by_final(view: &RuleView) -> Vec<i64> {
    let mut shots: Vec<_> = view.shots.iter().collect();
    shots.sort_by_key(|s| s.final_index);
    shots.into_iter().map(|s| s.container.id).collect()
}
/// The set's shot ids by `shoot_index`.
fn by_shoot(view: &RuleView) -> Vec<i64> {
    let mut shots: Vec<_> = view.shots.iter().collect();
    shots.sort_by_key(|s| s.shoot_index);
    shots.into_iter().map(|s| s.container.id).collect()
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
/// A 6000 × 4000 photo in B under the type's framing (Square, zoom 30).
fn b_type() -> Rect {
    Rect {
        x: 4.0 / 15.0,
        y: 0.15,
        w: 7.0 / 15.0,
        h: 0.7,
    }
}
/// `(id, final_no, shoot_no)` of each container in the view's order.
fn numbers(containers: &[Container]) -> Vec<(i64, i64, i64)> {
    containers
        .iter()
        .map(|c| (c.id, c.final_no, c.shoot_no))
        .collect()
}
fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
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
fn cr10_c2a_moving_only_the_added_shot_keeps_following_the_original() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = r2(&a, &t);
    let first = set_view(
        rules(&a)
            .rule_shots_order_set(r, OrderKind::Final, &[ca, cb, top, cc])
            .unwrap(),
        r,
    );
    assert!(!first.own_final);
    assert_eq!(by_final(&first), vec![ca, cb, top, cc]);
    templates(&a)
        .containers_reorder(t.id, &[cc, cb, ca])
        .unwrap();
    let after = set_view(rules(&a).rules(t.id).unwrap(), r);
    assert!(!after.own_final);
    assert_eq!(by_final(&after), vec![cc, cb, top, ca]);
}

#[test]
fn cr10_c2b_reordering_the_original_shots_makes_an_own_order() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = r2(&a, &t);
    let r3 = rule(&a, &t, vec![cond("extensions", TestKind::Is, &["1"])]);
    let views = rules(&a)
        .rule_shots_order_set(r, OrderKind::Final, &[cc, ca, top, cb])
        .unwrap();
    let set = set_view(views.clone(), r);
    assert!(set.own_final);
    assert_eq!(by_final(&set), vec![cc, ca, top, cb]);
    let original = templates(&a).get("Table").unwrap().unwrap();
    assert_eq!(
        numbers(&original.containers),
        vec![(ca, 1, 1), (cb, 2, 2), (cc, 3, 3)]
    );
    assert_eq!(by_final(&set_view(views, r3)), vec![ca, cb, cc]);
}

#[test]
fn cr10_c2c_a_set_keeps_two_own_orders() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = r2(&a, &t);
    let s = rules(&a);
    s.rule_shots_order_set(r, OrderKind::Final, &[cc, ca, top, cb])
        .unwrap();
    let set = set_view(
        s.rule_shots_order_set(r, OrderKind::Shooting, &[top, cc, cb, ca])
            .unwrap(),
        r,
    );
    assert!(set.own_shooting);
    assert_eq!(by_shoot(&set), vec![top, cc, cb, ca]);
    assert!(set.own_final);
}

#[test]
fn cr10_c2d_use_the_original_order_resets_one_order() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = own(&a, &t);
    let set = set_view(rules(&a).rule_order_reset(r, OrderKind::Final).unwrap(), r);
    assert!(!set.own_final);
    assert_eq!(by_final(&set), vec![ca, top, cb, cc]);
    assert!(set.own_shooting);
    assert_eq!(by_shoot(&set), vec![top, cc, cb, ca]);
}

#[test]
fn cr10_c2e_an_order_must_list_every_shot_once() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = r2(&a, &t);
    let before = rules(&a).rules(t.id).unwrap();
    for ids in [
        vec![ca, top, cb],
        vec![ca, top, cb, cc, cc],
        vec![ca, top, cb, cc, 999],
    ] {
        match rules(&a).rule_shots_order_set(r, OrderKind::Final, &ids) {
            Err(Error::InvalidValue(got)) => {
                assert_eq!(got, "the order must list every shot of the set once")
            }
            other => panic!("{ids:?}: {other:?}"),
        }
    }
    assert_eq!(rules(&a).rules(t.id).unwrap(), before);
}

#[test]
fn cr10_c2f_a_left_out_shot_is_listed_and_not_numbered() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = r2(&a, &t);
    rules(&a)
        .rule_shot_set(
            r,
            cc,
            ShotChangeInput {
                left_out: true,
                presets: t.containers[2].presets.clone(),
            },
        )
        .unwrap();
    let set = set_view(
        rules(&a)
            .rule_shots_order_set(r, OrderKind::Final, &[cc, ca, top, cb])
            .unwrap(),
        r,
    );
    let c = set.shots.iter().find(|s| s.container.id == cc).unwrap();
    assert_eq!(
        (c.final_index, c.mark, c.container.final_no),
        (1, ShotMark::LeftOut, 0)
    );
    let (item, s) = session(&a, "C2F", "Table");
    value(&a, item, "extensions", json!(2));
    let finals: Vec<(i64, i64)> = view(&a, s)
        .containers
        .iter()
        .map(|c| (c.id, c.final_no))
        .collect();
    assert_eq!(finals, vec![(ca, 1), (top, 2), (cb, 3)]);
}

#[test]
fn cr10_c3a_a_matching_session_follows_the_set_orders() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (_, top) = own(&a, &t);
    let (item, s) = session(&a, "C3A", "Table");
    value(&a, item, "extensions", json!(2));
    let v = view(&a, s);
    assert_eq!(
        numbers(&v.containers),
        vec![(cc, 1, 2), (ca, 2, 4), (top, 3, 1), (cb, 4, 3)]
    );
    assert_eq!(v.next_shot, Some(1));
    assert_eq!(current(&a, s), Some(Current::Shot(top)));
}

#[test]
fn cr10_c3b_placement_and_the_main_order_follow_the_set() {
    let a = app();
    shop(&a);
    let t = table(&a);
    own(&a, &t);
    let (item, s) = session(&a, "C3B", "Table");
    value(&a, item, "extensions", json!(2));
    let p = framed(&a, s, 1, 4);
    assert_eq!(place(&a, p[0].id), (C::Main, Some(3)));
    assert_eq!(place(&a, p[1].id), (C::Main, Some(1)));
    assert_eq!(place(&a, p[2].id), (C::Main, Some(4)));
    assert_eq!(place(&a, p[3].id), (C::Main, Some(2)));
    assert_eq!(main_order(&a, s), vec![p[1].id, p[3].id, p[0].id, p[2].id]);
}

#[test]
fn cr10_c3c_the_phone_follows_the_set_orders() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (_, top) = own(&a, &t);
    let (item, s) = session(&a, "C3C", "Table");
    value(&a, item, "extensions", json!(2));
    let p = phone(&a, s);
    let session = &p["session"];
    // The phone lists its shots in shooting order (PH6); each carries its final number.
    let shots: Vec<(i64, i64, i64)> = session["shots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["container_id"].as_i64().unwrap(),
                s["final_no"].as_i64().unwrap(),
                s["shoot_no"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(shots, vec![(top, 3, 1), (cc, 1, 2), (cb, 4, 3), (ca, 2, 4)]);
    let mut by_final = shots.clone();
    by_final.sort_by_key(|s| s.1);
    assert_eq!(
        by_final.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>(),
        vec![(cc, 1), (ca, 2), (top, 3), (cb, 4)]
    );
    assert_eq!(
        session["current"],
        json!({"kind": "shot", "container_id": top})
    );
}

#[test]
fn cr10_c3d_the_original_is_unchanged_beside_it() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, _, _) = abc(&t);
    own(&a, &t);
    let (item, s) = session(&a, "C3D", "Table");
    value(&a, item, "extensions", json!(1));
    assert_eq!(current(&a, s), Some(Current::Shot(ca)));
    let p = framed(&a, s, 1, 3);
    assert_eq!(place(&a, p[0].id), (C::Main, Some(1)));
    assert_eq!(place(&a, p[1].id), (C::Main, Some(2)));
    assert_eq!(place(&a, p[2].id), (C::Main, Some(3)));
    assert_eq!(main_order(&a, s), vec![p[0].id, p[1].id, p[2].id]);
}

#[test]
fn cr10_c4a_a_change_of_set_keeps_photos_in_their_shots_across_orders() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (_, _, cc) = abc(&t);
    own(&a, &t);
    let (item, s) = session(&a, "C4A", "Table");
    let p = framed(&a, s, 1, 2);
    assert_eq!(place(&a, p[0].id), (C::Main, Some(1)));
    assert_eq!(place(&a, p[1].id), (C::Main, Some(2)));
    value(&a, item, "extensions", json!(2));
    view(&a, s);
    assert_eq!(place(&a, p[0].id), (C::Main, Some(2)));
    assert_eq!(place(&a, p[1].id), (C::Main, Some(4)));
    rect_eq(rect(&a, p[1].id), b_type());
    assert_eq!(main_order(&a, s), vec![p[0].id, p[1].id]);
    assert_eq!(current(&a, s), Some(Current::Shot(cc)));
}

#[test]
fn cr10_c4b_the_next_shots_follow_the_new_set_order() {
    let a = app();
    shop(&a);
    let t = table(&a);
    own(&a, &t);
    let (item, s) = session(&a, "C4B", "Table");
    let p = framed(&a, s, 1, 2);
    value(&a, item, "extensions", json!(2));
    view(&a, s);
    let more = framed(&a, s, 3, 4);
    assert_eq!(place(&a, more[0].id), (C::Main, Some(1)));
    assert_eq!(place(&a, more[1].id), (C::Main, Some(3)));
    assert_eq!(
        main_order(&a, s),
        vec![more[0].id, p[0].id, more[1].id, p[1].id]
    );
}

#[test]
fn cr10_c5a_a_removed_original_shot_leaves_the_own_orders() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    assert!(cc > cb && cc > ca);
    let (r, top) = own(&a, &t);
    templates(&a).container_remove(cc).unwrap();
    let set = set_view(rules(&a).rules(t.id).unwrap(), r);
    assert_eq!(by_final(&set), vec![ca, top, cb]);
    assert_eq!(by_shoot(&set), vec![top, cb, ca]);
    let added = templates(&a).container_add(t.id, None).unwrap();
    let d = added
        .containers
        .iter()
        .map(|c| c.id)
        .find(|id| ![ca, cb].contains(id))
        .unwrap();
    assert_eq!(d, cc, "precondition: SQLite reuses the removed rowid");
    let set = set_view(rules(&a).rules(t.id).unwrap(), r);
    assert_eq!(by_final(&set), vec![ca, top, cb, d]);
    assert_eq!(by_shoot(&set), vec![top, cb, ca, d]);
    assert!(set.own_final && set.own_shooting);
}

#[test]
fn cr10_c6a_an_older_database_gains_the_order_columns() {
    let mut a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = r2(&a, &t);
    let before = set_view(rules(&a).rules(t.id).unwrap(), r);
    {
        let conn = db(&a);
        conn.execute("ALTER TABLE template_rules DROP COLUMN final_order", [])
            .unwrap();
        conn.execute("ALTER TABLE template_rules DROP COLUMN shoot_order", [])
            .unwrap();
    }
    a.kill_and_restart().unwrap();
    let conn = db(&a);
    let columns: Vec<String> = conn
        .prepare("PRAGMA table_info(template_rules)")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(columns.contains(&"final_order".to_owned()), "{columns:?}");
    assert!(columns.contains(&"shoot_order".to_owned()), "{columns:?}");
    let set = set_view(rules(&a).rules(t.id).unwrap(), r);
    assert!(!set.own_final && !set.own_shooting);
    assert_eq!(set.shots, before.shots);
    let (item, s) = session(&a, "C6A", "Table");
    value(&a, item, "extensions", json!(2));
    let finals: Vec<(i64, i64)> = view(&a, s)
        .containers
        .iter()
        .map(|c| (c.id, c.final_no))
        .collect();
    assert_eq!(finals, vec![(ca, 1), (top, 2), (cb, 3), (cc, 4)]);
}

#[test]
fn cr10_c7a_the_log_line_is_written_only_after_commit() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let (item, s) = session(&a, "C7A", "Table");
    let p1 = framed(&a, s, 1, 1).remove(0);
    value(&a, item, "extensions", json!(2));
    let (dropped, text) = logged(|| drop_on_container(&hand(&a), p1.id, 99));
    match dropped {
        Err(Error::InvalidValue(got)) => assert_eq!(got, "no container 99"),
        other => panic!("{other:?}"),
    }
    assert_eq!(rule_lines(&text), Vec::<String>::new());
    let (_, text) = logged(|| view(&a, s));
    assert_eq!(
        rule_lines(&text),
        vec![format!("template.rule session={s} rule={r} reason=first")]
    );
}

#[test]
fn cr10_c7b_a_set_without_a_complete_condition_reads_new_set() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let new = rules(&a).rule_add(t.id).unwrap().last().unwrap().id;
    let older = rules(&a).rule_add(t.id).unwrap().last().unwrap().id;
    db(&a)
        .execute(
            "UPDATE template_rules SET auto_name='New rule' WHERE id=?1",
            [older],
        )
        .unwrap();
    let views = rules(&a).rules(t.id).unwrap();
    let fresh = set_view(views.clone(), new);
    assert_eq!(fresh.display_name, "New set");
    assert_eq!(fresh.sentence, "Table: add a condition");
    assert_eq!(set_view(views, older).display_name, "New set");
}
