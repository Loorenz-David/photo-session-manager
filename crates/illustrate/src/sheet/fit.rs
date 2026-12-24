//! MC-DI8: the exact fit and the path of a point.
//!
//! Order: cleared drawing layer → the owner's framing (§28.5) → the silhouette box → resize to
//! exactly `W' × H'` → house palette → sheet. Points stay stored normalised on the unframed
//! drawing; they reach the sheet through `map_point` and the box, and come back by the exact
//! inverse.
use std::collections::VecDeque;

use image::{RgbaImage, imageops};

use super::{CENTRE, FLOOR, Fit, Position, SHEET};
use crate::{
    frame::{DrawingFrame, OUTSIDE_TOLERANCE, frame_drawing, framed_size, map_point, unmap_point},
    mask::PxBox,
    palette::snap_house,
};

/// The container a group's widest and tallest view fill (§32 point 5, §32B).
pub(crate) const CONTAINER: (f64, f64) = (1020.0, 1060.0);
/// A pixel belongs to the piece when its alpha is above this (MC-DI8).
const OPAQUE_ABOVE: u8 = 127;
/// Connected parts smaller than this share of the silhouette's pixels are loose specks.
const SPECK_SHARE: f64 = 0.0005;

/// The silhouette box: pixels with alpha > 127, after removing connected parts (8 neighbours)
/// smaller than 0.05 % of all such pixels. `None` when nothing is left.
pub fn silhouette_box(image: &RgbaImage) -> Option<PxBox> {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let solid: Vec<bool> = image.pixels().map(|p| p[3] > OPAQUE_ABOVE).collect();
    let total = solid.iter().filter(|s| **s).count();
    let mut seen = vec![false; w * h];
    let mut answer: Option<PxBox> = None;
    let mut queue = VecDeque::new();
    for start in 0..w * h {
        if seen[start] || !solid[start] {
            continue;
        }
        seen[start] = true;
        queue.push_back(start);
        let mut count = 0usize;
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        while let Some(i) = queue.pop_front() {
            count += 1;
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
            for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let n = ny * w + nx;
                    if !seen[n] && solid[n] {
                        seen[n] = true;
                        queue.push_back(n);
                    }
                }
            }
        }
        if (count as f64) < SPECK_SHARE * total as f64 {
            continue;
        }
        let part = PxBox {
            x0: x0 as u32,
            y0: y0 as u32,
            x1: x1 as u32,
            y1: y1 as u32,
        };
        answer = Some(match answer {
            Some(b) => PxBox {
                x0: b.x0.min(part.x0),
                y0: b.y0.min(part.y0),
                x1: b.x1.max(part.x1),
                y1: b.y1.max(part.y1),
            },
            None => part,
        });
    }
    answer
}

/// The target box and its place (MC-DI8). `size` is the view's (width, height) in centimetres
/// and `scale` its group's pixels per centimetre: `W' = max(1, round(W · s))`, the same for H,
/// each axis on its own. Without a size (a detail view, MC-DI7) the box keeps its proportions
/// and fills 1020 × 1060. `x0 = 800 − floor(W'/2)`; standing `y0 = 1360 − H'`; from above and
/// detail `y0 = 800 − floor(H'/2)`.
pub fn fit(source_box: PxBox, size: Option<(f64, f64)>, scale: f64, position: Position) -> Fit {
    let (bw, bh) = (
        f64::from(source_box.width()),
        f64::from(source_box.height()),
    );
    let target = |v: f64| v.round().max(1.0) as u32;
    let (width, height) = match size {
        Some((w, h)) => (target(w * scale), target(h * scale)),
        None => {
            let s = (CONTAINER.0 / bw).min(CONTAINER.1 / bh);
            (target(bw * s), target(bh * s))
        }
    };
    let x0 = i64::from(CENTRE) - i64::from(width / 2);
    let y0 = match position {
        Position::Standing => i64::from(FLOOR) - i64::from(height),
        Position::FromAbove | Position::Detail => i64::from(CENTRE) - i64::from(height / 2),
    };
    Fit {
        x0,
        y0,
        width,
        height,
        source_box,
        factor_x: f64::from(width) / bw,
        factor_y: f64::from(height) / bh,
    }
}

/// The piece on a transparent 1600 × 1600 sheet: the framed drawing's silhouette box resized
/// (Lanczos3, as `compose`) to exactly the target and snapped to the house palette. `None` when
/// the framed drawing has no silhouette.
pub fn place_piece(
    drawing: &RgbaImage,
    framing: &DrawingFrame,
    size: Option<(f64, f64)>,
    scale: f64,
    position: Position,
) -> Option<(RgbaImage, Fit)> {
    let framed = frame_drawing(drawing, framing);
    let source_box = silhouette_box(&framed)?;
    let placed = fit(source_box, size, scale, position);
    let crop = imageops::crop_imm(
        &framed,
        source_box.x0,
        source_box.y0,
        source_box.width(),
        source_box.height(),
    )
    .to_image();
    let resized = imageops::resize(
        &crop,
        placed.width,
        placed.height,
        imageops::FilterType::Lanczos3,
    );
    let mut sheet = RgbaImage::new(SHEET, SHEET);
    imageops::replace(&mut sheet, &snap_house(&resized), placed.x0, placed.y0);
    Some((sheet, placed))
}

/// A point of the unframed drawing (normalised by `drawing_size`) on the sheet, in continuous
/// sheet pixels: through the framing, then `x0 + (px − box.x0) · W'/box.width`, the same for y.
/// A point outside the box is carried on by the same formula; a point the crop removed has no
/// place (`None`).
pub fn to_sheet(
    framing: &DrawingFrame,
    drawing_size: (u32, u32),
    placed: &Fit,
    point: (f64, f64),
) -> Option<(f64, f64)> {
    let framed = map_point(framing, drawing_size, point)?;
    let (fw, fh) = framed_size(framing, drawing_size);
    Some((
        placed.x0 as f64
            + (framed.0 * f64::from(fw) - f64::from(placed.source_box.x0)) * placed.factor_x,
        placed.y0 as f64
            + (framed.1 * f64::from(fh) - f64::from(placed.source_box.y0)) * placed.factor_y,
    ))
}

/// The exact inverse of `to_sheet`: a sheet point back on the unframed drawing (normalised by
/// `drawing_size`). `None` when it falls where the crop removed the drawing (outside the framed
/// drawing).
pub fn from_sheet(
    framing: &DrawingFrame,
    drawing_size: (u32, u32),
    placed: &Fit,
    point: (f64, f64),
) -> Option<(f64, f64)> {
    if !point.0.is_finite() || !point.1.is_finite() {
        return None;
    }
    let (fw, fh) = framed_size(framing, drawing_size);
    let framed = (
        (f64::from(placed.source_box.x0) + (point.0 - placed.x0 as f64) / placed.factor_x)
            / f64::from(fw),
        (f64::from(placed.source_box.y0) + (point.1 - placed.y0 as f64) / placed.factor_y)
            / f64::from(fh),
    );
    let inside = |v: f64| (-OUTSIDE_TOLERANCE..=1.0 + OUTSIDE_TOLERANCE).contains(&v);
    if !inside(framed.0) || !inside(framed.1) {
        return None;
    }
    Some(unmap_point(framing, drawing_size, framed))
}
