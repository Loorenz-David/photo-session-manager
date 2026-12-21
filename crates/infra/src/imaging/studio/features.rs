use psm_core::{
    domain::develop::{AnalysisRendition, Mask},
    ports::studio::{FeatureSource, RegistrationFeature},
};

/// Loose floor and wall corners. Masks are expanded by 2% of the analysis long edge.
pub struct LooseFeatures;

impl LooseFeatures {
    fn colour(image: &AnalysisRendition, x: i32, y: i32) -> [u8; 3] {
        let x = x.clamp(0, image.width as i32 - 1) as usize;
        let y = y.clamp(0, image.height as i32 - 1) as usize;
        let at = (y * image.width as usize + x) * 4;
        [image.pixels[at], image.pixels[at + 1], image.pixels[at + 2]]
    }

    fn descriptor(image: &AnalysisRendition, x: i32, y: i32) -> ([u8; 16], i32) {
        let r = 20;
        let corners = [(-r, -r), (r, -r), (-r, r), (r, r)]
            .map(|(dx, dy)| Self::colour(image, x + dx, y + dy));
        let near = [(-1, -1), (1, -1), (-1, 1), (1, 1)]
            .map(|(dx, dy)| Self::colour(image, x + dx, y + dy));
        let difference = |a: [u8; 3], b: [u8; 3]| -> i32 {
            (0..3)
                .map(|i| (i32::from(a[i]) - i32::from(b[i])).abs())
                .sum()
        };
        let horizontal = difference(near[0], near[1]) + difference(near[2], near[3]);
        let vertical = difference(near[0], near[2]) + difference(near[1], near[3]);
        let score = horizontal.min(vertical);
        let mut descriptor = [0; 16];
        for i in 0..4 {
            descriptor[i * 3..i * 3 + 3].copy_from_slice(&corners[i]);
        }
        let centre = Self::colour(image, x, y);
        descriptor[12..15].copy_from_slice(&centre);
        descriptor[15] = (score / 4).min(255) as u8;
        (descriptor, score)
    }
}

impl FeatureSource for LooseFeatures {
    fn id(&self) -> &'static str {
        "loose_features"
    }
    fn version(&self) -> u32 {
        1
    }

    fn find(&self, image: &AnalysisRendition, subject: &Mask) -> Vec<RegistrationFeature> {
        if image.width != subject.width
            || image.height != subject.height
            || image.width < 64
            || image.height < 64
        {
            return Vec::new();
        }
        let (w, h) = (image.width as usize, image.height as usize);
        // Summed-area table makes the mask dilation check constant-time per candidate.
        let mut sum = vec![0u32; (w + 1) * (h + 1)];
        for y in 0..h {
            let mut row = 0u32;
            for x in 0..w {
                row += u32::from(subject.pixels[y * w + x] != 0);
                sum[(y + 1) * (w + 1) + x + 1] = sum[y * (w + 1) + x + 1] + row;
            }
        }
        let radius = (image.width.max(image.height) as f64 * 0.02).ceil() as usize;
        let clear = |x: usize, y: usize| {
            let (x0, y0) = (x.saturating_sub(radius), y.saturating_sub(radius));
            let (x1, y1) = ((x + radius + 1).min(w), (y + radius + 1).min(h));
            sum[y1 * (w + 1) + x1] + sum[y0 * (w + 1) + x0]
                == sum[y1 * (w + 1) + x0] + sum[y0 * (w + 1) + x1]
        };
        let mut candidates = Vec::new();
        for y in (28..h - 28).step_by(5) {
            for x in (28..w - 28).step_by(5) {
                if !clear(x, y) {
                    continue;
                }
                let (_, score) = Self::descriptor(image, x as i32, y as i32);
                if score < 100 {
                    continue;
                }
                let mut best = (score, x, y);
                for dy in -4..=4 {
                    for dx in -4..=4 {
                        let xx = (x as i32 + dx) as usize;
                        let yy = (y as i32 + dy) as usize;
                        if !clear(xx, yy) {
                            continue;
                        }
                        let (_, s) = Self::descriptor(image, xx as i32, yy as i32);
                        if s > best.0 {
                            best = (s, xx, yy);
                        }
                    }
                }
                let (descriptor, _) = Self::descriptor(image, best.1 as i32, best.2 as i32);
                let mut weight = 0.0;
                let (mut sx, mut sy) = (0.0, 0.0);
                for dy in -2..=2 {
                    for dx in -2..=2 {
                        let xx = best.1 as i32 + dx;
                        let yy = best.2 as i32 + dy;
                        let (_, score) = Self::descriptor(image, xx, yy);
                        let w = (score as f64).powi(2);
                        weight += w;
                        sx += w * f64::from(xx);
                        sy += w * f64::from(yy);
                    }
                }
                let (fx, fy) = if weight > 0.0 {
                    (sx / weight, sy / weight)
                } else {
                    (best.1 as f64, best.2 as f64)
                };
                candidates.push((
                    best.0,
                    RegistrationFeature {
                        x: fx,
                        y: fy,
                        descriptor,
                    },
                ));
            }
        }
        candidates.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.y.total_cmp(&b.1.y))
                .then_with(|| a.1.x.total_cmp(&b.1.x))
        });
        let mut selected: Vec<RegistrationFeature> = Vec::new();
        for (_, candidate) in candidates {
            if selected.iter().all(|other| {
                (other.x - candidate.x).abs() >= 48.0 || (other.y - candidate.y).abs() >= 48.0
            }) {
                selected.push(candidate);
                if selected.len() == 1200 {
                    break;
                }
            }
        }
        selected
    }
}
