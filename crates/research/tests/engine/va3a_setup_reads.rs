use crate::id2_runs::{Ill, SEAT, TYPE, ill};
use image::{Rgba, RgbaImage};
use psm_core::domain::attribute::{AiStatus, CoreType, Provenance, Value};
use psm_core::domain::dimension_guide::ExampleSource;
use psm_core::domain::dimension_guide::{GapPick, LinePlacement, LineRule, LineSide, SetupEnd};
use psm_core::{
    domain::{
        dimension_guide::{GuideLine, GuideLineSpec},
        illustration::IllustrationState,
    },
    services::dimension_guide::DimensionGuideService,
};
use psm_research::illustrate::mask::Mask;
use psm_research::illustrator::place;
use psm_research::illustrator::setup::{RuleDraft, rule_for};
use psm_research::illustrator::{files::GuideFiles, setup::ExampleSourceOption};
use serde_json::json;

fn samples(s: &Ill) {
    let mut defs = crate::id2_runs::definitions();
    let mut extensions = defs[0].clone();
    extensions.key = "ill.extensions".into();
    extensions.label = "Extensions".into();
    extensions.core_type = CoreType::DecimalList;
    extensions.validations = json!({});
    defs.push(extensions);
    s.h.app
        .store()
        .transaction(&mut |tx| tx.replace_attribute_definitions("illus", &defs))
        .unwrap();
    let guide = DimensionGuideService::new(s.h.app.store());
    guide.dimension_add(TYPE, "ill.extensions").unwrap();
    s.h.query(|c| {
        c.execute(
            "UPDATE attribute_values SET value=?3 WHERE item_id=?1 AND key=?2",
            rusqlite::params![
                s.h.item_id,
                crate::id2_runs::W,
                json!({"value":"126.8","unit":"CENTIMETERS"}).to_string()
            ],
        )
        .unwrap()
    });
    let put = |item_id: i64, key: &str, value: serde_json::Value, status: Option<AiStatus>| {
        s.h.put(&Value {
            item_id,
            key: key.into(),
            value: value.to_string(),
            valid: true,
            provenance: Provenance::Human,
            ai_evidence: None,
            ai_confidence: None,
            ai_status: status,
            ai_reason: None,
            ai_sources: None,
            ai_prior: None,
            updated_at: s.h.now(),
        })
    };
    put(s.h.item_id, "ill.extensions", json!(["47.5", "47.5"]), None);
    let (item, _) =
        s.h.app
            .items()
            .create_local("ID2-2", "newer chair", TYPE, None)
            .unwrap();
    put(
        item.id,
        crate::id2_runs::W,
        json!({"value":"999","unit":"CENTIMETERS"}),
        Some(AiStatus::Cleared),
    );
    put(item.id, "ill.extensions", json!(["50"]), None);
}

