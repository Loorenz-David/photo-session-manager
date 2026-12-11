use crate::mask::Mask;
use serde::{Deserialize, Serialize};

pub const TIE_SHARE: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormBox {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CutHint {
    pub frame: Option<NormBox>,
    pub tap: Option<(f64, f64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChosenBy {
    Framing,
    Photo,
    Tap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    pub index: usize,
    pub by: ChosenBy,
    pub seen: u32,
}

pub fn choose(instances: &[Mask], hint: &CutHint) -> Option<Choice> {
    let first = instances.iter().find(|m| m.bbox().is_some())?;
    let (w, h) = (first.width, first.height);
    let frame = hint.frame.unwrap_or(NormBox {
        x0: 0.0,
        y0: 0.0,
        x1: 1.0,
        y1: 1.0,
    });
    let center = (
        (frame.x0 + frame.x1) * w as f64 / 2.0,
        (frame.y0 + frame.y1) * h as f64 / 2.0,
    );
    let tap = hint.tap.map(|(x, y)| {
        (
            (x.clamp(0.0, 1.0) * w as f64).floor().min((w - 1) as f64) as u32,
            (y.clamp(0.0, 1.0) * h as f64).floor().min((h - 1) as f64) as u32,
        )
    });
    let mut candidates = Vec::new();
    for (index, mask) in instances.iter().enumerate() {
        if mask.width != w || mask.height != h {
            continue;
        }
        let (mut area, mut inside, mut sx, mut sy, mut nearest) =
            (0u32, 0u32, 0f64, 0f64, u64::MAX);
        for y in 0..h {
            for x in 0..w {
                if !mask.get(x, y) {
                    continue;
                }
                area += 1;
                let (px, py) = ((x as f64 + 0.5) / w as f64, (y as f64 + 0.5) / h as f64);
                if px >= frame.x0 && px <= frame.x1 && py >= frame.y0 && py <= frame.y1 {
                    inside += 1;
                }
                sx += x as f64 + 0.5;
                sy += y as f64 + 0.5;
                if let Some((tx, ty)) = tap {
                    let dx = x.abs_diff(tx) as u64;
                    let dy = y.abs_diff(ty) as u64;
                    nearest = nearest.min(dx * dx + dy * dy);
                }
            }
        }
        if area == 0 {
            continue;
        }
        let distance =
            (sx / area as f64 - center.0).powi(2) + (sy / area as f64 - center.1).powi(2);
        candidates.push((index, area, inside as f64 / area as f64, distance, nearest));
    }
    let seen = candidates.len() as u32;
    if tap.is_some() {
        let best = candidates.into_iter().min_by(|a, b| {
            a.4.cmp(&b.4)
                .then_with(|| b.1.cmp(&a.1))
                .then_with(|| a.0.cmp(&b.0))
        })?;
        return Some(Choice {
            index: best.0,
            by: ChosenBy::Tap,
            seen,
        });
    }
    let best_share = candidates.iter().map(|c| c.2).fold(0.0, f64::max);
    if best_share == 0.0 {
        return None;
    }
    let best = candidates
        .into_iter()
        .filter(|c| c.2 > 0.0 && best_share - c.2 <= TIE_SHARE + 1e-12)
        .min_by(|a, b| {
            a.3.total_cmp(&b.3)
                .then_with(|| b.1.cmp(&a.1))
                .then_with(|| a.0.cmp(&b.0))
        })?;
    Some(Choice {
        index: best.0,
        by: if hint.frame.is_some() {
            ChosenBy::Framing
        } else {
            ChosenBy::Photo
        },
        seen,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rect(x0: u32, y0: u32, x1: u32, y1: u32) -> Mask {
        let mut m = Mask::new(100, 100);
        for y in y0..=y1 {
            for x in x0..=x1 {
                m.set(x, y, true);
            }
        }
        m
    }
    fn frame() -> CutHint {
        CutHint {
            frame: Some(NormBox {
                x0: 0.30,
                y0: 0.25,
                x1: 0.70,
                y1: 0.65,
            }),
            tap: None,
        }
    }
    #[test]
    fn ic4_c1a_table_inside_frame() {
        let c = choose(&[rect(0, 40, 39, 99), rect(40, 35, 60, 55)], &frame()).unwrap();
        assert_eq!(
            c,
            Choice {
                index: 1,
                by: ChosenBy::Framing,
                seen: 2
            }
        );
    }
    #[test]
    fn ic4_c1b_center_breaks_full_share_tie() {
        let c = choose(&[rect(31, 27, 44, 40), rect(46, 44, 54, 52)], &frame()).unwrap();
        assert_eq!(c.index, 1);
        assert_eq!(c.by, ChosenBy::Framing);
    }
    #[test]
    fn ic4_c1c_tie_band() {
        let a = rect(31, 27, 44, 40);
        let mut b = rect(46, 44, 54, 52);
        for x in 0..4 {
            b.set(x, 0, true);
        }
        assert_eq!(choose(&[a.clone(), b.clone()], &frame()).unwrap().index, 1);
        // 81 inside of 90: share 0.90, outside the 0.05 band.
        for x in 4..9 {
            b.set(x, 0, true);
        }
        assert_eq!(choose(&[a, b], &frame()).unwrap().index, 0);
    }
    #[test]
    fn ic4_c1d_outside_never_wins() {
        // A: the largest, every pixel centre left of x = 0.30 (wholly outside).
        // B: small, rows 60..64 of 60..69 inside (share 0.5, partly inside).
        let a = rect(0, 0, 29, 99);
        let b = rect(30, 60, 39, 69);
        assert_eq!(choose(&[a.clone(), b], &frame()).unwrap().index, 1);
        assert_eq!(choose(&[a], &frame()), None);
    }
    #[test]
    fn ic4_c1e_whole_photo_center() {
        let c = choose(
            &[
                rect(0, 0, 39, 99),
                rect(45, 45, 55, 55),
                Mask::new(100, 100),
            ],
            &CutHint::default(),
        )
        .unwrap();
        assert_eq!(
            c,
            Choice {
                index: 1,
                by: ChosenBy::Photo,
                seen: 2
            }
        );
    }
    #[test]
    fn ic4_c2a_tap_ignores_frame() {
        let mut h = frame();
        h.tap = Some((0.1, 0.8));
        let c = choose(&[rect(0, 40, 39, 99), rect(40, 35, 60, 55)], &h).unwrap();
        assert_eq!(c.index, 0);
        assert_eq!(c.by, ChosenBy::Tap);
    }
    #[test]
    fn ic4_c2b_nearest_between() {
        let h = CutHint {
            tap: Some((0.52, 0.5)),
            frame: None,
        };
        assert_eq!(
            choose(&[rect(20, 45, 42, 55), rect(55, 45, 65, 55)], &h)
                .unwrap()
                .index,
            1
        );
    }
    #[test]
    fn ic4_c2c_ties_area_then_index() {
        let h = CutHint {
            tap: Some((0.5, 0.5)),
            frame: None,
        };
        let a = rect(45, 45, 49, 84);
        let b = rect(51, 45, 53, 84);
        assert_eq!(choose(&[a.clone(), b], &h).unwrap().index, 0);
        assert_eq!(choose(&[a.clone(), a], &h).unwrap().index, 0);
    }
    #[test]
    fn ic4_c2d_edge_and_none() {
        let h = CutHint {
            tap: Some((1.0, 1.0)),
            frame: None,
        };
        assert_eq!(choose(&[rect(99, 99, 99, 99)], &h).unwrap().index, 0);
        assert_eq!(choose(&[], &h), None);
    }
}
