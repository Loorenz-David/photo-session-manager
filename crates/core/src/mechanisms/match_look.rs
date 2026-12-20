//! MC-ND17 (book `10M`; R-N9): Match to reference. A look's `matched` transform is fitted from
//! its reference photo rendered with the look without `matched` (`X`) and the approved rendering
//! the person chooses (`Y`), both sRGB-encoded in 0…1 and resized to [`MATCH_LONG_EDGE`] px on the
//! long edge. Per output channel ten terms `1, r, g, b, r², g², b², rg, rb, gb`, by least squares
//! over the pixels whose 3 × 3 neighbourhood varies by at most [`FLAT_LIMIT`] in every channel
//! (edges and small misalignments left out). Stored as 30 numbers, channel-major
//! `[R: 1,r,g,b,r²,g²,b²,rg,rb,gb][G: …][B: …]` (master plan §4.3). Deterministic: no model runs.
use crate::{Error, Result};

/// The R1 method's size: both pictures are compared at 384 px on the long edge.
pub const MATCH_LONG_EDGE: u32 = 384;
/// A pixel is used when its 3 × 3 neighbourhood varies by at most this much in every channel.
pub const FLAT_LIMIT: f64 = 0.1;
/// The ten terms of one channel.
pub const TERMS: usize = 10;
/// MC-ND17 §1: the two frames' proportions differ by at most 1 %.
pub const FRAME_TOLERANCE: f64 = 0.01;

/// An RGB picture, sRGB-encoded values in 0…1, row-major, three values a pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct RgbImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<f64>,
}

impl RgbImage {
    fn at(&self, x: u32, y: u32) -> [f64; 3] {
        let i = (y as usize * self.width as usize + x as usize) * 3;
        [self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]]
    }

    fn checked(&self) -> Result<()> {
        if self.width == 0
            || self.height == 0
            || self.pixels.len() != self.width as usize * self.height as usize * 3
        {
            return Err(Error::InvalidData(
                "picture pixels do not match its size".into(),
            ));
        }
        Ok(())
    }
}

/// The engine's finished pixels (sRGB-encoded RGBA, 8 or 16 bit) as 0…1 RGB.
pub fn rgb_of(finished: &crate::domain::develop::Finished) -> Result<RgbImage> {
    use crate::domain::develop::FinishedPixels;
    let pixels: Vec<f64> = match &finished.pixels {
        FinishedPixels::Rgba8(values) => values
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]].map(|v| f64::from(v) / 255.0))
            .collect(),
        FinishedPixels::Rgba16(values) => values
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]].map(|v| f64::from(v) / 65535.0))
            .collect(),
    };
    let image = RgbImage {
        width: finished.width,
        height: finished.height,
        pixels,
    };
    image.checked()?;
    Ok(image)
}

/// The fitted transform: 30 numbers, channel-major (MC-ND17 §2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matched(pub [f64; 3 * TERMS]);

impl Matched {
    pub fn to_vec(&self) -> Vec<f64> {
        self.0.to_vec()
    }

    /// The stored form back; any length but 30, or a number that is not finite, is refused.
    pub fn from_slice(values: &[f64]) -> Result<Self> {
        let array: [f64; 3 * TERMS] = values
            .try_into()
            .map_err(|_| Error::InvalidData(format!("matched has {} numbers", values.len())))?;
        if array.iter().any(|v| !v.is_finite()) {
            return Err(Error::InvalidData("non-finite matched coefficient".into()));
        }
        Ok(Self(array))
    }
}

fn terms([r, g, b]: [f64; 3]) -> [f64; TERMS] {
    [1.0, r, g, b, r * r, g * g, b * b, r * g, r * b, g * b]
}

/// MC-ND17 §3: one pixel through the transform, each channel clamped to 0…1.
pub fn apply_matched(pixel: [f64; 3], matched: &Matched) -> [f64; 3] {
    let t = terms(pixel);
    let mut out = [0.0; 3];
    for (channel, value) in out.iter_mut().enumerate() {
        let c = &matched.0[channel * TERMS..(channel + 1) * TERMS];
        *value = c
            .iter()
            .zip(t.iter())
            .map(|(a, b)| a * b)
            .sum::<f64>()
            .clamp(0.0, 1.0);
    }
    out
}

