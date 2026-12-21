//! Class B: Core Image and Vision on images the tests draw (`PSM_APPLE_TESTS=1`).

use crate::{apple, recipe};
use psm_apple_engine::AppleEngine;
use psm_apple_engine::{AppleAnalysis, raw::apply_linear_chain};
use psm_core::domain::composition::{Frame, Perspective};
use psm_core::domain::develop::Warp;
use psm_core::domain::develop::{
    AnalysisRendition, FinishRequest, FinishedPixels, LinearFrame, LinearPixels, Mask, MaskInput,
    RenderPurpose, ResolvedBaseline, ResolvedRecipe,
};
use psm_core::mechanisms::perspective::perspective_frame;
use psm_core::ports::develop::{Analysis, DevelopEngine};
use serde_json::{Value, json};

/// The half-float bits of a value that half represents exactly (normal values and 0).
fn half(value: f32) -> u16 {
    if value == 0.0 {
        return 0;
    }
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    assert!((1..31).contains(&exponent), "{value} is not a normal half");
    assert_eq!(bits & 0x1fff, 0, "{value} is not exact in half");
    sign | ((exponent as u16) << 10) | ((bits >> 13) & 0x3ff) as u16
}

/// L3: a 16 × 8 RGBA half-float frame whose values (multiples of 1/8 and 1/4, some above 1)
/// are exact in half; alpha 1.
fn drawn_frame() -> LinearFrame {
    let (width, height) = (16u32, 8u32);
    let mut pixels = Vec::new();
    for y in 0..height {
        for x in 0..width {
            pixels.extend([
                half(x as f32 / 8.0),
                half(y as f32 / 8.0 + 0.125),
                half(((x + 2 * y) % 7) as f32 / 4.0),
                half(1.0),
            ]);
        }
    }
    LinearFrame {
        width,
        height,
        pixels: LinearPixels::Rgba16Float(pixels),
        white_balance: (5500, 0),
    }
}

fn baseline(matrix: [[f64; 3]; 3]) -> ResolvedBaseline {
    ResolvedBaseline {
        matrix,
        lut_digest: None,
        tone_curve: vec![],
    }
}

fn values(frame: &LinearFrame) -> &[u16] {
    match &frame.pixels {
        LinearPixels::Rgba16Float(values) => values,
        LinearPixels::Rgba16Unorm(_) => panic!("the linear frame is half float"),
    }
}

