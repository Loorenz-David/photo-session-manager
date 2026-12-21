//! Deterministic feature matching and homography fitting (MC-SR8 §1).
use psm_core::domain::develop::{AnalysisRendition, Mask};
use psm_core::{
    domain::studio::{RegistrationOutcome, RegistrationThresholds},
    mechanisms::studio_cleanup::registration_outcome,
    ports::studio::{FeatureSource, RegistrationFeature},
};

pub type Pair = ([f64; 2], [f64; 2]);

fn solve(mut a: [[f64; 9]; 8]) -> Option<[f64; 8]> {
    for k in 0..8 {
        let pivot = (k..8).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))?;
        if a[pivot][k].abs() < 1e-10 {
            return None;
        }
        a.swap(k, pivot);
        let divisor = a[k][k];
        for value in &mut a[k][k..] {
            *value /= divisor;
        }
        let pivot_row = a[k];
        for (i, row) in a.iter_mut().enumerate() {
            if i != k {
                let factor = row[k];
                for (value, pivot_value) in row[k..].iter_mut().zip(&pivot_row[k..]) {
                    *value -= factor * pivot_value;
                }
            }
        }
    }
    Some(std::array::from_fn(|i| a[i][8]))
}

/// Least-squares fit with h33 fixed to 1. Coordinates are normalized for stability.
pub fn refine(pairs: &[Pair]) -> Option<[[f64; 3]; 3]> {
    if pairs.len() < 4 {
        return None;
    }
    let scale = pairs
        .iter()
        .flat_map(|(a, b)| [a[0], a[1], b[0], b[1]])
        .fold(1.0_f64, f64::max);
    let mut normal = [[0.0; 9]; 8];
    for (a, b) in pairs {
        let (x, y, u, v) = (a[0] / scale, a[1] / scale, b[0] / scale, b[1] / scale);
        for row in [
            [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u],
            [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v],
        ] {
            for i in 0..8 {
                for j in 0..9 {
                    normal[i][j] += row[i] * row[j];
                }
            }
        }
    }
    let p = solve(normal)?;
    Some([
        [p[0], p[1], p[2] * scale],
        [p[3], p[4], p[5] * scale],
        [p[6] / scale, p[7] / scale, 1.0],
    ])
}

fn project(h: [[f64; 3]; 3], p: [f64; 2]) -> [f64; 2] {
    let d = h[2][0] * p[0] + h[2][1] * p[1] + h[2][2];
    [
        (h[0][0] * p[0] + h[0][1] * p[1] + h[0][2]) / d,
        (h[1][0] * p[0] + h[1][1] * p[1] + h[1][2]) / d,
    ]
}

/// Returns the fit, inlier indices and their RMS. The seed belongs to the two analysis keys.
pub fn ransac_homography(
    pairs: &[Pair],
    reproj_px: f64,
    iterations: usize,
    mut seed: u64,
) -> Option<([[f64; 3]; 3], Vec<usize>, f64)> {
    if pairs.len() < 4 {
        return None;
    }
    let mut best = Vec::new();
    seed = seed.max(1);
    for _ in 0..iterations {
        let mut picked = [usize::MAX; 4];
        for at in 0..4 {
            loop {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let index = (seed as usize) % pairs.len();
                if !picked[..at].contains(&index) {
                    picked[at] = index;
                    break;
                }
            }
        }
        let sample = picked.map(|i| pairs[i]);
        let Some(h) = refine(&sample) else {
            continue;
        };
        let inliers: Vec<_> = pairs
            .iter()
            .enumerate()
            .filter_map(|(i, (a, b))| {
                let p = project(h, *a);
                let err = (p[0] - b[0]).hypot(p[1] - b[1]);
                (err <= reproj_px).then_some(i)
            })
            .collect();
        if inliers.len() > best.len() {
            best = inliers;
        }
    }
    if best.len() < 4 {
        return None;
    }
    let fit: Vec<_> = best.iter().map(|&i| pairs[i]).collect();
    let h = refine(&fit)?;
    let final_inliers: Vec<_> = pairs
        .iter()
        .enumerate()
        .filter_map(|(i, (a, b))| {
            let p = project(h, *a);
            ((p[0] - b[0]).hypot(p[1] - b[1]) <= reproj_px).then_some(i)
        })
        .collect();
    let rms = (final_inliers
        .iter()
        .map(|&i| {
            let (a, b) = pairs[i];
            let p = project(h, a);
            (p[0] - b[0]).powi(2) + (p[1] - b[1]).powi(2)
        })
        .sum::<f64>()
        / final_inliers.len() as f64)
        .sqrt();
    Some((h, final_inliers, rms))
}

fn distance(a: &[u8; 16], b: &[u8; 16]) -> u32 {
    a[..12]
        .iter()
        .zip(&b[..12])
        .map(|(x, y)| (i32::from(*x) - i32::from(*y)).unsigned_abs())
        .sum()
}

fn matches(a: &[RegistrationFeature], b: &[RegistrationFeature]) -> Vec<Pair> {
    let mut proposed = Vec::new();
    for left in a {
        let mut first = (u32::MAX, usize::MAX);
        let mut second = u32::MAX;
        for (i, right) in b.iter().enumerate() {
            let d = distance(&left.descriptor, &right.descriptor);
            if d < first.0 {
                second = first.0;
                first = (d, i);
            } else if d < second {
                second = d;
            }
        }
        if first.1 != usize::MAX && first.0 < 80 && (first.0 as f64) < (second as f64) * 0.75 {
            proposed.push((first.0, first.1, [left.x, left.y]));
        }
    }
    proposed.sort_by_key(|x| x.0);
    let mut used = std::collections::HashSet::new();
    proposed
        .into_iter()
        .filter_map(|(_, i, p)| used.insert(i).then_some((p, [b[i].x, b[i].y])))
        .collect()
}

pub struct RegistrationFit {
    pub outcome: RegistrationOutcome,
    pub inliers: usize,
    pub matches: usize,
    pub features_a: usize,
    pub features_b: usize,
}

/// The sources are a list, even while the first build has only `LooseFeatures`.
pub fn register(
    sources: &[Box<dyn FeatureSource>],
    a: (&AnalysisRendition, &Mask),
    b: (&AnalysisRendition, &Mask),
    key_a: &str,
    key_b: &str,
    thresholds: &RegistrationThresholds,
) -> RegistrationFit {
    let fa: Vec<_> = sources.iter().flat_map(|s| s.find(a.0, a.1)).collect();
    let fb: Vec<_> = sources.iter().flat_map(|s| s.find(b.0, b.1)).collect();
    let pairs = matches(&fa, &fb);
    let seed = key_a
        .bytes()
        .chain(key_b.bytes())
        .fold(0xcbf29ce484222325_u64, |h, v| {
            (h ^ u64::from(v)).wrapping_mul(0x100000001b3)
        });
    let result = ransac_homography(&pairs, thresholds.reproj_px, thresholds.iterations, seed);
    let (h, inliers, rms) = result.map_or(
        (
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            0,
            f64::INFINITY,
        ),
        |(h, indices, rms)| (h, indices.len(), rms),
    );
    RegistrationFit {
        outcome: registration_outcome(fa.len(), fb.len(), pairs.len(), inliers, rms, h, thresholds),
        inliers,
        matches: pairs.len(),
        features_a: fa.len(),
        features_b: fb.len(),
    }
}
