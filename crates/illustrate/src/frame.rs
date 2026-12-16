//! FR.2 (UCe, book 08D §28.5): a drawing framed like a picture (10D MC-27, MC-28), on the
//! engine's own types (HD7: no `psm-*` crate).
//!
//! Order (MC-28): quarter turns (clockwise) and the horizontal flip (after the turns, in the
//! turned frame) as pure index remaps; then `straighten` (degrees, clockwise on screen) about the
//! turned frame's centre — output point `p` samples the turned layer at `c + R(−θ)(p − c)`; then
//! the pixel rect of MC-27's pixel rule on the turned frame `W_t × H_t` (`left = round(x·W_t)`,
//! `top = round(y·H_t)`, `width = round(w·W_t)`, `height = round(h·H_t)`, half away from zero).
//! Straighten resamples bilinearly on premultiplied RGBA; where it uncovers the canvas the layer
//! is transparent (L11).
//!
//! Points: the unframed space is normalised by the layer's `width × height`, the framed space by
//! `framed_size` (the pixel rect). `map_point` answers `None` only when the point lands outside
//! the crop by more than `OUTSIDE_TOLERANCE` (normalised), and clamps to `[0, 1]` otherwise.

use image::{Rgba, RgbaImage};

/// How far outside the crop (normalised) a mapped point may land and still be clamped in.
pub const OUTSIDE_TOLERANCE: f64 = 1e-9;

/// A drawing's framing: `rect` = x, y, w, h as fractions of the turned, flipped, unstraightened
/// drawing (10D MC-27's meaning).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawingFrame {
    pub quarter_turns: u8,
    pub flip_horizontal: bool,
    pub straighten: f64,
    pub rect: (f64, f64, f64, f64),
}

impl DrawingFrame {
    /// No turn, no flip, no straighten, the whole drawing.
    pub fn identity() -> Self {
        Self {
            quarter_turns: 0,
            flip_horizontal: false,
            straighten: 0.0,
            rect: (0.0, 0.0, 1.0, 1.0),
        }
    }
}

/// The turned frame's size (odd turns swap width and height).
fn turned_size(frame: &DrawingFrame, size: (u32, u32)) -> (u32, u32) {
    if frame.quarter_turns % 2 == 1 {
        (size.1, size.0)
    } else {
        size
    }
}

/// MC-27's rounding: half away from zero.
fn round(v: f64) -> i64 {
    v.round() as i64
}

/// The pixel rect `(left, top, width, height)` on the turned frame, kept inside it.
fn pixel_rect(frame: &DrawingFrame, size: (u32, u32)) -> (i64, i64, i64, i64) {
    let (wt, ht) = turned_size(frame, size);
    let (wt, ht) = (i64::from(wt), i64::from(ht));
    let (x, y, w, h) = frame.rect;
    let left = round(x * wt as f64).clamp(0, wt);
    let top = round(y * ht as f64).clamp(0, ht);
    let width = round(w * wt as f64).min(wt - left).max(1);
    let height = round(h * ht as f64).min(ht - top).max(1);
    (left, top, width, height)
}

/// The framed drawing's size: the pixel rect's width × height.
pub fn framed_size(frame: &DrawingFrame, size: (u32, u32)) -> (u32, u32) {
    let (_, _, w, h) = pixel_rect(frame, size);
    (w as u32, h as u32)
}

/// Unframed continuous pixel coordinates → turned and flipped ones.
fn turn(frame: &DrawingFrame, size: (u32, u32), p: (f64, f64)) -> (f64, f64) {
    let (w0, h0) = (f64::from(size.0), f64::from(size.1));
    let (x, y) = p;
    let (u, v) = match frame.quarter_turns % 4 {
        0 => (x, y),
        1 => (h0 - y, x),
        2 => (w0 - x, h0 - y),
        _ => (y, w0 - x),
    };
    if frame.flip_horizontal {
        let (wt, _) = turned_size(frame, size);
        (f64::from(wt) - u, v)
    } else {
        (u, v)
    }
}

/// Turned and flipped continuous coordinates → unframed ones (the inverse of `turn`).
fn unturn(frame: &DrawingFrame, size: (u32, u32), p: (f64, f64)) -> (f64, f64) {
    let (w0, h0) = (f64::from(size.0), f64::from(size.1));
    let (wt, _) = turned_size(frame, size);
    let (u, v) = if frame.flip_horizontal {
        (f64::from(wt) - p.0, p.1)
    } else {
        p
    };
    match frame.quarter_turns % 4 {
        0 => (u, v),
        1 => (v, h0 - u),
        2 => (w0 - u, h0 - v),
        _ => (w0 - v, u),
    }
}

/// Output (straightened) turned coordinates → the turned layer's, `s = c + R(−θ)(p − c)`.
fn unstraighten(frame: &DrawingFrame, size: (u32, u32), p: (f64, f64)) -> (f64, f64) {
    let (wt, ht) = turned_size(frame, size);
    let (cx, cy) = (f64::from(wt) / 2.0, f64::from(ht) / 2.0);
    let (sin, cos) = frame.straighten.to_radians().sin_cos();
    let (dx, dy) = (p.0 - cx, p.1 - cy);
    (cx + cos * dx + sin * dy, cy - sin * dx + cos * dy)
}

/// The turned layer's coordinates → output (straightened) ones, `p = c + R(θ)(s − c)`.
fn straighten(frame: &DrawingFrame, size: (u32, u32), s: (f64, f64)) -> (f64, f64) {
    let (wt, ht) = turned_size(frame, size);
    let (cx, cy) = (f64::from(wt) / 2.0, f64::from(ht) / 2.0);
    let (sin, cos) = frame.straighten.to_radians().sin_cos();
    let (dx, dy) = (s.0 - cx, s.1 - cy);
    (cx + cos * dx - sin * dy, cy + sin * dx + cos * dy)
}

