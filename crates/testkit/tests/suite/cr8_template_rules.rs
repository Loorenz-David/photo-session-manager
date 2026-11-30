//! CR8·U2 — property rules stored as differences, the effective template's shots as the editor
//! reads them, the rules service and older data (book 10G §11 rule 2; `master_plan_corrections.md`
//! §5 ET, RE1): rows CR8·C9–C15. Fixtures as the plan's "Shared for all units": `shop` (six
//! Shopify definitions), `table` (A "Front", B "Side" Square zoom 30, C "Detail"), `r2` (the rule
//! "Extensions is 2": B zoom 10, an added split shot T "Top view" after A in final order and
//! after C in shooting order).
use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Preset, PresetField},
        composition::Shape,
        property_rule::{ConditionState, TestKind},
        template::{FramePosition, OrderKind, Presets, RuleShotView, RuleView, ShotMark, Template},
    },
    mechanisms::template::{RULE_SHOT_ID_BASE, effective},
    services::{
        template_rules::{ConditionInput, ShotChangeInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::imaging::ImageOpsImpl;
use psm_integrations::session_delete;
use psm_testkit::TestApp;
use rusqlite::{Connection, params};
use serde_json::json;

const SHOP: &str = "shopify";
const TABLES: [&str; 5] = [
    "template_rules",
    "template_rule_conditions",
    "template_rule_changes",
    "template_rule_shots",
    "session_template_rules",
];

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
fn definitions(shapes: &[&str]) -> Vec<Definition> {
    vec![
        def("custom.extensions", "Extensions", CoreType::Integer, &[]),
        def("custom.table_shape", "Shape", CoreType::Choice, shapes),
        def("custom.quantity", "Quantity", CoreType::Integer, &[]),
        def("custom.width", "Width", CoreType::Dimension, &[]),
        def("custom.folding", "Folding", CoreType::Boolean, &[]),
        def("custom.notes", "Notes", CoreType::Textarea, &[]),
    ]
}
fn shop(a: &TestApp) {
    a.attributes(Some(SHOP))
        .import_definitions(SHOP, definitions(&["Round", "Square", "Oval"]))
        .unwrap();
}
fn presets(split: bool, shape: Option<Shape>, zoom: u8) -> Presets {
    Presets {
        split,
        shape,
        zoom,
        frame_position: FramePosition::CENTRE,
    }
}
/// "Table": A "Front", B "Side" (Square, zoom 30), C "Detail"; final and shooting order A, B, C.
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
/// (A, B, C) ids of `table`.
fn abc(t: &Template) -> (i64, i64, i64) {
    (t.containers[0].id, t.containers[1].id, t.containers[2].id)
}
fn cond(key: &str, test: TestKind, values: &[&str], unit: Option<&str>) -> ConditionInput {
    ConditionInput {
        key: format!("custom.{key}"),
        test,
        values: values.iter().map(|v| (*v).to_owned()).collect(),
        unit: unit.map(str::to_owned),
    }
}
fn ext2() -> ConditionInput {
    cond("extensions", TestKind::Is, &["2"], None)
}
fn keep(presets: Presets) -> ShotChangeInput {
    ShotChangeInput {
        left_out: false,
        presets,
    }
}
/// CR8·C9(a)'s calls: the rule "Extensions is 2" on `t`. Returns (rule id, T's id).
fn r2(a: &TestApp, t: &Template) -> (i64, i64) {
    let (ca, cb, cc) = abc(t);
    let s = rules(a);
    let r = s.rule_add(t.id).unwrap().last().unwrap().id;
    s.rule_conditions_set(r, vec![ext2()]).unwrap();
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
    let shot = views[0]
        .shots
        .iter()
        .find(|v| v.mark == ShotMark::Added)
        .unwrap()
        .container
        .id;
    s.rule_shot_presets_set(shot, presets(true, None, 0))
        .unwrap();
    s.rule_shot_label_set(shot, "Top view", "").unwrap();
    s.rule_shots_order_set(r, OrderKind::Final, &[ca, shot, cb, cc])
        .unwrap();
    s.rule_shots_order_set(r, OrderKind::Shooting, &[ca, cb, cc, shot])
        .unwrap();
    (r, shot)
}
fn only(views: Vec<RuleView>) -> RuleView {
    assert_eq!(views.len(), 1, "{views:?}");
    views.into_iter().next().unwrap()
}
fn shot(view: &RuleView, id: i64) -> &RuleShotView {
    view.shots.iter().find(|s| s.container.id == id).unwrap()
}
fn ids(view: &RuleView) -> Vec<i64> {
    view.shots.iter().map(|s| s.container.id).collect()
}
fn db(a: &TestApp) -> Connection {
    Connection::open(a.app.paths.db()).unwrap()
}
fn count(conn: &Connection, sql: &str, id: i64) -> i64 {
    conn.query_row(sql, [id], |r| r.get(0)).unwrap()
}

#[test]
fn cr8_c9a_a_rule_reads_back_as_the_editor_shows_it() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (_, top) = r2(&a, &t);
    let view = only(rules(&a).rules(t.id).unwrap());
    assert_eq!(view.display_name, "Extensions is 2");
    assert_eq!(view.sentence, "Table where Extensions is 2");
    assert_eq!(view.name, None);
    let marks: Vec<(i64, ShotMark)> = view
        .shots
        .iter()
        .map(|s| (s.container.id, s.mark))
        .collect();
    assert_eq!(
        marks,
        vec![
            (ca, ShotMark::Template),
            (top, ShotMark::Added),
            (cb, ShotMark::Changed),
            (cc, ShotMark::Template)
        ]
    );
    let finals: Vec<i64> = view.shots.iter().map(|s| s.final_index).collect();
    let shoots: Vec<i64> = view.shots.iter().map(|s| s.shoot_index).collect();
    assert_eq!(finals, vec![1, 2, 3, 4]);
    assert_eq!(shoots, vec![1, 4, 2, 3]);
    assert!(top >= RULE_SHOT_ID_BASE, "{top}");
}

#[test]
fn cr8_c9b_a_rule_survives_a_reopen() {
    let mut a = app();
    shop(&a);
    let t = table(&a);
    r2(&a, &t);
    let before = rules(&a).rules(t.id).unwrap();
    a.kill_and_restart().unwrap();
    assert_eq!(rules(&a).rules(t.id).unwrap(), before);
}

#[test]
fn cr8_c10a_a_change_equal_to_the_type_is_not_stored() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (_, cb, _) = abc(&t);
    let (r, _) = r2(&a, &t);
    let view = only(
        rules(&a)
            .rule_shot_set(r, cb, keep(t.containers[1].presets.clone()))
            .unwrap(),
    );
    assert_eq!(shot(&view, cb).mark, ShotMark::Template);
    let mut stored = Vec::new();
    a.store()
        .transaction(&mut |tx| {
            stored = tx.template_rules(t.id)?;
            Ok(())
        })
        .unwrap();
    let base = templates(&a).get("Table").unwrap().unwrap();
    let e = effective(&base, stored.first());
    assert_eq!(
        e.containers
            .iter()
            .find(|c| c.id == cb)
            .unwrap()
            .presets
            .zoom,
        30
    );
}

