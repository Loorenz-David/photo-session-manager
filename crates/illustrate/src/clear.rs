use crate::mask::Mask;
use image::{RgbImage, Rgba, RgbaImage};
use std::collections::VecDeque;

pub const WHITE_MIN: u8 = 245;
pub const ENCLOSED_MIN_SHARE: f64 = 0.0001;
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