/// The turned, flipped layer's pixel at `(u, v)`, premultiplied (transparent outside it).
fn turned_pixel(img: &RgbaImage, frame: &DrawingFrame, u: i64, v: i64) -> [f32; 4] {
    let (wt, ht) = turned_size(frame, img.dimensions());
    if u < 0 || v < 0 || u >= i64::from(wt) || v >= i64::from(ht) {
        return [0.0; 4];
    }
    let (x, y) = source_index(img, frame, u, v);
    let p = img.get_pixel(x, y).0;
    let a = f32::from(p[3]) / 255.0;
    [
        f32::from(p[0]) * a,
        f32::from(p[1]) * a,
        f32::from(p[2]) * a,
        f32::from(p[3]),
    ]
}

/// Bilinear sample (premultiplied) at continuous turned coordinates (pixel centres at `n + 0.5`).
fn bilinear(img: &RgbaImage, frame: &DrawingFrame, s: (f64, f64)) -> Rgba<u8> {
    let fx = s.0 - 0.5;
    let fy = s.1 - 0.5;
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = ((fx - x0) as f32, (fy - y0) as f32);
    let (x0, y0) = (x0 as i64, y0 as i64);
    let mut sum = [0f32; 4];
    for (dy, wy) in [(0, 1.0 - ty), (1, ty)] {
        for (dx, wx) in [(0, 1.0 - tx), (1, tx)] {
            let p = turned_pixel(img, frame, x0 + dx, y0 + dy);
            for c in 0..4 {
                sum[c] += p[c] * wx * wy;
            }
        }
    }
    let alpha = sum[3];
    if alpha <= 0.0 {
        return Rgba([0, 0, 0, 0]);
    }
    let scale = 255.0 / alpha;
    Rgba([
        (sum[0] * scale).round().clamp(0.0, 255.0) as u8,
        (sum[1] * scale).round().clamp(0.0, 255.0) as u8,
        (sum[2] * scale).round().clamp(0.0, 255.0) as u8,
        alpha.round().clamp(0.0, 255.0) as u8,
    ])
}

/// The drawing layer framed (MC-28's order, MC-27's pixel rule).
pub fn frame_drawing(img: &RgbaImage, frame: &DrawingFrame) -> RgbaImage {
    let size = img.dimensions();
    let (left, top, width, height) = pixel_rect(frame, size);
    let mut out = RgbaImage::new(width as u32, height as u32);
    for j in 0..height {
        for i in 0..width {
            let (u, v) = (left + i, top + j);
            let pixel = if frame.straighten == 0.0 {
                // A pure index remap: the source pixel itself.
                let (x, y) = source_index(img, frame, u, v);
                *img.get_pixel(x, y)
            } else {
                let s = unstraighten(frame, size, (u as f64 + 0.5, v as f64 + 0.5));
                bilinear(img, frame, s)
            };
            out.put_pixel(i as u32, j as u32, pixel);
        }
    }
    out
}

/// The source pixel shown at turned-and-flipped `(u, v)` (inside the turned frame).
fn source_index(img: &RgbaImage, frame: &DrawingFrame, u: i64, v: i64) -> (u32, u32) {
    let (w0, h0) = img.dimensions();
    let (wt, _) = turned_size(frame, (w0, h0));
    let (u, v) = (u as u32, v as u32);
    let x1 = if frame.flip_horizontal { wt - 1 - u } else { u };
    let y1 = v;
    match frame.quarter_turns % 4 {
        0 => (x1, y1),
        1 => (y1, h0 - 1 - x1),
        2 => (w0 - 1 - x1, h0 - 1 - y1),
        _ => (w0 - 1 - y1, x1),
    }
}

/// An unframed point (normalised by `size`) in the framed drawing (normalised by
/// `framed_size`); `None` when it lands outside the crop by more than `OUTSIDE_TOLERANCE`.
pub fn map_point(frame: &DrawingFrame, size: (u32, u32), p: (f64, f64)) -> Option<(f64, f64)> {
    if !p.0.is_finite() || !p.1.is_finite() {
        return None;
    }
    let px = (p.0 * f64::from(size.0), p.1 * f64::from(size.1));
    let turned = turn(frame, size, px);
    let out = straighten(frame, size, turned);
    let (left, top, width, height) = pixel_rect(frame, size);
    let q = (
        (out.0 - left as f64) / width as f64,
        (out.1 - top as f64) / height as f64,
    );
    let inside = |v: f64| (-OUTSIDE_TOLERANCE..=1.0 + OUTSIDE_TOLERANCE).contains(&v);
    if !inside(q.0) || !inside(q.1) {
        return None;
    }
    Some((q.0.clamp(0.0, 1.0), q.1.clamp(0.0, 1.0)))
}

/// A framed point (normalised by `framed_size`) back in the unframed drawing (normalised by
/// `size`): the inverse of `map_point`.
pub fn unmap_point(frame: &DrawingFrame, size: (u32, u32), p: (f64, f64)) -> (f64, f64) {
    let (left, top, width, height) = pixel_rect(frame, size);
    let out = (
        left as f64 + p.0 * width as f64,
        top as f64 + p.1 * height as f64,
    );
    let turned = unstraighten(frame, size, out);
    let px = unturn(frame, size, turned);
    (px.0 / f64::from(size.0), px.1 / f64::from(size.1))
}
