//! SC3 (book `10M` MC-SR9 §6, `10L` SR11, SRS1, MC-SR3; amended N14; master plan §4.6, PC-5): the
//! first build's one method, rebuilding a region from the surrounding floor, as neutral Rust on
//! the developed linear frame. No plate method: `plate` is a reserved id, anticipated with
//! per-shot plates (10L SR17). A change to what the method makes bumps its `version()` and
//! `DEVELOP_ENGINE_VERSION` (PC-5).
use psm_core::{
    domain::{
        develop::{AnalysisRendition, LinearFrame, LinearPixels, Mask},
        studio::{METHOD_SURROUND, Region},
    },
    ports::studio::{MethodContext, StudioMethod},
};

/// The ring around a region is this share of the long edge wide (MC-SR9 §6).
const RING: f64 = 0.03;
/// At most this many ring pixels feed the surface fit (a regular subsample beyond it).
const MAX_SAMPLES: usize = 20_000;
/// A ring with fewer floor pixels than this cannot judge the floor: the method is unavailable.
const MIN_RING: usize = 16;

/// Bitmaps of a window `(x0, y0, w, h)` of the analysis rendition: the region, and the ring (the
/// region dilated by 3 % of the long edge, minus the region, minus the Subject mask).
struct Ring {
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    region: Vec<bool>,
    ring: Vec<bool>,
}

impl Ring {
    fn of(width: u32, height: u32, subject: &Mask, region: &Region) -> Option<Self> {
        let (rx0, ry0, rx1, ry1) = region.bounds()?;
        let (aw, ah) = (width as usize, height as usize);
        let r = (f64::from(width.max(height)) * RING).ceil() as usize;
        let (x0, y0) = (
            (rx0 as usize).saturating_sub(r),
            (ry0 as usize).saturating_sub(r),
        );
        let (x1, y1) = (((rx1 as usize) + r).min(aw), ((ry1 as usize) + r).min(ah));
        let (w, h) = (x1.checked_sub(x0)?, y1.checked_sub(y0)?);
        let mut inside = vec![false; w * h];
        for run in &region.runs {
            let y = run[0] as usize;
            if y < y0 || y >= y1 {
                continue;
            }
            for x in (run[1] as usize).max(x0)..(run[2] as usize).min(x1) {
                inside[(y - y0) * w + (x - x0)] = true;
            }
        }
        // Square dilation by r: along the rows, then along the columns (prefix counts).
        let mut rows = vec![false; w * h];
        for y in 0..h {
            let mut prefix = vec![0usize; w + 1];
            for x in 0..w {
                prefix[x + 1] = prefix[x] + usize::from(inside[y * w + x]);
            }
            for x in 0..w {
                rows[y * w + x] = prefix[(x + r + 1).min(w)] > prefix[x.saturating_sub(r)];
            }
        }
        let mut dilated = vec![false; w * h];
        for x in 0..w {
            let mut prefix = vec![0usize; h + 1];
            for y in 0..h {
                prefix[y + 1] = prefix[y] + usize::from(rows[y * w + x]);
            }
            for y in 0..h {
                dilated[y * w + x] = prefix[(y + r + 1).min(h)] > prefix[y.saturating_sub(r)];
            }
        }
        let masked = |x: usize, y: usize| {
            subject
                .pixels
                .get((y0 + y) * aw + x0 + x)
                .is_some_and(|&p| p != 0)
        };
        let ring = (0..w * h)
            .map(|i| dilated[i] && !inside[i] && !masked(i % w, i / w))
            .collect();
        Some(Self {
            x0,
            y0,
            w,
            h,
            region: inside,
            ring,
        })
    }

    fn at(&self, bitmap: &[bool], x: usize, y: usize) -> bool {
        x >= self.x0
            && y >= self.y0
            && x < self.x0 + self.w
            && y < self.y0 + self.h
            && bitmap[(y - self.y0) * self.w + (x - self.x0)]
    }
}

