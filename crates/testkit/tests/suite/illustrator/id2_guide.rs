use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        dimension_guide::{GuideLineSpec, LineSide},
    },
    services::{dimension_guide::DimensionGuideService, templates::TemplatesService},
};
use psm_infra::{imaging::ImageOpsImpl, sqlite::store::SqliteStore};
use psm_testkit::TestApp;
use rusqlite::Connection;
use serde_json::json;

const TYPE: &str = "Dining chairs";
fn app() -> TestApp {
    let a = TestApp::new().unwrap();
    let definitions = [
        ("custom.width", "Width", CoreType::Dimension),
        ("custom.height", "Height", CoreType::Dimension),
        ("custom.seat_height", "Seat height", CoreType::Dimension),
        // CR34: a Dimension field that declares no unit lengths (a decimal is a length in cm since
        // LC3 (a), so the field that is not eligible is a Dimension without them).
        ("custom.volume", "Volume", CoreType::Dimension),
        ("custom.designer", "Designer", CoreType::Text),
    ]
    .into_iter()
    .map(|(key, label, core_type)| Definition {
        integration: "shopify".into(),
        key: key.into(),
        label: label.into(),
        core_type,
        choices: vec![],
        validations: if core_type == CoreType::Dimension && key != "custom.volume" {
            json!({"unit_lengths_dmm":{"CENTIMETERS":100},"unit_names":{"cm":"CENTIMETERS"}})
        } else {
            json!({})
        },
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    })
    .collect::<Vec<_>>();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &definitions))
        .unwrap();
    a
}
fn service(a: &TestApp) -> DimensionGuideService<'_> {
    DimensionGuideService::new(a.store())
}
fn template(a: &TestApp) -> Vec<i64> {
    let templates = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = templates.create(TYPE).unwrap();
    let t = templates.container_add(t.id, None).unwrap();
    templates
        .container_add(t.id, None)
        .unwrap()
        .containers
        .iter()
        .map(|c| c.id)
        .collect()
}
fn two_dimensions(a: &TestApp) -> (i64, i64) {
    let s = service(a);
    s.dimension_add(TYPE, "custom.width").unwrap();
    let guide = s.dimension_add(TYPE, "custom.height").unwrap();
    (guide.dimensions[0].id, guide.dimensions[1].id)
}
fn spec(value: serde_json::Value) -> GuideLineSpec {
    serde_json::from_value(value).unwrap()
}

#[test]
fn id2_c1a_fresh_and_second_open_keep_six_tables() {
    let a = app();
    // DS1: ensure_drawn_at_columns adds drawn_at to dimension_guide_views.
    let expected = [
        "dimension_guide_dimensions",
        "dimension_guide_views",
        "dimension_guide_lines",
        "dimension_guide_references",
        "illustration_drawings",
        "illustrations",
    ];
    let columns = |conn: &Connection| {
        expected
            .iter()
            .map(|table| {
                let mut stmt = conn
                    .prepare(&format!("PRAGMA table_info({table})"))
                    .unwrap();
                (
                    *table,
                    stmt.query_map([], |row| row.get::<_, String>(1))
                        .unwrap()
                        .collect::<rusqlite::Result<Vec<_>>>()
                        .unwrap(),
                )
            })
            .collect::<Vec<_>>()
    };
    let before = columns(&Connection::open(a.app.paths.db()).unwrap());
    assert_eq!(
        before.iter().map(|(table, _)| *table).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        before
            .iter()
            .map(|(_, names)| names.iter().map(String::as_str).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        vec![
            vec![
                "id",
                "item_type",
                "position",
                "attribute_key",
                "label",
                "hint",
                "required",
                "count_key"
            ],
            vec![
                "id",
                "item_type",
                "position",
                "name",
                "container_id",
                "detail_of",
                "drawn_at"
            ],
            vec!["id", "view_id", "dimension_id", "position", "spec"],
            vec![
                "view_id",
                "drawing_sha",
                "geometry",
                "kept_at",
                "from_illustration_id"
            ],
            vec![
                "id",
                "session_id",
                "item_id",
                "source_photo_id",
                "run_id",
                "drawing_sha",
                "other_sha",
                "source",
                "check_outcome",
                "reason",
                "findings",
                "iou",
                "created_at"
            ],
            vec![
                "id",
                "session_id",
                "item_id",
                "view_id",
                "drawing_id",
                "source_photo_id",
                "state",
                "approved",
                "reason",
                "geometry",
                "human_points",
                "values_snapshot",
                "webp_sha",
                "changed_at",
                "approved_by",
                "lines_snapshot",
                "export_shape",
                "layout_version",
                "not_on_piece",
                // UCe (FR.3): the drawing's framing.
                "framing",
                // DS5 (MC-DI13): the delivered file's format and the sheet key.
                "file_format",
                "sheet_key"
            ],
        ]
    );
    let reopened = SqliteStore::open(&a.app.paths).unwrap();
    drop(reopened);
    assert_eq!(
        columns(&Connection::open(a.app.paths.db()).unwrap()),
        before
    );
}

#[test]
fn id2_c2b_only_declared_dimension_fields_are_eligible() {
    let a = app();
    let mut definitions = Vec::new();
    a.store()
        .transaction(&mut |tx| {
            definitions = tx.attribute_definitions("shopify")?;
            Ok(())
        })
        .unwrap();
    definitions.retain(|d| {
        matches!(
            d.key.as_str(),
            "custom.width" | "custom.volume" | "custom.designer"
        )
    });
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &definitions))
        .unwrap();
    let fields = service(&a).fields().unwrap();
    assert_eq!(
        fields
            .iter()
            .map(|field| field.key.as_str())
            .collect::<Vec<_>>(),
        ["custom.width"]
    );
    assert_eq!(
        fields
            .iter()
            .find(|field| field.key == "custom.width")
            .unwrap()
            .label,
        "Width"
    );
    assert_eq!(
        fields
            .iter()
            .find(|field| field.key == "custom.width")
            .unwrap()
            .unit_names,
        json!({"cm":"CENTIMETERS"})
    );
}