#[test]
fn ne3_c3a_identity_matrix_leaves_the_pixels() {
    if !apple() {
        return;
    }
    let input = drawn_frame();
    let identity = baseline([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let output = apply_linear_chain(&input, Some(&identity)).unwrap();
    assert_eq!((output.width, output.height), (16, 8));
    assert_eq!(values(&output), values(&input));
}

#[test]
fn ne3_c3b_cyclic_matrix_permutes_the_channels() {
    if !apple() {
        return;
    }
    let input = drawn_frame();
    // L4: row i = output channel i; r ← g, g ← b, b ← r.
    let cyclic = baseline([[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]]);
    let output = apply_linear_chain(&input, Some(&cyclic)).unwrap();
    let expected: Vec<u16> = values(&input)
        .chunks(4)
        .flat_map(|p| [p[1], p[2], p[0], p[3]])
        .collect();
    assert_eq!((output.width, output.height), (16, 8));
    assert_eq!(values(&output), expected.as_slice());
}

#[test]
fn ne3_c3c_no_baseline_is_an_empty_chain() {
    if !apple() {
        return;
    }
    let input = drawn_frame();
    let output = apply_linear_chain(&input, None).unwrap();
    assert_eq!(output, input);
}

#[test]
fn ne3_c4a_plain_white_rendition_gives_an_all_zero_mask() {
    if !apple() {
        return;
    }
    let rendition = AnalysisRendition {
        width: 640,
        height: 427,
        pixels: vec![255; 640 * 427 * 4],
    };
    let mask = AppleAnalysis::new()
        .unwrap()
        .subject_mask(&rendition)
        .unwrap();
    assert_eq!((mask.width, mask.height), (640, 427));
    assert_eq!(mask.pixels.len(), 640 * 427);
    assert!(mask.pixels.iter().all(|value| *value == 0));
}

fn colour_frame() -> LinearFrame {
    let patches = [
        [0.0, 0.0, 0.0],
        [0.125, 0.125, 0.125],
        [0.25, 0.25, 0.25],
        [0.5, 0.5, 0.5],
        [0.75, 0.75, 0.75],
        [1.0, 1.0, 1.0],
        [0.75, 0.125, 0.125],
        [0.75, 0.75, 0.125],
        [0.125, 0.75, 0.125],
        [0.125, 0.75, 0.75],
        [0.125, 0.125, 0.75],
        [0.75, 0.125, 0.75],
    ];
    let pixels = patches
        .iter()
        .flat_map(|p| [half(p[0]), half(p[1]), half(p[2]), half(1.0)])
        .collect();
    LinearFrame {
        width: 12,
        height: 1,
        pixels: LinearPixels::Rgba16Float(pixels),
        white_balance: (5500, 0),
    }
}
fn finished(frame: LinearFrame, recipe: ResolvedRecipe, mask: Option<Mask>) -> Vec<u8> {
    let request = FinishRequest {
        mask: mask.map(|mask| MaskInput {
            analysis_key: "test-key".into(),
            mask,
        }),
        recipe,
        studio_cleanup: "off".into(),
        purpose: RenderPurpose::Preview,
        warp: None,
    };
    let result = AppleEngine::new().unwrap().finish(frame, &request).unwrap();
    let FinishedPixels::Rgba8(bytes) = result.pixels else {
        panic!("expected rgba8")
    };
    bytes
}

/// NE16·C8(a) (class B; book `10M` MC-ND13 §4–§5): a drawn 240 × 160 frame holding a red
/// quadrilateral; `H` from its corners. In the result the red fills the axis-aligned rectangle
/// core computed (± 2 px at its edges), in a frame of the perspective frame's size.
#[test]
fn ne16_c8a_apple_warp_rectifies_a_drawn_quadrilateral() {
    if !apple() {
        return;
    }
    let (w, h) = (240u32, 160u32);
    let perspective = Perspective {
        points: [[0.15, 0.2], [0.85, 0.3], [0.75, 0.85], [0.3, 0.7]],
        aspect: 1.0,
    };
    let source = Frame {
        w: i64::from(w),
        h: i64::from(h),
    };
    let pf = perspective_frame(&perspective, source, None).unwrap();
    let q = perspective
        .points
        .map(|p| [p[0] * f64::from(w), p[1] * f64::from(h)]);
    let inside = |x: f64, y: f64| {
        (0..4).all(|i| {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) >= 0.0
        })
    };
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let red = if inside(f64::from(x) + 0.5, f64::from(y) + 0.5) {
                half(0.75)
            } else {
                0
            };
            pixels.extend([red, 0, 0, half(1.0)]);
        }
    }
    let frame = LinearFrame {
        width: w,
        height: h,
        pixels: LinearPixels::Rgba16Float(pixels),
        white_balance: (5500, 0),
    };
    let request = FinishRequest {
        recipe: recipe(&[]),
        studio_cleanup: "off".into(),
        purpose: RenderPurpose::Output,
        mask: None,
        warp: Some(Warp {
            h: pf.h,
            width: pf.frame.w as u32,
            height: pf.frame.h as u32,
        }),
    };
    let result = AppleEngine::new().unwrap().finish(frame, &request).unwrap();
    assert_eq!(
        (result.width, result.height),
        (pf.frame.w as u32, pf.frame.h as u32)
    );
    let FinishedPixels::Rgba16(out) = result.pixels else {
        panic!("an output is 16-bit");
    };
    let red = |x: u32, y: u32| {
        let i = ((y * result.width + x) * 4) as usize;
        out[i] > 30_000 && out[i + 1] < 5_000 && out[i + 2] < 5_000
    };
    let [left, top] = pf.rectangle[0];
    let [right, bottom] = pf.rectangle[2];
    // The rectangle is not centred vertically, so a flipped y would move it.
    assert!((top - (f64::from(result.height) - bottom)).abs() > 5.0);
    // Red inside the rectangle (2 px in from its edges), not red 2 px outside it.
    for y in (top.ceil() as u32 + 2)..(bottom.floor() as u32 - 2) {
        for x in (left.ceil() as u32 + 2)..(right.floor() as u32 - 2) {
            assert!(red(x, y), "({x}, {y}) inside the rectangle is not red");
        }
    }
    let (mid_x, mid_y) = (((left + right) / 2.0) as u32, ((top + bottom) / 2.0) as u32);
    let row: Vec<u32> = (0..result.width).filter(|&x| red(x, mid_y)).collect();
    let column: Vec<u32> = (0..result.height).filter(|&y| red(mid_x, y)).collect();
    let (x0, x1) = (*row.first().unwrap(), *row.last().unwrap() + 1);
    let (y0, y1) = (*column.first().unwrap(), *column.last().unwrap() + 1);
    for (got, want) in [(x0, left), (x1, right), (y0, top), (y1, bottom)] {
        assert!(
            (f64::from(got) - want).abs() <= 2.0,
            "edge {got} expected {want:.1}"
        );
    }
}
fn masked_recipe(layer: &str, id: &str, value: Value) -> ResolvedRecipe {
    let mut recipe = recipe(&[]);
    let target = if layer == "subject" {
        &mut recipe.subject
    } else {
        &mut recipe.background
    };
    target.insert(id.into(), value);
    recipe
}
fn pixel(bytes: &[u8], x: usize) -> [u8; 3] {
    [bytes[4 * x], bytes[4 * x + 1], bytes[4 * x + 2]]
}
fn grey(p: [u8; 3]) -> bool {
    p[0].abs_diff(p[1]) <= 1 && p[1].abs_diff(p[2]) <= 1
}

