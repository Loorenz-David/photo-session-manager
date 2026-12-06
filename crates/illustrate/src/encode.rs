use image::{ExtendedColorType, ImageEncoder, Rgba, RgbaImage, codecs::webp::WebPEncoder};
use std::collections::HashMap;
pub const MAX_COLOURS: usize = 16;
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
    let mut colors: Vec<_> = counts.into_iter().collect();
    colors.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut palette: Vec<[u8; 4]> = colors.into_iter().take(max).map(|p| p.0).collect();
    if input.pixels().any(|p| p[3] == 0) && !palette.contains(&[0, 0, 0, 0]) {
        if palette.len() == max {
            palette.pop();
        }
        palette.push([0, 0, 0, 0]);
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
                .filter(|c| c[3] != 0)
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
