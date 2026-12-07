use super::common::*;
use psm_illustrate::{
    clear::clear_white,
    compose::{ComposeOptions, compose},
    encode::{reduce_colours, webp_lossless},
    layer::{DrawnLine, LineStyle, line_svg},
    lines::{Direction, LineSpec, Placement, Rule, Side, Unplaced, place},
    mask::PxBox,
    ports::{
        CHECK_INSTRUCTION, CheckAnswer, SPOTS_INSTRUCTION, STYLE_INSTRUCTION, SpotAnswer,
        check_schema, spots_input_text, spots_schema, style_prompt,
    },
    spots::SpotMap,
};
use serde_json::{Value, json};
fn lines() -> Vec<DrawnLine> {
    let m = clear_white(&drawing("sideboard_front")).silhouette;
    [
        ("w", Side::Bottom, Some("120 cm")),
        ("h", Side::Right, Some("45.5 cm")),
    ]
    .into_iter()
    .map(|(id, side, label)| {
        let spec = LineSpec {
            id: id.into(),
            rule: Rule::Extent,
            side,
            row: 0,
            direction: Direction::Straight,
            flip: false,
        };
        let placement = place(&m, &spec, &SpotMap::new(), None);
        DrawnLine {
            spec,
            placement,
            label: label.map(str::to_owned),
            highlight: false,
        }
    })
    .collect()
}
fn svg(lines: &[DrawnLine], numbers: bool) -> String {
    line_svg(
        1254,
        1254,
        160,
        lines,
        numbers,
        PxBox {
            x0: 46,
            y0: 353,
            x1: 1207,
            y1: 877,
        },
    )
}
#[test]
fn id1_c11a_two_labels_only() {
    let s = svg(&lines(), true);
    assert_eq!(s.matches("<text ").count(), 2);
    assert!(s.contains(">120 cm</text>"));
    assert!(s.contains(">45.5 cm</text>"));
}
#[test]
fn id1_c11b_unknown_unit_line_without_label() {
    let mut l = lines();
    l[1].label = None;
    let s = svg(&l[1..], true);
    assert!(s.contains("data-line-id=\"h\""));
    assert!(!s.contains("<text "));
}
#[test]
fn id1_c11c_numbers_off() {
    let s = svg(&lines(), false);
    assert!(!s.contains("<text "));
    assert!(s.contains("data-line-id=\"w\""));
    assert!(s.contains("data-line-id=\"h\""));
}
#[test]
fn id1_c11d_highlight_only_one() {
    let mut l = lines();
    l[0].highlight = true;
    let s = svg(&l, true);
    let a = s.find("data-line-id=\"w\"").unwrap();
    let b = s.find("data-line-id=\"h\"").unwrap();
    assert!(s[a..].starts_with("data-line-id=\"w\" d="));
    assert!(s[a..].contains(&format!("stroke=\"{}\"", LineStyle::HIGHLIGHT)));
    assert!(s[b..].contains(&format!("stroke=\"{}\"", LineStyle::INK)));
}
#[test]
fn id1_c11e_unplaced_not_drawn() {
    let mut l = lines();
    l[0].placement = Placement::Unplaced(Unplaced::NoEmptySpan);
    let s = svg(&l[0..1], true);
    assert!(!s.contains("data-line-id"));
    assert!(!s.contains("<text "));
}
fn render() -> image::RgbaImage {
    let c = clear_white(&drawing("sideboard_front"));
    compose(
        &c.drawing,
        &lines(),
        ComposeOptions {
            numbers: true,
            max_edge: 1600,
        },
    )
}
#[test]
fn id1_c12a_transparent_1600() {
    let i = render();
    assert_eq!(i.width().max(i.height()), 1600);
    assert_eq!(i.get_pixel(0, 0)[3], 0);
}
#[test]
fn id1_c12b_lossless_webp() {
    let i = reduce_colours(&render(), 16);
    let mut set = std::collections::HashSet::new();
    for p in i.pixels() {
        set.insert(p.0);
    }
    assert!(set.len() <= 16);
    let b = webp_lossless(&i);
    assert_eq!(&b[..4], b"RIFF");
    assert_eq!(&b[8..12], b"WEBP");
    assert!(b.windows(4).any(|w| w == b"VP8L"));
    let decoded = image::load_from_memory(&b).unwrap().to_rgba8();
    assert_eq!(decoded, i);
}

