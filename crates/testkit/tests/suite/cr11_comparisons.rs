//! CR11·U3 — comparison storage and service (book 10G §12 rule 6; `master_plan_corrections.md` §5
//! CP1–CP4): rows CR11·C14–C17. Fixtures copy `cr10_set_orders.rs`: `table` (A "Front", B "Side"
//! Square zoom 30, C "Detail"), `r2` (the set "Extensions is 2": B zoom 10 and an added shot T
//! "Top view"); `chair` = "Dining chair" with D1, D2 (no photo) and D3 (a photo, zoom 30, frame
//! {0, 50}) and its set `rq` "Quantity 7–12" changing D3 to zoom 20.
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Provenance},
        composition::Shape,
        property_rule::TestKind,
        template::{
            CardRef, ComparisonView, FramePosition, Presets, RuleView, ShotMark, Template,
            TemplateView,
        },
    },
    ports::clock::Clock,
    services::{
        phone_view::phone_view,
        template_comparisons::TemplateComparisonsService,
        template_placement,
        template_rules::{ConditionInput, ShotChangeInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_testkit::TestApp;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::path::PathBuf;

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
fn comparisons(a: &TestApp) -> TemplateComparisonsService<'_> {
    TemplateComparisonsService::new(
        a.store(),
        a.clock.as_ref(),
        a.app.paths.root.join("templates"),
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
fn image(a: &TestApp, name: &str, width: u32, height: u32) -> PathBuf {
    let path = a.app.paths.root.join(name);
    image::RgbImage::from_pixel(width, height, image::Rgb([120, 90, 50]))
        .save(&path)
        .unwrap();
    path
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
fn sideboards(a: &TestApp) -> Template {
    let s = templates(a);
    let t = s.create("Sideboards").unwrap();
    for _ in 0..3 {
        s.container_add(t.id, None).unwrap();
    }
    let t = s.get("Sideboards").unwrap().unwrap();
    for (c, name) in t.containers.iter().zip(["Front", "Side", "Detail"]) {
        s.container_label_set(c.id, name, "").unwrap();
    }
    s.get("Sideboards").unwrap().unwrap()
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
fn rule(a: &TestApp, t: &Template, conditions: Vec<ConditionInput>) -> i64 {
    let r = rules(a).rule_add(t.id).unwrap().last().unwrap().id;
    rules(a).rule_conditions_set(r, conditions).unwrap();
    r
}
fn added(views: &[RuleView], r: i64) -> i64 {
    views
        .iter()
        .find(|v| v.id == r)
        .unwrap()
        .shots
        .iter()
        .find(|v| v.mark == ShotMark::Added)
        .unwrap()
        .container
        .id
}
/// The set "Extensions is 2" (`r2`): B zoom 10, an added shot T; (set id, T's id).
fn r2(a: &TestApp, t: &Template) -> (i64, i64) {
    let (_, cb, _) = abc(t);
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
    let top = added(&s.rule_shot_add(r, None).unwrap(), r);
    s.rule_shot_label_set(top, "Top view", "").unwrap();
    (r, top)
}
/// "Dining chair": D1 "Front", D2 "Side", D3 "Corner" (a photo, zoom 30, frame {0, 50}); the set
/// `rq` "Quantity 7–12" changing D3 to zoom 20. (template, rq, [D1, D2, D3]).
fn chair(a: &TestApp) -> (Template, i64, [i64; 3]) {
    let s = templates(a);
    let t = s.create("Dining chair").unwrap();
    s.container_add(t.id, None).unwrap();
    s.container_add(t.id, None).unwrap();
    let t = s
        .container_add(t.id, Some(&image(a, "d3.jpg", 3000, 2000)))
        .unwrap();
    let ids = [t.containers[0].id, t.containers[1].id, t.containers[2].id];
    for (id, name) in ids.iter().zip(["Front", "Side", "Corner"]) {
        s.container_label_set(*id, name, "").unwrap();
    }
    let d3 = Presets {
        split: false,
        shape: None,
        zoom: 30,
        frame_position: FramePosition { x: 0, y: 50 },
        look: None,
        cleanup: None,
    };
    let t = s.container_presets_set(ids[2], d3.clone()).unwrap();
    let rq = rule(
        a,
        &t,
        vec![cond("quantity", TestKind::Between, &["7", "12"])],
    );
    rules(a)
        .rule_shot_set(rq, ids[2], keep(Presets { zoom: 20, ..d3 }))
        .unwrap();
    (s.get("Dining chair").unwrap().unwrap(), rq, ids)
}
fn card(template_id: i64, rule_id: Option<i64>, container_id: i64) -> CardRef {
    CardRef {
        template_id,
        rule_id,
        container_id,
    }
}
fn listed(a: &TestApp, t: &Template) -> Vec<ComparisonView> {
    comparisons(a).comparisons(t.id).unwrap()
}
/// (card, other) pairs of the views.
fn pairs(views: &[ComparisonView]) -> Vec<(CardRef, CardRef)> {
    views.iter().map(|v| (v.card, v.other)).collect()
}
fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}
/// C14(c)'s two comparisons: the Original's B → D2, r2's B → rq's D3.
fn two(a: &TestApp, t: &Template, r: i64, ch: &Template, rq: i64, d: [i64; 3]) {
    let (_, cb, _) = abc(t);
    let s = comparisons(a);
    s.comparison_set(card(t.id, None, cb), card(ch.id, None, d[1]))
        .unwrap();
    s.comparison_set(card(t.id, Some(r), cb), card(ch.id, Some(rq), d[2]))
        .unwrap();
}

#[test]
fn cr11_c14a_a_comparison_reads_back_the_compared_shot() {
    let a = app();
    shop(&a);
    let t = table(&a);
    r2(&a, &t);
    let (ch, _, d) = chair(&a);
    let (_, cb, _) = abc(&t);
    let views = comparisons(&a)
        .comparison_set(card(t.id, None, cb), card(ch.id, None, d[2]))
        .unwrap();
    assert_eq!(views.len(), 1);
    let v = &views[0];
    assert_eq!(v.card, card(t.id, None, cb));
    assert_eq!(v.other, card(ch.id, None, d[2]));
    assert_eq!(v.other_item_type, "Dining chair");
    assert_eq!(v.other_set_name, "Original");
    assert_eq!(v.other_shot.presets.zoom, 30);
    assert_eq!(
        v.other_shot.presets.frame_position,
        FramePosition { x: 0, y: 50 }
    );
    let expected = templates(&a)
        .get("Dining chair")
        .unwrap()
        .unwrap()
        .containers[2]
        .example_path
        .clone();
    assert!(expected.as_deref().is_some_and(|p| !p.is_empty()));
    assert_eq!(v.other_shot.example_path, expected);
}

#[test]
fn cr11_c14b_one_comparison_per_card_per_set() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ch, _, d) = chair(&a);
    let (_, cb, _) = abc(&t);
    let s = comparisons(&a);
    s.comparison_set(card(t.id, None, cb), card(ch.id, None, d[2]))
        .unwrap();
    let views = s
        .comparison_set(card(t.id, None, cb), card(ch.id, None, d[1]))
        .unwrap();
    assert_eq!(
        pairs(&views),
        vec![(card(t.id, None, cb), card(ch.id, None, d[1]))]
    );
}

#[test]
fn cr11_c14c_a_comparison_in_a_set_shows_the_shot_as_its_set_has_it() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let (ch, rq, d) = chair(&a);
    let (_, cb, _) = abc(&t);
    two(&a, &t, r, &ch, rq, d);
    let views = listed(&a, &t);
    assert_eq!(
        pairs(&views),
        vec![
            (card(t.id, None, cb), card(ch.id, None, d[1])),
            (card(t.id, Some(r), cb), card(ch.id, Some(rq), d[2])),
        ]
    );
    let set = &views[1];
    assert_eq!(set.other_set_name, "Quantity 7–12");
    assert_eq!(set.other_shot.presets.zoom, 20);
    assert_eq!(
        set.other_shot.presets.frame_position,
        FramePosition { x: 0, y: 50 }
    );
}

#[test]
fn cr11_c14d_refusals_store_nothing() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let (ch, rq, d) = chair(&a);
    let (_, cb, _) = abc(&t);
    two(&a, &t, r, &ch, rq, d);
    let before = listed(&a, &t);
    match comparisons(&a).comparison_set(card(t.id, None, cb), card(t.id, None, cb)) {
        Err(Error::InvalidValue(m)) => assert_eq!(m, "compare with another shot"),
        other => panic!("{other:?}"),
    }
    assert_eq!(listed(&a, &t), before);
    match comparisons(&a).comparison_set(card(t.id, Some(r), d[2]), card(ch.id, None, d[0])) {
        Err(Error::NotFound(m)) => assert_eq!(m, "container"),
        other => panic!("{other:?}"),
    }
    assert_eq!(listed(&a, &t), before);
}