#[test]
fn id2_c3a_dimension_add_refuses_duplicate_and_text() {
    let a = app();
    let s = service(&a);
    let guide = s.dimension_add(TYPE, "custom.width").unwrap();
    assert_eq!(
        (
            guide.dimensions[0].required,
            guide.dimensions[0].label.as_ref(),
            guide.dimensions[0].hint.as_ref()
        ),
        (true, None, None)
    );
    assert!(
        matches!(s.dimension_add(TYPE,"custom.width"), Err(Error::InvalidValue(message)) if message.contains("duplicate"))
    );
    assert!(
        matches!(s.dimension_add(TYPE,"custom.designer"), Err(Error::NotADimensionField(key)) if key == "custom.designer")
    );
}

#[test]
fn id2_c3b_dimension_update_and_reorder_persist() {
    let a = app();
    let (width, height) = two_dimensions(&a);
    let s = service(&a);
    s.dimension_update(
        height,
        Some("Seat height".into()),
        Some("Floor to seat top".into()),
        false,
    )
    .unwrap();
    let guide = s.dimensions_reorder(TYPE, &[height, width]).unwrap();
    assert_eq!(
        guide.dimensions.iter().map(|d| d.id).collect::<Vec<_>>(),
        [height, width]
    );
    assert_eq!(
        (
            guide.dimensions[0].label.as_deref(),
            guide.dimensions[0].hint.as_deref(),
            guide.dimensions[0].required
        ),
        (Some("Seat height"), Some("Floor to seat top"), false)
    );
}

#[test]
fn id2_c3c_usage_and_remove_cascade_lines() {
    let a = app();
    let containers = template(&a);
    let (width, _) = two_dimensions(&a);
    let s = service(&a);
    s.view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap();
    s.view_add(TYPE, "Side", Some(containers[1]), None).unwrap();
    assert_eq!(s.dimension_usage(width).unwrap(), ["Front", "Side"]);
    let guide = s.dimension_remove(width).unwrap();
    assert!(guide.dimensions.iter().all(|d| d.id != width));
    assert!(guide.lines.iter().all(|line| line.dimension_id != width));
}

#[test]
fn id2_c4a_new_view_gets_two_extent_lines_and_refuses_other_template() {
    let a = app();
    let containers = template(&a);
    two_dimensions(&a);
    let s = service(&a);
    let guide = s
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap();
    assert_eq!(
        guide
            .lines
            .iter()
            .map(|line| (line.spec.side, line.spec.row))
            .collect::<Vec<_>>(),
        [(LineSide::Bottom, 0), (LineSide::Right, 0)]
    );
    let other = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let t = other
        .container_add(other.create("Other").unwrap().id, None)
        .unwrap();
    assert!(matches!(
        s.view_add(TYPE, "Other", Some(t.containers[0].id), None),
        Err(Error::ViewSourceInvalid(_))
    ));
}

#[test]
fn id2_c4b_detail_view_rename_reorder_and_none_source() {
    let a = app();
    let containers = template(&a);
    two_dimensions(&a);
    let s = service(&a);
    let front = s
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap()
        .views[0]
        .id;
    let detail = s
        .view_add(TYPE, "Back detail", Some(containers[0]), Some(front))
        .unwrap()
        .views[1]
        .id;
    s.view_update(detail, "Seat detail", None).unwrap();
    let guide = s.views_reorder(TYPE, &[detail, front]).unwrap();
    assert_eq!(
        (
            guide.views[0].name.as_str(),
            guide.views[0].detail_of,
            guide.views[0].container_id
        ),
        ("Seat detail", Some(front), None)
    );
}

