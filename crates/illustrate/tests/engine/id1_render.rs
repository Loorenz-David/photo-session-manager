use super::common::*;
use psm_illustrate::{
    clear::clear_white,
    compose::{ComposeOptions, compose},
    encode::{reduce_colours, webp_lossless},
    layer::{DrawnLine, LineStyle, Metrics, canvas_margin, line_svg},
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
            beside: false,
            moved: false,
            row: 0,
            direction: Direction::Straight,
            flip: false,
            placement: psm_illustrate::lines::LinePlacement::Outside,
            across_height: 0.5,
            distance: 0.0,
            number_side: None,
        };
        let placement = place(&m, &spec, &SpotMap::new(), None);
        DrawnLine {
            spec,
            placement,
            label: label.map(str::to_owned),
            highlight: false,
            group: None,
            total: false,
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
        None,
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
    assert!(s[b..].contains(&format!("stroke=\"{}\"", LineStyle::LINE)));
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
            frame: psm_illustrate::compose::Frame::AsDrawn,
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
        beside: false,
        moved: false,
        row: 0,
        direction: Direction::Straight,
        flip: false,
        placement: psm_illustrate::lines::LinePlacement::Outside,
        across_height: 0.5,
        distance: 0.0,
        number_side: None,
    };
    let line = DrawnLine {
        placement: place(&cleared.silhouette, &spec, &SpotMap::new(), None),
        spec,
        label: Some("120 cm".into()),
        highlight: false,
        group: None,
        total: false,
    };
    let canvas_margin =
        (cleared.drawing.width().max(cleared.drawing.height()) as f64 * 0.16).ceil() as u32;
    let composed = compose(
        &cleared.drawing,
        &[line],
        ComposeOptions {
            numbers: true,
            max_edge: 1600,
            frame: psm_illustrate::compose::Frame::AsDrawn,
        },
    );
    let encoded = webp_lossless(&reduce_colours(&composed, 16));
    let decoded = image::load_from_memory(&encoded).unwrap().to_rgba8();
    let ink = [200, 193, 185, 255];
    let outline = cleared.silhouette.bbox().unwrap();
    let scale = decoded.width() as f64 / (cleared.drawing.width() + canvas_margin * 2) as f64;
    let x0 = ((outline.x0 + canvas_margin) as f64 * scale).floor() as u32;
    let x1 = ((outline.x1 + canvas_margin) as f64 * scale).ceil() as u32;
    let line_y = ((outline.y1 as f64
        + Metrics::for_drawing(cleared.drawing.width(), cleared.drawing.height()).base
        + canvas_margin as f64)
        * scale)
        .round() as u32;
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
                frame: psm_illustrate::compose::Frame::AsDrawn,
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
            beside: false,
            moved: false,
            row: 0,
            direction: Direction::Straight,
            flip: false,
            placement: psm_illustrate::lines::LinePlacement::Outside,
            across_height: 0.5,
            distance: 0.0,
            number_side: None,
        };
        let line = DrawnLine {
            placement: place(&cleared.silhouette, &spec, &SpotMap::new(), None),
            spec,
            label: Some("120 cm".into()),
            highlight: true,
            group: None,
            total: false,
        };
        let margin = canvas_margin(
            cleared.drawing.width(),
            cleared.drawing.height(),
            std::slice::from_ref(&line),
        );
        let composed = compose(
            &cleared.drawing,
            &[line],
            ComposeOptions {
                numbers: true,
                max_edge: 1600,
                frame: psm_illustrate::compose::Frame::AsDrawn,
            },
        );
        let decoded = image::load_from_memory(&webp_lossless(&reduce_colours(&composed, 16)))
            .unwrap()
            .to_rgba8();
        let outline = cleared.silhouette.bbox().unwrap();
        let scale = decoded.width() as f64 / (cleared.drawing.width() + margin * 2) as f64;
        let x0 = (((outline.x0 + margin) as f64 * scale).floor() - 25.0).max(0.0) as u32;
        let x1 = ((outline.x1 + margin) as f64 * scale).ceil() + 25.0;
        let x1 = x1.min((decoded.width() - 1) as f64) as u32;
        let y0 = (((outline.y1 + margin) as f64 * scale).floor() - 4.0).max(0.0) as u32;
        let y1 = ((outline.y1 as f64
            + Metrics::for_drawing(cleared.drawing.width(), cleared.drawing.height()).base
            + margin as f64)
            * scale
            + 80.0)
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
            "{name}: highlight outside line bounds: {:?}; bounds {x0}..{x1}, {y0}..{y1}",
            highlight_pixels
                .iter()
                .find(|(x, y, _)| *x < x0 || *x > x1 || *y < y0 || *y > y1)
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
        beside: false,
        moved: false,
        row: 0,
        direction: Direction::Straight,
        flip: false,
        placement: psm_illustrate::lines::LinePlacement::Outside,
        across_height: 0.5,
        distance: 0.0,
        number_side: None,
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
        group: None,
        total: false,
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
        None,
    );
    let expected_x = outline.x1 as f64
        + Metrics::for_drawing(cleared.drawing.width(), cleared.drawing.height()).base
        + margin as f64;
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
    let expected = json!({"type":"object","additionalProperties":false,"required":["points","parts"],"properties":{"points":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","found","x","y"],"properties":{"name":{"type":"string"},"found":{"type":"boolean"},"x":{"type":"number"},"y":{"type":"number"}}}},"parts":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","side","found"],"properties":{"name":{"type":"string"},"side":{"type":"string"},"found":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["start_x","start_y","end_x","end_y"],"properties":{"start_x":{"type":"number"},"start_y":{"type":"number"},"end_x":{"type":"number"},"end_y":{"type":"number"}}}}}}}}});
    assert_eq!(spots_schema(), expected);
    assert_eq!(
        SPOTS_INSTRUCTION,
        "You locate named spots on a furniture line drawing. For each name give the exact spot as x, y in normalised image coordinates (0,0 top-left, 1,1 bottom-right), on the drawn outline of the piece. found=false (x=y=0) if the spot is not visible or you are unsure. For each Parts line, find every separate <part> of the piece along the named side and give where each one starts and ends, in the order given. Return none if you cannot see them."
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
        spots_input_text(
            &[
                "back of the seat top where it meets the backrest".into(),
                "top of the seat at its front edge".into()
            ],
            &[]
        ),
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
    assert_eq!(
        psm_illustrate::ports::LEGACY_STYLE_INSTRUCTION,
        spike.trim()
    );
    assert_eq!(style_prompt(STYLE_INSTRUCTION, None), STYLE_INSTRUCTION);
    assert_eq!(
        style_prompt(STYLE_INSTRUCTION, Some("Leg missing")),
        format!("{STYLE_INSTRUCTION}\n\nCorrections: Leg missing")
    );
}
#[test]
fn ic1_c4a_shipped_style_matches_house_text() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/spikes/dimension_illustrator");
    let v2 = std::fs::read_to_string(root.join("prompt_v2.txt")).unwrap();
    let v3 = std::fs::read_to_string(root.join("prompt_v3.txt")).unwrap();
    let expected = v3
        .trim()
        .replace(
            " One very soft, light grey ground shadow directly under the piece.",
            "",
        )
        .replace("No gradients,", "No ground shadow, no gradients,");
    assert_eq!(psm_illustrate::ports::LEGACY_STYLE_INSTRUCTION, v2.trim());
    assert_eq!(psm_illustrate::ports::E9_STYLE_INSTRUCTION, expected);
}
use std::path::PathBuf;