#[test]
fn cr26_c7a_same_type_original_and_set_shots_are_stored() {
    let a = app();
    shop(&a);
    let t = sideboards(&a);
    let (r, d) = r2(&a, &t);
    let (ca, cb, _) = abc(&t);
    let svc = comparisons(&a);
    svc.comparison_set(card(t.id, None, cb), card(t.id, None, ca))
        .unwrap();
    svc.comparison_set(card(t.id, Some(r), d), card(t.id, None, cb))
        .unwrap();
    let views = listed(&a, &t);
    assert_eq!(
        pairs(&views),
        vec![
            (card(t.id, None, cb), card(t.id, None, ca)),
            (card(t.id, Some(r), d), card(t.id, None, cb))
        ]
    );
    assert_eq!(
        views
            .iter()
            .map(|v| (
                &*v.other_item_type,
                &*v.other_set_name,
                v.other_shot.name.as_deref()
            ))
            .collect::<Vec<_>>(),
        vec![
            ("Sideboards", "Original", Some("Front")),
            ("Sideboards", "Original", Some("Side"))
        ]
    );
}

#[test]
fn cr26_c7b_same_shot_in_another_set_is_allowed() {
    let a = app();
    shop(&a);
    let t = sideboards(&a);
    let (r, _) = r2(&a, &t);
    let (_, cb, _) = abc(&t);
    let views = comparisons(&a)
        .comparison_set(card(t.id, Some(r), cb), card(t.id, None, cb))
        .unwrap();
    assert_eq!(
        pairs(&views),
        vec![(card(t.id, Some(r), cb), card(t.id, None, cb))]
    );
    assert_eq!(views[0].other_set_name, "Original");
}

