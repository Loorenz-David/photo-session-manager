use crate::{
    lines::{LineSpec, PartEnds, Rule, Side, SpotRef},
    mask::Mask,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
pub const SPOT_TOLERANCE_SHARE: f64 = 0.02;
pub type SpotMap = HashMap<String, (f64, f64)>;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpotAnswer {
    pub name: String,
    pub found: bool,
    pub x: f64,
    pub y: f64,
}
pub fn spot_names(specs: &[LineSpec]) -> Vec<String> {
    let mut out = BTreeSet::new();
    for spec in specs {
        if let Rule::Spots { a, b } = &spec.rule {
            for p in [a, b] {
                if let SpotRef::Named(n) = p {
                    out.insert(n.clone());
                }
            }
        }
    }
    out.into_iter().collect()
}
/// One parts line the spots call is asked about (LC6 (d)).
#[derive(Debug, Clone, PartialEq)]
pub struct PartsQuestion {
    pub name: String,
    pub side: Side,
}
/// One part the model reports, normalised.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PartAnswer {
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
}
/// The model's answer to one parts question.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartsAnswer {
    pub name: String,
    pub side: String,
    pub found: Vec<PartAnswer>,
}
/// The point acceptance every spot passes: inside the image and within the tolerance of the
/// silhouette. Returns the point in pixels.
fn accepted(mask: &Mask, x: f64, y: f64) -> Option<(f64, f64)> {
    if !x.is_finite() || !y.is_finite() || !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return None;
    }
    let tolerance = SPOT_TOLERANCE_SHARE * mask.width.max(mask.height) as f64;
    let radius = tolerance.ceil() as i32;
    let x = x * mask.width as f64;
    let y = y * mask.height as f64;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let px = x.round() as i32 + dx;
            let py = y.round() as i32 + dy;
            if px >= 0
                && py >= 0
                && px < mask.width as i32
                && py < mask.height as i32
                && mask.get(px as u32, py as u32)
                && ((px as f64 - x).powi(2) + (py as f64 - y).powi(2)).sqrt() <= tolerance
            {
                return Some((x, y));
            }
        }
    }
    None
}
pub fn accept(mask: &Mask, answers: &[SpotAnswer]) -> SpotMap {
    let mut out = SpotMap::new();
    for a in answers {
        if !a.found {
            continue;
        }
        if let Some(point) = accepted(mask, a.x, a.y) {
            out.insert(a.name.clone(), point);
        }
    }
    out
}
/// LC6 (e): each found part's two points pass the spot acceptance (a part with a rejected point
/// is dropped); the kept parts of one `(name, side)` are sorted by their start along the side's
/// axis (x for top and bottom, y for left and right), a part's ends swapped when its end comes
/// first on that axis.
pub fn accept_parts(
    mask: &Mask,
    answers: &[PartsAnswer],
) -> BTreeMap<(String, String), Vec<PartEnds>> {
    let mut out = BTreeMap::<(String, String), Vec<PartEnds>>::new();
    for answer in answers {
        let vertical = matches!(answer.side.as_str(), "left" | "right");
        let axis = |p: (f64, f64)| if vertical { p.1 } else { p.0 };
        let kept = out
            .entry((answer.name.clone(), answer.side.clone()))
            .or_default();
        for part in &answer.found {
            if accepted(mask, part.start_x, part.start_y).is_none()
                || accepted(mask, part.end_x, part.end_y).is_none()
            {
                continue;
            }
            let mut ends = PartEnds {
                start: (part.start_x, part.start_y),
                end: (part.end_x, part.end_y),
            };
            if axis(ends.end) < axis(ends.start) {
                std::mem::swap(&mut ends.start, &mut ends.end);
            }
            kept.push(ends);
        }
        kept.sort_by(|p, q| axis(p.start).total_cmp(&axis(q.start)));
    }
    out
}