fn ready_rectangle(s: &Ill) {
    let image = RgbaImage::from_fn(1024, 800, |x, y| {
        if (100..=923).contains(&x) && (200..=599).contains(&y) {
            Rgba([20, 20, 20, 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    });
    let bytes = psm_research::illustrate::encode::webp_lossless(&image);
    let sha = GuideFiles::new(&s.h.app.app.paths.root)
        .put(&bytes)
        .unwrap();
    s.h.query(|c|c.execute("INSERT INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,?2,'{}',1)",rusqlite::params![s.front,sha]).unwrap());
    s.h.service
        .example_use(
            s.front,
            s.containers[0],
            &ExampleSourceOption {
                kind: ExampleSource::Reference,
                illustration_id: None,
                sku: None,
                label: "Use the kept drawing (free)".into(),
            },
        )
        .unwrap();
}

fn three_lines(s: &Ill) -> (i64, i64, i64) {
    let g = DimensionGuideService::new(s.h.app.store());
    let guide = g.get(TYPE).unwrap();
    let width = guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == crate::id2_runs::W)
        .unwrap()
        .id;
    let height = guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == crate::id2_runs::H)
        .unwrap()
        .id;
    let seat = guide
        .dimensions
        .iter()
        .find(|d| d.attribute_key == SEAT)
        .unwrap()
        .id;
    let spec:GuideLineSpec=serde_json::from_value(json!({"rule":"example","side":"bottom","row":1,"ends":{"a":{"x":0.1,"y":0.8},"b":{"x":0.9,"y":0.8}}})).unwrap();
    g.line_set(s.front, seat, spec).unwrap();
    let spec: GuideLineSpec = serde_json::from_value(
        json!({"rule":"spots","a":{"spot":"rear edge"},"b":"floor","side":"right"}),
    )
    .unwrap();
    g.line_set(s.front, height, spec).unwrap();
    (width, height, seat)
}

#[test]
fn va3a_c13a_rule_stored_and_none_in_guide_order() {
    let s = ill();
    three_lines(&s);
    ready_rectangle(&s);
    s.h.query(|c| {
        c.execute(
            "UPDATE dimension_view_examples SET source='style' WHERE view_id=?1",
            [s.front],
        )
        .unwrap()
    });
    let lines = s.h.service.lines_on_example(s.front, None).unwrap();
    let origins: Vec<_> = lines.iter().map(|l| l.origin.as_str()).collect();
    assert_eq!(origins, vec!["rule", "none", "stored"]);
    assert_eq!(lines[0].ends.as_ref().unwrap().a.x, 100.0 / 1024.0);
    assert_eq!(lines[2].ends.as_ref().unwrap().a.x, 0.1);
}

#[test]
fn va3a_c13b_kept_reference_supplies_legacy_spot_ends() {
    let s = ill();
    let (_, height, _) = three_lines(&s);
    ready_rectangle(&s);
    let line =
        s.h.service
            .lines_on_example(s.front, None)
            .unwrap()
            .into_iter()
            .find(|l| l.dimension_id == height)
            .unwrap();
    let geometry =
        json!({line.line_id.to_string():{"a":[100.0,200.0],"b":[100.0,599.0],"origin":"human"}})
            .to_string();
    s.h.query(|c| {
        c.execute(
            "UPDATE dimension_guide_references SET geometry=?2 WHERE view_id=?1",
            rusqlite::params![s.front, geometry],
        )
        .unwrap()
    });
    let line =
        s.h.service
            .lines_on_example(s.front, None)
            .unwrap()
            .into_iter()
            .find(|l| l.dimension_id == height)
            .unwrap();
    assert_eq!(line.origin, "reference");
    assert_eq!(line.ends.unwrap().b.y, 599.0 / 800.0);
}

#[test]
fn va3a_c13c_without_ready_example_every_origin_is_none() {
    let s = ill();
    three_lines(&s);
    assert!(
        s.h.service
            .lines_on_example(s.front, None)
            .unwrap()
            .iter()
            .all(|l| l.origin == "none" && l.ends.is_none())
    );
}

#[test]
fn va3a_c15a_latest_valid_value_per_measurement() {
    let s = ill();
    samples(&s);
    let values = s.h.service.sample_values(TYPE).unwrap();
    assert_eq!(
        values[crate::id2_runs::W],
        json!({"value":"126.8","unit":"CENTIMETERS"})
    );
    assert_eq!(values["ill.extensions"], json!(["50"]));
}

fn published_fixture(s: &Ill) -> (i64, i64, i64) {
    samples(s);
    let (width, height, seat) = three_lines(s);
    let g = DimensionGuideService::new(s.h.app.store());
    g.dimension_update(width, Some("Width".into()), None, false)
        .unwrap();
    g.dimension_update(seat, Some("Depth".into()), None, false)
        .unwrap();
    s.h.query(|c| {
        c.execute(
            "DELETE FROM attribute_values WHERE item_id=?1 AND key=?2",
            rusqlite::params![s.h.item_id, SEAT],
        )
        .unwrap()
    });
    ready_rectangle(s);
    (width, height, seat)
}

#[test]
fn va3a_c16a_as_published_draws_sample_and_name_without_call() {
    let s = ill();
    published_fixture(&s);
    let labels = s.h.service.published_labels(s.front, None).unwrap();
    assert_eq!(
        labels,
        vec![
            ("Width".into(), "126.8 cm".into()),
            ("Depth".into(), "Depth".into())
        ]
    );
    let path = s.h.service.example_render(s.front, None, None).unwrap();
    assert_eq!(path.extension().unwrap(), "png");
    assert!(path.exists());
    assert_eq!(
        s.h.query(|c| c
            .query_row("SELECT COUNT(*) FROM research_calls", [], |r| r
                .get::<_, i64>(0))
            .unwrap()),
        0
    );
}

#[test]
fn va3a_c16b_parts_and_sum_show_sample_totals() {
    let s = ill();
    published_fixture(&s);
    let g = DimensionGuideService::new(s.h.app.store());
    let ext = g
        .get(TYPE)
        .unwrap()
        .dimensions
        .into_iter()
        .find(|d| d.attribute_key == "ill.extensions")
        .unwrap()
        .id;
    let spec:GuideLineSpec=serde_json::from_value(json!({"rule":"parts","part":"Extensions","total":false,"side":"bottom","row":2,"ends":{"a":{"x":0.1,"y":0.75},"b":{"x":0.9,"y":0.75}}})).unwrap();
    g.line_set(s.front, ext, spec).unwrap();
    g.line_sum_add(s.front, &[g.get(TYPE).unwrap().dimensions[0].id, ext])
        .unwrap();
    let labels = s.h.service.published_labels(s.front, None).unwrap();
    assert!(
        labels.iter().any(|(_, label)| label == "50 cm"),
        "{labels:?}"
    );
    assert!(
        labels.iter().any(|(_, label)| label == "176.8 cm"),
        "{labels:?}"
    );

    // A sum whose float total has a tail (30.7 + 16.9 = 47.599999…) reads as a piece writes it.
    s.h.query(|c| {
        c.execute(
            "UPDATE attribute_values SET value=?3 WHERE item_id=?1 AND key=?2",
            rusqlite::params![
                s.h.item_id,
                crate::id2_runs::W,
                json!({"value":"30.7","unit":"CENTIMETERS"}).to_string()
            ],
        )
        .unwrap();
        c.execute(
            "UPDATE attribute_values SET value=?2 WHERE key='ill.extensions' AND value=?1",
            rusqlite::params![json!(["50"]).to_string(), json!(["16.9"]).to_string()],
        )
        .unwrap()
    });
    let labels = s.h.service.published_labels(s.front, None).unwrap();
    let sum: Vec<_> = labels
        .iter()
        .filter(|(name, _)| name.contains(" + "))
        .map(|(_, label)| label.as_str())
        .collect();
    assert_eq!(sum, vec!["47.6 cm"], "{labels:?}");
    assert!(
        labels.iter().any(|(_, label)| label == "16.9 cm"),
        "{labels:?}"
    );
}

#[test]
fn va3a_c16c_sum_with_missing_member_shows_name() {
    let s = ill();
    let (width, _, seat) = published_fixture(&s);
    DimensionGuideService::new(s.h.app.store())
        .line_sum_add(s.front, &[width, seat])
        .unwrap();
    let labels = s.h.service.published_labels(s.front, None).unwrap();
    assert!(
        labels
            .iter()
            .any(|(name, label)| name == "Width + Depth" && label == "Width + Depth"),
        "{labels:?}"
    );
}

#[test]
fn va3a_c12a_outline_scales_to_512_and_preserves_rows() {
    let s = ill();
    ready_rectangle(&s);
    let outline = s.h.service.example_outline(s.front).unwrap().unwrap();
    assert_eq!((outline.width, outline.height), (512, 400));
    assert!(outline.rows[..100].iter().all(Vec::is_empty));
    assert!(
        outline.rows[100..300]
            .iter()
            .all(|row| row.as_slice() == [[50, 461]])
    );
    assert!(outline.rows[300..].iter().all(Vec::is_empty));
}

fn ends(x: f64, y: f64) -> SetupEnd {
    SetupEnd {
        x: x / 1024.0,
        y: y / 800.0,
        words: None,
    }
}
fn table_mask() -> Mask {
    let mut m = Mask::new(1024, 800);
    for y in 200..=599 {
        for x in 100..=923 {
            if y <= 300 || x <= 150 || x >= 873 {
                m.set(x, y, true)
            }
        }
    }
    m
}
fn draft(a: (f64, f64), b: (f64, f64), side: LineSide, placement: LinePlacement) -> RuleDraft {
    RuleDraft {
        a: ends(a.0, a.1),
        b: ends(b.0, b.1),
        kind: "single".into(),
        placement,
        side,
        part: None,
        dimension_name: None,
    }
}

#[test]
fn va3a_c14a_outer_edge_and_reverse_keep_the_line_side() {
    let m = table_mask();
    for (a, b, side) in [
        ((105.0, 203.0), (920.0, 198.0), LineSide::Top),
        ((920.0, 198.0), (105.0, 203.0), LineSide::Top),
        ((105.0, 203.0), (920.0, 198.0), LineSide::Bottom),
    ] {
        let spec = rule_for(&m, &draft(a, b, side, LinePlacement::Outside));
        assert!(matches!(spec.rule, LineRule::Extent), "{spec:?}");
        assert_eq!(spec.side, side);
        assert!(spec.ends.is_some());
    }
}

#[test]
fn va3a_c14b_gap_across_keeps_height() {
    let m = table_mask();
    let spec = rule_for(
        &m,
        &draft(
            (150.0, 450.0),
            (873.0, 450.0),
            LineSide::Bottom,
            LinePlacement::Across,
        ),
    );
    assert!(
        matches!(
            spec.rule,
            LineRule::Gap {
                pick: GapPick::Outermost,
                ..
            }
        ),
        "{spec:?}"
    );
    assert!(
        (spec.across_height.unwrap_or(0.5)
            - psm_research::illustrate::lines::across_height_of(
                &m,
                ((150.0, 450.0), (873.0, 450.0))
            )
            .unwrap())
        .abs()
            < 1e-8,
        "{spec:?}"
    );
}

#[test]
fn va3a_c14c_second_opening_is_nth_two() {
    let mut m = table_mask();
    for y in 301..=599 {
        for x in 500..=524 {
            m.set(x, y, true)
        }
    }
    let spec = rule_for(
        &m,
        &draft(
            (524.0, 450.0),
            (873.0, 450.0),
            LineSide::Bottom,
            LinePlacement::Outside,
        ),
    );
    assert!(
        matches!(
            spec.rule,
            LineRule::Gap {
                pick: GapPick::Nth(2),
                ..
            }
        ),
        "{spec:?}"
    );
}

#[test]
fn va3a_c14d_vertical_and_repeat() {
    let m = table_mask();
    let spec = rule_for(
        &m,
        &draft(
            (100.0, 200.0),
            (100.0, 599.0),
            LineSide::Left,
            LinePlacement::Outside,
        ),
    );
    assert!(matches!(spec.rule, LineRule::Extent));
    let mut d = draft(
        (150.0, 450.0),
        (873.0, 450.0),
        LineSide::Bottom,
        LinePlacement::Across,
    );
    d.kind = "repeat".into();
    d.part = Some("Extensions".into());
    let spec = rule_for(&m, &d);
    assert!(matches!(spec.rule,LineRule::Parts{part,..} if part=="Extensions"));
}

#[test]
fn va3a_c14e_unmatched_or_across_extent_becomes_example() {
    let m = table_mask();
    for d in [
        draft(
            (300.0, 300.0),
            (500.0, 420.0),
            LineSide::Bottom,
            LinePlacement::Outside,
        ),
        draft(
            (105.0, 203.0),
            (920.0, 198.0),
            LineSide::Top,
            LinePlacement::Across,
        ),
    ] {
        let spec = rule_for(&m, &d);
        assert!(matches!(spec.rule, LineRule::Example), "{spec:?}");
        assert!(spec.ends.is_some());
    }
}

#[test]
fn va3a_c14f_same_input_same_spec() {
    let m = table_mask();
    let d = draft(
        (150.0, 450.0),
        (873.0, 450.0),
        LineSide::Bottom,
        LinePlacement::Across,
    );
    assert_eq!(rule_for(&m, &d), rule_for(&m, &d));
}

fn example(s: &Ill, distance: Option<f64>, number_side: Option<&str>) -> GuideLine {
    let g = DimensionGuideService::new(s.h.app.store());
    let dimension = g
        .get(TYPE)
        .unwrap()
        .dimensions
        .into_iter()
        .find(|d| d.attribute_key == SEAT)
        .unwrap();
    g.dimension_update(dimension.id, Some("Leg gap".into()), None, false)
        .unwrap();
    let mut value = json!({"rule":"example","side":"bottom","row":1,"ends":{"a":{"x":0.1,"y":0.8},"b":{"x":0.9,"y":0.8}}});
    if let Some(distance) = distance {
        value["distance"] = json!(distance);
    }
    if let Some(side) = number_side {
        value["number_side"] = json!(side);
    }
    let spec: GuideLineSpec = serde_json::from_value(value).unwrap();
    g.line_set(s.front, dimension.id, spec).unwrap();
    g.get(TYPE)
        .unwrap()
        .lines
        .into_iter()
        .find(|line| line.view_id == s.front && line.dimension_id == dimension.id)
        .unwrap()
}

#[test]
fn va3a_c5a_example_waits_without_spots_call() {
    let s = ill();
    let line = example(&s, None, None);
    s.styled(1, "sideboard_front");
    s.draw();
    let front = s.view(s.front);
    assert_eq!(front.state, IllustrationState::NeedsPoints);
    assert_eq!(front.reason.as_deref(), Some("Show where \"Leg gap\" goes"));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&front.geometry).unwrap()[line.id.to_string()]["unplaced"],
        format!("spot_not_found:{}", line.id)
    );
    assert!(
        !s.calls(s.run().id)
            .iter()
            .any(|(stage, _, _)| stage == "spots")
    );
}

