use psm_core::{
    Error,
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        dimension_guide::{GuideLineSpec, LineSide},
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_testkit::TestApp;
use serde_json::json;

const TYPE: &str = "Sideboards";
fn app(fields: &[(&str, &str)]) -> TestApp {
    let a = TestApp::new().unwrap();
    let definitions = fields
        .iter()
        .map(|(key, label)| Definition {
            integration: "shopify".into(),
            key: (*key).into(),
            label: (*label).into(),
            core_type: CoreType::Dimension,
            choices: vec![],
            validations: json!({"unit_lengths_dmm":{"CENTIMETERS":100}}),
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
fn add(a: &TestApp, keys: &[&str]) -> Vec<i64> {
    let s = service(a);
    for key in keys {
        s.dimension_add(TYPE, key).unwrap();
    }
    s.get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .map(|d| d.id)
        .collect()
}
fn view(a: &TestApp) -> i64 {
    service(a)
        .view_add(TYPE, "Front", None, None)
        .unwrap()
        .views[0]
        .id
}
fn spec(side: &str, row: u32, rule: &str) -> GuideLineSpec {
    serde_json::from_value(json!({"rule":rule,"side":side,"row":row})).unwrap()
}
fn current_lines(a: &TestApp, view_id: i64) -> Vec<(i64, LineSide, u32, i64)> {
    service(a)
        .get(TYPE)
        .unwrap()
        .lines
        .into_iter()
        .filter(|l| l.view_id == view_id)
        .map(|l| (l.dimension_id, l.spec.side, l.spec.row, l.id))
        .collect()
}
#[test]
fn ic1_c6a_sideboard_starts_width_bottom_height_right() {
    let a = app(&[
        ("custom.height_dimension", "Height"),
        ("custom.width_dimension", "Width"),
        ("custom.depth_dimension", "Depth"),
    ]);
    let ids = add(
        &a,
        &[
            "custom.height_dimension",
            "custom.width_dimension",
            "custom.depth_dimension",
        ],
    );
    let v = view(&a);
    let lines = current_lines(&a, v);
    assert_eq!(
        lines.iter().map(|l| (l.0, l.1, l.2)).collect::<Vec<_>>(),
        [(ids[1], LineSide::Bottom, 0), (ids[0], LineSide::Right, 0)]
    );
}
#[test]
fn ic1_c6b_localised_height_starts_right() {
    let a = app(&[("custom.matt_a", "Höjd"), ("custom.bredd", "Bredd")]);
    let ids = add(&a, &["custom.matt_a", "custom.bredd"]);
    let v = view(&a);
    assert_eq!(
        current_lines(&a, v)
            .iter()
            .map(|l| (l.0, l.1))
            .collect::<Vec<_>>(),
        [(ids[1], LineSide::Bottom), (ids[0], LineSide::Right)]
    );
}
#[test]
fn ic1_c6c_missing_width_or_height() {
    let a = app(&[("custom.width", "Width"), ("custom.depth", "Depth")]);
    let ids = add(&a, &["custom.width", "custom.depth"]);
    let v = view(&a);
    assert_eq!(
        current_lines(&a, v)
            .iter()
            .map(|l| (l.0, l.1))
            .collect::<Vec<_>>(),
        [(ids[0], LineSide::Bottom)]
    );
    let b = app(&[
        ("custom.seat_height", "Seat height"),
        ("custom.height", "Height"),
    ]);
    let ids = add(&b, &["custom.seat_height", "custom.height"]);
    let v = view(&b);
    assert_eq!(
        current_lines(&b, v)
            .iter()
            .map(|l| (l.0, l.1))
            .collect::<Vec<_>>(),
        [(ids[0], LineSide::Right)]
    );
    let c = app(&[]);
    let v = view(&c);
    assert!(current_lines(&c, v).is_empty());
}
#[test]
fn ic1_c7a_add_height_then_width_to_next_free_row() {
    let a = app(&[
        ("custom.depth", "Depth"),
        ("custom.height", "Height"),
        ("custom.width", "Width"),
    ]);
    let depth = add(&a, &["custom.depth"])[0];
    let v = view(&a);
    let s = service(&a);
    let height = s.dimension_add(TYPE, "custom.height").unwrap().dimensions[1].id;
    let width = s.dimension_add(TYPE, "custom.width").unwrap().dimensions[2].id;
    s.line_add(v, height).unwrap();
    s.line_add(v, width).unwrap();
    assert_eq!(
        current_lines(&a, v)
            .iter()
            .map(|l| (l.0, l.1, l.2))
            .collect::<Vec<_>>(),
        [
            (depth, LineSide::Bottom, 0),
            (height, LineSide::Right, 0),
            // DS8 re-derivation (08D §32 point 8): a second width goes above the piece.
            (width, LineSide::Top, 0)
        ]
    );
}
#[test]
fn ic1_c7b_add_fills_hole() {
    let a2 = app(&[
        ("custom.width", "Width"),
        ("custom.depth", "Depth"),
        ("custom.length", "Length"),
    ]);
    let ids = add(&a2, &["custom.width", "custom.depth", "custom.length"]);
    let v = view(&a2);
    let s = service(&a2);
    // DS8 re-derivation (08D §32 point 8): the second width goes above, on the free row there.
    s.line_set(v, ids[0], spec("bottom", 0, "extent")).unwrap();
    s.line_set(v, ids[1], spec("top", 1, "extent")).unwrap();
    let guide = s.line_add(v, ids[2]).unwrap();
    let added = guide
        .lines
        .iter()
        .find(|l| l.dimension_id == ids[2])
        .unwrap();
    assert_eq!((added.spec.side, added.spec.row), (LineSide::Top, 0));
}
#[test]
fn ic1_c7c_duplicate_add_refused_unchanged() {
    let a = app(&[("custom.width", "Width")]);
    let ids = add(&a, &["custom.width"]);
    let v = view(&a);
    let before = service(&a).get(TYPE).unwrap();
    assert!(matches!(
        service(&a).line_add(v, ids[0]),
        Err(Error::DimensionAlreadyInView)
    ));
    assert_eq!(service(&a).get(TYPE).unwrap(), before);
}
#[test]
fn ic1_c8a_edit_preserves_line_identity() {
    let a = app(&[("custom.height", "Height")]);
    let ids = add(&a, &["custom.height"]);
    let v = view(&a);
    let before = current_lines(&a, v);
    let guide = service(&a)
        .line_set(v, ids[0], spec("left", 0, "extent"))
        .unwrap();
    assert_eq!(guide.lines.len(), 1);
    assert_eq!(guide.lines[0].id, before[0].3);
    assert_eq!(
        (guide.lines[0].spec.side, guide.lines[0].spec.row),
        (LineSide::Left, 0)
    );
}
#[test]
fn ic1_c8b_taken_place_refuses_and_reports_holder() {
    let a = app(&[("custom.width", "Width"), ("custom.depth", "Depth")]);
    let ids = add(&a, &["custom.width", "custom.depth"]);
    let v = view(&a);
    let before = service(&a).get(TYPE).unwrap();
    let holder = before.lines[0].id;
    let err = service(&a)
        .line_set(v, ids[1], spec("bottom", 0, "extent"))
        .unwrap_err();
    let (code, data) = err.code_and_data();
    assert_eq!(code, "line_place_taken");
    assert_eq!(data.get("side").unwrap(), "bottom");
    assert_eq!(data.get("row").unwrap(), "0");
    assert_eq!(data.get("line_id").unwrap(), &holder.to_string());
    assert_eq!(service(&a).get(TYPE).unwrap(), before);
}
#[test]
fn ic1_c8c_older_duplicate_place_stays_editable() {
    let a = app(&[("custom.height", "Height"), ("custom.depth", "Depth")]);
    let ids = add(&a, &["custom.height", "custom.depth"]);
    let v = view(&a);
    let mut guide = service(&a).get(TYPE).unwrap();
    guide
        .lines
        .iter_mut()
        .find(|line| line.dimension_id == ids[1])
        .unwrap()
        .spec = spec("right", 0, "extent");
    a.store().dimension_guide_replace(&guide).unwrap();
    let s = service(&a);
    s.line_set(
        v,
        ids[1],
        serde_json::from_value(
            json!({"rule":"gap","at":0.1,"pick":"outermost","side":"right","row":0}),
        )
        .unwrap(),
    )
    .unwrap();
    s.line_set(v, ids[1], spec("right", 1, "extent")).unwrap();
    let lines = current_lines(&a, v);
    assert_eq!(lines.iter().find(|line| line.0 == ids[0]).unwrap().2, 0);
    assert_eq!(lines.iter().find(|line| line.0 == ids[1]).unwrap().2, 1);
}
#[test]
fn ic1_c8d_duplicate_import_content_refused_before_store() {
    let a = app(&[("custom.width", "Width"), ("custom.depth", "Depth")]);
    let ids = add(&a, &["custom.width", "custom.depth"]);
    let v = view(&a);
    let before = service(&a).get(TYPE).unwrap();
    let mut imported = before.clone();
    imported
        .lines
        .push(psm_core::domain::dimension_guide::GuideLine {
            id: -1,
            view_id: v,
            dimension_id: ids[1],
            position: 1,
            spec: spec("bottom", 0, "extent"),
        });
    let error = service(&a).replace(&imported).unwrap_err();
    let (code, data) = error.code_and_data();
    assert_eq!(code, "line_place_taken");
    assert_eq!(data.get("side").unwrap(), "bottom");
    assert_eq!(data.get("row").unwrap(), "0");
    assert_eq!(
        data.get("line_id").unwrap(),
        &before.lines[0].id.to_string()
    );
    assert!(error.to_string().contains("Front"));
    assert!(error.to_string().contains("Bottom") && error.to_string().contains("row 0"));
    assert_eq!(service(&a).get(TYPE).unwrap(), before);
}
