//! MC-ND16 §A (book `10M`): the camera baseline from one ColorChecker Classic shot.
//!
//! - **Corners** (§A.1, NE18 projection L4): the four outer corners of the 24-patch area (the
//!   outer corner of patch 1, 6, 24 and 19, never the card's edges), in the order the person
//!   places them as seen: patch 1 "dark skin", patch 6, patch 24, patch 19 "white". Patch `n`
//!   (1-based) sits in row `(n − 1) / 6`, column `(n − 1) % 6` of the chart's own 4 × 6 grid;
//!   the chart's `(u, v)` is the bilinear interpolation of the corners (`u` from patch 1 towards
//!   patch 6, `v` from patch 1 towards patch 19).
//! - **Sampling** (§A.2, L5): per channel the median (lower middle for an even count) of the
//!   pixels whose centre lies in the cell's bilinear `(u, v) ∈ [0.3, 0.7]²`; alpha is ignored;
//!   both `LinearPixels` kinds are read; values are never clipped (N3: patch 18 is outside sRGB).
//! - **Reference** (§A.3, L7): [`REFERENCE_LAB_D50`] adapted D50 → D65 with Bradford and
//!   converted to linear sRGB; D50 = (0.96422, 1, 0.82521), D65 = (0.95047, 1, 1.08883), the
//!   sRGB matrix of IEC 61966-2-1 (its primaries and the D65 white above).
//! - **Fit** (§A.4, L6, L16): `scale = Y(ref₂₂) / Y(sample₂₂)` with
//!   `Y = 0.2126 r + 0.7152 g + 0.0722 b`; then per output row the least squares over the 24
//!   patches with the row constrained to sum to 1 (the third column eliminated), in `f64`.
//! - **Evaluation** (§A.5, L7): corrected = `M · (scale · sample)` → XYZ D65 → Bradford → D50 →
//!   Lab, compared with [`REFERENCE_LAB_D50`] by CIEDE2000 (`kL = kC = kH = 1`).
use crate::{
    Error, Result,
    domain::develop::{LinearFrame, LinearPixels},
    mechanisms::perspective::{Matrix, Point, inverse},
};

/// The chart editions a reference exists for (the card's choice; MC-ND16 §A.3).
pub const CHART_EDITIONS: &[&str] = &["2014"];
/// The default edition: the formulation sold since November 2014.
pub const DEFAULT_CHART_EDITION: &str = "2014";

/// ColorChecker Classic 24, formulation sold since November 2014: the chart maker's L*a*b* (D50)
/// in patch order. Copied from `docs/intention/evidence/native_develop_r0_r1.md` §ColorChecker
/// reference (X-Rite, `ColorChecker24_After_Nov2014.txt`, measured 2015-04-28; fetched
/// 2026-12-20 from the Internet Archive; cross-checked with colour-science). Generated from the
/// evidence table, never typed from memory (rule 17).
pub const REFERENCE_LAB_D50: [[f64; 3]; 24] = [
    [37.54, 14.37, 14.92],   // 1 dark skin (A1)
    [64.66, 19.27, 17.5],    // 2 light skin (B1)
    [49.32, -3.82, -22.54],  // 3 blue sky (C1)
    [43.46, -12.74, 22.72],  // 4 foliage (D1)
    [54.94, 9.61, -24.79],   // 5 blue flower (E1)
    [70.48, -32.26, -0.37],  // 6 bluish green (F1)
    [62.73, 35.83, 56.5],    // 7 orange (A2)
    [39.43, 10.75, -45.17],  // 8 purplish blue (B2)
    [50.57, 48.64, 16.67],   // 9 moderate red (C2)
    [30.1, 22.54, -20.87],   // 10 purple (D2)
    [71.77, -24.13, 58.19],  // 11 yellow green (E2)
    [71.51, 18.24, 67.37],   // 12 orange yellow (F2)
    [28.37, 15.42, -49.8],   // 13 blue (A3)
    [54.38, -39.72, 32.27],  // 14 green (B3)
    [42.43, 51.05, 28.62],   // 15 red (C3)
    [81.8, 2.67, 80.41],     // 16 yellow (D3)
    [50.63, 51.28, -14.12],  // 17 magenta (E3)
    [49.57, -29.71, -28.32], // 18 cyan (F3)
    [95.19, -1.03, 2.93],    // 19 white 9.5 (.05 D) (A4)
    [81.29, -0.57, 0.44],    // 20 neutral 8 (.23 D) (B4)
    [66.89, -0.75, -0.06],   // 21 neutral 6.5 (.44 D) (C4)
    [50.76, -0.13, 0.14],    // 22 neutral 5 (.70 D) (D4)
    [35.63, -0.46, -0.48],   // 23 neutral 3.5 (1.05 D) (E4)
    [20.64, 0.07, -0.46],    // 24 black 2 (1.5 D) (F4)
];