const FIXTURE_DRAWINGS: [&str; 15] = [
    "cabinet_front",
    "cabinet_open",
    "cabinet_side",
    "chest_front",
    "chest_side",
    "dchairA_main",
    "dchairA_side",
    "dchairB_main",
    "dchairB_side",
    "easychair_main",
    "easychair_side",
    "sideboard_front",
    "sideboard_side",
    "table_extended",
    "table_main",
];

fn dimension_render(name: &str, highlighted: bool) -> (image::RgbaImage, u32, u32, u32, u32, u32) {
    let cleared = clear_white(&drawing(name));
    let outline = cleared.silhouette.bbox().unwrap();
    let make_line = |id: &str, side: Side, label: &str, highlight: bool| {
        let spec = LineSpec {
            id: id.into(),
            rule: Rule::Extent,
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
        };
        DrawnLine {
            placement: place(&cleared.silhouette, &spec, &SpotMap::new(), None),
            spec,
            label: Some(label.into()),
            highlight,
            group: None,
            total: false,
        }
    };
    let lines = [
        make_line("width", Side::Bottom, "120 cm", highlighted),
        make_line("height", Side::Right, "45.5 cm", false),
    ];
    let margin = canvas_margin(cleared.drawing.width(), cleared.drawing.height(), &lines);
    let canvas_w = cleared.drawing.width() + margin * 2;
    let canvas_h = cleared.drawing.height() + margin * 2;
    let decoded = image::load_from_memory(&webp_lossless(&reduce_colours(
        &compose(&cleared.drawing, &lines, ComposeOptions::default()),
        16,
    )))
    .unwrap()
    .to_rgba8();
    let sx = decoded.width() as f64 / canvas_w as f64;
    let sy = decoded.height() as f64 / canvas_h as f64;
    let x0 = ((outline.x0 + margin) as f64 * sx).ceil() as u32;
    let x1 = ((outline.x1 + margin) as f64 * sx).floor() as u32;
    let base = Metrics::for_drawing(cleared.drawing.width(), cleared.drawing.height()).base;
    let bottom_y = ((outline.y1 as f64 + base + margin as f64) * sy).round() as u32;
    let height_top = ((outline.y0 + margin) as f64 * sy).ceil() as u32;
    let right_x = ((outline.x1 as f64 + base + margin as f64) * sx).round() as u32;
    (decoded, x0, x1, bottom_y, right_x, height_top)
}

