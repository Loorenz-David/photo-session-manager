use crate::mask::Mask;
use image::{Rgb, RgbImage, Rgba, RgbaImage};
use std::collections::VecDeque;

pub const WHITE_MIN: u8 = 245;
pub const ENCLOSED_MIN_SHARE: f64 = 0.0001;
/// CS.3: the border around a delivered drawing's silhouette, a share of the bbox's longer side.
pub const SILHOUETTE_BORDER_SHARE: f64 = 0.04;
pub struct Cleared {
    pub drawing: RgbaImage,
    pub silhouette: Mask,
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

/// CS.3: the drawing cropped to its silhouette (every pixel that is not white, `WHITE_MIN`) plus a
/// border of `border_share` × the bbox's longer side (rounded) on each side; where the border
/// passes the canvas edge it is white. An image with no silhouette is returned unchanged.
pub fn crop_to_silhouette(rgb: &RgbImage, border_share: f64) -> RgbImage {
    let (w, h) = rgb.dimensions();
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, p) in rgb.enumerate_pixels() {
        if !p.0.iter().all(|c| *c >= WHITE_MIN) {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    if x0 == u32::MAX || w == 0 || h == 0 {
        return rgb.clone();
    }
    let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
    let border = (border_share.max(0.0) * f64::from(bw.max(bh))).round() as u32;
    let (ow, oh) = (bw + 2 * border, bh + 2 * border);
    let (left, top) = (
        i64::from(x0) - i64::from(border),
        i64::from(y0) - i64::from(border),
    );
    RgbImage::from_fn(ow, oh, |x, y| {
        let (sx, sy) = (left + i64::from(x), top + i64::from(y));
        if sx >= 0 && sy >= 0 && sx < i64::from(w) && sy < i64::from(h) {
            *rgb.get_pixel(sx as u32, sy as u32)
        } else {
            Rgb([255, 255, 255])
        }
    })
}