/// The D50 white (ICC), the reference's illuminant.
pub const D50: [f64; 3] = [0.96422, 1.0, 0.82521];
/// The D65 white, sRGB's.
pub const D65: [f64; 3] = [0.95047, 1.0, 1.08883];
/// The Bradford cone response matrix.
const BRADFORD: Matrix = [
    [0.8951, 0.2664, -0.1614],
    [-0.7502, 1.7135, 0.0367],
    [0.0389, -0.0685, 1.0296],
];
/// IEC 61966-2-1 primaries (x, y): red, green, blue.
const SRGB_PRIMARIES: [[f64; 2]; 3] = [[0.64, 0.33], [0.30, 0.60], [0.15, 0.06]];
/// Patch 22 (neutral 5), the exposure anchor (§A.4).
const ANCHOR: usize = 21;
/// The sampling window inside each cell (§A.2: the central 40 % × 40 %).
const WINDOW: (f64, f64) = (0.3, 0.7);

fn mul(m: &Matrix, v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn matmul(a: &Matrix, b: &Matrix) -> Matrix {
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn invert(m: &Matrix) -> Matrix {
    inverse(*m).expect("a colour matrix of this module is invertible")
}

/// Linear sRGB → XYZ (D65), from the IEC 61966-2-1 primaries and the D65 white.
fn srgb_to_xyz() -> Matrix {
    let xyz = |[x, y]: [f64; 2]| [x / y, 1.0, (1.0 - x - y) / y];
    let p = SRGB_PRIMARIES.map(xyz);
    let columns: Matrix = [
        [p[0][0], p[1][0], p[2][0]],
        [p[0][1], p[1][1], p[2][1]],
        [p[0][2], p[1][2], p[2][2]],
    ];
    let s = mul(&invert(&columns), D65);
    let mut m = columns;
    for row in &mut m {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell *= s[j];
        }
    }
    m
}

/// Bradford adaptation from the `from` white to the `to` white.
fn bradford(from: [f64; 3], to: [f64; 3]) -> Matrix {
    let a = mul(&BRADFORD, from);
    let b = mul(&BRADFORD, to);
    let gain: Matrix = [
        [b[0] / a[0], 0.0, 0.0],
        [0.0, b[1] / a[1], 0.0],
        [0.0, 0.0, b[2] / a[2]],
    ];
    matmul(&invert(&BRADFORD), &matmul(&gain, &BRADFORD))
}

const DELTA: f64 = 6.0 / 29.0;

fn lab_f(t: f64) -> f64 {
    if t > DELTA * DELTA * DELTA {
        t.cbrt()
    } else {
        t / (3.0 * DELTA * DELTA) + 4.0 / 29.0
    }
}

fn lab_f_inverse(f: f64) -> f64 {
    if f > DELTA {
        f * f * f
    } else {
        3.0 * DELTA * DELTA * (f - 4.0 / 29.0)
    }
}

/// CIE L*a*b* (D50) → linear sRGB (D65), through Bradford.
fn lab_d50_to_linear_srgb(lab: [f64; 3]) -> [f64; 3] {
    let fy = (lab[0] + 16.0) / 116.0;
    let fx = fy + lab[1] / 500.0;
    let fz = fy - lab[2] / 200.0;
    let xyz50 = [
        D50[0] * lab_f_inverse(fx),
        D50[1] * lab_f_inverse(fy),
        D50[2] * lab_f_inverse(fz),
    ];
    let xyz65 = mul(&bradford(D50, D65), xyz50);
    mul(&invert(&srgb_to_xyz()), xyz65)
}

/// Linear sRGB (D65) → CIE L*a*b* (D50): the exact inverse of [`lab_d50_to_linear_srgb`].
fn linear_srgb_to_lab_d50(rgb: [f64; 3]) -> [f64; 3] {
    let xyz65 = mul(&srgb_to_xyz(), rgb);
    let xyz50 = mul(&bradford(D65, D50), xyz65);
    let [fx, fy, fz] = [0, 1, 2].map(|i| lab_f(xyz50[i] / D50[i]));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// The luminance of a linear sRGB value (§A.4, L6).
pub fn luminance(rgb: [f64; 3]) -> f64 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

/// The chart's reference Lab (D50) for `edition`; `InvalidData` for an edition without one.
pub fn reference_lab(edition: &str) -> Result<[[f64; 3]; 24]> {
    match edition {
        "2014" => Ok(REFERENCE_LAB_D50),
        other => Err(Error::InvalidData(format!(
            "unknown chart edition {other:?}"
        ))),
    }
}

/// §A.3: the reference values of `edition` in linear sRGB (Lab D50 → Bradford → D65 → linear
/// sRGB). Values outside 0…1 are kept (patch 18).
pub fn reference_linear_srgb(edition: &str) -> Result<[[f64; 3]; 24]> {
    Ok(reference_lab(edition)?.map(lab_d50_to_linear_srgb))
}

/// The bilinear point of the chart at `(u, v)`.
fn bilinear(corners: &[Point; 4], u: f64, v: f64) -> Point {
    let [a, b, c, d] = corners;
    [0, 1].map(|i| {
        (1.0 - u) * (1.0 - v) * a[i] + u * (1.0 - v) * b[i] + u * v * c[i] + (1.0 - u) * v * d[i]
    })
}

/// §A.1: the 24 patch centres, patch 1 first: the bilinear interpolation of the four corners
/// (patch 1, 6, 24, 19's outer corners, in that order) at each cell's centre of the 4 × 6 grid.
/// Works in whatever units the corners are given in.
pub fn patch_centres(corners: [Point; 4]) -> [Point; 24] {
    std::array::from_fn(|n| {
        let (row, column) = (n / 6, n % 6);
        bilinear(
            &corners,
            (column as f64 + 0.5) / 6.0,
            (row as f64 + 0.5) / 4.0,
        )
    })
}

fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// The chart's `(u, v)` of point `p` (the inverse of the corners' bilinear interpolation), or
/// `None` when no solution exists. A point outside the chart gets coordinates outside 0…1.
pub fn chart_uv(corners: [Point; 4], p: Point) -> Option<Point> {
    let [a, b, c, d] = corners;
    let e = [b[0] - a[0], b[1] - a[1]];
    let f = [d[0] - a[0], d[1] - a[1]];
    let g = [a[0] - b[0] + c[0] - d[0], a[1] - b[1] + c[1] - d[1]];
    let h = [p[0] - a[0], p[1] - a[1]];
    let k2 = cross(g, f);
    let k1 = cross(e, f) + cross(h, g);
    let k0 = cross(h, e);
    let u_of = |v: f64| {
        let (dx, dy) = (e[0] + g[0] * v, e[1] + g[1] * v);
        if dx.abs() >= dy.abs() {
            (h[0] - f[0] * v) / dx
        } else {
            (h[1] - f[1] * v) / dy
        }
    };
    let candidates: Vec<f64> = if k2.abs() <= 1e-12 * k1.abs().max(1e-300) {
        if k1 == 0.0 {
            return None;
        }
        vec![-k0 / k1]
    } else {
        let w = k1 * k1 - 4.0 * k0 * k2;
        if w < 0.0 {
            return None;
        }
        let w = w.sqrt();
        vec![(-k1 - w) / (2.0 * k2), (-k1 + w) / (2.0 * k2)]
    };
    // The root nearest the chart (the other one of a quadratic lies far outside it).
    let outside = |t: f64| (-t).max(t - 1.0).max(0.0);
    candidates
        .into_iter()
        .map(|v| [u_of(v), v])
        .filter(|q| q[0].is_finite() && q[1].is_finite())
        .min_by(|x, y| (outside(x[0]) + outside(x[1])).total_cmp(&(outside(y[0]) + outside(y[1]))))
}

/// IEEE 754 half → `f64`.
fn half(bits: u16) -> f64 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exponent = i32::from((bits >> 10) & 0x1f);
    let mantissa = f64::from(bits & 0x3ff);
    sign * match exponent {
        0 => mantissa * 2f64.powi(-24),
        31 if mantissa == 0.0 => f64::INFINITY,
        31 => f64::NAN,
        _ => (1.0 + mantissa / 1024.0) * 2f64.powi(exponent - 15),
    }
}

/// The lower middle of the values (the median for an odd count).
fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values[(values.len() - 1) / 2]
}

