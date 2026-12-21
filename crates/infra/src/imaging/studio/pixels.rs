//! SC4 (book `10M` MC-SR10 §2–§5, MC-SR9 §7–§8; `10L` SRS2, SRS4, SR6; master plan PC-3, PC-5):
//! the clean-up's pixels, made at every render from the stored decisions, as neutral Rust on the
//! engine's developed linear frame (between `develop` and `finish`). Everything is written inside
//! the zone only: the accepted regions are rebuilt by their methods; the piece (the Subject mask
//! minus the roller regions) and its near shadow move down column by column by `s(c)`, values
//! copied exactly; the strip the piece leaves is rebuilt like a roller region; the contact shadow
//! darkens the floor around each contact point. Regions are at analysis size and are mapped to
//! the frame as the methods map them (a frame pixel belongs to the analysis pixel
//! `(x · aw / fw, y · ah / fh)`), so a frame pixel is in exactly one analysis pixel.
use super::methods::{f64_to_half, half_to_f64};
use psm_core::{
    Error, Result,
    domain::{
        develop::{AnalysisRendition, LinearFrame, LinearPixels, Mask},
        studio::{Decisions, Region},
    },
    ports::studio::{MethodContext, StudioMethod},
};
use std::sync::Arc;

/// Padding around the original, unturned frame in full-resolution pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Padding {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

/// The same set-fit inputs used by `extend_set` for uncovered outside pixels.
pub struct Continuation<'a> {
    pub shadow: &'a [u16],
    pub analysis: [u32; 2],
    pub surface: Option<&'a [f64; 6]>,
    pub seed: u64,
}

fn linear_words(pixels: &LinearPixels) -> &[u16] {
    match pixels {
        LinearPixels::Rgba16Unorm(v) | LinearPixels::Rgba16Float(v) => v,
    }
}

/// Extend a developed linear frame without writing any in-frame pixel. The plate's homography
/// maps its analysis pixels to the photo's; uncovered pixels continue the nearest set floor.
pub fn fill_outside(
    frame: &mut LinearFrame,
    padding: Padding,
    plate: Option<(
        &LinearFrame,
        [[f64; 3]; 3],
        psm_core::domain::studio::RegistrationExtents,
    )>,
    continuation: Option<Continuation<'_>>,
) {
    if padding == Padding::default() {
        return;
    }
    let (w, h) = (frame.width, frame.height);
    let (new_w, new_h) = (
        w + padding.left + padding.right,
        h + padding.top + padding.bottom,
    );
    let inverse = plate.and_then(|(_, h, _)| psm_core::mechanisms::perspective::inverse(h));
    let original = linear_words(&frame.pixels);
    let plate_words = plate.map(|(p, _, _)| linear_words(&p.pixels));
    let mut expanded = vec![0u16; new_w as usize * new_h as usize * 4];
    for y in 0..new_h {
        for x in 0..new_w {
            let px = i64::from(x) - i64::from(padding.left);
            let py = i64::from(y) - i64::from(padding.top);
            let dst = ((y * new_w + x) * 4) as usize;
            if px >= 0 && py >= 0 && px < i64::from(w) && py < i64::from(h) {
                let src = ((py as u32 * w + px as u32) * 4) as usize;
                expanded[dst..dst + 4].copy_from_slice(&original[src..src + 4]);
                continue;
            }
            let plate_src = plate.zip(inverse).and_then(|((p, _, ext), inv)| {
                if ext.photo_w == 0 || ext.photo_h == 0 || ext.plate_w == 0 || ext.plate_h == 0 {
                    return None;
                }
                let fx = (px as f64 + 0.5) * f64::from(ext.photo_w) / f64::from(w);
                let fy = (py as f64 + 0.5) * f64::from(ext.photo_h) / f64::from(h);
                let d = inv[2][0] * fx + inv[2][1] * fy + inv[2][2];
                if !d.is_finite() || d.abs() < 1e-12 {
                    return None;
                }
                let ax = (inv[0][0] * fx + inv[0][1] * fy + inv[0][2]) / d;
                let ay = (inv[1][0] * fx + inv[1][1] * fy + inv[1][2]) / d;
                let sx = (ax * f64::from(p.width) / f64::from(ext.plate_w)).floor() as i64;
                let sy = (ay * f64::from(p.height) / f64::from(ext.plate_h)).floor() as i64;
                (sx >= 0 && sy >= 0 && sx < i64::from(p.width) && sy < i64::from(p.height))
                    .then_some(((sy as u32 * p.width + sx as u32) * 4) as usize)
            });
            if let (Some(src), Some(words)) = (plate_src, plate_words) {
                expanded[dst..dst + 4].copy_from_slice(&words[src..src + 4]);
            } else {
                let sx = px.clamp(0, i64::from(w) - 1) as u32;
                let sy = py.clamp(0, i64::from(h) - 1) as u32;
                let src = ((sy * w + sx) * 4) as usize;
                expanded[dst..dst + 4].copy_from_slice(&original[src..src + 4]);
                if let Some(ref fit) = continuation {
                    let [aw, ah] = fit.analysis;
                    let ax = (u64::from(sx) * u64::from(aw) / u64::from(w.max(1))) as usize;
                    let ay = (u64::from(sy) * u64::from(ah) / u64::from(h.max(1))) as usize;
                    let ratio = f64::from(*fit.shadow.get(ay * aw as usize + ax).unwrap_or(&54612))
                        / 65535.0
                        * 1.2;
                    let ratio = ratio.max(0.01);
                    let fall_off = fit.surface.map_or(1.0, |surface| {
                        surface_at(
                            surface,
                            px as f64 / f64::from(w.max(1)),
                            py as f64 / f64::from(h.max(1)),
                        ) / surface_at(
                            surface,
                            f64::from(sx) / f64::from(w.max(1)),
                            f64::from(sy) / f64::from(h.max(1)),
                        )
                    });
                    let hash = (fit.seed
                        ^ ((px as u64).wrapping_mul(0x9E3779B97F4A7C15))
                        ^ (py as u64).wrapping_mul(0xBF58476D1CE4E5B9))
                    .rotate_left(17);
                    let grain = 1.0 + ((hash & 1023) as f64 / 1023.0 - 0.5) * 0.01;
                    let float = matches!(&frame.pixels, LinearPixels::Rgba16Float(_));
                    for c in 0..3 {
                        let value = if float {
                            half_to_f64(original[src + c])
                        } else {
                            f64::from(original[src + c]) / 65535.0
                        };
                        let value = (value / ratio * fall_off * ratio.min(1.1) * grain).max(0.0);
                        expanded[dst + c] = if float {
                            f64_to_half(value)
                        } else {
                            (value * 65535.0).round().clamp(0.0, 65535.0) as u16
                        };
                    }
                }
            }
        }
    }
    frame.width = new_w;
    frame.height = new_h;
    frame.pixels = match &frame.pixels {
        LinearPixels::Rgba16Unorm(_) => LinearPixels::Rgba16Unorm(expanded),
        LinearPixels::Rgba16Float(_) => LinearPixels::Rgba16Float(expanded),
    };
}

