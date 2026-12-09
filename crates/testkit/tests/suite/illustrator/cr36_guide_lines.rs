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
fn va3a_c5d_service_stores_example_spec() {
    let (a, view, dimensions) = fx();
    let value = json!({"rule":"example","side":"bottom","ends":{"a":{"x":0.12345,"y":0.9,"words":"front left foot"},"b":{"x":0.88,"y":0.9}},"distance":1.5,"number_side":"above"});
    let spec: GuideLineSpec = serde_json::from_value(value.clone()).unwrap();
    service(&a).line_set(view, dimensions[1], spec).unwrap();
    let guide = service(&a).get("Tables").unwrap();
    let stored = guide
        .lines
        .iter()
        .find(|line| line.view_id == view && line.dimension_id == dimensions[1])
        .unwrap();
    let written = serde_json::to_value(&stored.spec).unwrap();
    assert_eq!(written["rule"], "example");
    assert_eq!(written["ends"]["a"]["x"], json!(0.1235));
    assert_eq!(written["distance"], json!(1.5));
    assert_eq!(written["number_side"], "above");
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

// ---- CR36·U5 (C18–C19): the update-time switch (LA6 (a)-(e)) at the store's open ----------------

mod switch {
    use psm_core::{
        domain::{
            attribute::{AttributeGroup, CoreType, Definition},
            dimension_guide::{GuideEntity, GuideLineSpec, LinePlacement, LineSide},
        },
        mechanisms::dimension_guide::SUM_SLOT_BASE,
        services::{
            dimension_guide::DimensionGuideService, template_rules::TemplateRulesService,
            templates::TemplatesService,
        },
    };
    use psm_infra::imaging::ImageOpsImpl;
    use psm_testkit::TestApp;
    use rusqlite::{Connection, params};
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    const TYPE: &str = "Tables";
    const X_KEY: &str = "custom.extensions";
    const Y_KEY: &str = "custom.leaves";

    struct Fx {
        a: TestApp,
        set: i64,
        front: i64,
        side: i64,
        /// Height, Width, Depth, Extensions (X).
        dims: Vec<i64>,
        /// The parts line of X on Front (`leaf`, top, row 0).
        l: i64,
    }

    fn service(a: &TestApp) -> DimensionGuideService<'_> {
        DimensionGuideService::new(a.store())
    }
    fn def(key: &str, label: &str, core_type: CoreType) -> Definition {
        Definition {
            integration: "shopify".into(),
            key: key.into(),
            label: label.into(),
            core_type,
            choices: vec![],
            validations: if core_type == CoreType::Dimension {
                json!({"unit_lengths_dmm":{"CENTIMETERS":100}})
            } else {
                json!({"min":"0"})
            },
            group: AttributeGroup::Details,
            description: None,
            writable: true,
        }
    }
    fn parts(part: &str, total: bool) -> GuideLineSpec {
        serde_json::from_value(
            json!({"rule":"parts","part":part,"total":total,"side":"top","row":0}),
        )
        .unwrap()
    }
    /// `fx()` of `ic2_sets.rs` with a set, plus Extensions X (a decimal list) and its parts line
    /// L on Front.
    fn fx() -> Fx {
        let a = TestApp::new().unwrap();
        let defs = vec![
            def("custom.height", "Height", CoreType::Dimension),
            def("custom.width", "Width", CoreType::Dimension),
            def("custom.depth", "Depth", CoreType::Dimension),
            def(X_KEY, "Extensions", CoreType::DecimalList),
            def(Y_KEY, "Leaves", CoreType::DecimalList),
        ];
        a.store()
            .transaction(&mut |tx| tx.replace_attribute_definitions("shopify", &defs))
            .unwrap();
        let root = a.app.paths.root.join("templates");
        let t = TemplatesService::new(a.store(), a.clock.as_ref(), &ImageOpsImpl, root.clone())
            .create(TYPE)
            .unwrap();
        let set = TemplateRulesService::new(
            a.store(),
            a.clock.as_ref(),
            &ImageOpsImpl,
            root,
            Some("shopify"),
        )
        .rule_add(t.id)
        .unwrap()[0]
            .id;
        let g = service(&a);
        for key in ["custom.height", "custom.width", "custom.depth", X_KEY] {
            g.dimension_add(TYPE, key).unwrap();
        }
        g.view_add(TYPE, "Front", None, None).unwrap();
        let guide = g.view_add(TYPE, "Side", None, None).unwrap();
        let dims: Vec<i64> = guide.dimensions.iter().map(|d| d.id).collect();
        let (front, side) = (guide.views[0].id, guide.views[1].id);
        let l = g
            .line_set(front, dims[3], parts("leaf", false))
            .unwrap()
            .lines
            .iter()
            .find(|l| l.view_id == front && l.dimension_id == dims[3])
            .unwrap()
            .id;
        Fx {
            a,
            set,
            front,
            side,
            dims,
            l,
        }
    }
    fn conn(f: &Fx) -> Connection {
        Connection::open(f.a.app.paths.db()).unwrap()
    }
    fn spec_of(f: &Fx, table: &str, id: i64) -> String {
        conn(f)
            .query_row(
                &format!("SELECT spec FROM {table} WHERE id=?1"),
                [id],
                |r| r.get(0),
            )
            .unwrap()
    }
    /// "Before the update": a stored total, and the switch's flag gone.
    fn total_on(f: &Fx, table: &str, id: i64) {
        conn(f)
            .execute(
                &format!(
                    "UPDATE {table} SET spec=json_set(spec,'$.total',json('true')) WHERE id=?1"
                ),
                [id],
            )
            .unwrap();
    }
    fn unflag(f: &Fx) {
        conn(f)
            .execute("DELETE FROM settings WHERE key='guide_lines_e19'", [])
            .unwrap();
    }
    fn set_change(f: &Fx, target: i64, spec: &GuideLineSpec) {
        conn(f)
            .execute(
                "INSERT INTO dimension_guide_set_changes(set_id,entity,target_id,left_out,spec) VALUES (?1,'line',?2,0,?3)",
                params![f.set, target, serde_json::to_string(spec).unwrap()],
            )
            .unwrap();
    }
    fn change_spec(f: &Fx, target: i64) -> Option<String> {
        conn(f)
            .query_row(
                "SELECT spec FROM dimension_guide_set_changes WHERE set_id=?1 AND entity='line' AND target_id=?2",
                params![f.set, target],
                |r| r.get(0),
            )
            .unwrap()
    }
    /// Every stored guide line (Original and set) with its id and spec text.
    fn all_lines(f: &Fx) -> Vec<(i64, i64, String)> {
        let c = conn(f);
        let mut stmt = c
            .prepare("SELECT id,dimension_id,spec FROM dimension_guide_lines UNION ALL SELECT id,dimension_id,spec FROM dimension_guide_set_lines ORDER BY 1")
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }
    fn sum_spec(side: LineSide, row: u32, member: i64) -> GuideLineSpec {
        let mut s = GuideLineSpec::extent(side);
        s.row = row;
        s.sum_of = vec![member];
        s
    }
    fn restart(f: &mut Fx) -> String {
        let buffer = Arc::new(Mutex::new(Vec::new()));
        let output = LogBytes(buffer.clone());
        psm_testkit::logs::keep_log_sites_interested();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || output.clone())
            .without_time()
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(subscriber, || f.a.kill_and_restart().unwrap());
        String::from_utf8(buffer.lock().unwrap().clone()).unwrap()
    }
    #[derive(Clone)]
    struct LogBytes(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for LogBytes {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// C18(a)'s state: L's total on, Width's Front line on top row 1, the flag gone, restarted.
    fn switched_original() -> (Fx, String, i64) {
        let mut f = fx();
        let mut width = GuideLineSpec::extent(LineSide::Top);
        width.row = 1;
        service(&f.a).line_set(f.front, f.dims[1], width).unwrap();
        total_on(&f, "dimension_guide_lines", f.l);
        unflag(&f);
        let max: i64 = conn(&f)
            .query_row(
                "SELECT MAX(position) FROM dimension_guide_lines WHERE view_id=?1",
                [f.front],
                |r| r.get(0),
            )
            .unwrap();
        let log = restart(&mut f);
        (f, log, max)
    }

    #[test]
    fn cr36_c18a_a_parts_total_becomes_a_sum_line() {
        let (f, log, max) = switched_original();
        let l = spec_of(&f, "dimension_guide_lines", f.l);
        assert!(l.contains("\"total\":false"), "{l}");
        let new: Vec<(i64, i64, String)> = conn(&f)
            .prepare("SELECT dimension_id,position,spec FROM dimension_guide_lines WHERE view_id=?1 AND dimension_id>=?2")
            .unwrap()
            .query_map(params![f.front, SUM_SLOT_BASE], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(new.len(), 1);
        let (slot, position, spec) = &new[0];
        assert_eq!((*slot, *position), (SUM_SLOT_BASE, max + 1));
        let spec: GuideLineSpec = serde_json::from_str(spec).unwrap();
        assert_eq!(spec, sum_spec(LineSide::Top, 2, f.dims[3]));
        assert_eq!(spec.placement(), LinePlacement::Outside);
        assert!(log.contains("guide.lines_switched sums=1 views=1"), "{log}");
    }

    #[test]
    fn cr36_c18b_gap_lines_are_not_rewritten() {
        let mut f = fx();
        let gap = r#"{"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","row":0}"#;
        let side_line = service(&f.a)
            .get(TYPE)
            .unwrap()
            .lines
            .iter()
            .find(|l| l.view_id == f.side)
            .unwrap()
            .id;
        conn(&f)
            .execute(
                "UPDATE dimension_guide_lines SET spec=?2 WHERE id=?1",
                params![side_line, gap],
            )
            .unwrap();
        unflag(&f);
        restart(&mut f);
        assert_eq!(spec_of(&f, "dimension_guide_lines", side_line), gap);
        let read = service(&f.a).get(TYPE).unwrap();
        let line = read.lines.iter().find(|l| l.id == side_line).unwrap();
        assert_eq!(line.spec.placement(), LinePlacement::Across);
    }

    #[test]
    fn cr36_c18c_once() {
        let (mut f, _, _) = switched_original();
        let before = all_lines(&f);
        let log = restart(&mut f);
        assert_eq!(all_lines(&f), before);
        assert_eq!(
            before
                .iter()
                .filter(|(_, dimension, _)| *dimension >= SUM_SLOT_BASE)
                .count(),
            1
        );
        assert!(!log.contains("guide.lines_switched"), "{log}");
    }

    fn sum_line_id(f: &Fx) -> i64 {
        conn(f)
            .query_row(
                "SELECT id FROM dimension_guide_lines WHERE view_id=?1 AND dimension_id>=?2",
                params![f.front, SUM_SLOT_BASE],
                |r| r.get(0),
            )
            .unwrap()
    }
    fn left_out(f: &Fx, target: i64) -> Option<i64> {
        conn(f)
            .query_row(
                "SELECT left_out FROM dimension_guide_set_changes WHERE set_id=?1 AND entity='line' AND target_id=?2",
                params![f.set, target],
                |r| r.get(0),
            )
            .ok()
    }
    fn set_front_sums(f: &Fx) -> Vec<GuideLineSpec> {
        service(&f.a)
            .set_get(TYPE, f.set)
            .unwrap()
            .guide
            .lines
            .into_iter()
            .filter(|l| l.view_id == f.front && l.dimension_id >= SUM_SLOT_BASE)
            .map(|l| l.spec)
            .collect()
    }

    #[test]
    fn cr36_c19a_a_set_that_leaves_l_out() {
        let mut f = fx();
        total_on(&f, "dimension_guide_lines", f.l);
        service(&f.a)
            .set_leave_out(f.set, GuideEntity::Line, f.l)
            .unwrap();
        unflag(&f);
        restart(&mut f);
        let s = sum_line_id(&f);
        assert_eq!(left_out(&f, s), Some(1));
        assert!(set_front_sums(&f).is_empty());
    }

    #[test]
    fn cr36_c19b_a_set_that_turned_the_total_off() {
        let mut f = fx();
        // The set's change of L turns the total off (stored as the service stored it before CR36).
        set_change(&f, f.l, &parts("drawer", false));
        total_on(&f, "dimension_guide_lines", f.l);
        let before = change_spec(&f, f.l);
        unflag(&f);
        restart(&mut f);
        let s = sum_line_id(&f);
        assert_eq!(left_out(&f, s), Some(1));
        assert!(set_front_sums(&f).is_empty());
        assert_eq!(change_spec(&f, f.l), before);
    }

    #[test]
    fn cr36_c19c_a_set_that_turned_the_total_on() {
        let mut f = fx();
        set_change(&f, f.l, &parts("drawer", true));
        unflag(&f);
        restart(&mut f);
        let originals: i64 = conn(&f)
            .query_row(
                "SELECT COUNT(*) FROM dimension_guide_lines WHERE dimension_id>=?1",
                [SUM_SLOT_BASE],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(originals, 0);
        assert!(change_spec(&f, f.l).unwrap().contains("\"total\":false"));
        let own: Vec<(i64, i64, String)> = conn(&f)
            .prepare(
                "SELECT view_id,dimension_id,spec FROM dimension_guide_set_lines WHERE set_id=?1",
            )
            .unwrap()
            .query_map([f.set], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(own.len(), 1);
        assert_eq!((own[0].0, own[0].1), (f.front, SUM_SLOT_BASE));
        let spec: GuideLineSpec = serde_json::from_str(&own[0].2).unwrap();
        assert_eq!(spec, sum_spec(LineSide::Top, 1, f.dims[3]));
        assert_eq!(set_front_sums(&f), [spec]);
    }

    #[test]
    fn cr36_c19d_a_sets_own_parts_line() {
        let mut f = fx();
        let y = service(&f.a)
            .set_dimension_add(f.set, Y_KEY)
            .unwrap()
            .guide
            .dimensions
            .iter()
            .find(|d| d.attribute_key == Y_KEY)
            .unwrap()
            .id;
        // Row 1: L holds top row 0 in the set's effective Front.
        let mut leaves = parts("leaf", false);
        leaves.row = 1;
        let own = service(&f.a)
            .set_line_set(f.set, f.front, y, leaves)
            .unwrap()
            .guide
            .lines
            .iter()
            .find(|l| l.view_id == f.front && l.dimension_id == y)
            .unwrap()
            .id;
        total_on(&f, "dimension_guide_set_lines", own);
        unflag(&f);
        restart(&mut f);
        assert!(spec_of(&f, "dimension_guide_set_lines", own).contains("\"total\":false"));
        let sums: Vec<GuideLineSpec> = set_front_sums(&f)
            .into_iter()
            .filter(|s| s.sum_of == [y])
            .collect();
        assert_eq!(sums.len(), 1);
    }
}
