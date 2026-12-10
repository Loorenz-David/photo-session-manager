use super::common::*;
use psm_illustrate::{
    clear::clear_white,
    label::cm_label,
    layer::Metrics,
    lines::*,
    mask::Mask,
    spots::{SpotAnswer, SpotMap, accept, spot_names},
};
use serde_json::Value;
fn mask(name: &str) -> Mask {
    clear_white(&drawing(name)).silhouette
}
fn spec(id: &str, rule: Rule, side: Side) -> LineSpec {
    LineSpec {
        id: id.into(),
        rule,
        side,
        beside: false,
        moved: false,
        row: 0,
        direction: Direction::Straight,
        flip: false,
        placement: psm_illustrate::lines::LinePlacement::Outside,
        across_height: 0.5,
        distance: 0.0,
        number_side: None,
    }
}
fn ends(p: Placement) -> Ends {
    match p {
        Placement::Placed(e) => e,
        x => panic!("{x:?}"),
    }
}
fn at(s: &Mask, l: &LineSpec) -> Ends {
    ends(place(s, l, &SpotMap::new(), None))
}
fn gap(pick: GapPick) -> Rule {
    Rule::Gap { at: 0.1, pick }
}
fn xy_near(a: (f64, f64), b: (f64, f64), tol: (f64, f64)) {
    near(a.0, b.0, tol.0);
    near(a.1, b.1, tol.1);
}
fn answers(name: &str, aligned: bool) -> Vec<SpotAnswer> {
    let dir = if aligned { "spots_aligned" } else { "spots" };
    let v: Value = serde_json::from_slice(
        &std::fs::read(fixture(&format!("responses/{dir}/{name}.json"))).unwrap(),
    )
    .unwrap();
    serde_json::from_value(v["answer"].clone()).unwrap()
}
#[test]
fn id1_c5a_extent_bottom_all() {
    let all = expected();
    for (name, v) in all["pieces"].as_object().unwrap() {
        let m = mask(name);
        let e = at(&m, &spec("w", Rule::Extent, Side::Bottom));
        let b = &v["extent"];
        let tol = (
            (b["x1"].as_f64().unwrap() - b["x0"].as_f64().unwrap()) * 0.01,
            (b["y1"].as_f64().unwrap() - b["y0"].as_f64().unwrap()) * 0.01,
        );
        xy_near(
            e.a,
            (b["x0"].as_f64().unwrap(), b["y1"].as_f64().unwrap()),
            tol,
        );
        xy_near(
            e.b,
            (b["x1"].as_f64().unwrap(), b["y1"].as_f64().unwrap()),
            tol,
        );
        assert_eq!(e.origin, Origin::Rule);
    }
}
#[test]
fn id1_c5b_extent_right_all() {
    let all = expected();
    for (name, v) in all["pieces"].as_object().unwrap() {
        let m = mask(name);
        let e = at(&m, &spec("h", Rule::Extent, Side::Right));
        let b = &v["extent"];
        let tol = (
            (b["x1"].as_f64().unwrap() - b["x0"].as_f64().unwrap()) * 0.01,
            (b["y1"].as_f64().unwrap() - b["y0"].as_f64().unwrap()) * 0.01,
        );
        xy_near(
            e.a,
            (b["x1"].as_f64().unwrap(), b["y0"].as_f64().unwrap()),
            tol,
        );
        xy_near(
            e.b,
            (b["x1"].as_f64().unwrap(), b["y1"].as_f64().unwrap()),
            tol,
        );
    }
}
#[test]
fn id1_c5c_extent_top_left() {
    let m = mask("sideboard_front");
    let top = at(&m, &spec("t", Rule::Extent, Side::Top));
    let left = at(&m, &spec("l", Rule::Extent, Side::Left));
    assert_eq!((top.a, top.b), ((46., 353.), (1207., 353.)));
    assert_eq!((left.a, left.b), ((46., 353.), (46., 877.)));
}
#[test]
fn id1_c5d_empty_outline() {
    let m = Mask::new(10, 10);
    assert_eq!(
        place(
            &m,
            &spec("w", Rule::Extent, Side::Bottom),
            &SpotMap::new(),
            None
        ),
        Placement::Unplaced(Unplaced::NoOutline)
    );
}
#[test]
fn id1_c6a_gap_outermost_all() {
    let all = expected();
    let mut count = 0;
    for (name, v) in all["pieces"].as_object().unwrap() {
        let g = &v["gap_outermost_at_0.10"];
        if g.is_null() {
            continue;
        }
        count += 1;
        let e = at(
            &mask(name),
            &spec("gap", gap(GapPick::Outermost), Side::Bottom),
        );
        let b = &v["extent"];
        let tx = (b["x1"].as_f64().unwrap() - b["x0"].as_f64().unwrap()) * 0.01;
        let ty = (b["y1"].as_f64().unwrap() - b["y0"].as_f64().unwrap()) * 0.01;
        near(e.a.0, g["x_left_inner"].as_f64().unwrap(), tx);
        near(e.b.0, g["x_right_inner"].as_f64().unwrap(), tx);
        near(e.a.1, g["row_y"].as_f64().unwrap(), ty);
    }
    assert_eq!(count, 13);
}
#[test]
fn id1_c6b_gap_no_empty_span() {
    for name in ["easychair_main", "table_main"] {
        assert_eq!(
            place(
                &mask(name),
                &spec("gap", gap(GapPick::Outermost), Side::Bottom),
                &SpotMap::new(),
                None
            ),
            Placement::Unplaced(Unplaced::NoEmptySpan)
        );
    }
}
fn synthetic_gap() -> Mask {
    let mut m = Mask::new(100, 100);
    for y in 0..100 {
        for x in 10..90 {
            if y < 10 || (10..20).contains(&x) || (40..45).contains(&x) || (80..90).contains(&x) {
                m.set(x, y, true);
            }
        }
    }
    m
}
#[test]
fn id1_c6c_gap_picks() {
    let m = synthetic_gap();
    for (pick, a, b) in [
        (GapPick::Outermost, 20., 79.),
        (GapPick::Widest, 45., 79.),
        (GapPick::Nth(1), 20., 39.),
        (GapPick::Nth(2), 45., 79.),
    ] {
        let e = at(&m, &spec("g", gap(pick), Side::Bottom));
        assert_eq!((e.a, e.b), ((a, 89.), (b, 89.)));
    }
}
#[test]
fn id1_c6d_gap_missing_nth_or_only_one_run() {
    let m = synthetic_gap();
    assert_eq!(
        place(
            &m,
            &spec("g", gap(GapPick::Nth(3)), Side::Bottom),
            &SpotMap::new(),
            None
        ),
        Placement::Unplaced(Unplaced::NoEmptySpan)
    );
    let mut one = Mask::new(100, 100);
    for y in 0..100 {
        for x in 10..20 {
            one.set(x, y, true);
        }
    }
    assert_eq!(
        place(
            &one,
            &spec("g", gap(GapPick::Outermost), Side::Bottom),
            &SpotMap::new(),
            None
        ),
        Placement::Unplaced(Unplaced::NoEmptySpan)
    );
}
fn seat_floor() -> LineSpec {
    spec(
        "seat",
        Rule::Spots {
            a: SpotRef::Named("top of the seat at its front edge".into()),
            b: SpotRef::Floor,
        },
        Side::Right,
    )
}
#[test]
fn id1_c7a_spot_and_floor() {
    let m = mask("dchairA_side");
    let map = accept(&m, &answers("dchairA_side", false));
    let e = ends(place(&m, &seat_floor(), &map, None));
    assert_eq!(e.origin, Origin::Model);
    xy_near(e.a, (895.4, 519.2), (1., 1.));
    xy_near(e.b, (895.4, 1157.), (1., 1.));
}
#[test]
fn id1_c7b_spots_straight() {
    let m = mask("dchairA_main");
    let map = accept(&m, &answers("dchairA_main", false));
    let s = spec(
        "seat",
        Rule::Spots {
            a: SpotRef::Named("front left corner of the seat".into()),
            b: SpotRef::Named("front right corner of the seat".into()),
        },
        Side::Bottom,
    );
    let e = ends(place(&m, &s, &map, None));
    let l = layout(
        &e,
        &s,
        m.bbox().unwrap(),
        &Metrics::for_drawing(m.width, m.height),
    );
    near((l.line.1.0 - l.line.0.0).abs(), 383.7, 1.);
    near(l.line.0.1, l.line.1.1, 0.);
}
#[test]
fn id1_c7c_off_outline_rejected() {
    let m = mask("dchairA_side");
    let n = "top of the seat at its front edge";
    let map = accept(
        &m,
        &[SpotAnswer {
            name: n.into(),
            found: true,
            x: 0.02,
            y: 0.02,
        }],
    );
    assert!(!map.contains_key(n));
    assert_eq!(
        place(&m, &seat_floor(), &map, None),
        Placement::Unplaced(Unplaced::SpotNotFound(n.into()))
    );
}
#[test]
fn id1_c7d_false_or_missing_rejected() {
    let m = mask("dchairA_side");
    let n = "top of the seat at its front edge";
    for map in [
        accept(
            &m,
            &[SpotAnswer {
                name: n.into(),
                found: false,
                x: 0.714,
                y: 0.414,
            }],
        ),
        accept(&m, &[]),
    ] {
        assert_eq!(
            place(&m, &seat_floor(), &map, None),
            Placement::Unplaced(Unplaced::SpotNotFound(n.into()))
        );
    }
}
#[test]
fn id1_c7e_all_recorded_spots_accepted() {
    let names = [
        ("dchairA_main", false),
        ("dchairA_side", false),
        ("dchairB_main", false),
        ("dchairB_side", false),
        ("easychair_main", false),
        ("easychair_side", false),
        ("dchairA_main", true),
        ("dchairB_main", true),
        ("easychair_main", true),
        ("table_main", true),
    ];
    let mut total = 0;
    for (name, aligned) in names {
        let a = answers(name, aligned);
        total += a.len();
        assert_eq!(
            accept(&mask(name), &a).len(),
            a.len(),
            "{name} aligned={aligned}"
        );
    }
    assert_eq!(total, 46);
}
#[test]
fn id1_c7f_spot_names_sorted_unique() {
    let pairs = [
        (
            "top left corner of the backrest",
            "top right corner of the backrest",
        ),
        (
            "front left corner of the seat",
            "front right corner of the seat",
        ),
        ("front right corner of the seat", "floor"),
        (
            "bottom edge of the backrest at its right end",
            "top edge of the backrest at its right end",
        ),
    ];
    let lines: Vec<_> = pairs
        .iter()
        .enumerate()
        .map(|(i, (a, b))| {
            spec(
                &i.to_string(),
                Rule::Spots {
                    a: SpotRef::Named((*a).into()),
                    b: if *b == "floor" {
                        SpotRef::Floor
                    } else {
                        SpotRef::Named((*b).into())
                    },
                },
                Side::Bottom,
            )
        })
        .collect();
    let names = spot_names(&lines);
    let v: Value = serde_json::from_slice(
        &std::fs::read(fixture("responses/spots/dchairA_main.json")).unwrap(),
    )
    .unwrap();
    let expected: Vec<String> = serde_json::from_value(v["spots"].clone()).unwrap();
    assert_eq!(names, expected);
}
fn table_layout(flip: bool, swap: bool) -> (Ends, LineLayout) {
    let m = mask("table_main");
    let map = accept(&m, &answers("table_main", true));
    let s = LineSpec {
        direction: Direction::Aligned,
        flip,
        ..spec(
            "table",
            Rule::Spots {
                a: SpotRef::Named(
                    if swap {
                        "front right corner of the tabletop"
                    } else {
                        "front left corner of the tabletop"
                    }
                    .into(),
                ),
                b: SpotRef::Named(
                    if swap {
                        "front left corner of the tabletop"
                    } else {
                        "front right corner of the tabletop"
                    }
                    .into(),
                ),
            },
            Side::Top,
        )
    };
    let e = ends(place(&m, &s, &map, None));
    let l = layout(
        &e,
        &s,
        m.bbox().unwrap(),
        &Metrics::for_drawing(m.width, m.height),
    );
    (e, l)
}
#[test]
fn id1_c8a_aligned_outer() {
    let (e, l) = table_layout(false, false);
    let angle = (e.b.1 - e.a.1).atan2(e.b.0 - e.a.0).to_degrees();
    near(angle, 6.4, 0.5);
    near(l.label_deg, 6.4, 0.5);
    assert!(l.line.0.1 + l.line.1.1 < e.a.1 + e.b.1);
}
#[test]
fn id1_c8b_aligned_flip() {
    let (e, l) = table_layout(true, false);
    assert!(l.line.0.1 + l.line.1.1 > e.a.1 + e.b.1);
}
#[test]
fn id1_c8c_aligned_swapped() {
    let (_, l) = table_layout(false, true);
    near(l.label_deg, 6.4, 0.5);
}
#[test]
fn id1_c8d_vertical_angles() {
    let b = psm_illustrate::mask::PxBox {
        x0: 0,
        y0: 0,
        x1: 100,
        y1: 100,
    };
    let s = LineSpec {
        direction: Direction::Aligned,
        ..spec("v", Rule::Extent, Side::Right)
    };
    for e in [
        Ends {
            a: (10., 0.),
            b: (10., 20.),
            origin: Origin::Rule,
        },
        Ends {
            a: (10., 20.),
            b: (10., 0.),
            origin: Origin::Rule,
        },
    ] {
        assert_eq!(
            layout(&e, &s, b, &Metrics::for_drawing(1254, 1254)).label_deg,
            -90.
        );
    }
}
#[test]
fn id1_c8e_rows_outward() {
    let m = mask("sideboard_front");
    for side in [Side::Bottom, Side::Right] {
        let mut s = spec("e", Rule::Extent, side);
        let e = at(&m, &s);
        let l0 = layout(
            &e,
            &s,
            m.bbox().unwrap(),
            &Metrics::for_drawing(m.width, m.height),
        );
        s.row = 1;
        let l1 = layout(
            &e,
            &s,
            m.bbox().unwrap(),
            &Metrics::for_drawing(m.width, m.height),
        );
        if side == Side::Bottom {
            assert!(l1.line.0.1 > l0.line.0.1 && l0.line.0.1 > 877.);
        } else {
            assert!(l1.line.0.0 > l0.line.0.0 && l0.line.0.0 > 1207.);
        }
    }
}
#[test]
fn id1_c9a_human_wins() {
    let m = mask("dchairA_side");
    let map = accept(&m, &answers("dchairA_side", false));
    let e = ends(place(
        &m,
        &seat_floor(),
        &map,
        Some(NormEnds {
            a: (0.5, 0.4),
            b: (0.5, 0.9),
        }),
    ));
    assert_eq!(e.origin, Origin::Human);
    xy_near(e.a, (627., 501.6), (1., 1.));
    xy_near(e.b, (627., 1128.6), (1., 1.));
}
#[test]
fn id1_c9b_model_then_rule() {
    let m = mask("dchairA_side");
    let map = accept(&m, &answers("dchairA_side", false));
    assert_eq!(
        ends(place(&m, &seat_floor(), &map, None)).origin,
        Origin::Model
    );
    assert_eq!(
        ends(place(
            &m,
            &spec("e", Rule::Extent, Side::Bottom),
            &map,
            None
        ))
        .origin,
        Origin::Rule
    );
}
#[test]
fn id1_c9c_human_on_unplaced_rule() {
    let m = mask("table_main");
    let s = spec("g", gap(GapPick::Outermost), Side::Bottom);
    let e = ends(place(
        &m,
        &s,
        &SpotMap::new(),
        Some(NormEnds {
            a: (0.2, 0.3),
            b: (0.8, 0.3),
        }),
    ));
    assert_eq!(e.origin, Origin::Human);
}
#[test]
fn id1_c10a_exact_units() {
    for (v, u, want) in [
        ("120", 100, "120 cm"),
        ("1.2", 10000, "120 cm"),
        ("47.25", 254, "120 cm"),
        ("12", 10000, "1200 cm"),
        ("1200", 10, "120 cm"),
    ] {
        assert_eq!(cm_label(v, u).as_deref(), Some(want));
    }
}
#[test]
fn id1_c10b_round_half_away() {
    for (v, u, want) in [
        ("455", 10, "45.5 cm"),
        ("45.5", 10, "4.6 cm"),
        ("45.4", 10, "4.5 cm"),
        ("0.3048", 3048, "9.3 cm"),
    ] {
        assert_eq!(cm_label(v, u).as_deref(), Some(want));
    }
}
#[test]
fn id1_c10c_invalid_decimal() {
    for (v, u) in [("abc", 100), ("120", 0), ("", 100), ("1e3", 100)] {
        assert_eq!(cm_label(v, u), None);
    }
}