fn bitmap(region: &Region, aw: u32, ah: u32) -> Vec<bool> {
    let mut out = vec![false; aw as usize * ah as usize];
    for run in &region.runs {
        if run[0] >= ah {
            continue;
        }
        for x in run[1]..run[2].min(aw) {
            out[(run[0] * aw + x) as usize] = true;
        }
    }
    out
}

/// The decisions at one frame size: the piece, its moving near shadow (`band`) and the zone as
/// analysis-size bitmaps, mapped to frame pixels, and `s(c)` per frame column.
pub struct FramePlan {
    pub width: u32,
    pub height: u32,
    aw: u32,
    ah: u32,
    piece: Vec<bool>,
    band: Vec<bool>,
    zone: Vec<bool>,
    background_zone: Vec<bool>,
    shifts: Vec<u32>,
    shifting: bool,
    ax: Vec<u32>,
    ay: Vec<u32>,
}

impl FramePlan {
    /// A `width` × `height` frame's plan from analysis-size (`analysis`) regions; `shifts` holds
    /// `s(c)` per frame column (empty = no shift).
    pub fn new(
        width: u32,
        height: u32,
        analysis: [u32; 2],
        piece: &Region,
        band: &Region,
        zone: &Region,
        shifts: Vec<u32>,
    ) -> Self {
        let [aw, ah] = analysis;
        let (fw, fh) = (u64::from(width.max(1)), u64::from(height.max(1)));
        Self {
            width,
            height,
            aw,
            ah,
            piece: bitmap(piece, aw, ah),
            band: bitmap(band, aw, ah),
            zone: bitmap(zone, aw, ah),
            background_zone: vec![false; aw as usize * ah as usize],
            shifting: shifts.iter().any(|&s| s > 0),
            shifts,
            ax: (0..width)
                .map(|x| (u64::from(x) * u64::from(aw) / fw) as u32)
                .collect(),
            ay: (0..height)
                .map(|y| (u64::from(y) * u64::from(ah) / fh) as u32)
                .collect(),
        }
    }

    fn analysis_index(&self, x: u32, y: u32) -> usize {
        (self.ay[y as usize] * self.aw + self.ax[x as usize]) as usize
    }
    fn at(&self, map: &[bool], x: u32, y: u32) -> bool {
        map.get(self.analysis_index(x, y)).copied().unwrap_or(false)
    }
    /// `s(c)` of frame column `x` (0 without a shift).
    pub fn shift(&self, x: u32) -> u32 {
        self.shifts.get(x as usize).copied().unwrap_or(0)
    }
    pub fn shifting(&self) -> bool {
        self.shifting
    }
    /// The piece where it was (the Subject mask minus the roller regions).
    pub fn piece(&self, x: u32, y: u32) -> bool {
        self.at(&self.piece, x, y)
    }
    pub fn zone(&self, x: u32, y: u32) -> bool {
        self.at(&self.zone, x, y)
    }
    pub fn background_zone(&self, x: u32, y: u32) -> bool {
        self.at(&self.background_zone, x, y)
    }
    pub fn with_background_zone(mut self, region: &Region) -> Self {
        self.background_zone = bitmap(region, self.aw, self.ah);
        self
    }
    fn band(&self, x: u32, y: u32) -> bool {
        self.at(&self.band, x, y)
    }
    fn moving(&self, x: u32, y: u32) -> bool {
        self.piece(x, y) || self.band(x, y)
    }
    /// The piece's shifted area: `(x, y)` holds the piece pixel `(x, y − s(x))`.
    pub fn shifted_piece(&self, x: u32, y: u32) -> bool {
        let s = self.shift(x);
        s > 0 && y >= s && self.piece(x, y - s)
    }
    /// Where the piece is after the clean-up (shifted, or where it was).
    pub fn piece_now(&self, x: u32, y: u32) -> bool {
        if self.shifting {
            self.shifted_piece(x, y)
        } else {
            self.piece(x, y)
        }
    }
    /// `(x, y)` receives a moved value: a piece pixel always, a near-shadow pixel inside the zone.
    fn written(&self, x: u32, y: u32) -> bool {
        let s = self.shift(x);
        s > 0 && y >= s && {
            let from = y - s;
            self.piece(x, from) || (self.band(x, from) && self.zone(x, y))
        }
    }
    /// A moving pixel nothing moved onto: the strip the piece leaves (rebuilt like a region).
    pub fn vacated(&self, x: u32, y: u32) -> bool {
        self.shift(x) > 0 && self.moving(x, y) && !self.written(x, y)
    }
    /// MC-SR10 §6 (i): what the clean-up may change — the zone and, when the piece moved, its old
    /// and its shifted area.
    pub fn exempt(&self, x: u32, y: u32) -> bool {
        self.zone(x, y)
            || self.background_zone(x, y)
            || (self.shifting && (self.piece(x, y) || self.shifted_piece(x, y)))
    }
}