#[test]
fn cr11_c15a_comparisons_survive_a_restart() {
    let mut a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let (ch, rq, d) = chair(&a);
    two(&a, &t, r, &ch, rq, d);
    let before = listed(&a, &t);
    a.kill_and_restart().unwrap();
    assert_eq!(listed(&a, &t), before);
}

#[test]
fn cr11_c15b_an_older_database_gets_the_table() {
    let mut a = app();
    shop(&a);
    let t = table(&a);
    let before = templates(&a).get("Table").unwrap();
    db(&a)
        .execute_batch("DROP TABLE template_comparisons")
        .unwrap();
    a.kill_and_restart().unwrap();
    let exists: i64 = db(&a)
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='template_comparisons'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(exists, 1);
    assert_eq!(listed(&a, &t), vec![]);
    assert_eq!(templates(&a).get("Table").unwrap(), before);
}

#[test]
fn cr11_c16a_deleting_the_compared_template_removes_them() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let (ch, rq, d) = chair(&a);
    two(&a, &t, r, &ch, rq, d);
    let before = templates(&a).get("Table").unwrap();
    templates(&a).delete(ch.id).unwrap();
    assert_eq!(listed(&a, &t), vec![]);
    let rows: i64 = db(&a)
        .query_row("SELECT COUNT(*) FROM template_comparisons", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(rows, 0);
    assert_eq!(templates(&a).get("Table").unwrap(), before);
}

#[test]
fn cr11_c16b_deleting_the_compared_set_removes_its_comparison() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let (ch, rq, d) = chair(&a);
    let (_, cb, _) = abc(&t);
    two(&a, &t, r, &ch, rq, d);
    rules(&a).rule_delete(rq).unwrap();
    assert_eq!(
        pairs(&listed(&a, &t)),
        vec![(card(t.id, None, cb), card(ch.id, None, d[1]))]
    );
}

#[test]
fn cr11_c16c_a_removed_shot_takes_its_comparison_and_a_reused_id_does_not_revive_it() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ch, _, d) = chair(&a);
    let (_, cb, _) = abc(&t);
    comparisons(&a)
        .comparison_set(card(t.id, None, cb), card(ch.id, None, d[2]))
        .unwrap();
    templates(&a).container_remove(d[2]).unwrap();
    assert_eq!(listed(&a, &t), vec![]);
    let after = templates(&a).container_add(ch.id, None).unwrap();
    let d4 = after.containers.iter().map(|c| c.id).max().unwrap();
    assert_eq!(d4, d[2], "precondition: SQLite reuses the largest rowid");
    assert_eq!(listed(&a, &t), vec![]);
}

#[test]
fn cr11_c16d_the_card_itself_going_takes_its_comparison() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, top) = r2(&a, &t);
    let (ch, _, d) = chair(&a);
    let (ca, cb, _) = abc(&t);
    let s = comparisons(&a);
    let original_b = (card(t.id, None, cb), card(ch.id, None, d[0]));
    let set_t = (card(t.id, Some(r), top), card(ch.id, None, d[1]));
    let set_a = (card(t.id, Some(r), ca), card(ch.id, None, d[2]));
    for (c, o) in [original_b, set_t, set_a] {
        s.comparison_set(c, o).unwrap();
    }
    rules(&a).rule_shot_remove(top).unwrap();
    assert_eq!(pairs(&listed(&a, &t)), vec![original_b, set_a]);
    rules(&a).rule_delete(r).unwrap();
    assert_eq!(pairs(&listed(&a, &t)), vec![original_b]);
    templates(&a).container_remove(cb).unwrap();
    assert_eq!(listed(&a, &t), vec![]);
    let rows: i64 = db(&a)
        .query_row("SELECT COUNT(*) FROM template_comparisons", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(rows, 0);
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

#[test]
fn cr11_c17a_a_comparison_is_a_view_only() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let (ch, rq, d) = chair(&a);
    let (item, opened) = a.items().create_local("T-1", "T-1", "Table", None).unwrap();
    a.sessions().activate(opened.session.id).unwrap();
    let s = opened.session.id;
    a.attributes(Some(SHOP))
        .set_value(item.id, "custom.extensions", json!(2), Provenance::Human)
        .unwrap();
    let before = (
        view(&a, s),
        phone(&a, s),
        templates(&a).get("Dining chair").unwrap(),
        rules(&a).rules(ch.id).unwrap(),
    );
    two(&a, &t, r, &ch, rq, d);
    let after = (
        view(&a, s),
        phone(&a, s),
        templates(&a).get("Dining chair").unwrap(),
        rules(&a).rules(ch.id).unwrap(),
    );
    assert_eq!(after, before);
}