/// MC-ND17 §2's neighbourhood rule: every channel of the 3 × 3 neighbourhood within
/// [`FLAT_LIMIT`]. Border pixels (no full neighbourhood) are never flat.
fn flat(image: &RgbImage, x: u32, y: u32) -> bool {
    if x == 0 || y == 0 || x + 1 >= image.width || y + 1 >= image.height {
        return false;
    }
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for ny in y - 1..=y + 1 {
        for nx in x - 1..=x + 1 {
            for (c, v) in image.at(nx, ny).into_iter().enumerate() {
                low[c] = low[c].min(v);
                high[c] = high[c].max(v);
            }
        }
    }
    (0..3).all(|c| high[c] - low[c] <= FLAT_LIMIT)
}

/// MC-ND17 §2: least squares of `Y` on the ten terms of `X`, per output channel, over the pixels
/// flat in both pictures (an edge that moved between the two is left out on both sides). `X` and
/// `Y` must have the same size. Fewer than 30 usable pixels, or terms the pixels cannot tell
/// apart, is `InvalidData`: no fit.
pub fn fit_matched(x: &RgbImage, y: &RgbImage) -> Result<Matched> {
    x.checked()?;
    y.checked()?;
    if (x.width, x.height) != (y.width, y.height) {
        return Err(Error::InvalidData("the two pictures differ in size".into()));
    }
    let mut normal = [[0.0f64; TERMS]; TERMS];
    let mut rhs = [[0.0f64; TERMS]; 3];
    let mut used = 0usize;
    for py in 0..x.height {
        for px in 0..x.width {
            if !flat(x, px, py) || !flat(y, px, py) {
                continue;
            }
            used += 1;
            let t = terms(x.at(px, py));
            let target = y.at(px, py);
            for i in 0..TERMS {
                for j in i..TERMS {
                    normal[i][j] += t[i] * t[j];
                }
                for c in 0..3 {
                    rhs[c][i] += t[i] * target[c];
                }
            }
        }
    }
    if used < 3 * TERMS {
        return Err(Error::InvalidData(format!(
            "only {used} usable pixels for the fit (at least {} needed)",
            3 * TERMS
        )));
    }
    for i in 1..TERMS {
        let (upper, lower) = normal.split_at_mut(i);
        for (j, row) in upper.iter().enumerate() {
            lower[0][j] = row[i];
        }
    }
    let mut out = [0.0; 3 * TERMS];
    for c in 0..3 {
        let solved = solve(normal, rhs[c])?;
        out[c * TERMS..(c + 1) * TERMS].copy_from_slice(&solved);
    }
    Matched::from_slice(&out)
}

/// Gaussian elimination with partial pivoting in `f64` (master plan delegated choice: no new
/// dependency). A pivot this small relative to the matrix means the terms are not independent.
fn solve(mut a: [[f64; TERMS]; TERMS], mut b: [f64; TERMS]) -> Result<[f64; TERMS]> {
    let scale = a
        .iter()
        .flatten()
        .fold(0.0f64, |m, v| m.max(v.abs()))
        .max(f64::MIN_POSITIVE);
    for col in 0..TERMS {
        let pivot = (col..TERMS)
            .max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))
            .unwrap_or(col);
        if a[pivot][col].abs() <= scale * 1e-14 {
            return Err(Error::InvalidData(
                "the picture's colours cannot be told apart for a fit".into(),
            ));
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        let (head, tail) = a.split_at_mut(col + 1);
        let pivot_row = &head[col];
        for (offset, target) in tail.iter_mut().enumerate() {
            let factor = target[col] / pivot_row[col];
            if factor == 0.0 {
                continue;
            }
            for (cell, p) in target[col..].iter_mut().zip(&pivot_row[col..]) {
                *cell -= factor * p;
            }
            b[col + 1 + offset] -= factor * b[col];
        }
    }
    let mut x = [0.0; TERMS];
    for row in (0..TERMS).rev() {
        let sum: f64 = (row + 1..TERMS).map(|k| a[row][k] * x[k]).sum();
        x[row] = (b[row] - sum) / a[row][row];
    }
    Ok(x)
}