fn words(frame: &LinearFrame) -> (&[u16], bool) {
    match &frame.pixels {
        LinearPixels::Rgba16Unorm(words) => (words, false),
        LinearPixels::Rgba16Float(words) => (words, true),
    }
}

fn words_mut(frame: &mut LinearFrame) -> (&mut Vec<u16>, bool) {
    match &mut frame.pixels {
        LinearPixels::Rgba16Unorm(words) => (words, false),
        LinearPixels::Rgba16Float(words) => (words, true),
    }
}

fn check_size(frame: &LinearFrame, plan: &FramePlan) -> Result<()> {
    let (w, _) = words(frame);
    if frame.width != plan.width
        || frame.height != plan.height
        || w.len() != frame.width as usize * frame.height as usize * 4
    {
        return Err(Error::InvalidData(
            "the clean-up plan does not fit the frame".into(),
        ));
    }
    Ok(())
}

/// MC-SR10 §4 (10L SRS2): each column `c` of the piece and of its near shadow moves down by
/// `s(c)`, values copied exactly, never resampled (a near-shadow pixel only where it lands in the
/// zone). Returns the strip left behind, as the analysis pixels holding a vacated frame pixel
/// (empty when nothing moved).
pub fn shift_piece(frame: &mut LinearFrame, plan: &FramePlan) -> Result<Region> {
    check_size(frame, plan)?;
    let (w, h) = (frame.width, frame.height);
    let (words, _) = words_mut(frame);
    let ah = plan.ay.last().map_or(0, |y| y + 1);
    let mut strip = vec![false; plan.aw as usize * ah as usize];
    for x in 0..w {
        let s = plan.shift(x);
        if s == 0 {
            continue;
        }
        // Bottom-up: a row is read before anything is written onto it.
        for y in (0..h).rev() {
            let dest = y + s;
            if dest >= h || !plan.moving(x, y) {
                continue;
            }
            if plan.piece(x, y) || plan.zone(x, dest) {
                let (from, to) = (((y * w + x) * 4) as usize, ((dest * w + x) * 4) as usize);
                words.copy_within(from..from + 4, to);
            }
        }
        for y in 0..h {
            if plan.vacated(x, y) {
                strip[plan.analysis_index(x, y)] = true;
            }
        }
    }
    let aw = plan.aw;
    Ok(Region::from_fn(aw, ah, |x, y| strip[(y * aw + x) as usize]))
}

/// The strip a shift with this plan leaves, without moving anything (the job asks the methods
/// whether they can rebuild it before it decides to shift).
pub fn strip_of(plan: &FramePlan) -> Region {
    let ah = plan.ay.last().map_or(0, |y| y + 1);
    let mut strip = vec![false; plan.aw as usize * ah as usize];
    for x in 0..plan.width {
        if plan.shift(x) == 0 {
            continue;
        }
        for y in 0..plan.height {
            if plan.vacated(x, y) {
                strip[plan.analysis_index(x, y)] = true;
            }
        }
    }
    let aw = plan.aw;
    Region::from_fn(aw, ah, |x, y| strip[(y * aw + x) as usize])
}

/// The strip is rebuilt by `method`; frame pixels of the strip's analysis pixels that were not
/// vacated (the shifted piece's edge) are kept as they are.
fn rebuild_strip(
    frame: &mut LinearFrame,
    plan: &FramePlan,
    method: &dyn StudioMethod,
    context: &MethodContext<'_>,
    strip: &Region,
) {
    let inside = bitmap(strip, plan.aw, plan.ay.last().map_or(0, |y| y + 1));
    let w = frame.width;
    let mut kept = Vec::new();
    {
        let (words, _) = words(frame);
        for y in 0..frame.height {
            for x in 0..w {
                if inside[plan.analysis_index(x, y)] && !plan.vacated(x, y) {
                    let at = ((y * w + x) * 4) as usize;
                    kept.push((at, [words[at], words[at + 1], words[at + 2], words[at + 3]]));
                }
            }
        }
    }
    method.rebuild(frame, context, strip);
    let (words, _) = words_mut(frame);
    for (at, value) in kept {
        words[at..at + 4].copy_from_slice(&value);
    }
}