/// §A.2 (L5): each patch's per-channel median over the pixels whose centre lies in its cell's
/// bilinear `(u, v) ∈ [0.3, 0.7]²`. `corners` are fractions (0…1) of the frame, in the order of
/// [`patch_centres`]. `Rgba16Unorm` is read as value ÷ 65 535, `Rgba16Float` as IEEE half; alpha
/// is ignored and nothing is clipped. A window holding no pixel → `InvalidData`.
pub fn sample_patches(frame: &LinearFrame, corners: [Point; 4]) -> Result<[[f64; 3]; 24]> {
    let (width, height) = (frame.width as usize, frame.height as usize);
    let (words, float) = match &frame.pixels {
        LinearPixels::Rgba16Unorm(words) => (words, false),
        LinearPixels::Rgba16Float(words) => (words, true),
    };
    if words.len() != width * height * 4 {
        return Err(Error::InvalidData(
            "the frame's pixels do not match its size".into(),
        ));
    }
    let value = |word: u16| {
        if float {
            half(word)
        } else {
            f64::from(word) / 65535.0
        }
    };
    let pixels = corners.map(|c| [c[0] * width as f64, c[1] * height as f64]);
    let mut out = [[0.0; 3]; 24];
    for (n, sample) in out.iter_mut().enumerate() {
        let (row, column) = ((n / 6) as f64, (n % 6) as f64);
        let window = [
            [WINDOW.0, WINDOW.0],
            [WINDOW.1, WINDOW.0],
            [WINDOW.1, WINDOW.1],
            [WINDOW.0, WINDOW.1],
        ]
        .map(|[lu, lv]| bilinear(&pixels, (column + lu) / 6.0, (row + lv) / 4.0));
        let low = |i: usize| {
            window
                .iter()
                .map(|p| p[i])
                .fold(f64::INFINITY, f64::min)
                .floor()
                .max(0.0) as usize
        };
        let high = |i: usize, limit: usize| {
            (window
                .iter()
                .map(|p| p[i])
                .fold(f64::NEG_INFINITY, f64::max)
                .ceil()
                .max(0.0) as usize)
                .min(limit)
        };
        let mut channels: [Vec<f64>; 3] = Default::default();
        for y in low(1)..high(1, height) {
            for x in low(0)..high(0, width) {
                let Some([u, v]) = chart_uv(pixels, [x as f64 + 0.5, y as f64 + 0.5]) else {
                    continue;
                };
                let (lu, lv) = (u * 6.0 - column, v * 4.0 - row);
                if !((WINDOW.0..=WINDOW.1).contains(&lu) && (WINDOW.0..=WINDOW.1).contains(&lv)) {
                    continue;
                }
                let at = (y * width + x) * 4;
                for (channel, values) in channels.iter_mut().enumerate() {
                    values.push(value(words[at + channel]));
                }
            }
        }
        if channels[0].is_empty() {
            return Err(Error::InvalidData(format!(
                "patch {} has no pixels to sample",
                n + 1
            )));
        }
        for (channel, values) in channels.iter_mut().enumerate() {
            sample[channel] = median(values);
        }
    }
    Ok(out)
}

