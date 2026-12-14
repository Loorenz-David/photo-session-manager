use crate::mask::Mask;
use image::{RgbImage, Rgba, RgbaImage};
use std::collections::VecDeque;

pub const WHITE_MIN: u8 = 245;
pub const ENCLOSED_MIN_SHARE: f64 = 0.0001;
pub struct Cleared {
    pub drawing: RgbaImage,
    pub silhouette: Mask,
}

/// The white margin a centred drawing keeps on each side, as a share of the piece's larger side.
pub const CENTRED_PAD_SHARE: f64 = 0.04;

/// The drawing centred on its piece: cropped to the box of its non-white pixels (min channel below
/// `WHITE_MIN`) with `pad_share` of that box's larger side as white on every side. The image-edit
/// model keeps the piece where it was in the crop it was sent, so a cut-out box wider than the
/// piece gave an off-centre drawing; centring here makes the drawing independent of that. An
/// all-white image is returned unchanged.
pub fn centred_on_piece(input: &RgbImage, pad_share: f64) -> RgbImage {
    let (w, h) = input.dimensions();
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
    for (x, y, p) in input.enumerate_pixels() {
        if p.0.iter().any(|c| *c < WHITE_MIN) {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    if x0 == u32::MAX {
        return input.clone();
    }
    let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
    let pad = (pad_share * f64::from(bw.max(bh))).round() as u32;
    let mut out = RgbImage::from_pixel(bw + 2 * pad, bh + 2 * pad, image::Rgb([255; 3]));
    for y in 0..bh {
        for x in 0..bw {
            out.put_pixel(x + pad, y + pad, *input.get_pixel(x0 + x, y0 + y));
        }
    }
    debug_assert!(x1 < w && y1 < h);
    out
}

pub fn clear_white(input: &RgbImage) -> Cleared {
    let (w, h) = input.dimensions();
    let mut drawing = RgbaImage::new(w, h);
    let mut silhouette = Mask::new(w, h);
    let mut seen = vec![false; (w * h) as usize];
    let mut transparent = vec![false; (w * h) as usize];
    let white = |x: u32, y: u32| input.get_pixel(x, y).0.iter().all(|c| *c >= WHITE_MIN);
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            if seen[idx] || !white(x, y) {
                continue;
            }
            let mut q = VecDeque::from([(x, y)]);
            seen[idx] = true;
            let mut pixels = Vec::new();
            let mut edge = false;
            while let Some((cx, cy)) = q.pop_front() {
                pixels.push((cx, cy));
                edge |= cx == 0 || cy == 0 || cx + 1 == w || cy + 1 == h;
                for (nx, ny) in [
                    (cx.wrapping_sub(1), cy),
                    (cx + 1, cy),
                    (cx, cy.wrapping_sub(1)),
                    (cx, cy + 1),
                ] {
                    if nx < w && ny < h && white(nx, ny) {
                        let j = (ny * w + nx) as usize;
                        if !seen[j] {
                            seen[j] = true;
                            q.push_back((nx, ny));
                        }
                    }
                }
            }
            let clear = edge || pixels.len() as f64 >= ENCLOSED_MIN_SHARE * (w as f64 * h as f64);
            for (px, py) in pixels {
                if !edge {
                    silhouette.set(px, py, true);
                }
                if clear {
                    transparent[(py * w + px) as usize] = true;
                }
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            if !white(x, y) {
                silhouette.set(x, y, true);
            }
            let p = input.get_pixel(x, y);
            drawing.put_pixel(
                x,
                y,
                Rgba([
                    p[0],
                    p[1],
                    p[2],
                    if transparent[(y * w + x) as usize] {
                        0
                    } else {
                        255
                    },
                ]),
            );
        }
    }
    Cleared {
        drawing,
        silhouette,
    }
}

#[cfg(test)]
mod centred_tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn an_off_centre_piece_comes_back_centred_with_its_pad() {
        // A 20 × 40 piece in the right part of a 200 × 100 white frame.
        let mut input = RgbImage::from_pixel(200, 100, Rgb([255; 3]));
        for y in 30..70 {
            for x in 150..170 {
                input.put_pixel(x, y, Rgb([120, 90, 60]));
            }
        }
        let out = centred_on_piece(&input, 0.05);
        // pad = 5 % of 40 = 2 on each side.
        assert_eq!(out.dimensions(), (24, 44));
        assert_eq!(out.get_pixel(1, 1), &Rgb([255; 3]));
        assert_eq!(out.get_pixel(2, 2), &Rgb([120, 90, 60]));
        assert_eq!(out.get_pixel(21, 41), &Rgb([120, 90, 60]));
        assert_eq!(out.get_pixel(22, 42), &Rgb([255; 3]));
    }

    #[test]
    fn an_all_white_image_is_unchanged() {
        let input = RgbImage::from_pixel(30, 20, Rgb([250; 3]));
        assert_eq!(centred_on_piece(&input, 0.05), input);
    }
}