/// MC-SR10 §5 (10L SR6): around each contact point `(x, y)` (frame pixels), every pixel where
/// `floor(x, y)` holds is multiplied by `1 − density · g(d)`, `g` the Gaussian of `radius`
/// (`exp(−d² / 2r²)`, `d` from the pixel's centre); alpha is kept. Density 0 is no pixel
/// operation.
pub fn contact_shadow(
    frame: &mut LinearFrame,
    points: &[[f64; 2]],
    density: f64,
    radius: f64,
    floor: impl Fn(u32, u32) -> bool,
) {
    if !(density > 0.0 && radius > 0.0) {
        return;
    }
    let (w, h) = (frame.width, frame.height);
    let reach = (4.0 * radius).ceil();
    let (words, float) = words_mut(frame);
    for point in points {
        let x0 = (point[0] - reach).floor().max(0.0) as u32;
        let y0 = (point[1] - reach).floor().max(0.0) as u32;
        let x1 = ((point[0] + reach).ceil().max(0.0) as u32).min(w);
        let y1 = ((point[1] + reach).ceil().max(0.0) as u32).min(h);
        for y in y0..y1 {
            for x in x0..x1 {
                if !floor(x, y) {
                    continue;
                }
                let (dx, dy) = (f64::from(x) + 0.5 - point[0], f64::from(y) + 0.5 - point[1]);
                let factor = 1.0 - density * (-(dx * dx + dy * dy) / (2.0 * radius * radius)).exp();
                let at = ((y * w + x) * 4) as usize;
                for word in &mut words[at..at + 3] {
                    *word = if float {
                        f64_to_half(half_to_f64(*word) * factor)
                    } else {
                        (f64::from(*word) * factor).round().clamp(0.0, 65535.0) as u16
                    };
                }
            }
        }
    }
}

/// `s(c)` per frame column from the decisions' full-resolution shift (MC-SR10 §4: whole
/// full-resolution pixels, scaled for a preview).
pub fn frame_shifts(full: &[u32], full_width: u32, width: u32) -> Vec<u32> {
    if full.is_empty() || width == 0 {
        return Vec::new();
    }
    if width == full_width {
        return full.to_vec();
    }
    let scale = f64::from(width) / f64::from(full_width.max(1));
    (0..width)
        .map(|c| {
            let at = (u64::from(c) * u64::from(full_width) / u64::from(width)) as usize;
            (f64::from(full[at.min(full.len() - 1)]) * scale).round() as u32
        })
        .collect()
}

/// The decisions' plan at the frame's size.
pub fn frame_plan(decisions: &Decisions, width: u32, height: u32) -> FramePlan {
    FramePlan::new(
        width,
        height,
        decisions.analysis_size,
        &decisions.piece,
        &decisions.band,
        &decisions.zone,
        frame_shifts(&decisions.shift, decisions.full_size[0], width),
    )
    .with_background_zone(&decisions.background_zone)
}

/// A fitted floor surface and the blurred shadow ratio at analysis size. The surface uses
/// `[1,x,y,x²,xy,y²]` with x and y as fractions of the frame.
pub struct ShadowField {
    pub width: u32,
    pub height: u32,
    pub surface: [f64; 6],
    pub ratios: Vec<u16>, // 0..1.2 encoded as 0..65535
}

fn srgb_linear(byte: u8) -> f64 {
    let c = f64::from(byte) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn basis(x: f64, y: f64) -> [f64; 6] {
    [1.0, x, y, x * x, x * y, y * y]
}
fn surface_at(coef: &[f64; 6], x: f64, y: f64) -> f64 {
    coef.iter()
        .zip(basis(x, y))
        .map(|(a, b)| a * b)
        .sum::<f64>()
        .max(0.01)
}

fn fit_surface(samples: &[[f64; 3]]) -> [f64; 6] {
    let mut m = [[0.0; 7]; 6];
    for &[x, y, v] in samples {
        let b = basis(x, y);
        for (i, row) in m.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().take(6).enumerate() {
                *cell += b[i] * b[j];
            }
            row[6] += b[i] * v;
        }
    }
    for (i, row) in m.iter_mut().enumerate() {
        row[i] += 1e-8;
    }
    for i in 0..6 {
        let pivot = (i..6)
            .max_by(|&a, &b| m[a][i].abs().total_cmp(&m[b][i].abs()))
            .unwrap();
        m.swap(i, pivot);
        let d = m[i][i];
        if d.abs() < 1e-12 {
            return [0.9, 0.0, 0.0, 0.0, 0.0, 0.0];
        }
        for cell in m[i].iter_mut().skip(i) {
            *cell /= d;
        }
        let pivot_row = m[i];
        for (k, row) in m.iter_mut().enumerate() {
            if k == i {
                continue;
            }
            let f = row[i];
            for (cell, pivot_cell) in row.iter_mut().zip(pivot_row).skip(i) {
                *cell -= f * pivot_cell;
            }
        }
    }
    std::array::from_fn(|i| m[i][6])
}

