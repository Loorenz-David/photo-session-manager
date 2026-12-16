//! UCc·C4–C5 (08D §28.2; MV.1–MV.3): a scale from rule lines corrects a model pair more than 8 %
//! off its measured value and completes a line with one end known.
use crate::common::near;
use psm_illustrate::{
    lines::{Direction, Ends, LinePlacement, LineSpec, Origin, Rule, Side, SpotRef},
    mask::Mask,
    measured::{Scale, ScaleSource, SpotEnd, complete, correct, scale_of},
};

/// A 1000 × 800 canvas whose silhouette box is x 300..=500, y 200..=400: centre (400, 300).
fn piece() -> Mask {
    let mut m = Mask::new(1000, 800);
    for y in 200..=400 {
        for x in 300..=500 {
            m.set(x, y, true);
        }
    }
    m
}

fn spots(a: SpotRef, b: SpotRef, side: Side, direction: Direction) -> LineSpec {
    LineSpec {
        id: "line".into(),
        rule: Rule::Spots { a, b },
        side,
        beside: false,
        moved: false,
        row: 0,
        direction,
        flip: false,
        placement: LinePlacement::Outside,
        across_height: 0.5,
        distance: 0.0,
        number_side: None,
    }
}

fn named(n: &str) -> SpotRef {
    SpotRef::Named(n.into())
}

fn ends(a: (f64, f64), b: (f64, f64), origin: Origin) -> Ends {
    Ends { a, b, origin }
}

/// A rule `extent` source of 400 px for 40 cm: 10 px/cm horizontally.
fn horizontal_ten() -> Scale {
    scale_of(&[ScaleSource {
        ends: ends((300.0, 400.0), (700.0, 400.0), Origin::Rule),
        cm: 40.0,
    }])
}

/// A vertical rule source of 400 px for 50 cm: 8 px/cm vertically.
fn vertical_eight() -> Scale {
    scale_of(&[ScaleSource {
        ends: ends((900.0, 100.0), (900.0, 500.0), Origin::Rule),
        cm: 50.0,
    }])
}

#[test]
fn ucc_c4a_a_model_pair_far_off_is_corrected_keeping_a_on_a_tie() {
    let scale = horizontal_ten();
    assert_eq!(scale.horizontal, Some(10.0));
    let spec = spots(
        named("left"),
        named("right"),
        Side::Bottom,
        Direction::Straight,
    );
    let model = ends((100.0, 500.0), (700.0, 500.0), Origin::Model);
    let fixed = correct(&model, &spec, 50.0, &scale, &piece()).expect("corrected");
    assert_eq!(fixed.a, (100.0, 500.0));
    near(fixed.b.0, 600.0, 1e-9);
    near(fixed.b.1, 500.0, 1e-9);
    assert_eq!(fixed.origin, Origin::Model);
}

#[test]
fn ucc_c4b_within_eight_percent_is_unchanged() {
    let spec = spots(
        named("left"),
        named("right"),
        Side::Bottom,
        Direction::Straight,
    );
    let model = ends((100.0, 500.0), (625.0, 500.0), Origin::Model);
    assert_eq!(
        correct(&model, &spec, 50.0, &horizontal_ten(), &piece()),
        None
    );
}

#[test]
fn ucc_c4c_the_floor_end_is_kept() {
    let spec = spots(
        named("seat front"),
        SpotRef::Floor,
        Side::Right,
        Direction::Straight,
    );
    // 210 px for 37.5 cm at 8 px/cm (300 px expected): 30 % too short.
    let model = ends((400.0, 290.0), (400.0, 500.0), Origin::Model);
    let fixed = correct(&model, &spec, 37.5, &vertical_eight(), &piece()).expect("corrected");
    assert_eq!(fixed.b, (400.0, 500.0));
    near(fixed.a.0, 400.0, 1e-9);
    near(fixed.a.1, 200.0, 1e-9);
    assert_eq!(fixed.origin, Origin::Model);
}

#[test]
fn ucc_c4d_no_rule_source_no_scale_nothing_changes() {
    let scale = scale_of(&[ScaleSource {
        ends: ends((300.0, 400.0), (700.0, 400.0), Origin::Model),
        cm: 40.0,
    }]);
    assert_eq!(
        scale,
        Scale {
            horizontal: None,
            vertical: None
        }
    );
    let spec = spots(
        named("left"),
        named("right"),
        Side::Bottom,
        Direction::Straight,
    );
    let model = ends((100.0, 500.0), (700.0, 500.0), Origin::Model);
    assert_eq!(correct(&model, &spec, 50.0, &scale, &piece()), None);
}

#[test]
fn ucc_c5a_one_end_found_completes_toward_the_centre() {
    let spec = spots(
        named("seat top"),
        named("seat bottom"),
        Side::Right,
        Direction::Straight,
    );
    let done = complete(
        &spec,
        SpotEnd::A((650.0, 200.0)),
        45.0,
        &vertical_eight(),
        &piece(),
    )
    .expect("completed");
    assert_eq!(done.a, (650.0, 200.0));
    near(done.b.0, 650.0, 1e-9);
    near(done.b.1, 560.0, 1e-9);
    assert_eq!(done.origin, Origin::Model);
}

#[test]
fn ucc_c5b_aligned_or_no_scale_is_not_completed() {
    let aligned = spots(
        named("seat top"),
        named("seat bottom"),
        Side::Right,
        Direction::Aligned,
    );
    assert_eq!(
        complete(
            &aligned,
            SpotEnd::A((650.0, 200.0)),
            45.0,
            &vertical_eight(),
            &piece()
        ),
        None
    );
    let straight = spots(
        named("seat top"),
        named("seat bottom"),
        Side::Right,
        Direction::Straight,
    );
    assert_eq!(
        complete(
            &straight,
            SpotEnd::A((650.0, 200.0)),
            45.0,
            &Scale::default(),
            &piece()
        ),
        None
    );
}