#[test]
fn id2_c4c_remove_view_clears_its_illustrations_and_reference() {
    let a = app();
    let containers = template(&a);
    two_dimensions(&a);
    let s = service(&a);
    let view = s
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap()
        .views[0]
        .id;
    let conn = Connection::open(a.app.paths.db()).unwrap();
    conn.execute("INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,'abc','{}',1)",[view]).unwrap();
    for session in [1, 2] {
        conn.execute("INSERT INTO illustrations(session_id,item_id,view_id,state,changed_at) VALUES (?1,1,?2,'to_check',1)",rusqlite::params![session,view]).unwrap();
    }
    let guide = s.view_remove(view).unwrap();
    assert!(guide.views.is_empty() && guide.lines.is_empty() && guide.references.is_empty());
    assert_eq!(
        conn.query_row(
            "SELECT count(*) FROM illustrations WHERE view_id=?1",
            [view],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
}

#[test]
fn id2_c5a_spots_direction_defaults_from_ends() {
    let a = app();
    let containers = template(&a);
    two_dimensions(&a);
    let s = service(&a);
    let guide = s.dimension_add(TYPE, "custom.seat_height").unwrap();
    let third = guide.dimensions[2].id;
    let view = s
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap()
        .views[0]
        .id;
    let named = spec(
        json!({"rule":"spots","a":{"spot":"front left corner of the seat"},"b":{"spot":"front right corner of the seat"},"side":"bottom","row":1}),
    );
    let floor = spec(
        json!({"rule":"spots","a":{"spot":"top of the seat"},"b":"floor","side":"right","row":1}),
    );
    let guide = s.line_set(view, third, named).unwrap();
    assert_eq!(
        guide.lines[2].spec.direction,
        psm_core::domain::dimension_guide::LineDirection::Aligned
    );
    s.line_remove(guide.lines[2].id).unwrap();
    let guide = s.line_set(view, third, floor).unwrap();
    assert_eq!(
        guide.lines[2].spec.direction,
        psm_core::domain::dimension_guide::LineDirection::Straight
    );
}

#[test]
fn id2_c5b_line_set_rejects_bad_spec_and_duplicate_dimension() {
    let a = app();
    let containers = template(&a);
    let (width, _) = two_dimensions(&a);
    let s = service(&a);
    let guide = s
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap();
    let view = guide.views[0].id;
    for value in [
        json!({"rule":"extent","side":"bottom","direction":"aligned"}),
        json!({"rule":"gap","side":"bottom","at":1.5,"pick":"outermost"}),
        json!({"rule":"gap","side":"bottom","at":0.1,"pick":{"nth":0}}),
        json!({"rule":"spots","side":"right","a":"floor","b":"floor"}),
    ] {
        let parsed = serde_json::from_value::<GuideLineSpec>(value);
        if let Ok(spec) = parsed {
            assert!(matches!(
                s.line_set(view, width, spec),
                Err(Error::InvalidValue(_))
            ));
        }
    }
    let updated = s
        .line_set(view, width, GuideLineSpec::extent(LineSide::Bottom))
        .unwrap();
    assert_eq!(updated.lines.len(), 2);
    assert_eq!(updated.lines[0].id, guide.lines[0].id);
}

#[test]
fn id2_c5c_remove_line_keeps_other_positions() {
    let a = app();
    let containers = template(&a);
    two_dimensions(&a);
    let s = service(&a);
    let guide = s
        .view_add(TYPE, "Front", Some(containers[0]), None)
        .unwrap();
    let guide = s.line_remove(guide.lines[0].id).unwrap();
    assert_eq!(guide.lines.len(), 1);
    assert_eq!(guide.lines[0].position, 0);
}

#[test]
fn id2_c6d_guide_with_no_rows_is_empty() {
    let a = app();
    let guide = service(&a).get("No guide").unwrap();
    assert!(
        guide.dimensions.is_empty()
            && guide.views.is_empty()
            && guide.lines.is_empty()
            && guide.references.is_empty()
    );
}

#[test]
fn id2_c6e_missing_shop_field_stays_visible_and_flagged() {
    let a = app();
    let s = service(&a);
    s.dimension_add(TYPE, "custom.width").unwrap();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &[]))
        .unwrap();
    let guide = s.get(TYPE).unwrap();
    assert_eq!(guide.dimensions.len(), 1);
    assert!(guide.dimensions[0].field_missing);
}