#[test]
fn va3a_c5b_research_hands_distance_and_side_to_layout() {
    let s = ill();
    let line = example(&s, Some(1.0), Some("below"));
    let spec = place::line_spec(&line);
    assert_eq!(spec.distance, 1.0);
    assert_eq!(
        spec.number_side,
        Some(psm_research::illustrate::lines::NumberSide::Below)
    );
    let ends = psm_research::illustrate::lines::Ends {
        a: (10.0, 80.0),
        b: (90.0, 80.0),
        origin: psm_research::illustrate::lines::Origin::Human,
    };
    let box_ = psm_research::illustrate::mask::PxBox {
        x0: 10,
        y0: 10,
        x1: 90,
        y1: 80,
    };
    let m = psm_research::illustrate::layer::Metrics::for_drawing(100, 100);
    let layout = psm_research::illustrate::lines::layout(&ends, &spec, box_, &m);
    assert!(layout.label_at.1 > layout.line.0.1);
}

#[test]
fn va3a_c5c_old_rules_map_unchanged() {
    let s = ill();
    let g = DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap();
    for line in g.lines {
        let spec = place::line_spec(&line);
        assert_eq!(spec.distance, 0.0);
        assert_eq!(spec.number_side, None);
    }
}

// ── VA3b: carried from the VA3a review (master plan v4), on the same harness ──────────────────────

