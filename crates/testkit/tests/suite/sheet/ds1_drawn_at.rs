use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition, Preset, PresetField, Provenance},
        dimension_guide::{
            DrawnAt, GuideEntity, GuideLineSpec, LineRule, LineSide, SetupEnd, SetupEnds,
        },
        property_rule::TestKind,
    },
    mechanisms::drawing_size::{FieldValues, ViewSize, view_size},
    services::{
        dimension_guide::DimensionGuideService,
        template_rules::{ConditionInput, TemplateRulesService},
        templates::TemplatesService,
    },
};
use psm_infra::{imaging::ImageOpsImpl, sqlite::store::SqliteStore};
use psm_testkit::TestApp;
use rusqlite::Connection;
use serde_json::json;

const TYPE: &str = "Sideboard";
fn app() -> TestApp {
    let a = TestApp::new().unwrap();
    let defs = [
        "width",
        "height",
        "depth",
        "extensions",
        "height_new",
        "height_alt",
    ]
    .into_iter()
    .map(|key| Definition {
        integration: "shopify".into(),
        key: key.into(),
        label: key.into(),
        core_type: if key == "extensions" {
            CoreType::DecimalList
        } else {
            CoreType::Decimal
        },
        choices: vec![],
        validations: json!({"unit_lengths_dmm": {"MILLIMETERS":10}, "length_cm":true}),
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    })
    .collect::<Vec<_>>();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &defs))
        .unwrap();
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    templates.container_add(t.id, None).unwrap();
    templates.container_add(t.id, None).unwrap();
    a
}
fn svc(a: &TestApp) -> DimensionGuideService<'_> {
    DimensionGuideService::new(a.store())
}
fn setup(a: &TestApp) -> (i64, i64, i64) {
    let s = svc(a);
    for key in ["width", "height", "depth", "extensions"] {
        s.dimension_add(TYPE, key).unwrap();
    }
    let template = a
        .store()
        .template_get(&psm_core::mechanisms::template::type_key(TYPE))
        .unwrap()
        .unwrap();
    let shot = template.containers[0].id;
    let front = s.view_add(TYPE, "Front", Some(shot), None).unwrap().views[0].id;
    let side = s.view_add(TYPE, "Side", Some(shot), None).unwrap().views[1].id;
    (front, side, template.id)
}
fn drawn(horizontal: &[&str], vertical: &[&str]) -> DrawnAt {
    DrawnAt {
        horizontal: horizontal.iter().map(|s| s.to_string()).collect(),
        vertical: vertical.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn ds1_c1a_reopened_confirmation() {
    let a = app();
    let (front, side, _) = setup(&a);
    svc(&a)
        .view_drawn_at_set(front, Some(drawn(&["width"], &["height"])))
        .unwrap();
    let reopened = SqliteStore::open(&a.app.paths).unwrap();
    let guide = DimensionGuideService::new(&reopened).get(TYPE).unwrap();
    assert_eq!(
        guide.views.iter().find(|v| v.id == front).unwrap().drawn_at,
        Some(drawn(&["width"], &["height"]))
    );
    assert_eq!(
        guide.views.iter().find(|v| v.id == side).unwrap().drawn_at,
        None
    );
}

#[test]
fn ds1_c1b_old_guide_tables_gain_empty_columns_once() {
    let a = app();
    let (front, _, _) = setup(&a);
    let conn = Connection::open(a.app.paths.db()).unwrap();
    for table in [
        "dimension_guide_views",
        "dimension_guide_set_views",
        "dimension_guide_set_changes",
    ] {
        conn.execute(&format!("ALTER TABLE {table} DROP COLUMN drawn_at"), [])
            .unwrap();
    }
    drop(conn);
    let first = SqliteStore::open(&a.app.paths).unwrap();
    assert_eq!(
        DimensionGuideService::new(&first)
            .get(TYPE)
            .unwrap()
            .views
            .iter()
            .find(|v| v.id == front)
            .unwrap()
            .drawn_at,
        None
    );
    drop(first);
    let second = SqliteStore::open(&a.app.paths).unwrap();
    let conn = Connection::open(a.app.paths.db()).unwrap();
    for table in [
        "dimension_guide_views",
        "dimension_guide_set_views",
        "dimension_guide_set_changes",
    ] {
        let n: i64 = conn
            .query_row(
                &format!("SELECT count(*) FROM pragma_table_info('{table}') WHERE name='drawn_at'"),
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1);
    }
    assert_eq!(
        DimensionGuideService::new(&second).get(TYPE).unwrap().views[0].drawn_at,
        None
    );
}

#[test]
fn ds1_c2a_set_override_and_follow() {
    let a = app();
    let (front, _, template) = setup(&a);
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    let set = rules.rule_add(template).unwrap()[0].id;
    svc(&a)
        .view_drawn_at_set(front, Some(drawn(&["width"], &["height"])))
        .unwrap();
    let view = svc(&a)
        .set_view_drawn_at_set(set, front, Some(drawn(&["width"], &["width"])))
        .unwrap();
    assert_eq!(
        view.guide.views[0].drawn_at,
        Some(drawn(&["width"], &["width"]))
    );
    assert_eq!(
        svc(&a).get(TYPE).unwrap().views[0].drawn_at,
        Some(drawn(&["width"], &["height"]))
    );
    assert_eq!(
        svc(&a)
            .set_view_drawn_at_set(set, front, None)
            .unwrap()
            .guide
            .views[0]
            .drawn_at,
        Some(drawn(&["width"], &["height"]))
    );
}

#[test]
fn ds1_c2b_set_shot_and_size_survive_each_other() {
    let a = app();
    let (front, _, template) = setup(&a);
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    let set = rules.rule_add(template).unwrap()[0].id;
    let shot = a
        .store()
        .template_get(&psm_core::mechanisms::template::type_key(TYPE))
        .unwrap()
        .unwrap()
        .containers[1]
        .id;
    svc(&a)
        .set_view_drawn_at_set(set, front, Some(drawn(&["width"], &["height"])))
        .unwrap();
    let view = svc(&a)
        .set_view_update(set, front, "Front", Some(shot))
        .unwrap();
    assert_eq!(
        view.guide.views[0].drawn_at,
        Some(drawn(&["width"], &["height"]))
    );
    assert_eq!(view.guide.views[0].container_id, Some(shot));
    let view = svc(&a)
        .set_view_drawn_at_set(set, front, Some(drawn(&["depth"], &["height"])))
        .unwrap();
    assert_eq!(
        view.guide.views[0].drawn_at,
        Some(drawn(&["depth"], &["height"]))
    );
    assert_eq!(view.guide.views[0].container_id, Some(shot));
}

#[test]
fn ds1_c8a_renames_original_and_set_drawn_at() {
    let a = app();
    let (front, _, template) = setup(&a);
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    let set = rules.rule_add(template).unwrap()[0].id;
    svc(&a)
        .view_drawn_at_set(front, Some(drawn(&["width"], &["height"])))
        .unwrap();
    svc(&a)
        .set_view_drawn_at_set(set, front, Some(drawn(&["depth"], &["height"])))
        .unwrap();
    let height = svc(&a)
        .get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == "height")
        .unwrap()
        .id;
    svc(&a).dimension_field(height, "height_new").unwrap();
    assert_eq!(
        svc(&a).get(TYPE).unwrap().views[0].drawn_at,
        Some(drawn(&["width"], &["height_new"]))
    );
    assert_eq!(
        svc(&a).set_get(TYPE, set).unwrap().guide.views[0].drawn_at,
        Some(drawn(&["depth"], &["height_new"]))
    );
    // The set-owned dimension is re-keyed only in that set.

    let a = app();
    let (front, _, template) = setup(&a);
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    let set = rules.rule_add(template).unwrap()[0].id;
    svc(&a).set_dimension_add(set, "height_new").unwrap();
    svc(&a)
        .set_view_drawn_at_set(set, front, Some(drawn(&["width"], &["height_new"])))
        .unwrap();
    let added = svc(&a)
        .set_get(TYPE, set)
        .unwrap()
        .guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == "height_new")
        .unwrap()
        .id;
    svc(&a)
        .set_dimension_field(set, added, "height_alt")
        .unwrap();
    assert_eq!(
        svc(&a).set_get(TYPE, set).unwrap().guide.views[0].drawn_at,
        Some(drawn(&["width"], &["height_alt"]))
    );
    assert_eq!(svc(&a).get(TYPE).unwrap().views[0].drawn_at, None);
}