#[test]
fn ne7_c2a_defaults_equal_plain_srgb() {
    if !apple() {
        return;
    }
    let bytes = finished(colour_frame(), recipe(&[]), None);
    for (x, linear) in [0.125f32, 0.25, 0.5, 0.75].iter().enumerate() {
        let expected = (255.0 * (1.055 * linear.powf(1.0 / 2.4) - 0.055)).round() as u8;
        assert!(
            pixel(&bytes, x + 1)
                .iter()
                .all(|v| v.abs_diff(expected) <= 1)
        );
    }
}

#[test]
fn ne7_c2b_each_finish_control_moves_a_pixel() {
    if !apple() {
        return;
    }
    let base = finished(colour_frame(), recipe(&[]), None);
    let curve = json!([{"x":0,"y":0},{"x":250,"y":150},{"x":750,"y":850},{"x":1000,"y":1000}]);
    let cases: Vec<(&str, Value)> = vec![
        ("contrast", json!(50)),
        ("brightness", json!(50)),
        ("highlights", json!(50)),
        ("shadows", json!(50)),
        ("black", json!(50)),
        ("white", json!(-50)),
        ("saturation", json!(-50)),
        ("saturation", json!(50)),
        ("curve_rgb", curve.clone()),
        ("curve_r", curve.clone()),
        ("curve_g", curve.clone()),
        ("curve_b", curve.clone()),
        ("curve_luma", curve),
        (
            "colour_balance",
            json!({"shadows":[0,0,0],"midtones":[50,0,0],"highlights":[0,0,0]}),
        ),
        (
            "colour_editor",
            json!([{"hue":0,"shift":30,"saturation":0,"lightness":0}]),
        ),
        (
            "colour_editor",
            json!([{"hue":0,"shift":0,"saturation":-100,"lightness":0}]),
        ),
        ("sharpening_amount", json!(500)),
    ];
    let mut outcomes = Vec::new();
    for (id, value) in cases {
        let got = finished(colour_frame(), recipe(&[(id, value)]), None);
        assert_ne!(got, base, "{id}");
        assert!(
            outcomes.iter().all(|previous| previous != &got),
            "{id} duplicated another control"
        );
        outcomes.push(got);
    }
    let hue_shift = &outcomes[14];
    let red = pixel(hue_shift, 6);
    let hue = 60.0 * (red[1] as f32 - red[2] as f32) / (red[0] as f32 - red[2] as f32);
    assert!((hue - 30.0).abs() <= 3.0);
    for x in 7..12 {
        assert!(
            pixel(hue_shift, x)
                .iter()
                .zip(pixel(&base, x))
                .all(|(a, b)| a.abs_diff(b) <= 1)
        );
    }
}

#[test]
fn ne7_c2c_known_tonal_answers() {
    if !apple() {
        return;
    }
    let greyed = finished(colour_frame(), recipe(&[("saturation", json!(-100))]), None);
    assert!((6..12).all(|x| grey(pixel(&greyed, x))));
    let red_zero = finished(
        colour_frame(),
        recipe(&[("curve_r", json!([{"x":0,"y":0},{"x":1000,"y":0}]))]),
        None,
    );
    assert!((0..12).all(|x| pixel(&red_zero, x)[0] == 0));
    let black_frame = LinearFrame {
        width: 12,
        height: 1,
        pixels: LinearPixels::Rgba16Float(
            [half(0.03125), half(0.03125), half(0.03125), half(1.0)].repeat(12),
        ),
        white_balance: (5500, 0),
    };
    let black = finished(black_frame, recipe(&[("black", json!(100))]), None);
    assert_eq!(pixel(&black, 1), [0, 0, 0]);
    let white = finished(colour_frame(), recipe(&[("white", json!(-100))]), None);
    assert_eq!(pixel(&white, 4), [255, 255, 255]);
    let mut with_baseline = recipe(&[]);
    with_baseline.baseline = Some(ResolvedBaseline {
        matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        lut_digest: None,
        tone_curve: vec![
            psm_core::domain::develop::CurvePoint { x: 0, y: 0 },
            psm_core::domain::develop::CurvePoint { x: 1000, y: 0 },
        ],
    });
    let zero = finished(colour_frame(), with_baseline, None);
    assert!((0..12).all(|x| pixel(&zero, x) == [0, 0, 0]));
}

