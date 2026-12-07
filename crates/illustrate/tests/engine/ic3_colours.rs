use super::common::*;
use psm_illustrate::{
    clear::{WHITE_MIN, clear_white},
    compose::{ComposeOptions, compose},
    layer::canvas_margin,
    palette::{FABRIC, HOUSE_PALETTE, OUTLINE, WHITE, WOOD},
};

const NAMES: [&str; 3] = ["sideboard_front", "dchairA_side", "easychair_main"];

fn full(name: &str, version: &str) -> image::RgbImage {
    image::open(fixture(&format!("drawings_full/{name}.{version}.webp")))
        .unwrap()
        .to_rgb8()
}
fn composed(name: &str, version: &str) -> image::RgbaImage {
    compose(
        &clear_white(&full(name, version)).drawing,
        &[],
        ComposeOptions::default(),
    )
}
/// Share of `colour` among the non-white opaque pixels.
fn share(out: &image::RgbaImage, colour: [u8; 3]) -> f64 {
    let body: Vec<_> = out
        .pixels()
        .filter(|p| p[3] == 255 && [p[0], p[1], p[2]] != WHITE)
        .collect();
    body.iter().filter(|p| [p[0], p[1], p[2]] == colour).count() as f64 / body.len() as f64
}
fn luminance(p: &[u8; 4]) -> u32 {
    (2126 * p[0] as u32 + 7152 * p[1] as u32 + 722 * p[2] as u32) / 10000
}

#[test]
fn ic3_c1a_palette_values() {
    assert_eq!(
        HOUSE_PALETTE,
        [
            [59, 52, 48],
            [239, 232, 222],
            [221, 213, 202],
            [255, 255, 255],
            [149, 142, 135],
            [140, 132, 125],
        ]
    );
    let blend = |fill: [u8; 3]| -> [u8; 3] {
        std::array::from_fn(|i| ((OUTLINE[i] as u16 + fill[i] as u16) / 2) as u8)
    };
    assert_eq!(HOUSE_PALETTE[4], blend(WOOD));
    assert_eq!(HOUSE_PALETTE[5], blend(FABRIC));
    for colour in HOUSE_PALETTE.iter().filter(|c| **c != WHITE) {
        assert!(colour.iter().all(|c| *c < WHITE_MIN), "{colour:?}");
    }
}

#[test]
fn ic3_c1b_palette_only() {
    for name in NAMES {
        for version in ["v2", "v3", "v4"] {
            let out = composed(name, version);
            for p in out.pixels().filter(|p| p[3] > 0) {
                let rgb = [p[0], p[1], p[2]];
                assert_eq!(p[3], 255, "{name}.{version}");
                assert!(HOUSE_PALETTE.contains(&rgb), "{name}.{version}: {rgb:?}");
                assert!(
                    rgb != [158, 150, 141] && rgb != [108, 101, 94],
                    "{name}.{version}: removed metal grey {rgb:?}"
                );
            }
        }
    }
}

#[test]
fn ic3_c1c_sideboard_handles_cream() {
    let out = composed("sideboard_front", "v4");
    let wood = share(&out, WOOD);
    let fabric = share(&out, FABRIC);
    assert!(wood >= 0.80, "wood {wood}");
    assert!(fabric <= 0.08, "fabric {fabric}");
}

#[test]
fn ic3_c1d_upholstery_greige() {
    for (name, least) in [("easychair_main", 0.40), ("dchairA_side", 0.20)] {
        let fabric = share(&composed(name, "v4"), FABRIC);
        assert!(fabric >= least, "{name}: fabric {fabric}");
    }
}

#[test]
fn ic3_c1e_outline_survives_v4() {
    for name in NAMES {
        let c = clear_white(&full(name, "v4"));
        let src = c
            .drawing
            .pixels()
            .filter(|p| p[3] > 127 && luminance(&p.0) < 100)
            .count() as f64;
        let margin = canvas_margin(c.drawing.width(), c.drawing.height(), &[]);
        let out = compose(&c.drawing, &[], ComposeOptions::default());
        let s = out.width().max(out.height()) as f64
            / (c.drawing.width().max(c.drawing.height()) + 2 * margin) as f64;
        let dark = out
            .pixels()
            .filter(|p| p[3] > 127 && luminance(&p.0) < 100)
            .count() as f64;
        let survival = dark / (src * s * s);
        assert!(survival >= 0.60, "{name}: {survival}");
    }
}

#[test]
fn ic3_c2a_style_text_v4() {
    use psm_illustrate::ports::{E9_STYLE_INSTRUCTION, STYLE_INSTRUCTION};
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/spikes/dimension_illustrator");
    let v3 = std::fs::read_to_string(root.join("prompt_v3.txt")).unwrap();
    let v4 = std::fs::read_to_string(root.join("prompt_v4.txt")).unwrap();
    assert_eq!(STYLE_INSTRUCTION, v4.trim());
    let e9 = v3
        .trim()
        .replace(
            " One very soft, light grey ground shadow directly under the piece.",
            "",
        )
        .replace("No gradients,", "No ground shadow, no gradients,");
    assert_eq!(E9_STYLE_INSTRUCTION, e9);
}
