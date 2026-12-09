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

fn fx_sum() -> (TestApp, i64, Vec<i64>) {
    let (a, v, d) = fx();
    service(&a)
        .line_set(v, d[2], {
            let mut s = GuideLineSpec::extent(psm_core::domain::dimension_guide::LineSide::Bottom);
            s.row = 1;
            s
        })
        .unwrap();
    (a, v, d)
}
fn slot_lines(a: &TestApp, v: i64) -> Vec<psm_core::domain::dimension_guide::GuideLine> {
    service(a)
        .get("Tables")
        .unwrap()
        .lines
        .into_iter()
        .filter(|l| {
            l.view_id == v && l.dimension_id >= psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE
        })
        .collect()
}
#[test]
fn cr36_c10a_sum_beside_members() {
    let (a, v, d) = fx_sum();
    let before = service(&a).get("Tables").unwrap().lines;
    service(&a).line_sum_add(v, &[d[2], d[1]]).unwrap();
    let all = service(&a).get("Tables").unwrap().lines;
    assert_eq!(all.len(), 4);
    assert_eq!(&all[..3], &before[..]);
    let sum = slot_lines(&a, v).pop().unwrap();
    assert_eq!(
        sum.dimension_id,
        psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE
    );
    assert_eq!(sum.spec.sum_of, [d[1], d[2]]);
    assert_eq!(sum.spec.row, 2);
    assert_eq!(sum.spec.placement(), LinePlacement::Outside);
}
#[test]
fn cr36_c10b_duplicate_and_slots() {
    let (a, v, d) = fx_sum();
    service(&a).line_sum_add(v, &[d[2], d[1]]).unwrap();
    assert_eq!(
        service(&a)
            .line_sum_add(v, &[d[1], d[2]])
            .unwrap_err()
            .to_string(),
        "invalid_value: this sum is already on the view"
    );
    service(&a).line_sum_add(v, &[d[0], d[1]]).unwrap();
    assert_eq!(
        slot_lines(&a, v)
            .iter()
            .map(|l| l.dimension_id)
            .collect::<Vec<_>>(),
        [
            psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE,
            psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE + 1
        ]
    );
}
#[test]
fn cr36_c10c_sum_refusals() {
    let (a, v, d) = fx_sum();
    for (ids, msg) in [
        (vec![d[1]], "a sum needs two or more dimensions"),
        (vec![d[1], d[1]], "a dimension is in the sum once"),
    ] {
        assert!(
            service(&a)
                .line_sum_add(v, &ids)
                .unwrap_err()
                .to_string()
                .contains(msg)
        );
    }
    assert!(matches!(
        service(&a).line_sum_add(v, &[d[1], 999999]),
        Err(psm_core::Error::NotFound(_))
    ));
    service(&a).line_sum_add(v, &[d[1], d[2]]).unwrap();
    let slot = psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE;
    let parts = serde_json::from_value(
        json!({"rule":"parts","part":"x","total":false,"side":"top","row":0,"sum_of":[d[1],d[2]]}),
    )
    .unwrap();
    assert!(
        service(&a)
            .line_set(v, slot, parts)
            .unwrap_err()
            .to_string()
            .contains("a sum line cannot be repeated parts")
    );
    let empty = GuideLineSpec::extent(psm_core::domain::dimension_guide::LineSide::Bottom);
    assert!(
        service(&a)
            .line_set(v, slot, empty)
            .unwrap_err()
            .to_string()
            .contains("a sum needs a dimension")
    );
    let total = serde_json::from_value(
        json!({"rule":"parts","part":"x","total":true,"side":"top","row":0}),
    )
    .unwrap();
    assert!(
        service(&a)
            .line_set(v, d[0], total)
            .unwrap_err()
            .to_string()
            .contains("the total is now a sum line")
    );
}
#[test]
fn cr36_c10d_set_member_left_out_and_remove() {
    use psm_core::domain::dimension_guide::GuideEntity;
    use psm_core::services::{template_rules::TemplateRulesService, templates::TemplatesService};
    use psm_infra::imaging::ImageOpsImpl;
    let (a, v, d) = fx_sum();
    let t = TemplatesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
    );
    let template = t.create("Tables").unwrap();
    let r = TemplateRulesService::new(
        a.store(),
        a.clock.as_ref(),
        &ImageOpsImpl,
        a.app.paths.root.join("templates"),
        Some("shopify"),
    );
    let set = r.rule_add(template.id).unwrap()[0].id;
    service(&a).line_sum_add(v, &[d[2], d[1]]).unwrap();
    let slot = psm_core::mechanisms::dimension_guide::SUM_SLOT_BASE;
    let g = service(&a)
        .set_leave_out(set, GuideEntity::Dimension, d[1])
        .unwrap();
    assert!(
        !g.guide
            .lines
            .iter()
            .any(|l| l.view_id == v && l.dimension_id == slot)
    );
    assert_eq!(slot_lines(&a, v).len(), 1);
    service(&a).dimension_remove(d[1]).unwrap();
    assert!(slot_lines(&a, v).is_empty());
    assert_eq!(service(&a).dimension_usage(d[2]).unwrap(), ["Front"]);
}