fn line_covered(image: &image::RgbaImage, x0: u32, x1: u32, y: u32, colour: [u8; 4]) -> bool {
    let mid = (x0 + x1) / 2;
    (x0..=x1)
        .filter(|x| (*x as i64 - mid as i64).abs() > 170)
        .all(|x| {
            (y.saturating_sub(4)..=(y + 4).min(image.height() - 1)).any(|row| {
                let p = image.get_pixel(x, row).0;
                p == colour
            })
        })
}

#[test]
fn id2_c0a_all_fixture_lines_and_labels_remain_readable() {
    for name in FIXTURE_DRAWINGS {
        let (image, x0, x1, y, right_x, _) = dimension_render(name, false);
        assert!(
            line_covered(&image, x0, x1, y, [200, 193, 185, 255]),
            "{name}: bottom line lost columns"
        );
        let label_dark = (x0..=x1)
            .filter(|x| (*x as i64 - ((x0 + x1) / 2) as i64).abs() <= 75)
            .flat_map(|x| {
                (y.saturating_sub(25)..(y + 25).min(image.height())).map(move |row| (x, row))
            })
            .filter(|(x, row)| {
                let p = image.get_pixel(*x, *row).0;
                p == [92, 85, 80, 255]
            })
            .count();
        assert!(
            label_dark >= 30,
            "{name}: 120 cm label has only {label_dark} dark pixels"
        );
        assert!(right_x < image.width(), "{name}: height line outside image");
    }
}

#[test]
fn id2_c0b_unhighlighted_fixture_drawings_have_no_copper() {
    for name in FIXTURE_DRAWINGS {
        let (image, ..) = dimension_render(name, false);
        assert!(
            image.pixels().all(|pixel| pixel.0 != [178, 107, 57, 255]),
            "{name}: stray highlight"
        );
    }
}

#[test]
fn id2_c0c_highlighted_width_and_unhighlighted_height_remain_visible() {
    for name in FIXTURE_DRAWINGS {
        let (image, x0, x1, y, right_x, height_top) = dimension_render(name, true);
        assert!(
            line_covered(&image, x0, x1, y, [178, 107, 57, 255]),
            "{name}: highlighted width lost columns"
        );
        let height_ink = (height_top..=y.saturating_sub(30))
            .filter(|row| {
                (right_x.saturating_sub(4)..=(right_x + 4).min(image.width() - 1)).any(|x| {
                    let p = image.get_pixel(x, *row).0;
                    p == [200, 193, 185, 255]
                })
            })
            .count();
        assert!(height_ink >= 30, "{name}: height line lost too many rows");
    }
}