/// MC-SR9 §6: the floor's texture around `region` — the standard deviation of the high-pass
/// luminance (each floor pixel's luminance, 0…1, minus the mean of the floor pixels in the
/// (2k + 1)² box around it, k = max(2, long edge / 640)) over the ring 3 % of the long edge wide
/// around the region, outside the Subject mask. Infinite when the ring holds fewer than 16
/// pixels or the sizes disagree.
pub fn floor_texture(analysis: &AnalysisRendition, subject: &Mask, region: &Region) -> f64 {
    let (aw, ah) = (analysis.width as usize, analysis.height as usize);
    if subject.width != analysis.width
        || subject.height != analysis.height
        || analysis.pixels.len() != aw * ah * 4
        || subject.pixels.len() != aw * ah
    {
        return f64::INFINITY;
    }
    let Some(ring) = Ring::of(analysis.width, analysis.height, subject, region) else {
        return f64::INFINITY;
    };
    let k = ((analysis.width.max(analysis.height) / 640) as usize).max(2);
    // The window of the ring, widened by k, with summed-area tables of floor luminance and count.
    let (x0, y0) = (ring.x0.saturating_sub(k), ring.y0.saturating_sub(k));
    let (x1, y1) = (
        (ring.x0 + ring.w + k).min(aw),
        (ring.y0 + ring.h + k).min(ah),
    );
    let (w, h) = (x1 - x0, y1 - y0);
    let luminance = |x: usize, y: usize| {
        let at = (y * aw + x) * 4;
        let p = &analysis.pixels[at..at + 3];
        (0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2])) / 255.0
    };
    let floor =
        |x: usize, y: usize| subject.pixels[y * aw + x] == 0 && !ring.at(&ring.region, x, y);
    let mut sum_l = vec![0.0f64; (w + 1) * (h + 1)];
    let mut sum_n = vec![0.0f64; (w + 1) * (h + 1)];
    for y in 0..h {
        let (mut row_l, mut row_n) = (0.0, 0.0);
        for x in 0..w {
            if floor(x0 + x, y0 + y) {
                row_l += luminance(x0 + x, y0 + y);
                row_n += 1.0;
            }
            sum_l[(y + 1) * (w + 1) + x + 1] = sum_l[y * (w + 1) + x + 1] + row_l;
            sum_n[(y + 1) * (w + 1) + x + 1] = sum_n[y * (w + 1) + x + 1] + row_n;
        }
    }
    let boxed = |table: &[f64], lx: usize, ly: usize| {
        let (a0, b0) = (lx.saturating_sub(k), ly.saturating_sub(k));
        let (a1, b1) = ((lx + k + 1).min(w), (ly + k + 1).min(h));
        table[b1 * (w + 1) + a1] + table[b0 * (w + 1) + a0]
            - table[b1 * (w + 1) + a0]
            - table[b0 * (w + 1) + a1]
    };
    let mut values = Vec::new();
    for ly in 0..ring.h {
        for lx in 0..ring.w {
            if !ring.ring[ly * ring.w + lx] {
                continue;
            }
            let (x, y) = (ring.x0 + lx, ring.y0 + ly);
            let (wx, wy) = (x - x0, y - y0);
            let n = boxed(&sum_n, wx, wy);
            values.push(luminance(x, y) - boxed(&sum_l, wx, wy) / n);
        }
    }
    if values.len() < MIN_RING {
        return f64::INFINITY;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64).sqrt()
}

pub(super) fn half_to_f64(bits: u16) -> f64 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exponent = i32::from((bits >> 10) & 0x1f);
    let mantissa = f64::from(bits & 0x3ff);
    sign * match exponent {
        0 => mantissa * 2f64.powi(-24),
        31 => f64::INFINITY,
        e => (1.0 + mantissa / 1024.0) * 2f64.powi(e - 15),
    }
}