#[test]
fn ds1_c7b_active_item_changes_suggestion_and_set_reports_stale_size() {
    let a = app();
    let (front, _, template) = setup(&a);
    let depth = svc(&a)
        .get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == "depth")
        .unwrap()
        .id;
    let width = svc(&a)
        .get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == "width")
        .unwrap()
        .id;
    let example = |row| {
        let mut spec = GuideLineSpec::extent(LineSide::Bottom);
        spec.rule = LineRule::Example;
        spec.row = row;
        spec.ends = Some(SetupEnds {
            a: SetupEnd {
                x: 0.1,
                y: 0.5,
                words: None,
            },
            b: SetupEnd {
                x: 0.9,
                y: 0.5,
                words: None,
            },
        });
        spec
    };
    svc(&a).line_set(front, width, example(0)).unwrap();
    svc(&a).line_set(front, depth, example(1)).unwrap();
    let before = svc(&a).drawn_at_view(TYPE, None).unwrap();
    assert_eq!(before[0].suggestion.horizontal, vec!["width"]);
    let (item, session) = a
        .items()
        .create_local("DS1-1", "Sideboard", TYPE, None)
        .unwrap();
    for (key, value) in [("width", "160"), ("depth", "200")] {
        a.attributes(Some("shopify"))
            .set_value(item.id, key, json!(value), Provenance::Human)
            .unwrap();
    }
    a.sessions().activate(session.session.id).unwrap();
    let active = svc(&a).drawn_at_view(TYPE, None).unwrap();
    assert_eq!(active[0].suggestion.horizontal, vec!["depth"]);
    let (_, other) = a
        .items()
        .create_local("DS1-OTHER", "Chair", "Chair", None)
        .unwrap();
    a.sessions().activate(other.session.id).unwrap();
    assert_eq!(
        svc(&a).drawn_at_view(TYPE, None).unwrap()[0]
            .suggestion
            .horizontal,
        vec!["width"]
    );
    a.sessions().activate(session.session.id).unwrap();
    svc(&a)
        .view_drawn_at_set(front, Some(drawn(&["depth"], &["height"])))
        .unwrap();
    let confirmed = svc(&a).drawn_at_view(TYPE, None).unwrap();
    assert!(confirmed[0].sizable);
    assert_eq!(confirmed[0].reason, None);
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    let set = rules.rule_add(template).unwrap()[0].id;
    svc(&a)
        .set_leave_out(set, GuideEntity::Dimension, depth)
        .unwrap();
    let stale = svc(&a).drawn_at_view(TYPE, Some(set)).unwrap();
    assert!(!stale[0].sizable);
    assert_eq!(stale[0].reason.as_deref(), Some("field_not_in_guide"));
    assert!(stale[0].follows_original);
    assert_eq!(stale[0].drawn_at, Some(drawn(&["depth"], &["height"])));
}