#[test]
fn id1_c12b_chest_dimension_ink_survives_lossless_webp() {
    let cleared = clear_white(&drawing("chest_front"));
    let spec = LineSpec {
        id: "bottom".into(),
        rule: Rule::Extent,
        side: Side::Bottom,
        row: 0,
        direction: Direction::Straight,
        flip: false,
    };
    let line = DrawnLine {
        placement: place(&cleared.silhouette, &spec, &SpotMap::new(), None),
        spec,
        label: Some("120 cm".into()),
        highlight: false,
    };
    let canvas_margin =
        (cleared.drawing.width().max(cleared.drawing.height()) as f64 * 0.16).ceil() as u32;
    let composed = compose(
        &cleared.drawing,
        &[line],
        ComposeOptions {
            numbers: true,
            max_edge: 1600,
        },
    );
    let encoded = webp_lossless(&reduce_colours(&composed, 16));
    let decoded = image::load_from_memory(&encoded).unwrap().to_rgba8();
    let ink = [38, 38, 38, 255];
    let outline = cleared.silhouette.bbox().unwrap();
    let scale = decoded.width() as f64 / (cleared.drawing.width() + canvas_margin * 2) as f64;
    let x0 = ((outline.x0 + canvas_margin) as f64 * scale).floor() as u32;
    let x1 = ((outline.x1 + canvas_margin) as f64 * scale).ceil() as u32;
    let line_y = ((outline.y1 + 30 + canvas_margin) as f64 * scale).round() as u32;
    let found_ink_on_bottom_line = (line_y.saturating_sub(3)
        ..=(line_y + 3).min(decoded.height() - 1))
        .any(|y| (x0..=x1.min(decoded.width() - 1)).any(|x| decoded.get_pixel(x, y).0 == ink));
    assert!(
        found_ink_on_bottom_line,
        "bottom dimension line pixels must decode as opaque ink"
    );
}

#[test]
fn id1_c12d_line_colours_do_not_recolour_drawings() {
    let highlight = [178, 107, 57, 255];
    for name in ["chest_front", "easychair_main"] {
        let cleared = clear_white(&drawing(name));
        let plain = compose(
            &cleared.drawing,
            &[],
            ComposeOptions {
                numbers: true,
                max_edge: 1600,
            },
        );
        let plain = image::load_from_memory(&webp_lossless(&reduce_colours(&plain, 16)))
            .unwrap()
            .to_rgba8();
        assert!(
            plain.pixels().all(|pixel| pixel.0 != highlight),
            "{name}: unhighlighted drawing must not contain the line highlight colour"
        );

        let spec = LineSpec {
            id: "bottom".into(),
            rule: Rule::Extent,
            side: Side::Bottom,
            row: 0,
            direction: Direction::Straight,
            flip: false,
        };
        let line = DrawnLine {
            placement: place(&cleared.silhouette, &spec, &SpotMap::new(), None),
            spec,
            label: Some("120 cm".into()),
            highlight: true,
        };
        let margin =
            (cleared.drawing.width().max(cleared.drawing.height()) as f64 * 0.16).ceil() as u32;
        let composed = compose(
            &cleared.drawing,
            &[line],
            ComposeOptions {
                numbers: true,
                max_edge: 1600,
            },
        );
        let decoded = image::load_from_memory(&webp_lossless(&reduce_colours(&composed, 16)))
            .unwrap()
            .to_rgba8();
        let outline = cleared.silhouette.bbox().unwrap();
        let scale = decoded.width() as f64 / (cleared.drawing.width() + margin * 2) as f64;
        let x0 = ((outline.x0 + margin) as f64 * scale).floor().max(0.0) as u32;
        let x1 = ((outline.x1 + margin) as f64 * scale)
            .ceil()
            .min((decoded.width() - 1) as f64) as u32;
        let y0 = ((outline.y1 + margin) as f64 * scale).floor().max(0.0) as u32;
        let y1 = ((outline.y1 + 30 + margin) as f64 * scale + 80.0)
            .ceil()
            .min((decoded.height() - 1) as f64) as u32;
        let highlight_pixels: Vec<_> = decoded
            .enumerate_pixels()
            .filter(|(_, _, pixel)| pixel.0 == highlight)
            .collect();
        assert!(
            !highlight_pixels.is_empty(),
            "{name}: highlighted line is visible"
        );
        assert!(
            highlight_pixels
                .iter()
                .all(|(x, y, _)| { *x >= x0 && *x <= x1 && *y >= y0 && *y <= y1 }),
            "{name}: highlight-coloured pixels must stay around the bottom line, its extensions, and label"
        );
    }
}

