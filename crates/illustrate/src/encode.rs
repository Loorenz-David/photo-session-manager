use crate::layer::LineStyle;
use image::{ExtendedColorType, ImageEncoder, Rgba, RgbaImage, codecs::webp::WebPEncoder};
use std::collections::HashMap;
pub const MAX_COLOURS: usize = 16;

fn style_colour(hex: &str) -> [u8; 4] {
    let hex = hex.strip_prefix('#').expect("style colour is hex");
    [
        u8::from_str_radix(&hex[0..2], 16).expect("style colour is valid"),
        u8::from_str_radix(&hex[2..4], 16).expect("style colour is valid"),
        u8::from_str_radix(&hex[4..6], 16).expect("style colour is valid"),
        255,
    ]
}

pub fn reduce_colours(input: &RgbaImage, max: usize) -> RgbaImage {
    let max = max.max(1);
    let mut counts = HashMap::<[u8; 4], usize>::new();
    for p in input.pixels() {
        let mut c = p.0;
        if c[3] == 0 {
            c = [0, 0, 0, 0];
        }
        *counts.entry(c).or_default() += 1;
    }
    let ink = style_colour(LineStyle::TICK);
    let highlight = style_colour(LineStyle::HIGHLIGHT);
    let has_highlight = counts.contains_key(&highlight);
    let mut colors: Vec<_> = counts.into_iter().collect();
    colors.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let required = [ink, style_colour(LineStyle::HALO), [0, 0, 0, 0]];
    let mut palette = Vec::<[u8; 4]>::new();
    for colour in required
        .into_iter()
        .chain(has_highlight.then_some(highlight))
    {
        if palette.len() < max && !palette.contains(&colour) {
            palette.push(colour);
        }
    }
    for (colour, _) in colors {
        if palette.len() >= max {
            break;
        }
        if !palette.contains(&colour) {
            palette.push(colour);
        }
    }
    RgbaImage::from_fn(input.width(), input.height(), |x, y| {
        let mut p = input.get_pixel(x, y).0;
        if p[3] == 0 {
            p = [0, 0, 0, 0];
        }
        let selected = if p[3] == 0 {
            [0, 0, 0, 0]
        } else {
            *palette
                .iter()
                .filter(|c| c[3] > 127 && (p == **c || (**c != ink && **c != highlight)))
                .min_by_key(|c| {
                    (0..4)
                        .map(|i| (p[i] as i32 - c[i] as i32).pow(2))
                        .sum::<i32>()
                })
                .unwrap_or(&palette[0])
        };
        Rgba(selected)
    })
}
pub fn webp_lossless(input: &RgbaImage) -> Vec<u8> {
    let mut out = Vec::new();
    WebPEncoder::new_lossless(&mut out)
        .write_image(
            input.as_raw(),
            input.width(),
            input.height(),
            ExtendedColorType::Rgba8,
        )
        .expect("valid RGBA image");
    out
}