/// §A.4 (L6, L16): the exposure scale from patch 22, then per row of the 3 × 3 matrix the least
/// squares over the 24 patches (`M · (scale · sample) ≈ reference`) with the row constrained to
/// sum to 1 (the third column eliminated; `f64`). `InvalidData` when patch 22's luminance is not
/// positive, a value is not finite or the system is singular.
pub fn fit_matrix(samples: &[[f64; 3]; 24], reference: &[[f64; 3]; 24]) -> Result<(f64, Matrix)> {
    if samples
        .iter()
        .chain(reference.iter())
        .flatten()
        .any(|v| !v.is_finite())
    {
        return Err(Error::InvalidData("a chart value is not finite".into()));
    }
    let anchor = luminance(samples[ANCHOR]);
    if anchor <= 0.0 {
        return Err(Error::InvalidData(
            "patch 22 is black: the chart cannot be scaled".into(),
        ));
    }
    let scale = luminance(reference[ANCHOR]) / anchor;
    let scaled = samples.map(|s| s.map(|v| v * scale));
    let mut matrix = [[0.0; 3]; 3];
    for (k, row) in matrix.iter_mut().enumerate() {
        let (mut a00, mut a01, mut a11, mut b0, mut b1) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (s, r) in scaled.iter().zip(reference) {
            let x = [s[0] - s[2], s[1] - s[2]];
            let t = r[k] - s[2];
            a00 += x[0] * x[0];
            a01 += x[0] * x[1];
            a11 += x[1] * x[1];
            b0 += x[0] * t;
            b1 += x[1] * t;
        }
        let det = a00 * a11 - a01 * a01;
        if det.abs() <= 1e-12 * (a00 * a11).abs().max(f64::MIN_POSITIVE) {
            return Err(Error::InvalidData(
                "the chart's colours do not determine a matrix".into(),
            ));
        }
        let p0 = (b0 * a11 - b1 * a01) / det;
        let p1 = (a00 * b1 - a01 * b0) / det;
        *row = [p0, p1, 1.0 - p0 - p1];
    }
    Ok((scale, matrix))
}