/// MC-SR10 §7, N14: the only first-build shadow path. A robust second-order fit rejects cast
/// shadows once, then the ratio is Gaussian-blurred at σ=4 and clamped to 0..1.2.
pub fn shadow_ratio(
    image: &AnalysisRendition,
    subject: &Mask,
    set: Option<&Region>,
) -> ShadowField {
    let (w, h) = (image.width as usize, image.height as usize);
    let n = w * h;
    let luma: Vec<f64> = image
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            0.2126 * srgb_linear(p[0]) + 0.7152 * srgb_linear(p[1]) + 0.0722 * srgb_linear(p[2])
        })
        .collect();
    let stride = (w.max(h) / 320).clamp(1, 16);
    let mut samples = Vec::new();
    for y in (0..h).step_by(stride) {
        for x in (0..w).step_by(stride) {
            let i = y * w + x;
            if subject.pixels.get(i).copied().unwrap_or(255) == 0
                && set.is_none_or(|r| r.contains(x as u32, y as u32))
            {
                samples.push([
                    x as f64 / w.max(1) as f64,
                    y as f64 / h.max(1) as f64,
                    *luma.get(i).unwrap_or(&0.9),
                ]);
            }
        }
    }
    let first = if samples.len() >= 6 {
        fit_surface(&samples)
    } else {
        [0.9, 0.0, 0.0, 0.0, 0.0, 0.0]
    };
    let retained: Vec<_> = samples
        .iter()
        .copied()
        .filter(|s| s[2] / surface_at(&first, s[0], s[1]) >= 0.9)
        .collect();
    let fit = if retained.len() >= 6 {
        fit_surface(&retained)
    } else {
        first
    };
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            (luma.get(i).copied().unwrap_or(0.0)
                / surface_at(&fit, x as f64 / w.max(1) as f64, y as f64 / h.max(1) as f64))
            .clamp(0.0, 1.2)
        })
        .collect();
    let kernel: Vec<f64> = (-12i32..=12)
        .map(|d| (-(f64::from(d * d)) / 32.0).exp())
        .collect();
    let total: f64 = kernel.iter().sum();
    let mut horizontal = vec![0.0; n];
    for y in 0..h {
        for x in 0..w {
            horizontal[y * w + x] = kernel
                .iter()
                .enumerate()
                .map(|(k, weight)| {
                    let xx = (x as isize + k as isize - 12).clamp(0, w.saturating_sub(1) as isize)
                        as usize;
                    weight * raw[y * w + xx]
                })
                .sum::<f64>()
                / total;
        }
    }
    let ratios = (0..n)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let ratio = kernel
                .iter()
                .enumerate()
                .map(|(k, weight)| {
                    let yy = (y as isize + k as isize - 12).clamp(0, h.saturating_sub(1) as isize)
                        as usize;
                    weight * horizontal[yy * w + x]
                })
                .sum::<f64>()
                / total;
            (ratio.clamp(0.0, 1.2) / 1.2 * 65535.0).round() as u16
        })
        .collect();
    ShadowField {
        width: image.width,
        height: image.height,
        surface: fit,
        ratios,
    }
}

fn luma(rgb: [f64; 3]) -> f64 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

/// Even the open background and the rebuilt floor by flat-field division. The frame's own
/// exposure, colour balance, grain and shadow remain in the numerator.
pub fn even_background(
    frame: &mut LinearFrame,
    plan: &FramePlan,
    _subject: &Mask,
    decisions: &Decisions,
) {
    let (w, h) = (frame.width, frame.height);
    let (aw, ah) = (plan.aw as usize, plan.ah as usize);
    let mut summed = vec![0u32; (aw + 1) * (ah + 1)];
    for y in 0..ah {
        for x in 0..aw {
            summed[(y + 1) * (aw + 1) + x + 1] = u32::from(plan.piece[y * aw + x])
                + summed[y * (aw + 1) + x + 1]
                + summed[(y + 1) * (aw + 1) + x]
                - summed[y * (aw + 1) + x];
        }
    }
    let radius = (f64::from(plan.aw.max(plan.ah)) * 0.005).ceil() as usize;
    let mut near_piece = vec![false; aw * ah];
    for y in 0..ah {
        for x in 0..aw {
            let (x0, y0, x1, y1) = (
                x.saturating_sub(radius),
                y.saturating_sub(radius),
                (x + radius + 1).min(aw),
                (y + radius + 1).min(ah),
            );
            near_piece[y * aw + x] = summed[y1 * (aw + 1) + x1] + summed[y0 * (aw + 1) + x0]
                > summed[y0 * (aw + 1) + x1] + summed[y1 * (aw + 1) + x0];
        }
    }
    let mut roller = vec![false; aw * ah];
    for region in &decisions.regions {
        for run in &region.region.runs {
            if run[0] as usize >= ah {
                continue;
            }
            for x in run[1]..run[2].min(plan.aw) {
                roller[run[0] as usize * aw + x as usize] = true;
            }
        }
    }
    let reference = luma(decisions.reference_white);
    let float = matches!(&frame.pixels, LinearPixels::Rgba16Float(_));
    let (pixels, _) = words_mut(frame);
    for y in 0..h {
        for x in 0..w {
            if plan.piece_now(x, y) || !(plan.background_zone(x, y) || plan.zone(x, y)) {
                continue;
            }
            let i_analysis = plan.analysis_index(x, y);
            // The 0.5% ring stays protected, while accepted roller regions and the vacated strip
            // receive the same evening as the open floor.
            if near_piece[i_analysis] && !roller[i_analysis] && !plan.vacated(x, y) {
                continue;
            }
            let f = surface_at(
                &decisions.surface,
                f64::from(x) / f64::from(w.max(1)),
                f64::from(y) / f64::from(h.max(1)),
            );
            let factor = reference / f;
            let i = ((y * w + x) * 4) as usize;
            for word in &mut pixels[i..i + 3] {
                let value = if float {
                    half_to_f64(*word)
                } else {
                    f64::from(*word) / 65535.0
                };
                *word = if float {
                    f64_to_half((value * factor).max(0.0))
                } else {
                    (value * factor * 65535.0).round().clamp(0.0, 65535.0) as u16
                };
            }
        }
    }
}

