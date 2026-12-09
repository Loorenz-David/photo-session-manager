use psm_core::{
    domain::{
        attribute::{AttributeGroup, CoreType, Definition},
        dimension_guide::{GuideLineSpec, LinePlacement},
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_testkit::TestApp;
use serde_json::json;
fn fx() -> (TestApp, i64, Vec<i64>) {
    let a = TestApp::new().unwrap();
    let defs = [
        ("custom.height", "Height"),
        ("custom.width", "Width"),
        ("custom.depth", "Depth"),
    ]
    .into_iter()
    .map(|(key, label)| Definition {
        integration: "shopify".into(),
        key: key.into(),
        label: label.into(),
        core_type: CoreType::Dimension,
        choices: vec![],
        validations: json!({"unit_lengths_dmm":{"CENTIMETERS":100}}),
        group: AttributeGroup::Details,
        description: None,
        writable: true,
    })
    .collect::<Vec<_>>();
    a.store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &defs))
        .unwrap();
    let g = DimensionGuideService::new(a.store());
    for (key, _) in [
        ("custom.height", "Height"),
        ("custom.width", "Width"),
        ("custom.depth", "Depth"),
    ] {
        g.dimension_add("Tables", key).unwrap();
    }
    let view = g.view_add("Tables", "Front", None, None).unwrap().views[0].id;
    let dims = g
        .get("Tables")
        .unwrap()
        .dimensions
        .iter()
        .map(|d| d.id)
        .collect();
    (a, view, dims)
}
fn service(a: &TestApp) -> DimensionGuideService<'_> {
    DimensionGuideService::new(a.store())
}
fn spec(placement: Option<&str>) -> GuideLineSpec {
    let mut v = json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","row":0});
    if let Some(p) = placement {
        v["placement"] = json!(p);
    }
    serde_json::from_value(v).unwrap()
}
#[test]
fn cr36_c7a_across_leaves_row_free() {
    let (a, v, d) = fx();
    service(&a).line_set(v, d[1], spec(None)).unwrap();
    service(&a)
        .line_set(
            v,
            d[2],
            GuideLineSpec::extent(psm_core::domain::dimension_guide::LineSide::Bottom),
        )
        .unwrap();
    let g = service(&a).get("Tables").unwrap();
    for id in [d[1], d[2]] {
        assert_eq!(
            g.lines
                .iter()
                .find(|l| l.view_id == v && l.dimension_id == id)
                .unwrap()
                .spec
                .row,
            0
        );
    }
}
#[test]
fn cr36_c7b_back_outside_moves_to_free_row() {
    let (a, v, d) = fx();
    service(&a).line_set(v, d[1], spec(None)).unwrap();
    service(&a)
        .line_set(
            v,
            d[2],
            GuideLineSpec::extent(psm_core::domain::dimension_guide::LineSide::Bottom),
        )
        .unwrap();
    service(&a)
        .line_set(v, d[1], spec(Some("outside")))
        .unwrap();
    let g = service(&a).get("Tables").unwrap();
    let line = g
        .lines
        .iter()
        .find(|l| l.view_id == v && l.dimension_id == d[1])
        .unwrap();
    assert_eq!(line.spec.placement(), LinePlacement::Outside);
    assert_eq!(line.spec.row, 1);
    assert_eq!(
        serde_json::to_value(&line.spec).unwrap()["placement"],
        "outside"
    );
}
#[test]
fn cr36_c7c_new_gap_across_by_default() {
    let (a, v, d) = fx();
    service(&a).line_set(v, d[0], spec(None)).unwrap();
    let g = service(&a).get("Tables").unwrap();
    let line = g
        .lines
        .iter()
        .find(|l| l.view_id == v && l.dimension_id == d[0])
        .unwrap();
    assert_eq!(line.spec.placement(), LinePlacement::Across);
    assert!(
        serde_json::to_value(&line.spec)
            .unwrap()
            .get("placement")
            .is_none()
    );
}
