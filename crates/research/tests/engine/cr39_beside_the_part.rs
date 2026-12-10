//! CR39: a guide line can land beside the measured part of each drawing.
use crate::{
    cr34_lengths::{dimension_of, guides, put_json},
    cr34_parts::{all_calls, line_of, value_event},
    id2_runs::{H, Ill, TYPE, W, ill, png},
};
use image::{Rgb, RgbImage};
use psm_core::domain::illustration::IllustrationState;
use psm_research::{
    illustrate::{cutout::FakeCutout, layer::DrawnLine, lines::Side, mask::Mask},
    illustrator::place,
};
use serde_json::{Value as Json, json};

fn bench(left: bool) -> (RgbImage, Mask) {
    let mut image = RgbImage::from_pixel(400, 300, Rgb([255, 255, 255]));
    let mut mask = Mask::new(400, 300);
    for y in 40..=259 {
        for x in 40..=359 {
            let xx = if left { x } else { 399 - x };
            if xx <= 139 || (y >= 160 && xx >= 140) {
                image.put_pixel(x, y, Rgb([0, 0, 0]));
                mask.set(x, y, true);
            }
        }
    }
    (image, mask)
}
fn set(s: &Ill, key: &str, value: Json) {
    guides(s)
        .line_set(
            s.front,
            dimension_of(s, key),
            serde_json::from_value(value).unwrap(),
        )
        .unwrap();
}
fn beside_height(s: &Ill) {
    set(
        s,
        H,
        json!({"rule":"extent","side":"right","row":0,"beside":true}),
    );
}
fn drawn_bench(left: bool, beside: bool) -> Ill {
    let s = ill();
    if beside {
        beside_height(&s);
    }
    let (image, mask) = bench(left);
    s.h.ill.cutout.set(FakeCutout::new(mask));
    s.style(png(&image));
    s.check("check:1", "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    s
}
fn geometry(s: &Ill) -> Json {
    serde_json::from_str(&s.view(s.front).geometry).unwrap()
}
fn drawn(s: &Ill) -> Vec<DrawnLine> {
    let guide = guides(s).get(TYPE).unwrap();
    let row = s.view(s.front);
    place::drawn_view(
        &guide,
        &place::view_lines(&guide, s.front),
        &serde_json::from_str(&row.geometry).unwrap(),
        &serde_json::from_str(&row.values_snapshot).unwrap(),
        &json!({W:{"CENTIMETERS":100,"INCHES":254},H:{"CENTIMETERS":100,"INCHES":254}}),
    )
}
fn height(s: &Ill) -> DrawnLine {
    let id = line_of(s, H).to_string();
    drawn(s)
        .into_iter()
        .find(|line| line.spec.id == id)
        .unwrap()
}
fn width(s: &Ill) -> DrawnLine {
    let id = line_of(s, W).to_string();
    drawn(s)
        .into_iter()
        .find(|line| line.spec.id == id)
        .unwrap()
}
#[test]
fn cr39_c4a_height_beside_cabinet_on_either_side() {
    for (left, side, x) in [(true, Side::Left, 40.0), (false, Side::Right, 359.0)] {
        let s = drawn_bench(left, true);
        assert_eq!(s.view(s.front).state, IllustrationState::ToCheck);
        let entry = &geometry(&s)[line_of(&s, H).to_string()];
        assert_eq!(entry["side"], json!(if left { "left" } else { "right" }));
        assert_eq!(entry["a"][0], json!(x));
        assert_eq!(entry["b"][0], json!(x));
        assert_eq!(height(&s).spec.side, side);
    }
}
#[test]
fn cr39_c4b_row_follows_landed_side() {
    let s = ill();
    beside_height(&s);
    set(&s, W, json!({"rule":"extent","side":"left","row":0}));
    let (image, mask) = bench(true);
    s.h.ill.cutout.set(FakeCutout::new(mask));
    s.style(png(&image));
    s.check("check:1", "sideboard_front");
    s.shoot(1, "sideboard_front");
    s.draw();
    assert_eq!((width(&s).spec.side, width(&s).spec.row), (Side::Left, 0));
    assert_eq!(
        (height(&s).spec.side, height(&s).spec.row),
        (Side::Left, 1),
        "{:?}",
        drawn(&s)
    );
}
#[test]
fn cr39_c4c_fixed_line_keeps_old_geometry_and_rows() {
    let s = drawn_bench(true, false);
    let g = geometry(&s);
    assert!(
        g.as_object()
            .unwrap()
            .values()
            .all(|e| e.get("side").is_none())
    );
    assert_eq!(g[line_of(&s, H).to_string()]["a"][0], json!(359.0));
    assert_eq!((width(&s).spec.row, height(&s).spec.row), (0, 0));
}
#[test]
fn cr39_c5a_recompose_keeps_landed_side() {
    let s = drawn_bench(true, true);
    let before = s.view(s.front);
    let calls = all_calls(&s);
    let runs = s.runs().len();
    put_json(&s, H, json!({"value":"81","unit":"CENTIMETERS"}));
    value_event(&s);
    let after = s.view(s.front);
    assert_eq!(all_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    assert_eq!(after.state, IllustrationState::ToCheck);
    assert_ne!(after.webp_sha, before.webp_sha);
    assert_eq!(
        geometry(&s)[line_of(&s, H).to_string()]["side"],
        json!("left")
    );
    assert_eq!(height(&s).spec.side, Side::Left);
}
#[test]
fn cr39_c5b_human_points_override_reach() {
    let s = drawn_bench(true, true);
    let calls = all_calls(&s);
    let runs = s.runs().len();
    s.h.service
        .illustration_points_set(
            s.view(s.front).id,
            line_of(&s, H),
            None,
            (0.85, 0.2),
            (0.85, 0.85),
        )
        .unwrap();
    assert_eq!(all_calls(&s), calls);
    assert_eq!(s.runs().len(), runs);
    let entry = &geometry(&s)[line_of(&s, H).to_string()];
    assert_eq!(entry["origin"], json!("human"));
    assert_eq!(entry["side"], json!("right"));
    assert_eq!(height(&s).spec.side, Side::Right);
}
#[test]
fn cr39_c5c_parts_question_uses_fallback() {
    let s = crate::cr34_parts::tables_undrawn(
        json!(["50", "50"]),
        false,
        Some(crate::cr34_parts::parts(2)),
    );
    set(
        &s,
        crate::cr34_parts::MX,
        json!({"rule":"parts","part":"extension","total":false,"side":"top","row":0,"beside":true}),
    );
    s.styled(1, crate::cr34_parts::DRAWING);
    s.draw();
    let request =
        s.h.model
            .requests()
            .into_iter()
            .find(|r| r.stage == Some(psm_research::domain::Stage::Spots))
            .unwrap();
    assert!(
        request.input.to_string().contains("along the top"),
        "{}",
        request.input
    );
    assert!(
        geometry(&s)[line_of(&s, crate::cr34_parts::MX).to_string()]["parts"]
            .as_array()
            .unwrap()
            .len()
            > 0
    );
}