/// A value ≥ 0 as an IEEE half (rounded to nearest; above the largest half → the largest).
pub(super) fn f64_to_half(value: f64) -> u16 {
    if value.is_nan() || value <= 0.0 {
        return 0;
    }
    if value >= 65504.0 {
        return 0x7bff;
    }
    if value < 2f64.powi(-14) {
        return (value / 2f64.powi(-24)).round() as u16;
    }
    let mut exponent = value.log2().floor() as i32;
    let mut mantissa = ((value / 2f64.powi(exponent) - 1.0) * 1024.0).round() as u32;
    if mantissa == 1024 {
        exponent += 1;
        mantissa = 0;
    }
    (((exponent + 15) as u16) << 10) | mantissa as u16
}

fn splitmix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A standard normal number for (seed, pixel, channel): Box–Muller on two hashed uniforms, so the
/// noise of a pixel does not depend on the order pixels are visited in.
fn gaussian(seed: u64, index: u64, channel: u64) -> f64 {
    let a = splitmix(seed ^ splitmix(index.wrapping_mul(4).wrapping_add(channel)));
    let b = splitmix(a);
    let u1 = ((a >> 11) as f64 + 1.0) / (1u64 << 53) as f64;
    let u2 = (b >> 11) as f64 / (1u64 << 53) as f64;
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}

/// Least squares of `terms`-term polynomials in (u, v) per channel; `None` when singular.
fn fit(samples: &[(f64, f64, [f64; 3])], terms: usize) -> Option<[Vec<f64>; 3]> {
    let basis = |u: f64, v: f64| [1.0, u, v, u * u, u * v, v * v];
    let mut out: [Vec<f64>; 3] = Default::default();
    for (channel, coefficients) in out.iter_mut().enumerate() {
        let mut a = vec![vec![0.0; terms + 1]; terms];
        for &(u, v, value) in samples {
            let b = basis(u, v);
            for i in 0..terms {
                for j in 0..terms {
                    a[i][j] += b[i] * b[j];
                }
                a[i][terms] += b[i] * value[channel];
            }
        }
        for col in 0..terms {
            let pivot =
                (col..terms).max_by(|&p, &q| a[p][col].abs().total_cmp(&a[q][col].abs()))?;
            if a[pivot][col].abs() < 1e-9 {
                return None;
            }
            a.swap(col, pivot);
            let pivot_row = a[col].clone();
            for (row, values) in a.iter_mut().enumerate() {
                if row != col {
                    let factor = values[col] / pivot_row[col];
                    for (value, p) in values.iter_mut().zip(&pivot_row).skip(col) {
                        *value -= factor * p;
                    }
                }
            }
        }
        *coefficients = (0..terms).map(|i| a[i][terms] / a[i][i]).collect();
    }
    Some(out)
}

/// MC-SR9 §6, 10L SR11 (1): rebuilds a region from the surrounding floor — available when
/// [`floor_texture`] ≤ `studio.surround.max_texture`; rebuilds by a smooth fill (a second-order
/// surface per channel fitted to the ring's pixels in the linear frame, falling back to a plane
/// and then the mean) plus Gaussian noise of the ring's own spread about that surface, seeded by
/// the caller. Only the region's pixels are written; alpha is kept.
pub struct SurroundMethod;