#[test]
fn id1_c11_seat_height_line_offsets_from_silhouette_box() {
    let cleared = clear_white(&drawing("dchairA_side"));
    let spec = LineSpec {
        id: "seat-height".into(),
        rule: Rule::Spots {
            a: psm_illustrate::lines::SpotRef::Named("top of the seat at its front edge".into()),
            b: psm_illustrate::lines::SpotRef::Floor,
        },
        side: Side::Right,
        row: 0,
        direction: Direction::Straight,
        flip: false,
    };
    let mut spots = SpotMap::new();
    spots.insert(
        "top of the seat at its front edge".into(),
        (
            0.714 * cleared.silhouette.width as f64,
            0.414 * cleared.silhouette.height as f64,
        ),
    );
    let line = DrawnLine {
        placement: place(&cleared.silhouette, &spec, &spots, None),
        spec,
        label: None,
        highlight: false,
    };
    let outline = cleared.silhouette.bbox().unwrap();
    let margin = 100;
    let s = line_svg(
        cleared.drawing.width(),
        cleared.drawing.height(),
        margin,
        &[line],
        false,
        outline,
    );
    let expected_x = outline.x1 + 30 + margin;
    assert!(
        s.contains(&format!("d=\"M{expected_x} ")),
        "line should start at silhouette x1 + base offset; expected x={expected_x}"
    );
}
#[test]
fn id1_c12c_deterministic_bytes() {
    let a = webp_lossless(&reduce_colours(&render(), 16));
    let b = webp_lossless(&reduce_colours(&render(), 16));
    assert_eq!(a, b);
}
#[test]
fn id1_c13a_recorded_check_findings() {
    let checks: Value =
        serde_json::from_slice(&std::fs::read(fixture("responses/checks.json")).unwrap()).unwrap();
    assert_eq!(checks.as_object().unwrap().len() - 1, 16);
    for (name, v) in checks.as_object().unwrap() {
        if name == "_note" {
            continue;
        }
        let a: CheckAnswer = serde_json::from_value(v.clone()).unwrap();
        let findings = a.findings();
        match name.as_str() {
            "sideboard_front" => assert!(findings.is_empty()),
            "sideboard_side" => assert_eq!(findings, ["Vertical handle on the visible panel"]),
            "sideboard_front_TAMPERED" => assert_eq!(
                findings,
                [
                    "Right front leg is missing.",
                    "Right rear leg is only partially drawn."
                ]
            ),
            "dchairB_side" => assert_eq!(findings.len(), 1),
            _ => {}
        }
    }
    let a: CheckAnswer = serde_json::from_value(
        json!({"faithful":false,"missing_parts":[],"extra_parts":[],"shape_differences":[]}),
    )
    .unwrap();
    assert_eq!(a.findings(), ["The drawing does not match the photo"]);
}
#[test]
fn id1_c13b_check_request_shape() {
    let expected = json!({"type":"object","additionalProperties":false,"required":["faithful","missing_parts","extra_parts","shape_differences"],"properties":{"faithful":{"type":"boolean"},"missing_parts":{"type":"array","items":{"type":"string"}},"extra_parts":{"type":"array","items":{"type":"string"}},"shape_differences":{"type":"array","items":{"type":"string"}}}});
    assert_eq!(check_schema(), expected);
    assert_eq!(
        CHECK_INSTRUCTION,
        "You check a product line drawing against the photo it was drawn from. The drawing is meant to be simplified: no colour, texture, grain, fabric, shadow or background. Ignore those. Report only structural differences a buyer would care about: a part visible in the photo that is missing in the drawing (a leg, rail, stretcher, door, drawer, handle, armrest, cushion, shelf), a part in the drawing that is not in the photo, or a clearly different shape or proportion. faithful = true only if there are none."
    );
}
#[test]
fn id1_c13c_spots_request_shape() {
    let expected = json!({"type":"object","additionalProperties":false,"required":["points"],"properties":{"points":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","found","x","y"],"properties":{"name":{"type":"string"},"found":{"type":"boolean"},"x":{"type":"number"},"y":{"type":"number"}}}}}});
    assert_eq!(spots_schema(), expected);
    assert_eq!(
        SPOTS_INSTRUCTION,
        "You locate named spots on a furniture line drawing. For each name give the exact spot as x, y in normalised image coordinates (0,0 top-left, 1,1 bottom-right), on the drawn outline of the piece. found=false (x=y=0) if the spot is not visible or you are unsure."
    );
    let dirs = ["spots", "spots_aligned"];
    let mut count = 0;
    for dir in dirs {
        for name in [
            "dchairA_main",
            "dchairA_side",
            "dchairB_main",
            "dchairB_side",
            "easychair_main",
            "easychair_side",
            "table_main",
        ] {
            let p = fixture(&format!("responses/{dir}/{name}.json"));
            if !p.exists() {
                continue;
            }
            let v: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
            let a: Vec<SpotAnswer> = serde_json::from_value(v["answer"].clone()).unwrap();
            count += a.len();
        }
    }
    assert_eq!(count, 46);
    assert_eq!(
        spots_input_text(&[
            "back of the seat top where it meets the backrest".into(),
            "top of the seat at its front edge".into()
        ]),
        "Spots, answer in this order: back of the seat top where it meets the backrest; top of the seat at its front edge"
    );
}
#[test]
fn id1_c13d_style_prompt() {
    let spike = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tools/spikes/dimension_illustrator/prompt_v2.txt"),
    )
    .unwrap();
    assert_eq!(STYLE_INSTRUCTION, spike.trim());
    assert_eq!(style_prompt(STYLE_INSTRUCTION, None), STYLE_INSTRUCTION);
    assert_eq!(
        style_prompt(STYLE_INSTRUCTION, Some("Leg missing")),
        format!("{STYLE_INSTRUCTION}\n\nCorrections: Leg missing")
    );
}
use std::path::PathBuf;
