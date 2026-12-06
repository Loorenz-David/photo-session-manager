//! S2 fix: Vision's subject lift fills the see-through space between legs. Remove inside-mask
//! pixels that look like the background (colour model from a ring around the mask) and are
//! connected to the outside through background-like pixels.

use image::{GrayImage, Luma, RgbImage};
use imageproc::distance_transform::Norm;
use imageproc::morphology::{dilate, erode, open};
use std::collections::VecDeque;

fn lab(p: [u8; 3]) -> [f32; 3] {
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(p[0]), lin(p[1]), lin(p[2]));
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f32| {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

const LB: usize = 10;
const AB: usize = 24;
fn bin(l: [f32; 3]) -> usize {
    let li = ((l[0] / 100.0) * LB as f32).clamp(0.0, LB as f32 - 1.0) as usize;
    let ai = (((l[1] + 60.0) / 120.0) * AB as f32).clamp(0.0, AB as f32 - 1.0) as usize;
    let bi = (((l[2] + 60.0) / 120.0) * AB as f32).clamp(0.0, AB as f32 - 1.0) as usize;
    (li * AB + ai) * AB + bi
}

pub struct Refined {
    pub mask: GrayImage,
    pub removed_share: f32,
}

pub fn refine(photo: &RgbImage, mask: &GrayImage, bbox_size: u32) -> Refined {
    let (w, h) = mask.dimensions();
    let k = |f: f32| ((bbox_size as f32 * f).round() as u32).clamp(1, 255) as u8;
    let near = dilate(mask, Norm::LInf, k(0.015));
    let far = dilate(mask, Norm::LInf, k(0.08));
    let core = erode(mask, Norm::LInf, k(0.03));
    let ys: Vec<u32> = (0..h)
        .filter(|y| (0..w).any(|x| mask.get_pixel(x, *y)[0] > 0))
        .collect();
    let (top, bottom) = (ys[0], *ys.last().unwrap());
    let body_limit = top + (bottom - top) / 2; // foreground sample: upper half of the piece
    let n = LB * AB * AB;
    let (mut bg, mut fg) = (vec![1.0f32; n], vec![1.0f32; n]);
    let labs: Vec<[f32; 3]> = photo.pixels().map(|p| lab(p.0)).collect();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if far.get_pixel(x, y)[0] > 0 && near.get_pixel(x, y)[0] == 0 {
                bg[bin(labs[i])] += 1.0;
            } else if core.get_pixel(x, y)[0] > 0 && y < body_limit {
                fg[bin(labs[i])] += 1.0;
            }
        }
    }
    let (sb, sf): (f32, f32) = (bg.iter().sum(), fg.iter().sum());
    let bglike = |i: usize| {
        let b = bin(labs[i]);
        bg[b] / sb > 2.0 * fg[b] / sf
    };
    // Flood from background-like mask pixels that touch the outside.
    let mut removed = vec![false; (w * h) as usize];
    let mut q = VecDeque::new();
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if mask.get_pixel(x, y)[0] == 0 || !bglike(i) {
                continue;
            }
            let touches = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)]
                .iter()
                .any(|(dx, dy)| {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    nx < 0
                        || ny < 0
                        || nx >= w as i32
                        || ny >= h as i32
                        || mask.get_pixel(nx as u32, ny as u32)[0] == 0
                });
            if touches {
                removed[i] = true;
                q.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            let (nx, ny) = (nx as u32, ny as u32);
            let j = (ny * w + nx) as usize;
            if !removed[j] && mask.get_pixel(nx, ny)[0] > 0 && bglike(j) {
                removed[j] = true;
                q.push_back((nx, ny));
            }
        }
    }
    let mut count = 0usize;
    let total = mask.pixels().filter(|p| p[0] > 0).count();
    let out = GrayImage::from_fn(w, h, |x, y| {
        let i = (y * w + x) as usize;
        let keep = mask.get_pixel(x, y)[0] > 0 && !removed[i];
        if mask.get_pixel(x, y)[0] > 0 && removed[i] {
            count += 1;
        }
        Luma([if keep { 255 } else { 0 }])
    });
    let out = open(&out, Norm::LInf, k(0.004));
    Refined {
        mask: out,
        removed_share: count as f32 / total.max(1) as f32,
    }
}
