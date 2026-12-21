//! SC7 (book `10L` MC-SR5, SRS3, SR6; `10M` MC-SR10 §5; amended N14): the studio's three
//! calibrations, neutral Rust on analysis renditions (sRGB RGBA8) and their Subject masks.
//! - [`measure_roller`]: a shot of a roller alone, its Subject mask being the roller → the hue band
//!   (the median hue ± the spread holding 95 % of the mask's pixels, plus a 2° margin; the least
//!   saturation is 0.8 × the 5th percentile), the outline (the mask's row-by-row contour relative to
//!   its bottom-centre, as `ShapeParams` holds it) and the pixel height (SRS3: the roller is its
//!   own ruler).
//! - [`fit_contact_shadow`]: three or more roller-free shots → one `(radius at analysis size,
//!   density)` fitted by least squares on `1 − density · g(d)` to the floor around the contact
//!   points (a grid search over the radius with the density in closed form).
//! - [`measure_white`]: the median linear colour of the set region on the wide plate (N14: no
//!   shot plate).
use super::finders::hue_saturation;
use psm_core::{
    domain::{
        develop::{AnalysisRendition, Mask},
        studio::{ColourParams, ContactShadow, Region, RollerMeasure, ShadowFit},
    },
    mechanisms::studio_cleanup::contact_points,
};

/// A mask pixel below this HSV saturation has no hue worth measuring; a roller whose pixels are
/// mostly below it is neutral (found by its shape, not its colour).
pub const NEUTRAL_SATURATION: f64 = 0.1;
/// The share of the roller's pixels the hue band holds (MC-SR5 delegated: the spread rule).
pub const BAND_SHARE: f64 = 0.95;
/// Added to each side of the band so a pixel at its measured edge is still inside.
pub const HUE_MARGIN_DEG: f64 = 2.0;
/// The least saturation is this share of the 5th percentile of the roller's saturations.
pub const SATURATION_MARGIN: f64 = 0.8;
/// The contact shadow's radius is searched in this range (analysis pixels).
pub const RADIUS_MIN_PX: f64 = 1.0;
pub const RADIUS_MAX_PX: f64 = 40.0;

fn sized(image: &AnalysisRendition, mask: &Mask) -> bool {
    let n = image.width as usize * image.height as usize;
    image.width == mask.width
        && image.height == mask.height
        && n > 0
        && image.pixels.len() == n * 4
        && mask.pixels.len() == n
}

/// `v` in `[0, 360)`.
fn degrees(v: f64) -> f64 {
    let d = v.rem_euclid(360.0);
    if d >= 360.0 { 0.0 } else { d }
}

/// A hue difference in `[-180, 180)`.
fn wrap(d: f64) -> f64 {
    (d + 180.0).rem_euclid(360.0) - 180.0
}

/// The value at `share` of a sorted list (the smallest value holding that share), `0` when empty.
fn quantile(sorted: &[f64], share: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let n = sorted.len();
    let index = ((share * n as f64).ceil() as usize).clamp(1, n) - 1;
    sorted[index]
}

/// Drops repeated points and points on a straight (axis-aligned) line between their neighbours.
fn simplify(points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let mut p: Vec<[f64; 2]> = Vec::with_capacity(points.len());
    for point in points {
        if p.last() != Some(&point) {
            p.push(point);
        }
    }
    while p.len() > 1 && p.first() == p.last() {
        p.pop();
    }
    loop {
        let n = p.len();
        if n <= 3 {
            return p;
        }
        let keep: Vec<bool> = (0..n)
            .map(|i| {
                let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
                !((a[0] == b[0] && b[0] == c[0]) || (a[1] == b[1] && b[1] == c[1]))
            })
            .collect();
        if keep.iter().all(|&k| k) {
            return p;
        }
        p = p
            .into_iter()
            .zip(keep)
            .filter_map(|(point, k)| k.then_some(point))
            .collect();
    }
}