/// A ready example of a table for `container`: a top and two legs with an opening between them
/// (the box 100..=923 × 200..=599; the opening 151..=872 × 301..=599).
fn ready_table(s: &Ill, container: i64) {
    let image = RgbaImage::from_fn(1024, 800, |x, y| {
        let inside = (100..=923).contains(&x) && (200..=599).contains(&y);
        if inside && (y <= 300 || x <= 150 || x >= 873) {
            Rgba([20, 20, 20, 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    });
    let bytes = psm_research::illustrate::encode::webp_lossless(&image);
    let sha = GuideFiles::new(&s.h.app.app.paths.root)
        .put(&bytes)
        .unwrap();
    s.h.query(|c|c.execute("INSERT OR REPLACE INTO dimension_guide_references(view_id,drawing_sha,geometry,kept_at) VALUES (?1,?2,'{}',1)",rusqlite::params![s.front,sha]).unwrap());
    s.h.service
        .example_use(
            s.front,
            container,
            &ExampleSourceOption {
                kind: ExampleSource::Reference,
                illustration_id: None,
                sku: None,
                label: "Use the kept drawing (free)".into(),
            },
        )
        .unwrap();
}

fn dimension_id(s: &Ill, key: &str) -> i64 {
    DimensionGuideService::new(s.h.app.store())
        .get(TYPE)
        .unwrap()
        .dimensions
        .iter()
        .find(|d| d.attribute_key == key)
        .unwrap()
        .id
}

#[test]
fn va3b_carried3_a_moved_parts_line_keeps_its_part_and_flip() {
    let s = ill();
    samples(&s);
    ready_table(&s, s.containers[0]);
    let g = DimensionGuideService::new(s.h.app.store());
    let extensions = dimension_id(&s, "ill.extensions");
    let spec: GuideLineSpec = serde_json::from_value(json!({
        "rule":"parts","part":"leaf","total":false,"side":"top","row":2,"flip":true,
        "ends":{"a":{"x":0.1,"y":0.25},"b":{"x":0.9,"y":0.25}}
    }))
    .unwrap();
    g.line_set(s.front, extensions, spec).unwrap();

    let moved =
        s.h.service
            .line_move(
                s.front,
                None,
                extensions,
                ends(120.0, 200.0),
                ends(900.0, 200.0),
            )
            .unwrap();
    let line = moved
        .guide
        .lines
        .iter()
        .find(|l| l.id == moved.line_id)
        .unwrap();
    assert_eq!(
        line.spec.rule,
        LineRule::Parts {
            part: "leaf".into(),
            total: false
        }
    );
    assert!(line.spec.flip, "{:?}", line.spec);
    assert_eq!(line.spec.row, 2);
    let moved_ends = line.spec.ends.clone().unwrap();
    assert_eq!((moved_ends.a.x, moved_ends.b.x), (0.1172, 0.8789));
}

#[test]
fn va3b_carried4_as_published_draws_a_legacy_across_gap_at_its_height() {
    let render = |height: f64| {
        let s = ill();
        ready_table(&s, s.containers[0]);
        let width = dimension_id(&s, crate::id2_runs::W);
        let spec: GuideLineSpec = serde_json::from_value(json!({
            "rule":"gap","at":0.1,"pick":"outermost","side":"bottom","placement":"across","across_height":height
        }))
        .unwrap();
        DimensionGuideService::new(s.h.app.store())
            .line_set(s.front, width, spec)
            .unwrap();
        // The line has no drawn ends: OE places it by its rule.
        let on = s.h.service.lines_on_example(s.front, None).unwrap();
        assert_eq!(
            on.iter().find(|l| l.dimension_id == width).unwrap().origin,
            "rule"
        );
        let path = s.h.service.example_render(s.front, None, None).unwrap();
        image::open(&path).unwrap().to_rgba8()
    };
    // A piece draws the line at `floor - height × (floor - underside)` of the opening: 0.25 near
    // the feet, 0.5 in the middle, 0.75 under the top, evenly spaced. (Drawn at its measured row,
    // as before the fix, the three renders would be the same picture.)
    let (low, mid, high) = (render(0.25), render(0.5), render(0.75));
    assert_eq!(low.dimensions(), high.dimensions());
    // A column inside the opening, left of the number: where two renders differ are their two lines.
    let x = low.width() * 35 / 100;
    let differing = |a: &RgbaImage, b: &RgbaImage| -> (f64, f64) {
        let rows: Vec<u32> = (0..a.height())
            .filter(|&y| a.get_pixel(x, y) != b.get_pixel(x, y))
            .collect();
        assert!(
            !rows.is_empty(),
            "the across height changes nothing in the render"
        );
        // The first row of the upper line and the first row of the lower one.
        let lower = rows
            .windows(2)
            .find(|pair| pair[1] > pair[0] + 5)
            .map(|pair| pair[1]);
        (rows[0] as f64, lower.expect("two lines") as f64)
    };
    let (at_high, at_low) = differing(&low, &high);
    let (at_mid, _) = differing(&low, &mid);
    assert!(
        at_high < at_mid && at_mid < at_low,
        "{at_high} {at_mid} {at_low}"
    );
    assert!(
        ((at_low - at_mid) - (at_mid - at_high)).abs() <= 3.0,
        "{at_high} {at_mid} {at_low}"
    );
    // Half the opening (149 of the drawing's 800 rows) lies between the lowest and the highest line.
    let share = (at_low - at_high) / low.height() as f64;
    assert!(share > 0.1, "{share}");
}

#[test]
fn va3b_carried5_the_rule_is_chosen_on_the_sets_shot() {
    let s = ill();
    let template: i64 = s.h.query(|c| {
        c.query_row(
            "SELECT id FROM shooting_templates WHERE item_type=?1",
            [TYPE],
            |r| r.get(0),
        )
        .unwrap()
    });
    let set = psm_core::services::template_rules::TemplateRulesService::new(
        s.h.app.store(),
        s.h.app.clock.as_ref(),
        &psm_infra::imaging::ImageOpsImpl,
        s.h.app.app.paths.root.join("templates"),
        Some("shopify"),
    )
    .rule_add(template)
    .unwrap()[0]
        .id;
    // The first shot has a ready example. The Original then draws the view from the second shot
    // (no example there); the set draws it from the first.
    ready_table(&s, s.containers[0]);
    let g = DimensionGuideService::new(s.h.app.store());
    let name = g
        .get(TYPE)
        .unwrap()
        .views
        .iter()
        .find(|v| v.id == s.front)
        .unwrap()
        .name
        .clone();
    g.view_update(s.front, &name, Some(s.containers[1]))
        .unwrap();
    g.set_view_update(set, s.front, &name, Some(s.containers[0]))
        .unwrap();
    let outer = RuleDraft {
        a: ends(100.0, 599.0),
        b: ends(923.0, 599.0),
        kind: "single".into(),
        placement: LinePlacement::Outside,
        side: LineSide::Bottom,
        part: None,
        dimension_name: None,
    };
    let spec = s.h.service.rule_for(s.front, Some(set), &outer).unwrap();
    assert!(matches!(spec.rule, LineRule::Extent), "{spec:?}");
    // The Original's shot has no example: the same question there is refused.
    assert!(s.h.service.rule_for(s.front, None, &outer).is_err());
}