/// MC-ND17 §1: whether two frames are of the same photo, by their proportion (within 1 %).
pub fn same_frame(a: (u32, u32), b: (u32, u32)) -> bool {
    if a.0 == 0 || a.1 == 0 || b.0 == 0 || b.1 == 0 {
        return false;
    }
    let pa = f64::from(a.0) / f64::from(a.1);
    let pb = f64::from(b.0) / f64::from(b.1);
    (pa - pb).abs() <= FRAME_TOLERANCE * pa
}

/// The size of `(width, height)` at [`MATCH_LONG_EDGE`] on the long edge (each side rounded,
/// at least 1).
pub fn match_size(width: u32, height: u32) -> (u32, u32) {
    let long = width.max(height).max(1) as f64;
    let side = |s: u32| ((f64::from(s) * f64::from(MATCH_LONG_EDGE) / long).round() as u32).max(1);
    (side(width), side(height))
}

/// Area-weighted resampling to `(width, height)` (each output pixel the mean of the input area it
/// covers), separable: rows, then columns.
pub fn resize(image: &RgbImage, width: u32, height: u32) -> Result<RgbImage> {
    image.checked()?;
    if width == 0 || height == 0 {
        return Err(Error::InvalidData("resize to an empty picture".into()));
    }
    let rows = resample_axis(image, width, true);
    let out = resample_axis(&rows, height, false);
    Ok(out)
}