/// §A.5: ΔE2000 per patch of `M · (scale · sample)` (converted linear sRGB → XYZ D65 → Bradford →
/// D50 → Lab) against `reference` (Lab D50), with their mean and maximum.
pub fn evaluate(
    samples: &[[f64; 3]; 24],
    scale: f64,
    matrix: &Matrix,
    reference: &[[f64; 3]; 24],
) -> ([f64; 24], f64, f64) {
    let per_patch: [f64; 24] = std::array::from_fn(|n| {
        let corrected = mul(matrix, samples[n].map(|v| v * scale));
        delta_e2000(linear_srgb_to_lab_d50(corrected), reference[n])
    });
    let mean = per_patch.iter().sum::<f64>() / 24.0;
    let max = per_patch.iter().copied().fold(0.0, f64::max);
    (per_patch, mean, max)
}

/// §A.5 (NE19): each patch after calibration, `M · (scale · sample)`, in linear sRGB — the colour
/// [`evaluate`] compares with the reference.
pub fn corrected(samples: &[[f64; 3]; 24], scale: f64, matrix: &Matrix) -> [[f64; 3]; 24] {
    std::array::from_fn(|n| mul(matrix, samples[n].map(|v| v * scale)))
}

/// CIEDE2000 (`kL = kC = kH = 1`) after Sharma, Wu and Dalal (2005).
pub fn delta_e2000(lab1: [f64; 3], lab2: [f64; 3]) -> f64 {
    let [l1, a1, b1] = lab1;
    let [l2, a2, b2] = lab2;
    let pow7 = |v: f64| v.powi(7);
    let twenty_five_7 = pow7(25.0);
    let c_bar = (a1.hypot(b1) + a2.hypot(b2)) / 2.0;
    let g = 0.5 * (1.0 - (pow7(c_bar) / (pow7(c_bar) + twenty_five_7)).sqrt());
    let (a1p, a2p) = ((1.0 + g) * a1, (1.0 + g) * a2);
    let (c1p, c2p) = (a1p.hypot(b1), a2p.hypot(b2));
    let hue = |b: f64, a: f64| {
        if b == 0.0 && a == 0.0 {
            0.0
        } else {
            b.atan2(a).to_degrees().rem_euclid(360.0)
        }
    };
    let (h1p, h2p) = (hue(b1, a1p), hue(b2, a2p));
    let dl = l2 - l1;
    let dc = c2p - c1p;
    let dh = if c1p * c2p == 0.0 {
        0.0
    } else {
        let d = h2p - h1p;
        if d.abs() <= 180.0 {
            d
        } else if d > 180.0 {
            d - 360.0
        } else {
            d + 360.0
        }
    };
    let dh_big = 2.0 * (c1p * c2p).sqrt() * (dh.to_radians() / 2.0).sin();
    let l_bar = (l1 + l2) / 2.0;
    let c_bar_p = (c1p + c2p) / 2.0;
    let h_bar = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let cos = |deg: f64| deg.to_radians().cos();
    let t =
        1.0 - 0.17 * cos(h_bar - 30.0) + 0.24 * cos(2.0 * h_bar) + 0.32 * cos(3.0 * h_bar + 6.0)
            - 0.20 * cos(4.0 * h_bar - 63.0);
    let d_theta = 30.0 * (-((h_bar - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (pow7(c_bar_p) / (pow7(c_bar_p) + twenty_five_7)).sqrt();
    let l50 = (l_bar - 50.0).powi(2);
    let sl = 1.0 + 0.015 * l50 / (20.0 + l50).sqrt();
    let sc = 1.0 + 0.045 * c_bar_p;
    let sh = 1.0 + 0.015 * c_bar_p * t;
    let rt = -(2.0 * d_theta).to_radians().sin() * rc;
    let (x, y, z) = (dl / sl, dc / sc, dh_big / sh);
    (x * x + y * y + z * z + rt * y * z).max(0.0).sqrt()
}

#[cfg(test)]
mod tests {
    //! MC-ND16 §A on its core mechanisms: criterion rows NE18·C1–C4.
    use super::*;
    use serde::Deserialize;

    /// The ColorChecker's colours as the synthetic chart paints them (distinct per patch).
    fn patch_value(n: usize) -> [u16; 3] {
        let n = n as u16;
        [1000 + n * 2000, 60_000 - n * 1500, 7000 + n * 700]
    }

    /// An upright synthetic chart `size × size` whose patch area spans `[lo, hi)` pixels on both
    /// axes; each cell's outer `border` fraction is dark (`dark`); `noise(n, x, y)` may set a
    /// pixel inside the patch to salt. Returns the pixels as RGBA words.
    fn upright(
        size: usize,
        lo: usize,
        hi: usize,
        border: f64,
        colour: &dyn Fn(usize) -> [u16; 3],
        dark: [u16; 3],
        salt: Option<[u16; 3]>,
    ) -> Vec<u16> {
        let mut words = vec![0u16; size * size * 4];
        let span = (hi - lo) as f64;
        let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
        for y in 0..size {
            for x in 0..size {
                let at = (y * size + x) * 4;
                words[at + 3] = 0xffff;
                if !(lo..hi).contains(&x) || !(lo..hi).contains(&y) {
                    continue;
                }
                let u = (x as f64 + 0.5 - lo as f64) / span * 6.0;
                let v = (y as f64 + 0.5 - lo as f64) / span * 4.0;
                let (column, row) = (u.floor(), v.floor());
                let (lu, lv) = (u - column, v - row);
                let n = row as usize * 6 + column as usize;
                let edge = lu < border || lu > 1.0 - border || lv < border || lv > 1.0 - border;
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let rgb = match salt {
                    _ if edge => dark,
                    Some(salt) if seed % 100 < 5 => salt,
                    _ => colour(n),
                };
                words[at..at + 3].copy_from_slice(&rgb);
            }
        }
        words
    }

    /// The pixels turned clockwise by `quarter` quarter turns (a square frame).
    fn turned(words: &[u16], size: usize, quarter: usize) -> Vec<u16> {
        let mut out = words.to_vec();
        for _ in 0..quarter {
            let from = out.clone();
            for y in 0..size {
                for x in 0..size {
                    // Clockwise: (x, y) → (size − 1 − y, x).
                    let (tx, ty) = (size - 1 - y, x);
                    let (s, t) = ((y * size + x) * 4, (ty * size + tx) * 4);
                    out[t..t + 4].copy_from_slice(&from[s..s + 4]);
                }
            }
        }
        out
    }

    /// A point (fractions of a square frame) turned clockwise by `quarter` quarter turns.
    fn turned_point(p: Point, quarter: usize) -> Point {
        (0..quarter).fold(p, |[x, y], _| [1.0 - y, x])
    }

    fn frame(words: Vec<u16>, size: usize, float: bool) -> LinearFrame {
        LinearFrame {
            width: size as u32,
            height: size as u32,
            pixels: if float {
                LinearPixels::Rgba16Float(words)
            } else {
                LinearPixels::Rgba16Unorm(words)
            },
            white_balance: (5500, 0),
        }
    }

    fn pixel_at(frame: &LinearFrame, p: Point) -> [u16; 3] {
        let (x, y) = (p[0].floor() as usize, p[1].floor() as usize);
        let at = (y * frame.width as usize + x) * 4;
        let LinearPixels::Rgba16Unorm(words) = &frame.pixels else {
            unreachable!()
        };
        [words[at], words[at + 1], words[at + 2]]
    }

    /// The corners of the upright chart's patch area as fractions: patch 1, 6, 24, 19.
    fn upright_corners(size: usize, lo: usize, hi: usize) -> [Point; 4] {
        let (a, b) = (lo as f64 / size as f64, hi as f64 / size as f64);
        [[a, a], [b, a], [b, b], [a, b]]
    }

    #[test]
    fn mc_nd16_c1a_axis_aligned_corners_give_the_4_by_6_grid() {
        let corners = [[100.0, 50.0], [700.0, 50.0], [700.0, 450.0], [100.0, 450.0]];
        let centres = patch_centres(corners);
        for (n, centre) in centres.iter().enumerate() {
            let (row, column) = ((n / 6) as f64, (n % 6) as f64);
            assert!((centre[0] - (150.0 + column * 100.0)).abs() < 1e-9, "{n}");
            assert!((centre[1] - (100.0 + row * 100.0)).abs() < 1e-9, "{n}");
        }
        let nearest = |corner: Point| {
            (0..24)
                .min_by(|&i, &j| {
                    let d = |k: usize| (centres[k][0] - corner[0]).hypot(centres[k][1] - corner[1]);
                    d(i).total_cmp(&d(j))
                })
                .unwrap()
                + 1
        };
        assert_eq!(corners.map(nearest), [1, 6, 24, 19]);
    }

    #[test]
    fn mc_nd16_c1b_turned_charts_keep_patch_1_on_dark_skin_and_19_on_white() {
        const SIZE: usize = 240;
        let (lo, hi) = (30, 210);
        // The chart's own colours: dark skin and white as they are, every other patch grey.
        let colour = |n: usize| match n {
            0 => [9000, 5000, 4000],
            18 => [60_000, 60_000, 58_000],
            _ => [20_000, 20_000, 20_000],
        };
        let base = upright(SIZE, lo, hi, 0.0, &colour, [0, 0, 0], None);
        for quarter in [1, 2, 3] {
            let pixels = turned(&base, SIZE, quarter);
            let shot = frame(pixels, SIZE, false);
            // The person places the corners at patch 1 → 6 → 24 → 19 of the turned chart.
            let corners = upright_corners(SIZE, lo, hi)
                .map(|p| turned_point(p, quarter))
                .map(|p| [p[0] * SIZE as f64, p[1] * SIZE as f64]);
            let centres = patch_centres(corners);
            assert_eq!(pixel_at(&shot, centres[0]), [9000, 5000, 4000], "{quarter}");
            assert_eq!(
                pixel_at(&shot, centres[18]),
                [60_000, 60_000, 58_000],
                "{quarter}"
            );
        }
    }

    /// `m / 256` as IEEE half bits (exact for `1 ≤ m ≤ 255`); 1.0 is `0x3c00`.
    fn half_of(m: u16) -> u16 {
        let value = f64::from(m) / 256.0;
        let exponent = value.log2().floor() as i32;
        let mantissa = ((value / 2f64.powi(exponent) - 1.0) * 1024.0).round() as u16;
        (((exponent + 15) as u16) << 10) | mantissa
    }

    #[test]
    fn mc_nd16_c2a_median_of_the_central_window_ignores_border_and_salt() {
        const SIZE: usize = 300;
        let (lo, hi) = (12, 288);
        let corners = upright_corners(SIZE, lo, hi);
        // Rgba16Unorm: the stored words are the truth (÷ 65 535).
        let unorm = upright(
            SIZE,
            lo,
            hi,
            0.10,
            &patch_value,
            [300, 300, 300],
            Some([65535; 3]),
        );
        let samples = sample_patches(&frame(unorm, SIZE, false), corners).unwrap();
        for (n, sample) in samples.iter().enumerate() {
            assert_eq!(
                *sample,
                patch_value(n).map(|w| f64::from(w) / 65535.0),
                "{n}"
            );
        }
        // Rgba16Float: the same chart in half floats (each value exactly m / 256).
        let truth = |n: usize| [10 + n as u16 * 10, 250 - n as u16 * 9, 40 + n as u16 * 5];
        let float = upright(
            SIZE,
            lo,
            hi,
            0.10,
            &|n| truth(n).map(half_of),
            [half_of(2); 3],
            Some([0x3c00; 3]),
        );
        let samples = sample_patches(&frame(float, SIZE, true), corners).unwrap();
        for (n, sample) in samples.iter().enumerate() {
            assert_eq!(*sample, truth(n).map(|m| f64::from(m) / 256.0), "{n}");
        }
    }

    #[test]
    fn mc_nd16_c3a_reference_whites_round_trip_and_neutrals() {
        // (i) Lab D50 (100, 0, 0) is sRGB's white.
        for v in lab_d50_to_linear_srgb([100.0, 0.0, 0.0]) {
            assert!((v - 1.0).abs() <= 1e-4, "{v}");
        }
        // (ii) The 24 values to linear sRGB and back.
        let linear = reference_linear_srgb("2014").unwrap();
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let (per_patch, _, max) = evaluate(&linear, 1.0, &identity, &REFERENCE_LAB_D50);
        assert!(max <= 1e-6, "{per_patch:?}");
        // (iii) Luminance strictly decreases from patch 19 to 24.
        let y: Vec<f64> = linear[18..24].iter().map(|v| luminance(*v)).collect();
        assert!(y.windows(2).all(|w| w[0] > w[1]), "{y:?}");
        // (iv) Patch 22 is neutral within 1 %.
        let p = linear[21];
        let (lo, hi) = (
            p.iter().copied().fold(f64::INFINITY, f64::min),
            p.iter().copied().fold(0.0, f64::max),
        );
        assert!(hi / lo - 1.0 <= 0.01, "{p:?}");
        assert!(reference_linear_srgb("1976").is_err());
    }

    #[derive(Deserialize)]
    struct Pair {
        row: u32,
        lab1: [f64; 3],
        lab2: [f64; 3],
        delta_e00: f64,
    }
    #[derive(Deserialize)]
    struct Cases {
        tolerance: f64,
        pairs: Vec<Pair>,
    }

    #[test]
    fn mc_nd16_c3b_delta_e2000_matches_every_published_pair() {
        let cases: Cases = serde_json::from_str(include_str!("chart_cases.json")).unwrap();
        assert_eq!(cases.pairs.len(), 34);
        for pair in &cases.pairs {
            let got = delta_e2000(pair.lab1, pair.lab2);
            assert!(
                (got - pair.delta_e00).abs() <= cases.tolerance,
                "row {}: {got} vs {}",
                pair.row,
                pair.delta_e00
            );
        }
    }

    fn distorted(distortion: &Matrix, factor: f64) -> [[f64; 3]; 24] {
        reference_linear_srgb("2014")
            .unwrap()
            .map(|r| mul(distortion, r).map(|v| v * factor))
    }

    #[test]
    fn mc_nd16_c4a_known_distortion_and_exposure_are_recovered() {
        let distortion = [[0.8, 0.15, 0.05], [0.1, 0.8, 0.1], [0.05, 0.15, 0.8]];
        let samples = distorted(&distortion, 0.8);
        let (scale, matrix) =
            fit_matrix(&samples, &reference_linear_srgb("2014").unwrap()).unwrap();
        let (_, mean, _) = evaluate(&samples, scale, &matrix, &REFERENCE_LAB_D50);
        assert!(mean <= 0.5, "{mean}");
        assert!((scale * 0.8 - 1.0).abs() <= 0.01, "{scale}");
    }

    #[test]
    fn mc_nd16_c4b_fitted_rows_sum_to_one_and_keep_neutrals_neutral() {
        let distortion = [[0.9, 0.15, 0.05], [0.1, 0.8, 0.1], [0.05, 0.15, 0.9]];
        let samples = distorted(&distortion, 1.0);
        let (scale, matrix) =
            fit_matrix(&samples, &reference_linear_srgb("2014").unwrap()).unwrap();
        for row in &matrix {
            assert!((row.iter().sum::<f64>() - 1.0).abs() <= 1e-9, "{row:?}");
        }
        let out = mul(&matrix, [0.4 * scale; 3]);
        assert!(
            (out[0] - out[1]).abs() <= 1e-9 && (out[1] - out[2]).abs() <= 1e-9,
            "{out:?}"
        );
    }
}