#[test]
fn cr8_c10b_left_out_is_shown_and_restorable() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = r2(&a, &t);
    let c20 = Presets {
        zoom: 20,
        ..t.containers[2].presets.clone()
    };
    let out = only(
        rules(&a)
            .rule_shot_set(
                r,
                cc,
                ShotChangeInput {
                    left_out: true,
                    presets: c20.clone(),
                },
            )
            .unwrap(),
    );
    assert_eq!(shot(&out, cc).mark, ShotMark::LeftOut);
    assert_eq!(shot(&out, cc).container.final_no, 0);
    let numbers: Vec<(i64, i64)> = [ca, top, cb]
        .iter()
        .map(|id| (*id, shot(&out, *id).container.final_no))
        .collect();
    assert_eq!(numbers, vec![(ca, 1), (top, 2), (cb, 3)]);
    let back = only(rules(&a).rule_shot_set(r, cc, keep(c20)).unwrap());
    assert_eq!(shot(&back, cc).mark, ShotMark::Changed);
    assert_eq!(shot(&back, cc).container.presets.zoom, 20);
}

#[test]
fn cr8_c11a_conditions_are_validated() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let before = rules(&a).rules(t.id).unwrap();
    let product_title = ConditionInput {
        key: "product.title".into(),
        test: TestKind::AnyOf,
        values: vec!["Table".into()],
        unit: None,
    };
    let cases = [
        (
            cond("notes", TestKind::AnyOf, &["x"], None),
            "not a property of Table",
        ),
        (product_title, "not a property of Table"),
        (
            cond("extensions", TestKind::AnyOf, &["2"], None),
            "the condition does not fit the property",
        ),
        (
            cond("extensions", TestKind::Is, &["two"], None),
            "not a number",
        ),
        (
            cond("table_shape", TestKind::AnyOf, &["Hexagon"], None),
            "not one of the property's options",
        ),
        (
            cond("width", TestKind::AtLeast, &["120"], Some("FEET")),
            "not one of the property's units",
        ),
    ];
    for (input, message) in cases {
        match rules(&a).rule_conditions_set(r, vec![input]) {
            Err(Error::InvalidValue(got)) => assert_eq!(got, message),
            other => panic!("{message}: {other:?}"),
        }
        assert_eq!(rules(&a).rules(t.id).unwrap(), before, "{message}");
    }
}