#[test]
fn ds1_c4_for_session_uses_set_guide_and_restores_size() {
    let a = app();
    let (front, _, template) = setup(&a);
    a.store()
        .transaction(&mut |tx| {
            tx.put_attribute_preset(&Preset {
                item_type: TYPE.into(),
                group: AttributeGroup::Details,
                layout: vec![PresetField {
                    key: "width".into(),
                    default: None,
                }],
            })
        })
        .unwrap();
    let (item, session) = a
        .items()
        .create_local("DS1-C4", "Table", TYPE, None)
        .unwrap();
    a.attributes(Some("shopify"))
        .set_value(item.id, "width", json!("180"), Provenance::Human)
        .unwrap();
    let s = svc(&a);
    let values = FieldValues {
        values: [
            ("width".into(), json!("180")),
            ("extensions".into(), json!(["45", "45"])),
            ("height".into(), json!("75")),
        ]
        .into(),
        ..FieldValues::default()
    };
    let original = s.for_session(session.session.id).unwrap();
    assert_eq!(
        view_size(&original, &original.views[0], &values),
        ViewSize::NotSet
    );
    s.view_drawn_at_set(front, Some(drawn(&["width", "extensions"], &["height"])))
        .unwrap();
    let original = s.for_session(session.session.id).unwrap();
    assert_eq!(
        view_size(&original, &original.views[0], &values),
        ViewSize::Sized {
            width: 2700,
            height: 750
        }
    );
    let rules = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    let set = rules.rule_add(template).unwrap()[0].id;
    rules
        .rule_conditions_set(
            set,
            vec![ConditionInput {
                key: "width".into(),
                test: TestKind::GreaterThan,
                values: vec!["100".into()],
                unit: None,
            }],
        )
        .unwrap();
    let extension = s
        .get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == "extensions")
        .unwrap()
        .id;
    s.set_leave_out(set, GuideEntity::Dimension, extension)
        .unwrap();
    let set_guide = s.for_session(session.session.id).unwrap();
    assert_eq!(
        view_size(&set_guide, &set_guide.views[0], &values),
        ViewSize::NotSet
    );
    s.set_restore(set, GuideEntity::Dimension, extension)
        .unwrap();
    let restored = s.for_session(session.session.id).unwrap();
    assert_eq!(
        view_size(&restored, &restored.views[0], &values),
        ViewSize::Sized {
            width: 2700,
            height: 750
        }
    );
}