/// Replace the off-set pixels with a rowwise continuation of the nearest in-set floor. A small
/// deterministic grain comes from the render key; only a dark shadow ratio from the boundary is
/// carried across the replacement. `surface` is the floor's fitted fall-off the continuation
/// follows; `None` when evening has already flattened the set (MC-SR10 §2 order), so the
/// continuation keeps the evened level (reference white × the carried S).
pub fn extend_set(
    frame: &mut LinearFrame,
    plan: &FramePlan,
    set: &Region,
    shadow: &[u16],
    surface: Option<&[f64; 6]>,
    seed: u64,
) {
    let (w, h) = (frame.width, frame.height);
    let aw = set.width.max(1);
    let ah = set.height.max(1);
    let inside: Vec<bool> = (0..h)
        .flat_map(|y| {
            (0..w).map(move |x| {
                let ax = (u64::from(x) * u64::from(aw) / u64::from(w.max(1))) as u32;
                let ay = (u64::from(y) * u64::from(ah) / u64::from(h.max(1))) as u32;
                set.contains(ax, ay) && !plan.piece_now(x, y)
            })
        })
        .collect();
    let mut nearest = vec![None; w as usize * h as usize];
    for y in 0..h as usize {
        let mut last = None;
        for x in 0..w as usize {
            if inside[y * w as usize + x] {
                last = Some(x);
            }
            nearest[y * w as usize + x] = last;
        }
        last = None;
        for x in (0..w as usize).rev() {
            if inside[y * w as usize + x] {
                last = Some(x);
            }
            let i = y * w as usize + x;
            if let Some(rx) = last
                && nearest[i].is_none_or(|lx| rx - x < x - lx)
            {
                nearest[i] = Some(rx);
            }
        }
    }
    let float = matches!(&frame.pixels, LinearPixels::Rgba16Float(_));
    #[derive(Clone, Copy)]
    struct Edge {
        rgb: [f64; 3],
        ratio: f64,
        x: f64,
    }
    let span = (f64::from(w.max(h)) * 0.02).ceil() as u32;
    let source = words(frame).0;
    let mut edges = vec![[None, None]; h as usize];
    for row in 0..h {
        for side in 0..2usize {
            let edge_x = nearest[(row * w + if side == 0 { 0 } else { w - 1 }) as usize];
            let Some(edge_x) = edge_x else {
                continue;
            };
            let x0 = if side == 0 {
                edge_x as u32
            } else {
                (edge_x as u32).saturating_sub(span)
            };
            let x1 = if side == 0 {
                (edge_x as u32).saturating_add(span).min(w - 1)
            } else {
                edge_x as u32
            };
            let mut rgb = [0.0; 3];
            let mut ratio = 0.0;
            let mut count = 0.0;
            let mut mean_x = 0.0;
            for sx in x0..=x1 {
                if !inside[(row * w + sx) as usize] {
                    continue;
                }
                let i = ((row * w + sx) * 4) as usize;
                for c in 0..3 {
                    rgb[c] += if float {
                        half_to_f64(source[i + c])
                    } else {
                        f64::from(source[i + c]) / 65535.0
                    };
                }
                let bx = (u64::from(sx) * u64::from(aw) / u64::from(w.max(1))) as usize;
                let by = (u64::from(row) * u64::from(ah) / u64::from(h.max(1))) as usize;
                ratio +=
                    f64::from(*shadow.get(by * aw as usize + bx).unwrap_or(&54612)) / 65535.0 * 1.2;
                mean_x += f64::from(sx);
                count += 1.0;
            }
            if count > 0.0 {
                edges[row as usize][side] = Some(Edge {
                    rgb: rgb.map(|v| v / count),
                    ratio: (ratio / count).max(0.01),
                    x: mean_x / count,
                });
            }
        }
    }
    let (pixels, _) = words_mut(frame);
    for y in 0..h {
        for x in 0..w {
            if !plan.background_zone(x, y) || plan.piece_now(x, y) {
                continue;
            }
            let (ax, ay) = (
                (u64::from(x) * u64::from(aw) / u64::from(w.max(1))) as u32,
                (u64::from(y) * u64::from(ah) / u64::from(h.max(1))) as u32,
            );
            if set.contains(ax, ay) {
                continue;
            }
            let sy = if nearest[(y * w + x) as usize].is_some() {
                y
            } else {
                (0..h)
                    .filter(|&yy| nearest[(yy * w + x) as usize].is_some())
                    .min_by_key(|&yy| yy.abs_diff(y))
                    .unwrap_or(y)
            };
            let Some(sx) = nearest[(sy * w + x) as usize].map(|v| v as u32) else {
                continue;
            };
            let side = usize::from(x > sx);
            let Some(edge) = edges[sy as usize][side] else {
                continue;
            };
            let dst = ((y * w + x) * 4) as usize;
            let ratio = edge.ratio;
            // A small value above one is ordinary floor grain in this analysis rendition; reserve
            // bright-patch suppression for a clearly over-bright S.
            let shade = ratio.min(1.1);
            // The evened set is flat: its continuation takes no fall-off.
            let fall_off = surface.map_or(1.0, |surface| {
                surface_at(
                    surface,
                    f64::from(x) / f64::from(w.max(1)),
                    f64::from(y) / f64::from(h.max(1)),
                ) / surface_at(
                    surface,
                    edge.x / f64::from(w.max(1)),
                    f64::from(sy) / f64::from(h.max(1)),
                )
            });
            let hash = (seed
                ^ (u64::from(x).wrapping_mul(0x9E3779B97F4A7C15))
                ^ u64::from(y).wrapping_mul(0xBF58476D1CE4E5B9))
            .rotate_left(17);
            let grain = 1.0 + ((hash & 1023) as f64 / 1023.0 - 0.5) * 0.01;
            for c in 0..3 {
                let value = edge.rgb[c];
                // Divide out the boundary's shadow once, continue the fitted floor, then put that
                // same shadow back only where S<1. A bright patch (S>1) is not propagated.
                let v = (value / ratio * fall_off * shade * grain).max(0.0);
                pixels[dst + c] = if float {
                    f64_to_half(v)
                } else {
                    (v * 65535.0).round().clamp(0.0, 65535.0) as u16
                };
            }
        }
    }
}