#[test]
fn cr8_c11b_a_rule_cannot_reorder_the_type_shots() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (r, top) = r2(&a, &t);
    let before = rules(&a).rules(t.id).unwrap();
    match rules(&a).rule_shots_order_set(r, OrderKind::Final, &[cb, ca, top, cc]) {
        Err(Error::InvalidValue(got)) => assert_eq!(got, "a rule cannot reorder the type's shots"),
        other => panic!("{other:?}"),
    }
    assert_eq!(rules(&a).rules(t.id).unwrap(), before);
}

#[test]
fn cr8_c12a_unchanged_fields_follow_later_type_edits() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, _) = abc(&t);
    r2(&a, &t);
    let s = templates(&a);
    s.container_presets_set(ca, presets(false, None, 20))
        .unwrap();
    s.container_label_set(ca, "Front, low", "").unwrap();
    s.container_presets_set(cb, presets(true, Some(Shape::Square), 40))
        .unwrap();
    let view = only(rules(&a).rules(t.id).unwrap());
    let front = shot(&view, ca);
    assert_eq!(front.mark, ShotMark::Template);
    assert_eq!(front.container.presets.zoom, 20);
    assert_eq!(front.container.name.as_deref(), Some("Front, low"));
    let side = shot(&view, cb);
    assert_eq!(side.mark, ShotMark::Changed);
    assert_eq!(side.container.presets.zoom, 10);
    assert!(side.container.presets.split);
}

#[test]
fn cr8_c12b_a_removed_type_shot_leaves_its_rules() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, cb, cc) = abc(&t);
    let (_, top) = r2(&a, &t);
    templates(&a).container_remove(ca).unwrap();
    let view = only(rules(&a).rules(t.id).unwrap());
    assert_eq!(ids(&view), vec![top, cb, cc]);
    assert_eq!(shot(&view, cb).mark, ShotMark::Changed);
}

#[test]
fn cr8_c12c_a_removed_shot_is_gone_and_a_new_one_appears() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (_, cb, _) = abc(&t);
    r2(&a, &t);
    templates(&a).container_remove(cb).unwrap();
    let after = templates(&a).container_add(t.id, None).unwrap();
    let d = after.containers.iter().map(|c| c.id).max().unwrap();
    let view = only(rules(&a).rules(t.id).unwrap());
    assert!(view.shots.iter().all(|s| s.container.id != cb));
    let last = view.shots.last().unwrap();
    assert_eq!(last.container.id, d);
    assert_eq!(last.mark, ShotMark::Template);
    let max_shoot = view.shots.iter().map(|s| s.shoot_index).max().unwrap();
    assert_eq!(shot(&view, d).shoot_index, max_shoot);
    assert_eq!(
        count(
            &db(&a),
            "SELECT COUNT(*) FROM template_rule_changes WHERE container_id=?1",
            cb
        ),
        0
    );
}

#[test]
fn cr8_c13a_rules_are_ordered_and_deleted() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (ca, _, _) = abc(&t);
    let s = rules(&a);
    let r1 = s.rule_add(t.id).unwrap().last().unwrap().id;
    let r2 = s.rule_add(t.id).unwrap().last().unwrap().id;
    let r3 = s.rule_add(t.id).unwrap().last().unwrap().id;
    s.rule_conditions_set(r1, vec![ext2()]).unwrap();
    s.rule_shot_set(r1, ca, keep(presets(false, None, 15)))
        .unwrap();
    s.rule_shot_add(r1, None).unwrap();
    s.rules_reorder(t.id, &[r3, r1, r2]).unwrap();
    let views = s.rule_delete(r1).unwrap();
    let order: Vec<(i64, i64)> = views.iter().map(|v| (v.id, v.position)).collect();
    assert_eq!(order, vec![(r3, 1), (r2, 2)]);
    let conn = db(&a);
    for table in [
        "template_rule_conditions",
        "template_rule_changes",
        "template_rule_shots",
    ] {
        assert_eq!(
            count(
                &conn,
                &format!("SELECT COUNT(*) FROM {table} WHERE rule_id=?1"),
                r1
            ),
            0,
            "{table}"
        );
    }
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM template_rules WHERE id=?1", r1),
        0
    );
}

#[test]
fn cr8_c13b_added_shot_ids_are_never_reused_nor_a_type_id() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let s = rules(&a);
    let r = s.rule_add(t.id).unwrap()[0].id;
    let added = |views: Vec<RuleView>| {
        views[0]
            .shots
            .iter()
            .find(|v| v.mark == ShotMark::Added)
            .map(|v| v.container.id)
    };
    let s1 = added(s.rule_shot_add(r, None).unwrap()).unwrap();
    assert_eq!(added(s.rule_shot_remove(s1).unwrap()), None);
    let s2 = added(s.rule_shot_add(r, None).unwrap()).unwrap();
    assert!(s1 >= RULE_SHOT_ID_BASE, "{s1}");
    assert!(s2 > s1, "{s2} > {s1}");
    let conn = db(&a);
    for id in [s1, s2] {
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM template_containers WHERE id=?1",
                id
            ),
            0
        );
    }
}