/// One axis of [`resize`]: `horizontal` resamples each row to `size` columns, else each column to
/// `size` rows.
fn resample_axis(image: &RgbImage, size: u32, horizontal: bool) -> RgbImage {
    let (src_len, lines) = if horizontal {
        (image.width, image.height)
    } else {
        (image.height, image.width)
    };
    let ratio = f64::from(src_len) / f64::from(size);
    // Per output index: the source indices it covers and their weights.
    let spans: Vec<Vec<(u32, f64)>> = (0..size)
        .map(|o| {
            let start = f64::from(o) * ratio;
            let end = start + ratio;
            let mut span = Vec::new();
            let mut s = start.floor() as u32;
            while f64::from(s) < end && s < src_len {
                let overlap = (end.min(f64::from(s) + 1.0) - start.max(f64::from(s))).max(0.0);
                if overlap > 0.0 {
                    span.push((s, overlap / ratio));
                }
                s += 1;
            }
            span
        })
        .collect();
    let (w, h) = if horizontal {
        (size, image.height)
    } else {
        (image.width, size)
    };
    let mut pixels = vec![0.0; w as usize * h as usize * 3];
    for line in 0..lines {
        for (o, span) in spans.iter().enumerate() {
            let mut acc = [0.0; 3];
            for &(s, weight) in span {
                let (sx, sy) = if horizontal { (s, line) } else { (line, s) };
                for (c, v) in image.at(sx, sy).into_iter().enumerate() {
                    acc[c] += v * weight;
                }
            }
            let (ox, oy) = if horizontal {
                (o as u32, line)
            } else {
                (line, o as u32)
            };
            let i = (oy as usize * w as usize + ox as usize) * 3;
            pixels[i..i + 3].copy_from_slice(&acc);
        }
    }
    RgbImage {
        width: w,
        height: h,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A known transform: small terms around the identity (channel-major).
    fn known() -> Matched {
        let mut m = [0.0; 30];
        let rows: [[f64; 10]; 3] = [
            [0.02, 0.9, 0.05, -0.03, 0.04, -0.02, 0.01, 0.03, -0.01, 0.02],
            [
                -0.01, 0.04, 0.85, 0.06, -0.03, 0.05, -0.02, 0.01, 0.02, -0.04,
            ],
            [
                0.03, -0.02, 0.07, 0.88, 0.01, -0.03, 0.04, -0.02, 0.03, 0.01,
            ],
        ];
        for (c, row) in rows.iter().enumerate() {
            m[c * 10..(c + 1) * 10].copy_from_slice(row);
        }
        Matched(m)
    }

    /// The polynomial without the clamp (the fit is on the raw values).
    fn poly(pixel: [f64; 3], m: &Matched) -> [f64; 3] {
        let t = terms(pixel);
        let mut out = [0.0; 3];
        for (c, v) in out.iter_mut().enumerate() {
            *v = (0..10).map(|k| m.0[c * 10 + k] * t[k]).sum();
        }
        out
    }

    /// A 384 × 288 picture with smooth gradients in all three channels; `edge` lifts every
    /// channel by 0.3 from that column on.
    fn gradients(edge: Option<u32>) -> RgbImage {
        let (w, h) = (384u32, 288u32);
        let mut pixels = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let lift = if edge.is_some_and(|e| x >= e) {
                    0.3
                } else {
                    0.0
                };
                let r = 0.05 + 0.6 * f64::from(x) / f64::from(w - 1);
                let g = 0.05 + 0.6 * f64::from(y) / f64::from(h - 1);
                let b = 0.5 + 0.3 * (f64::from(x) / 40.0 + f64::from(y) / 30.0).sin();
                pixels.extend([r * 0.7 + lift, g * 0.7 + lift, b * 0.7 + lift]);
            }
        }
        RgbImage {
            width: w,
            height: h,
            pixels,
        }
    }

    fn mapped(image: &RgbImage, m: &Matched) -> RgbImage {
        RgbImage {
            pixels: image
                .pixels
                .chunks(3)
                .flat_map(|p| poly([p[0], p[1], p[2]], m))
                .collect(),
            ..image.clone()
        }
    }

    #[test]
    fn ne10_c4a_mc_nd17_a_known_polynomial_is_fitted_back() {
        let m = known();
        let x = gradients(None);
        let y = mapped(&x, &m);
        let fitted = fit_matched(&x, &y).unwrap();
        for (k, (got, want)) in fitted.0.iter().zip(m.0.iter()).enumerate() {
            assert!(
                (got - want).abs() <= 1e-6,
                "coefficient {k}: {got} vs {want}"
            );
        }
    }

    #[test]
    fn ne10_c4b_mc_nd17_an_edge_moved_by_two_pixels_is_left_out() {
        let m = known();
        let x = gradients(Some(200));
        // `Y` is the transform of the same scene whose edge sits 2 px further right.
        let y = mapped(&gradients(Some(202)), &m);
        let fitted = fit_matched(&x, &y).unwrap();
        for (k, (got, want)) in fitted.0.iter().zip(m.0.iter()).enumerate() {
            assert!(
                (got - want).abs() <= 1e-4,
                "coefficient {k}: {got} vs {want}"
            );
        }
    }

    #[test]
    fn ne10_c4c_mc_nd17_fewer_than_thirty_usable_pixels_is_refused() {
        // A one-pixel checkerboard: every neighbourhood holds a 0 and a 1 (all edges).
        let (w, h) = (64u32, 48u32);
        let pixels = (0..h)
            .flat_map(|y| (0..w).flat_map(move |x| [f64::from((x + y) % 2); 3]))
            .collect();
        let x = RgbImage {
            width: w,
            height: h,
            pixels,
        };
        let error = fit_matched(&x, &x).unwrap_err();
        assert_eq!(error.code(), "invalid_data");
    }

    #[test]
    fn mc_nd17_apply_matched_evaluates_the_terms_and_clamps() {
        let m = known();
        let p = [0.4, 0.5, 0.6];
        let want = poly(p, &m);
        let got = apply_matched(p, &m);
        for c in 0..3 {
            assert!((got[c] - want[c].clamp(0.0, 1.0)).abs() < 1e-12);
        }
        let mut lift = [0.0; 30];
        lift[0] = 2.0;
        assert_eq!(apply_matched(p, &Matched(lift)), [1.0, 0.0, 0.0]);
    }
}