impl StudioMethod for SurroundMethod {
    fn name(&self) -> &'static str {
        METHOD_SURROUND
    }
    fn version(&self) -> u32 {
        1
    }
    fn available(&self, context: &MethodContext<'_>, region: &Region) -> bool {
        floor_texture(context.analysis, context.subject, region) <= context.max_texture
    }
    fn rebuild(&self, frame: &mut LinearFrame, context: &MethodContext<'_>, region: &Region) {
        let (aw, ah) = (
            u64::from(context.analysis.width),
            u64::from(context.analysis.height),
        );
        let (fw, fh) = (frame.width as usize, frame.height as usize);
        if aw == 0 || ah == 0 || fw == 0 || fh == 0 {
            return;
        }
        let Some(ring) = Ring::of(
            context.analysis.width,
            context.analysis.height,
            context.subject,
            region,
        ) else {
            return;
        };
        let (words, float) = match &mut frame.pixels {
            LinearPixels::Rgba16Unorm(words) => (words, false),
            LinearPixels::Rgba16Float(words) => (words, true),
        };
        if words.len() != fw * fh * 4 {
            return;
        }
        let read = |word: u16| {
            if float {
                half_to_f64(word)
            } else {
                f64::from(word) / 65535.0
            }
        };
        // The frame window of the ring's window, and each frame pixel's analysis pixel.
        let to_frame = |a: usize, af: u64, f: usize| (a as u64 * f as u64 / af) as usize;
        let up = |a: usize, af: u64, f: usize| (a as u64 * f as u64).div_ceil(af) as usize;
        let (fx0, fy0) = (to_frame(ring.x0, aw, fw), to_frame(ring.y0, ah, fh));
        let (fx1, fy1) = (
            up(ring.x0 + ring.w, aw, fw).min(fw),
            up(ring.y0 + ring.h, ah, fh).min(fh),
        );
        let analysis_of = |x: usize, y: usize| {
            (
                (x as u64 * aw / fw as u64) as usize,
                (y as u64 * ah / fh as u64) as usize,
            )
        };
        let (cx, cy) = ((fx0 + fx1) as f64 / 2.0, (fy0 + fy1) as f64 / 2.0);
        let scale = ((fx1 - fx0).max(fy1 - fy0) as f64 / 2.0).max(1.0);
        let uv = |x: usize, y: usize| ((x as f64 - cx) / scale, (y as f64 - cy) / scale);
        let ring_pixels = (fy0..fy1)
            .flat_map(|y| (fx0..fx1).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let (ax, ay) = analysis_of(x, y);
                ring.at(&ring.ring, ax, ay)
            })
            .count();
        if ring_pixels == 0 {
            return;
        }
        let stride = ((ring_pixels as f64 / MAX_SAMPLES as f64).sqrt().ceil() as usize).max(1);
        let mut samples = Vec::new();
        for y in (fy0..fy1).step_by(stride) {
            for x in (fx0..fx1).step_by(stride) {
                let (ax, ay) = analysis_of(x, y);
                if ring.at(&ring.ring, ax, ay) {
                    let at = (y * fw + x) * 4;
                    let (u, v) = uv(x, y);
                    samples.push((
                        u,
                        v,
                        [read(words[at]), read(words[at + 1]), read(words[at + 2])],
                    ));
                }
            }
        }
        if samples.is_empty() {
            return;
        }
        let surface = fit(&samples, 6)
            .or_else(|| fit(&samples, 3))
            .or_else(|| fit(&samples, 1))
            .unwrap_or_default();
        let evaluate = |channel: usize, u: f64, v: f64| {
            let b = [1.0, u, v, u * u, u * v, v * v];
            surface[channel]
                .iter()
                .zip(b)
                .map(|(c, t)| c * t)
                .sum::<f64>()
        };
        let mut spread = [0.0; 3];
        for (channel, s) in spread.iter_mut().enumerate() {
            let squares: f64 = samples
                .iter()
                .map(|&(u, v, value)| (value[channel] - evaluate(channel, u, v)).powi(2))
                .sum();
            *s = (squares / samples.len() as f64).sqrt();
        }
        for y in fy0..fy1 {
            for x in fx0..fx1 {
                let (ax, ay) = analysis_of(x, y);
                if !ring.at(&ring.region, ax, ay) {
                    continue;
                }
                let at = (y * fw + x) * 4;
                let (u, v) = uv(x, y);
                let index = (y * fw + x) as u64;
                for channel in 0..3 {
                    let value = evaluate(channel, u, v)
                        + spread[channel] * gaussian(context.seed, index, channel as u64);
                    words[at + channel] = if float {
                        f64_to_half(value)
                    } else {
                        (value.clamp(0.0, 1.0) * 65535.0).round() as u16
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use psm_core::mechanisms::studio_cleanup::choose_method;

    /// The analysis rendition is 400 × 250, the frame 800 × 500. The piece is the analysis
    /// rectangle 150…250 × 60…170 and its roller 160…190 × 170…185 (both in the Subject mask); the
    /// region to rebuild is the roller.
    const AW: u32 = 400;
    const AH: u32 = 250;
    const PIECE: (u32, u32, u32, u32) = (150, 60, 250, 170);
    const ROLLER: (u32, u32, u32, u32) = (160, 170, 190, 185);

    fn inside(r: (u32, u32, u32, u32), x: u32, y: u32) -> bool {
        x >= r.0 && x < r.2 && y >= r.1 && y < r.3
    }
    fn noise(seed: u64, i: u64) -> f64 {
        gaussian(seed, i, 0)
    }
    /// The floor's linear value at analysis pixel (x, y): 0.6 plus plain noise (σ 0.005) or a
    /// wood grain (stripes ± 0.05, 6 px period).
    fn floor_value(wood: bool, x: u32, y: u32) -> f64 {
        if wood {
            if (x / 3).is_multiple_of(2) {
                0.65
            } else {
                0.55
            }
        } else {
            0.6 + 0.005 * noise(99, u64::from(y * AW + x))
        }
    }
    struct Fixture {
        analysis: AnalysisRendition,
        subject: Mask,
        frame: LinearFrame,
        region: Region,
    }
    fn fixture(wood: bool) -> Fixture {
        let colour = |x: u32, y: u32| -> [f64; 3] {
            if inside(ROLLER, x, y) {
                [0.3, 0.1, 0.5]
            } else if inside(PIECE, x, y) {
                [0.8, 0.1, 0.1]
            } else {
                let v = floor_value(wood, x, y);
                [v; 3]
            }
        };
        let mut pixels = Vec::new();
        for y in 0..AH {
            for x in 0..AW {
                let c = colour(x, y);
                pixels.extend(c.map(|v| (v * 255.0).round() as u8));
                pixels.push(255);
            }
        }
        let subject = Mask {
            width: AW,
            height: AH,
            pixels: (0..AW * AH)
                .map(|i| {
                    let (x, y) = (i % AW, i / AW);
                    if inside(PIECE, x, y) || inside(ROLLER, x, y) {
                        255
                    } else {
                        0
                    }
                })
                .collect(),
        };
        let mut words = Vec::new();
        for y in 0..AH * 2 {
            for x in 0..AW * 2 {
                let c = colour(x / 2, y / 2);
                words.extend(c.map(|v| (v * 65535.0).round() as u16));
                words.push(65535);
            }
        }
        Fixture {
            analysis: AnalysisRendition {
                width: AW,
                height: AH,
                pixels,
            },
            subject,
            frame: LinearFrame {
                width: AW * 2,
                height: AH * 2,
                pixels: LinearPixels::Rgba16Unorm(words),
                white_balance: (5500, 0),
            },
            region: Region::rect(AW, AH, ROLLER.0, ROLLER.1, ROLLER.2, ROLLER.3),
        }
    }
    fn context(f: &Fixture, seed: u64) -> MethodContext<'_> {
        MethodContext {
            analysis: &f.analysis,
            subject: &f.subject,
            plate: None,
            seed,
            max_texture: 0.015,
        }
    }
    fn words(frame: &LinearFrame) -> &[u16] {
        match &frame.pixels {
            LinearPixels::Rgba16Unorm(w) | LinearPixels::Rgba16Float(w) => w,
        }
    }
    /// Per channel: the mean over frame pixels whose analysis pixel satisfies `pick`.
    fn mean(frame: &LinearFrame, pick: impl Fn(u32, u32) -> bool) -> [f64; 3] {
        let (mut sum, mut n) = ([0.0; 3], 0.0);
        for y in 0..frame.height {
            for x in 0..frame.width {
                if pick(x / 2, y / 2) {
                    let at = ((y * frame.width + x) * 4) as usize;
                    for (c, s) in sum.iter_mut().enumerate() {
                        *s += f64::from(words(frame)[at + c]) / 65535.0;
                    }
                    n += 1.0;
                }
            }
        }
        sum.map(|s| s / n)
    }
    /// The ring as the contract states it: within 3 % of the long edge (12 analysis px) of the
    /// roller, outside it and outside the Subject mask.
    fn in_ring(x: u32, y: u32) -> bool {
        let r = 12;
        let near = x + r >= ROLLER.0 && x < ROLLER.2 + r && y + r >= ROLLER.1 && y < ROLLER.3 + r;
        near && !inside(ROLLER, x, y) && !inside(PIECE, x, y)
    }

    /// SC3·C6(b) row 1: a plain floor (texture 0.005) → available, the rebuilt region's mean within
    /// 1 % of the ring's mean, every pixel outside the region bit-equal.
    #[test]
    fn mc_sr9_surround_rebuilds_a_plain_floor_inside_the_region_only() {
        let f = fixture(false);
        let texture = floor_texture(&f.analysis, &f.subject, &f.region);
        assert!(texture < 0.015, "texture {texture}");
        assert!(SurroundMethod.available(&context(&f, 7), &f.region));
        let mut rebuilt = f.frame.clone();
        SurroundMethod.rebuild(&mut rebuilt, &context(&f, 7), &f.region);
        let ring = mean(&f.frame, in_ring);
        let region = mean(&rebuilt, |x, y| inside(ROLLER, x, y));
        for c in 0..3 {
            assert!(
                (region[c] - ring[c]).abs() <= 0.01 * ring[c],
                "channel {c}: region {} ring {}",
                region[c],
                ring[c]
            );
        }
        let (before, after) = (words(&f.frame), words(&rebuilt));
        for y in 0..f.frame.height {
            for x in 0..f.frame.width {
                if !inside(ROLLER, x / 2, y / 2) {
                    let at = ((y * f.frame.width + x) * 4) as usize;
                    assert_eq!(before[at..at + 4], after[at..at + 4], "pixel ({x}, {y})");
                }
            }
        }
    }

    /// SC3·C6(b) row 2: a wood-grain floor (texture 0.05) → unavailable.
    #[test]
    fn mc_sr9_surround_is_unavailable_on_wood_grain() {
        let f = fixture(true);
        let texture = floor_texture(&f.analysis, &f.subject, &f.region);
        assert!(texture > 0.015, "texture {texture}");
        assert!(!SurroundMethod.available(&context(&f, 7), &f.region));
    }

    /// SC3·C6(c): the same seed twice → bit-equal results; another seed → different noise.
    #[test]
    fn mc_nd11_surround_noise_follows_the_seed() {
        let f = fixture(false);
        let run = |seed| {
            let mut frame = f.frame.clone();
            SurroundMethod.rebuild(&mut frame, &context(&f, seed), &f.region);
            frame
        };
        let (a, b, c) = (run(7), run(7), run(8));
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_ne!(a, f.frame);
    }

    /// SC3·C5 rows 1–2: order [surround] on a plain floor → `surround@1`; on a textured floor →
    /// none (`no_method`).
    #[test]
    fn mc_sr9_choose_method_surround_on_plain_and_textured_floors() {
        let order = vec![METHOD_SURROUND.to_owned()];
        let methods: [&dyn StudioMethod; 1] = [&SurroundMethod];
        let plain = fixture(false);
        assert_eq!(
            choose_method(&order, &methods, &context(&plain, 7), &plain.region).as_deref(),
            Some("surround@1")
        );
        let wood = fixture(true);
        assert_eq!(
            choose_method(&order, &methods, &context(&wood, 7), &wood.region),
            None
        );
    }
}