#[test]
fn cr8_c13c_a_rule_is_named_from_its_conditions_until_renamed() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    let named = only(rules(&a).rule_name_set(r, "2 ext").unwrap());
    assert_eq!(named.display_name, "2 ext");
    assert_eq!(named.name.as_deref(), Some("2 ext"));
    let blank = only(rules(&a).rule_name_set(r, "  ").unwrap());
    assert_eq!(blank.display_name, "Extensions is 2");
    assert_eq!(blank.name, None);
}

#[test]
fn cr8_c14a_an_older_database_opens_with_the_tables() {
    let mut a = app();
    let t = table(&a);
    {
        let conn = db(&a);
        for table in TABLES {
            conn.execute(&format!("DROP TABLE {table}"), []).unwrap();
        }
    }
    a.kill_and_restart().unwrap();
    let conn = db(&a);
    for table in TABLES {
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                [table],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            1,
            "{table}"
        );
    }
    let reopened = templates(&a).get("Table").unwrap().unwrap();
    assert_eq!(reopened.containers, t.containers);
    assert_eq!(rules(&a).rules(t.id).unwrap(), vec![]);
}

#[test]
fn cr8_c14b_delete_session_removes_its_rule_row() {
    let a = app();
    table(&a);
    let (_, opened) = a
        .items()
        .create_local("C14B", "C14B", "Table", None)
        .unwrap();
    let s = opened.session.id;
    let conn = db(&a);
    conn.execute(
        "INSERT INTO session_template_rules(session_id, rule_id, slots) VALUES (?1, NULL, '[]')",
        params![s],
    )
    .unwrap();
    session_delete::delete(&a.app.handles(), s).unwrap();
    assert_eq!(
        count(
            &conn,
            "SELECT COUNT(*) FROM session_template_rules WHERE session_id=?1",
            s
        ),
        0
    );
}

#[test]
fn cr8_c15a_a_field_removed_from_the_form_is_unavailable() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    rules(&a)
        .rule_conditions_set(
            r,
            vec![
                ext2(),
                cond("table_shape", TestKind::AnyOf, &["Round"], None),
            ],
        )
        .unwrap();
    let layout: Vec<PresetField> = [
        "custom.extensions",
        "custom.quantity",
        "custom.width",
        "custom.folding",
    ]
    .iter()
    .map(|key| PresetField {
        key: (*key).to_owned(),
        default: None,
    })
    .collect();
    a.store()
        .transaction(&mut |tx| {
            tx.put_attribute_preset(&Preset {
                item_type: "Table".into(),
                group: AttributeGroup::Details,
                layout: layout.clone(),
            })
        })
        .unwrap();
    let view = only(rules(&a).rules(t.id).unwrap());
    let shape = view
        .conditions
        .iter()
        .find(|c| c.condition.key == "custom.table_shape")
        .unwrap();
    assert_eq!(shape.state, ConditionState::Unavailable);
    assert!(!view.usable);
    assert!(
        view.sentence
            .ends_with(" — not used until every condition is complete"),
        "{}",
        view.sentence
    );
}

#[test]
fn cr8_c15b_an_option_the_shop_removed_stays_visible_as_stale() {
    let a = app();
    shop(&a);
    let t = table(&a);
    let (r, _) = r2(&a, &t);
    rules(&a)
        .rule_conditions_set(
            r,
            vec![
                ext2(),
                cond("table_shape", TestKind::AnyOf, &["Round", "Oval"], None),
            ],
        )
        .unwrap();
    a.attributes(Some(SHOP))
        .import_definitions(SHOP, definitions(&["Round", "Square"]))
        .unwrap();
    let view = only(rules(&a).rules(t.id).unwrap());
    let shape = view
        .conditions
        .iter()
        .find(|c| c.condition.key == "custom.table_shape")
        .unwrap();
    assert_eq!(shape.state, ConditionState::Ready);
    assert_eq!(shape.condition.values, vec!["Round", "Oval"]);
    assert_eq!(shape.stale_values, vec!["Oval"]);
}

#[test]
fn cr8_c15c_rule_fields_are_the_comparable_shop_fields_of_the_form() {
    let a = app();
    shop(&a);
    let keys: Vec<String> = rules(&a)
        .rule_fields("Table")
        .unwrap()
        .into_iter()
        .map(|d| d.key)
        .collect();
    assert_eq!(
        keys,
        vec![
            "custom.extensions",
            "custom.table_shape",
            "custom.quantity",
            "custom.width",
            "custom.folding"
        ]
    );
}