fn masked_colour_frame() -> LinearFrame {
    LinearFrame {
        width: 8,
        height: 1,
        pixels: LinearPixels::Rgba16Float(
            [half(0.75), half(0.125), half(0.125), half(1.0)].repeat(8),
        ),
        white_balance: (5500, 0),
    }
}
fn halves() -> Mask {
    Mask {
        width: 8,
        height: 1,
        pixels: vec![255, 255, 255, 255, 0, 0, 0, 0],
    }
}

#[test]
fn ne7_c3a_subject_only_changes_the_left_half() {
    if !apple() {
        return;
    }
    let base = finished(masked_colour_frame(), recipe(&[]), None);
    let sub = finished(
        masked_colour_frame(),
        masked_recipe("subject", "saturation", json!(-100)),
        Some(halves()),
    );
    assert!(grey(pixel(&sub, 0)));
    assert_eq!(pixel(&sub, 7), pixel(&base, 7));
}

#[test]
fn ne7_c3b_background_is_the_subject_complement() {
    if !apple() {
        return;
    }
    let base = finished(masked_colour_frame(), recipe(&[]), None);
    let back = finished(
        masked_colour_frame(),
        masked_recipe("background", "saturation", json!(-100)),
        Some(halves()),
    );
    assert!(grey(pixel(&back, 7)));
    assert_eq!(pixel(&back, 0), pixel(&base, 0));
}

#[test]
fn ne7_c3c_mask_scales_to_the_render_centre() {
    if !apple() {
        return;
    }
    let frame = LinearFrame {
        width: 5120,
        height: 1,
        pixels: LinearPixels::Rgba16Float(
            [half(0.75), half(0.125), half(0.125), half(1.0)].repeat(5120),
        ),
        white_balance: (5500, 0),
    };
    let mut pixels = vec![0; 2560];
    pixels[..1280].fill(255);
    let out = finished(
        frame,
        masked_recipe("subject", "saturation", json!(-100)),
        Some(Mask {
            width: 2560,
            height: 1,
            pixels,
        }),
    );
    assert!(grey(pixel(&out, 2557)));
    assert!(!grey(pixel(&out, 2563)));
}

#[test]
fn ne7_c3d_subject_colour_balance_respects_the_mask() {
    if !apple() {
        return;
    }
    let frame = LinearFrame {
        width: 8,
        height: 1,
        pixels: LinearPixels::Rgba16Float([half(0.5), half(0.25), half(0.25), half(1.0)].repeat(8)),
        white_balance: (5500, 0),
    };
    let base = finished(frame.clone(), recipe(&[]), None);
    let out = finished(
        frame,
        masked_recipe(
            "subject",
            "colour_balance",
            json!({"shadows":[0,0,0],"midtones":[50,0,0],"highlights":[0,0,0]}),
        ),
        Some(Mask {
            width: 8,
            height: 1,
            pixels: vec![255, 255, 255, 255, 0, 0, 0, 0],
        }),
    );
    assert!(pixel(&out, 0)[0] > pixel(&base, 0)[0]);
    assert_eq!(pixel(&out, 7), pixel(&base, 7));
}

#[test]
fn ne7_c4a_identity_match() {
    if !apple() {
        return;
    }
    let base = finished(colour_frame(), recipe(&[]), None);
    let mut identity = vec![0.0; 30];
    identity[1] = 1.0;
    identity[12] = 1.0;
    identity[23] = 1.0;
    let mut same = recipe(&[]);
    same.matched = Some(identity);
    let out = finished(colour_frame(), same, None);
    assert!(out.iter().zip(&base).all(|(a, b)| a.abs_diff(*b) <= 1));
}

#[test]
fn ne7_c4b_swap_and_clamp() {
    if !apple() {
        return;
    }
    let base = finished(colour_frame(), recipe(&[]), None);
    let mut swap = vec![0.0; 30];
    swap[3] = 1.0;
    swap[12] = 1.0;
    swap[21] = 1.0;
    let mut changed = recipe(&[]);
    changed.matched = Some(swap);
    let out = finished(colour_frame(), changed, None);
    assert!(pixel(&out, 6)[0].abs_diff(pixel(&base, 6)[2]) <= 1);
    assert!(pixel(&out, 6)[2].abs_diff(pixel(&base, 6)[0]) <= 1);
    let mut over = recipe(&[]);
    let mut coeff = vec![0.0; 30];
    coeff[0] = 2.0;
    over.matched = Some(coeff);
    let out = finished(colour_frame(), over, None);
    assert_eq!(pixel(&out, 6)[0], 255);
}
