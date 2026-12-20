//! Class B: Core Image and Vision on images the tests draw (`PSM_APPLE_TESTS=1`).

use crate::apple;
use psm_apple_engine::{AppleAnalysis, raw::apply_linear_chain};
use psm_core::domain::develop::{AnalysisRendition, LinearFrame, LinearPixels, ResolvedBaseline};
use psm_core::ports::develop::Analysis;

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