/// MC-SR5 "Calibrate roller" (SRS3): what a shot of the roller alone tells about its kind. The
/// Subject mask is the roller. An empty mask (or a rendition and mask of different sizes) gives
/// `mask_px` 0; `touches_edge` names the first side (top, bottom, left, right) the mask reaches.
pub fn measure_roller(rendition: &AnalysisRendition, mask: &Mask) -> RollerMeasure {
    let empty = RollerMeasure {
        hue_centre: 0.0,
        colour: None,
        outline: Vec::new(),
        height_px: 0,
        mask_px: 0,
        touches_edge: None,
    };
    if !sized(rendition, mask) {
        return empty;
    }
    let (w, h) = (mask.width as usize, mask.height as usize);
    let mut spans: Vec<Option<(usize, usize)>> = vec![None; h];
    let (mut hues, mut saturations) = (Vec::new(), Vec::new());
    let mut count = 0u64;
    for (y, span) in spans.iter_mut().enumerate() {
        for x in 0..w {
            let i = y * w + x;
            if mask.pixels[i] == 0 {
                continue;
            }
            count += 1;
            *span = Some(span.map_or((x, x + 1), |(a, b)| (a.min(x), b.max(x + 1))));
            let (hue, saturation) = hue_saturation(&rendition.pixels[i * 4..i * 4 + 3]);
            if saturation >= NEUTRAL_SATURATION {
                hues.push(hue);
                saturations.push(saturation);
            }
        }
    }
    let rows: Vec<usize> = (0..h).filter(|&y| spans[y].is_some()).collect();
    let (Some(&first), Some(&last)) = (rows.first(), rows.last()) else {
        return empty;
    };
    let (y0, y1) = (first, last + 1);
    let x0 = rows.iter().filter_map(|&y| spans[y]).map(|s| s.0).min();
    let x1 = rows.iter().filter_map(|&y| spans[y]).map(|s| s.1).max();
    let (x0, x1) = (x0.unwrap_or(0), x1.unwrap_or(0));
    let touches_edge = if y0 == 0 {
        Some("top")
    } else if y1 == h {
        Some("bottom")
    } else if x0 == 0 {
        Some("left")
    } else if x1 == w {
        Some("right")
    } else {
        None
    };
    let (hue_centre, colour) = if (hues.len() as f64) < 0.5 * count as f64 {
        (0.0, None)
    } else {
        let (sin, cos) = hues.iter().fold((0.0, 0.0), |(s, c), hue: &f64| {
            (s + hue.to_radians().sin(), c + hue.to_radians().cos())
        });
        let mean = sin.atan2(cos).to_degrees();
        let mut offsets: Vec<f64> = hues.iter().map(|hue| wrap(hue - mean)).collect();
        offsets.sort_by(f64::total_cmp);
        let median = quantile(&offsets, 0.5);
        let mut spread: Vec<f64> = offsets.iter().map(|d| (d - median).abs()).collect();
        spread.sort_by(f64::total_cmp);
        let half = (quantile(&spread, BAND_SHARE) + HUE_MARGIN_DEG).min(179.0);
        let centre = degrees(mean + median);
        saturations.sort_by(f64::total_cmp);
        let least = (quantile(&saturations, 1.0 - BAND_SHARE) * SATURATION_MARGIN).clamp(0.0, 1.0);
        (
            centre,
            Some(ColourParams {
                hue_from: degrees(centre - half),
                hue_to: degrees(centre + half),
                min_saturation: least,
            }),
        )
    };
    // The contour: each row's left edge from top to bottom, then its right edge back up.
    let mut contour = Vec::with_capacity(rows.len() * 4);
    for &y in &rows {
        if let Some((a, _)) = spans[y] {
            contour.push([a as f64, y as f64]);
            contour.push([a as f64, (y + 1) as f64]);
        }
    }
    for &y in rows.iter().rev() {
        if let Some((_, b)) = spans[y] {
            contour.push([b as f64, (y + 1) as f64]);
            contour.push([b as f64, y as f64]);
        }
    }
    let (cx, base) = ((x0 + x1) as f64 / 2.0, y1 as f64);
    RollerMeasure {
        hue_centre,
        colour,
        outline: simplify(contour)
            .into_iter()
            .map(|p| [p[0] - cx, p[1] - base])
            .collect(),
        height_px: (y1 - y0) as u32,
        mask_px: count,
        touches_edge,
    }
}