#[cfg(test)]
mod sc5_tests {
    use super::*;
    fn encoded(value: f64) -> u8 {
        let s = if value <= 0.0031308 {
            12.92 * value
        } else {
            1.055 * value.powf(1.0 / 2.4) - 0.055
        };
        (s * 255.0).round() as u8
    }
    #[test]
    fn sc5_c1a_fitted_shadow_ratio_rejects_cast_shadow_and_clamps_bright_patch() {
        let (w, h) = (256u32, 160u32);
        let pixels = (0..h)
            .flat_map(|y| {
                (0..w).flat_map(move |x| {
                    let mut value = 0.9 - 0.25 * f64::from(x) / f64::from(w);
                    if (70..110).contains(&x) && (100..130).contains(&y) {
                        value *= 0.6;
                    }
                    if (170..190).contains(&x) && (30..50).contains(&y) {
                        value = (value * 1.5).min(1.0);
                    }
                    let c = encoded(value);
                    [c, c, c, 255]
                })
            })
            .collect();
        let image = AnalysisRendition {
            width: w,
            height: h,
            pixels,
        };
        let subject = Mask {
            width: w,
            height: h,
            pixels: vec![0; (w * h) as usize],
        };
        let field = shadow_ratio(&image, &subject, None);
        let at = |x: u32, y: u32| f64::from(field.ratios[(y * w + x) as usize]) / 65535.0 * 1.2;
        assert!((at(90, 115) - 0.6).abs() <= 0.05, "shadow {}", at(90, 115));
        assert!(
            (at(30, 40) - 1.0).abs() <= 0.05,
            "open floor {}",
            at(30, 40)
        );
        assert!(
            (at(180, 40) - 1.2).abs() <= 0.01,
            "bright patch {}",
            at(180, 40)
        );
    }
}

fn method_of<'a>(
    methods: &'a [Arc<dyn StudioMethod>],
    decided: &str,
) -> Result<&'a dyn StudioMethod> {
    methods
        .iter()
        .find(|m| format!("{}@{}", m.name(), m.version()) == decided)
        .map(|m| m.as_ref())
        .ok_or_else(|| Error::InvalidData(format!("method {decided} is not in this build")))
}

/// MC-SR10 §2: the decisions' pixels on `frame` (the photo's own develop at the render's size),
/// inside the zone only: rebuild regions; shift (with the strip rebuilt); contact shadow. The
/// regions' methods see the photo's analysis rendition and Subject mask; `seed` comes from the
/// render key (MC-ND11 §3). Returns the plan the audit checks against.
#[allow(clippy::too_many_arguments)] // The render boundary passes the decided files and render inputs separately.
pub fn apply_decisions(
    frame: &mut LinearFrame,
    decisions: &Decisions,
    methods: &[Arc<dyn StudioMethod>],
    analysis: &AnalysisRendition,
    subject: &Mask,
    seed: u64,
    max_texture: f64,
    shadow: &[u16],
) -> Result<FramePlan> {
    let [aw, ah] = decisions.analysis_size;
    if analysis.width != aw || analysis.height != ah || subject.width != aw || subject.height != ah
    {
        return Err(Error::InvalidData(
            "the analysis files do not match the decisions".into(),
        ));
    }
    let context = MethodContext {
        analysis,
        subject,
        plate: None,
        seed,
        max_texture,
    };
    for region in &decisions.regions {
        if let Some(decided) = &region.method {
            method_of(methods, decided)?.rebuild(frame, &context, &region.region);
        }
    }
    let plan = frame_plan(decisions, frame.width, frame.height);
    if plan.shifting() {
        let strip = shift_piece(frame, &plan)?;
        if !strip.is_empty() {
            let decided = decisions.strip_method.as_deref().ok_or_else(|| {
                Error::InvalidData("the decisions shift without a strip method".into())
            })?;
            rebuild_strip(frame, &plan, method_of(methods, decided)?, &context, &strip);
        }
    }
    let contact = &decisions.contact_shadow;
    if contact.density > 0.0 {
        let (sx, sy) = (
            f64::from(frame.width) / f64::from(aw.max(1)),
            f64::from(frame.height) / f64::from(ah.max(1)),
        );
        let points: Vec<[f64; 2]> = contact
            .points
            .iter()
            .map(|p| [p[0] * sx, p[1] * sy])
            .collect();
        let radius =
            contact.radius_px * f64::from(frame.width) / f64::from(decisions.full_size[0].max(1));
        contact_shadow(frame, &points, contact.density, radius, |x, y| {
            plan.zone(x, y) && !plan.piece_now(x, y)
        });
    }
    if decisions.evening {
        even_background(frame, &plan, subject, decisions);
    }
    if let Some(set) = &decisions.set_region {
        let surface = (!decisions.evening).then_some(&decisions.surface);
        extend_set(frame, &plan, set, shadow, surface, seed);
    }
    Ok(plan)
}

#[cfg(test)]
pub(crate) mod fixture {
    //! A full-resolution table on two rollers of different heights (SC4·C3(b), C5(b)): 400 × 300,
    //! analysis at the same size; each pixel's red and green words are its column and row, so
    //! every pixel is unique. Without rollers the legs reach the floor line, row 249.
    use super::*;
    use psm_core::{
        domain::studio::RemovableRole,
        mechanisms::studio_cleanup::{ZoneBand, column_shift, gap_per_foot, zone},
    };

    pub const W: u32 = 400;
    pub const H: u32 = 300;
    pub const FLOOR_LINE: u32 = 249;
    /// The two rollers `(x0, y0, x1, y1)`, ends exclusive: 20 px under the left leg, 30 px
    /// under the right one.
    pub const ROLLERS: [(u32, u32, u32, u32); 2] = [(95, 230, 115, 250), (285, 220, 305, 250)];

