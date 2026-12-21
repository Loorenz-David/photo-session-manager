//! The white set on its wide plate, and its registered footprint on a photo.
use psm_core::domain::{develop::AnalysisRendition, studio::Region};
use std::collections::VecDeque;

fn linear(byte: u8) -> f64 {
    let c = f64::from(byte) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// A white, neutral component connected to the bottom of the wide plate. The compact contour
/// follows the left and right extents of each occupied row. Points are frame fractions.
pub fn find_set_region(image: &AnalysisRendition) -> Option<Vec<[f64; 2]>> {
    let (w, h) = (image.width as usize, image.height as usize);
    if w < 3 || h < 3 || image.pixels.len() != w * h * 4 {
        return None;
    }
    let eligible: Vec<bool> = image
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            let rgb = [linear(p[0]), linear(p[1]), linear(p[2])];
            let y = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
            let span = rgb.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                - rgb.iter().copied().fold(f64::INFINITY, f64::min);
            y >= 0.55 && span <= 0.10
        })
        .collect();
    let mut seen = vec![false; w * h];
    let mut queue = VecDeque::new();
    for x in 0..w {
        let i = (h - 1) * w + x;
        if eligible[i] {
            seen[i] = true;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        let x = i % w;
        let y = i / w;
        for n in [
            x.checked_sub(1).map(|v| y * w + v),
            (x + 1 < w).then_some(y * w + x + 1),
            y.checked_sub(1).map(|v| v * w + x),
            (y + 1 < h).then_some((y + 1) * w + x),
        ]
        .into_iter()
        .flatten()
        {
            if eligible[n] && !seen[n] {
                seen[n] = true;
                queue.push_back(n);
            }
        }
    }
    let mut left = Vec::new();
    let mut right = Vec::new();
    for y in 0..h {
        if let Some(x0) = (0..w).find(|&x| seen[y * w + x]) {
            let x1 = (0..w).rfind(|&x| seen[y * w + x]).unwrap() + 1;
            left.push([x0 as f64 / w as f64, y as f64 / h as f64]);
            right.push([x1 as f64 / w as f64, (y + 1) as f64 / h as f64]);
        }
    }
    if left.len() < 3 {
        return None;
    }
    fn simplify(side: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
        let mut out = Vec::new();
        for (i, p) in side.iter().copied().enumerate() {
            if i == 0
                || i + 1 == side.len()
                || (p[0] - side[i - 1][0]).abs() > 0.002
                || (i + 1 < side.len() && (p[0] - side[i + 1][0]).abs() > 0.002)
                || i % 64 == 0
            {
                out.push(p);
            }
        }
        out
    }
    right.reverse();
    let mut outline = simplify(left);
    outline.extend(simplify(right));
    Some(outline)
}

/// The registration maps wide-plate analysis pixels into photo analysis pixels.
pub fn carry(points: &[[f64; 2]], h: [[f64; 3]; 3], plate: [u32; 2], photo: [u32; 2]) -> Region {
    let mapped: Vec<[f64; 2]> = points
        .iter()
        .filter_map(|p| {
            let x = p[0] * f64::from(plate[0]);
            let y = p[1] * f64::from(plate[1]);
            let d = h[2][0] * x + h[2][1] * y + h[2][2];
            (d.abs() > 1e-12).then_some([
                (h[0][0] * x + h[0][1] * y + h[0][2]) / d,
                (h[1][0] * x + h[1][1] * y + h[1][2]) / d,
            ])
        })
        .collect();
    let mut runs = Vec::new();
    for row in 0..photo[1] {
        let y = f64::from(row) + 0.5;
        let mut crossings = Vec::new();
        for i in 0..mapped.len() {
            let a = mapped[i];
            let b = mapped[(i + 1) % mapped.len()];
            if (a[1] > y) != (b[1] > y) {
                crossings.push(a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]));
            }
        }
        crossings.sort_by(f64::total_cmp);
        for pair in crossings.as_chunks::<2>().0 {
            let x0 = (pair[0] - 0.5).ceil().max(0.0).min(f64::from(photo[0])) as u32;
            let x1 = (pair[1] - 0.5).ceil().max(0.0).min(f64::from(photo[0])) as u32;
            if x0 < x1 {
                runs.push([row, x0, x1]);
            }
        }
    }
    Region {
        width: photo[0],
        height: photo[1],
        runs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sc5_c4a_white_connected_set_excludes_stand_and_grey_wall() {
        let (w, h) = (200u32, 120u32);
        let pixels = (0..h)
            .flat_map(|_y| {
                (0..w).flat_map(|x| {
                    let c = if x < 12 {
                        20
                    } else if x >= 160 {
                        130
                    } else {
                        245
                    };
                    [c, c, c, 255]
                })
            })
            .collect();
        let image = AnalysisRendition {
            width: w,
            height: h,
            pixels,
        };
        let polygon = find_set_region(&image).unwrap();
        let region = carry(
            &polygon,
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [w, h],
            [w, h],
        );
        let expected = Region::rect(w, h, 12, 0, 160, h);
        assert!(
            region.iou(&expected) >= 0.9,
            "IoU {}",
            region.iou(&expected)
        );
        assert!(!region.contains(0, 60));
        assert!(!region.contains(190, 60));
    }
}