/// sRGB byte → linear light.
fn linear_table() -> [f64; 256] {
    std::array::from_fn(|i| {
        let c = i as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// One floor pixel near a contact point: its squared distance to the nearest contact, its
/// luminance over that contact's open floor, and its shot.
struct Sample {
    d2: f64,
    y: f64,
    shot: usize,
}

/// The least-squares density for radius `r` (closed form, clamped to 0…1) and the sum of squared
/// residuals of `1 − density · g(d)` over `samples`.
fn fit_at(samples: &[Sample], r: f64) -> (f64, f64) {
    let k = 1.0 / (2.0 * r * r);
    let (mut eg, mut gg, mut ee) = (0.0, 0.0, 0.0);
    for s in samples {
        let g = (-s.d2 * k).exp();
        let e = 1.0 - s.y;
        eg += e * g;
        gg += g * g;
        ee += e * e;
    }
    let density = if gg > 0.0 {
        (eg / gg).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (density, ee - 2.0 * density * eg + density * density * gg)
}

/// MC-SR5 "Calibrate contact shadow", MC-SR10 §5: one `(radius, density)` for the floor around
/// the contact points of every shot (`contact_points` of each Subject mask: the lowest point of each
/// bottom segment). The floor's own level at a contact is the median linear luminance of the open
/// floor `3 … 4 × RADIUS_MAX_PX` from it; every floor pixel nearer than `3 × RADIUS_MAX_PX` to a
/// contact (the nearest one) is a sample `luminance / level`, with `d` measured from the pixel's
/// centre as the renderer does. The radius (analysis pixels) is searched from `RADIUS_MIN_PX` to
/// `RADIUS_MAX_PX` in 0.5 px steps, then ± 0.5 px in 0.05 px steps; the density is the closed-form
/// least-squares value at each radius. `fit` holds the contacts used and the RMS overall and per
/// shot (in input order).
pub fn fit_contact_shadow(shots: &[(AnalysisRendition, Mask)]) -> ContactShadow {
    let lut = linear_table();
    let (near, far) = (3.0 * RADIUS_MAX_PX, 4.0 * RADIUS_MAX_PX);
    let mut samples = Vec::new();
    let mut contacts_used = 0u32;
    for (shot, (image, mask)) in shots.iter().enumerate() {
        if !sized(image, mask) {
            continue;
        }
        let (w, h) = (image.width as usize, image.height as usize);
        let luminance = |i: usize| {
            let p = &image.pixels[i * 4..i * 4 + 3];
            0.2126 * lut[p[0] as usize] + 0.7152 * lut[p[1] as usize] + 0.0722 * lut[p[2] as usize]
        };
        let contacts = contact_points(mask);
        let distance2 = |x: usize, y: usize, c: &[f64; 2]| {
            let (dx, dy) = (x as f64 + 0.5 - c[0], y as f64 + 0.5 - c[1]);
            dx * dx + dy * dy
        };
        let levels: Vec<Option<f64>> = contacts
            .iter()
            .map(|c| {
                let (xa, xb) = (
                    (c[0] - far).floor().max(0.0) as usize,
                    ((c[0] + far).ceil().max(0.0) as usize).min(w),
                );
                let (ya, yb) = (
                    (c[1] - far).floor().max(0.0) as usize,
                    ((c[1] + far).ceil().max(0.0) as usize).min(h),
                );
                let mut ring = Vec::new();
                for y in ya..yb {
                    for x in xa..xb {
                        let d2 = distance2(x, y, c);
                        if mask.pixels[y * w + x] == 0 && d2 >= near * near && d2 < far * far {
                            ring.push(luminance(y * w + x));
                        }
                    }
                }
                ring.sort_by(f64::total_cmp);
                (ring.len() >= 16)
                    .then(|| quantile(&ring, 0.5))
                    .filter(|l| *l > 0.0)
            })
            .collect();
        contacts_used += levels.iter().filter(|l| l.is_some()).count() as u32;
        for y in 0..h {
            for x in 0..w {
                if mask.pixels[y * w + x] != 0 {
                    continue;
                }
                let nearest = contacts
                    .iter()
                    .enumerate()
                    .map(|(k, c)| (distance2(x, y, c), k))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((d2, k)) = nearest
                    && d2 < near * near
                    && let Some(level) = levels[k]
                {
                    samples.push(Sample {
                        d2,
                        y: luminance(y * w + x) / level,
                        shot,
                    });
                }
            }
        }
    }
    let mut per_photo_rms = vec![0.0; shots.len()];
    if samples.is_empty() {
        return ContactShadow {
            fit: Some(ShadowFit {
                contacts: contacts_used,
                rms: 0.0,
                per_photo_rms,
            }),
            ..ContactShadow::default()
        };
    }
    let search = |from: f64, to: f64, step: f64, best: &mut (f64, f64, f64)| {
        let mut r = from;
        while r <= to + 1e-9 {
            if r >= RADIUS_MIN_PX {
                let (density, sse) = fit_at(&samples, r);
                if sse < best.2 {
                    *best = (r, density, sse);
                }
            }
            r += step;
        }
    };
    let mut best = (RADIUS_MIN_PX, 0.0, f64::INFINITY);
    search(RADIUS_MIN_PX, RADIUS_MAX_PX, 0.5, &mut best);
    let coarse = best.0;
    search(
        (coarse - 0.5).max(RADIUS_MIN_PX),
        (coarse + 0.5).min(RADIUS_MAX_PX),
        0.05,
        &mut best,
    );
    let (radius, density, sse) = best;
    let k = 1.0 / (2.0 * radius * radius);
    let mut counts = vec![0usize; shots.len()];
    for s in &samples {
        let residual = 1.0 - s.y - density * (-s.d2 * k).exp();
        per_photo_rms[s.shot] += residual * residual;
        counts[s.shot] += 1;
    }
    for (sum, n) in per_photo_rms.iter_mut().zip(counts) {
        *sum = if n == 0 {
            0.0
        } else {
            (*sum / n as f64).sqrt()
        };
    }
    ContactShadow {
        density,
        radius_px: radius,
        points: Vec::new(),
        fit: Some(ShadowFit {
            contacts: contacts_used,
            rms: (sse.max(0.0) / samples.len() as f64).sqrt(),
            per_photo_rms,
        }),
    }
}

/// Per channel, how many pixels of `region` hold each byte value.
fn histograms(image: &AnalysisRendition, region: &Region) -> ([[u64; 256]; 3], u64) {
    let mut out = [[0u64; 256]; 3];
    let mut n = 0;
    let (w, h) = (image.width, image.height);
    if image.pixels.len() != w as usize * h as usize * 4 {
        return (out, 0);
    }
    for run in &region.runs {
        if run[0] >= h {
            continue;
        }
        for x in run[1]..run[2].min(w) {
            let at = ((run[0] * w + x) * 4) as usize;
            for c in 0..3 {
                out[c][image.pixels[at + c] as usize] += 1;
            }
            n += 1;
        }
    }
    (out, n)
}

/// The lower median of values whose counts are `counts` (`values[i]` has `counts[i]`).
fn weighted_median(mut pairs: Vec<(f64, u64)>, n: u64) -> f64 {
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let target = n.saturating_sub(1) / 2;
    let mut seen = 0;
    for (value, count) in pairs {
        seen += count;
        if seen > target {
            return value;
        }
    }
    0.0
}

/// MC-SR5 "Reference white" (N14): the median linear colour, per channel, of `set_region` on the
/// wide plate's analysis rendition (`[0, 0, 0]` for an empty region).
pub fn measure_white(wide_plate_rendition: &AnalysisRendition, set_region: &Region) -> [f64; 3] {
    let lut = linear_table();
    let (hist, n) = histograms(wide_plate_rendition, set_region);
    std::array::from_fn(|c| {
        weighted_median(
            hist[c]
                .iter()
                .enumerate()
                .map(|(byte, &count)| (lut[byte], count))
                .collect(),
            n,
        )
    })
}

/// The per-channel median absolute deviation of `set_region`'s linear colour from `white` (the
/// `calibration.white` line's spread).
pub fn white_spread(image: &AnalysisRendition, set_region: &Region, white: [f64; 3]) -> [f64; 3] {
    let lut = linear_table();
    let (hist, n) = histograms(image, set_region);
    std::array::from_fn(|c| {
        weighted_median(
            hist[c]
                .iter()
                .enumerate()
                .map(|(byte, &count)| ((lut[byte] - white[c]).abs(), count))
                .collect(),
            n,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small deterministic noise source, uniform in `[-1, 1)`.
    struct Noise(u64);
    impl Noise {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.0 >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
        }
    }

    fn hsv_bytes(hue: f64, saturation: f64, value: f64) -> [u8; 3] {
        let c = value * saturation;
        let h = degrees(hue) / 60.0;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = value - c;
        [r, g, b].map(|v| ((v + m) * 255.0).round() as u8)
    }

    fn to_srgb_byte(linear: f64) -> u8 {
        let v = linear.clamp(0.0, 1.0);
        let e = if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (e * 255.0).round() as u8
    }

    fn band_contains(c: &ColourParams, hue: f64) -> bool {
        if c.hue_from <= c.hue_to {
            (c.hue_from..=c.hue_to).contains(&hue)
        } else {
            hue >= c.hue_from || hue <= c.hue_to
        }
    }

    /// SC7·C1(a) (10L MC-SR5, SRS3): a drawn roller of hue 280° (± 4° noise), 120 px high and
    /// 50 px wide at analysis size, alone on a grey floor → the band holds 276°…284° and is no
    /// wider than 20°; the pixel height is 120 ± 2; the outline's bounding box is the roller's
    /// (50 × 120, its base at 0).
    #[test]
    fn mc_sr5_c1a_a_drawn_roller_gives_its_band_height_and_outline() {
        let (w, h) = (300u32, 200u32);
        let inside = |x: u32, y: u32| (120..170).contains(&x) && (40..160).contains(&y);
        let mut noise = Noise(7);
        let mut pixels = Vec::new();
        let mut mask = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let rgb = if inside(x, y) {
                    hsv_bytes(280.0 + 4.0 * noise.next(), 0.7, 0.7)
                } else {
                    [128, 128, 128]
                };
                pixels.extend([rgb[0], rgb[1], rgb[2], 255]);
                mask.push(if inside(x, y) { 255 } else { 0 });
            }
        }
        let image = AnalysisRendition {
            width: w,
            height: h,
            pixels,
        };
        let mask = Mask {
            width: w,
            height: h,
            pixels: mask,
        };
        let m = measure_roller(&image, &mask);
        let colour = m.colour.expect("a coloured roller has a band");
        assert!(
            band_contains(&colour, 276.0) && band_contains(&colour, 284.0),
            "{colour:?}"
        );
        let width = (colour.hue_to - colour.hue_from).rem_euclid(360.0);
        assert!(width <= 20.0, "band {width}° wide: {colour:?}");
        assert!(
            band_contains(&colour, m.hue_centre) && (m.hue_centre - 280.0).abs() < 1.5,
            "{}",
            m.hue_centre
        );
        assert!(m.height_px.abs_diff(120) <= 2, "height {}", m.height_px);
        assert_eq!(m.mask_px, 50 * 120);
        assert_eq!(m.touches_edge, None);
        let xs = m.outline.iter().map(|p| p[0]);
        let ys = m.outline.iter().map(|p| p[1]);
        let (x0, x1) = (
            xs.clone().fold(f64::MAX, f64::min),
            xs.fold(f64::MIN, f64::max),
        );
        let (y0, y1) = (
            ys.clone().fold(f64::MAX, f64::min),
            ys.fold(f64::MIN, f64::max),
        );
        assert_eq!(
            (x0, x1, y0, y1),
            (-25.0, 25.0, -120.0, 0.0),
            "{:?}",
            m.outline
        );
    }

    /// Three roller-free shots: a 600 × 400 floor of linear 0.6 with a table whose legs stand at
    /// `legs` (x of each 20 px leg) on row 300, the floor darkened by `1 − 0.3 · g(d)`, radius
    /// 12 px, around each contact point.
    fn shadowed_shot(legs: [u32; 2], top: (u32, u32)) -> (AnalysisRendition, Mask) {
        let (w, h) = (600u32, 400u32);
        let piece = |x: u32, y: u32| {
            ((legs[0]..legs[1] + 20).contains(&x) && (top.0..top.1).contains(&y))
                || legs
                    .iter()
                    .any(|&l| (l..l + 20).contains(&x) && (top.1..300).contains(&y))
        };
        let mask = Mask {
            width: w,
            height: h,
            pixels: (0..h)
                .flat_map(|y| (0..w).map(move |x| if piece(x, y) { 255 } else { 0 }))
                .collect(),
        };
        let contacts = contact_points(&mask);
        assert_eq!(contacts.len(), 2, "{contacts:?}");
        let mut pixels = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let byte = if piece(x, y) {
                    60
                } else {
                    let factor: f64 = contacts
                        .iter()
                        .map(|c| {
                            let (dx, dy) = (f64::from(x) + 0.5 - c[0], f64::from(y) + 0.5 - c[1]);
                            1.0 - 0.3 * (-(dx * dx + dy * dy) / (2.0 * 12.0 * 12.0)).exp()
                        })
                        .product();
                    to_srgb_byte(0.6 * factor)
                };
                pixels.extend([byte, byte, byte, 255]);
            }
        }
        (
            AnalysisRendition {
                width: w,
                height: h,
                pixels,
            },
            mask,
        )
    }

    /// SC7·C2(a) (10L MC-SR5, MC-SR10 §5): three synthetic shots whose floor is darkened by
    /// `1 − 0.3 · g(d)` with radius 12 px around each foot → density 0.3 ± 0.02, radius 12 ± 1 px.
    #[test]
    fn mc_sr5_c2a_the_fit_recovers_radius_and_density() {
        let shots = [
            shadowed_shot([140, 440], (150, 220)),
            shadowed_shot([160, 420], (120, 200)),
            shadowed_shot([180, 400], (170, 240)),
        ];
        let fitted = fit_contact_shadow(&shots);
        assert!((fitted.density - 0.3).abs() <= 0.02, "{fitted:?}");
        assert!((fitted.radius_px - 12.0).abs() <= 1.0, "{fitted:?}");
        let fit = fitted.fit.expect("the fit's residual");
        assert_eq!(fit.contacts, 6);
        assert_eq!(fit.per_photo_rms.len(), 3);
    }

    /// SC7·C3(a) (10L MC-SR5, N14): a wide plate whose set region is linear (0.82, 0.80, 0.78)
    /// with ± 2 levels of noise, a dark stand outside it → the measured white is within 1 % per
    /// channel.
    #[test]
    fn mc_sr5_c3a_the_white_is_the_set_regions_median_colour() {
        let (w, h) = (400u32, 300u32);
        let region = Region::rect(w, h, 40, 100, 360, 290);
        let target = [0.82, 0.80, 0.78];
        let mut noise = Noise(11);
        let mut pixels = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let rgb: [u8; 3] = if region.contains(x, y) {
                    target.map(|v| {
                        (i32::from(to_srgb_byte(v)) + (noise.next() * 2.5).round() as i32)
                            .clamp(0, 255) as u8
                    })
                } else {
                    [20, 20, 20]
                };
                pixels.extend([rgb[0], rgb[1], rgb[2], 255]);
            }
        }
        let image = AnalysisRendition {
            width: w,
            height: h,
            pixels,
        };
        let white = measure_white(&image, &region);
        for c in 0..3 {
            assert!(
                (white[c] / target[c] - 1.0).abs() <= 0.01,
                "channel {c}: {white:?}"
            );
        }
    }
}