    pub fn piece() -> Region {
        Region::from_fn(W, H, |x, y| {
            ((100..300).contains(&x) && (100..180).contains(&y))
                || ((100..110).contains(&x) && (180..230).contains(&y))
                || ((290..300).contains(&x) && (180..220).contains(&y))
        })
    }

    pub fn frame() -> LinearFrame {
        let mut words = Vec::new();
        for y in 0..H {
            for x in 0..W {
                words.extend([x as u16, y as u16, (x * 3 + y * 5) as u16, u16::MAX]);
            }
        }
        LinearFrame {
            width: W,
            height: H,
            pixels: LinearPixels::Rgba16Unorm(words),
            white_balance: (5500, 0),
        }
    }

    /// The plan: feet from the rollers (`gap_per_foot`), `s(c)` by `column_shift`, the band below
    /// the piece's lowest row (229) by the largest gap (30), the zone of MC-SR10 §3.
    pub fn plan() -> FramePlan {
        let rollers: Vec<Region> = ROLLERS
            .iter()
            .map(|r| Region::rect(W, H, r.0, r.1, r.2, r.3))
            .collect();
        let feet: Vec<_> = rollers
            .iter()
            .filter_map(|r| gap_per_foot(RemovableRole::Roller, r, r.foot_point().unwrap()))
            .collect();
        let shifts = column_shift(
            &feet
                .iter()
                .map(|f| [f.x, f64::from(f.gap)])
                .collect::<Vec<_>>(),
            W,
        );
        let (x0, x1) = (feet[0].x.floor() as u32, feet[1].x.floor() as u32);
        let piece = piece();
        let lowest = piece.bounds().unwrap().3 - 1;
        let band = Region::from_fn(W, H, |x, y| {
            (x0..=x1).contains(&x) && y > lowest && y <= lowest + 30 && !piece.contains(x, y)
        });
        let z = zone(
            W,
            H,
            &rollers,
            Some(ZoneBand {
                lowest_row: lowest,
                largest_gap: 30,
                x0,
                x1,
            }),
        );
        FramePlan::new(W, H, [W, H], &piece, &band, &z, shifts)
    }

    pub fn pixel(frame: &LinearFrame, x: u32, y: u32) -> [u16; 4] {
        let (words, _) = words(frame);
        let at = ((y * frame.width + x) * 4) as usize;
        [words[at], words[at + 1], words[at + 2], words[at + 3]]
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::*;
    use super::*;

    /// SC4·C3(b): on a full-resolution frame, a piece with a per-pixel unique pattern on two
    /// rollers of different heights (20 and 30 px) → every pixel of the shifted piece equals the
    /// source pixel at `(x, y − s(x))` bit for bit, the audit's check (ii) passes, and the gap
    /// between the piece's lowest row and the floor line is ≤ 2 px at each foot.
    #[test]
    fn mc_sr10_shift_copies_the_piece_exactly_onto_the_floor_line() {
        let plan = plan();
        assert_eq!((plan.shift(104), plan.shift(294)), (20, 30));
        let source = frame();
        let mut shifted = source.clone();
        shift_piece(&mut shifted, &plan).unwrap();
        let mut checked = 0;
        for y in 0..H {
            for x in 0..W {
                if plan.shifted_piece(x, y) {
                    assert_eq!(
                        pixel(&shifted, x, y),
                        pixel(&source, x, y - plan.shift(x)),
                        "({x}, {y})"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, piece().area());
        assert_eq!(super::super::audit::audit(&shifted, &source, &plan), Ok(()));
        for roller in ROLLERS {
            let foot = (roller.0 + roller.2) / 2 - 1;
            let lowest = (0..H).rev().find(|&y| plan.shifted_piece(foot, y)).unwrap();
            assert!(
                lowest.abs_diff(FLOOR_LINE) <= 2,
                "foot column {foot}: lowest row {lowest}"
            );
        }
    }

    /// SC4·C4(a): density 0.3, radius 12 px, one contact point → the floor pixel at the point is
    /// multiplied by 0.7 (≤ 1e-4), at 3 radii by more than 0.99; no pixel of the piece changes.
    #[test]
    fn mc_sr10_contact_shadow_darkens_the_floor_around_the_point() {
        let (w, h) = (200u32, 200u32);
        let source = LinearFrame {
            width: w,
            height: h,
            pixels: LinearPixels::Rgba16Unorm(vec![40_000; (w * h * 4) as usize]),
            white_balance: (5500, 0),
        };
        let piece = |x: u32, y: u32| (50..150).contains(&x) && (20..100).contains(&y);
        let mut shaded = source.clone();
        contact_shadow(&mut shaded, &[[100.5, 110.5]], 0.3, 12.0, |x, y| {
            !piece(x, y)
        });
        let ratio = |x, y| f64::from(pixel(&shaded, x, y)[0]) / 40_000.0;
        assert!((ratio(100, 110) - 0.7).abs() <= 1e-4, "{}", ratio(100, 110));
        assert!(ratio(136, 110) > 0.99, "{}", ratio(136, 110));
        assert!(ratio(100, 146) > 0.99);
        assert_eq!(pixel(&shaded, 100, 110)[3], 40_000, "alpha kept");
        for y in 0..h {
            for x in 0..w {
                if piece(x, y) {
                    assert_eq!(pixel(&shaded, x, y), pixel(&source, x, y), "({x}, {y})");
                }
            }
        }
        assert!(ratio(100, 99) == 1.0 && ratio(100, 100) < 1.0);
    }
}
