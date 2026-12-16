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
/// One parts line the spots call is asked about (LC6 (d)); `count` = the line's entry count,
/// told to the model (PM.2).
#[derive(Debug, Clone, PartialEq)]
pub struct PartsQuestion {
    pub name: String,
    pub side: Side,
    pub count: usize,
}
/// PM.1: the first word of an answer's side, lower case, letters only ("top, left to right" →
/// "top"; " LEFT — top to bottom" → "left"). Empty when the side has no letter.
pub fn side_word(side: &str) -> String {
    side.chars()
        .skip_while(|c| !c.is_alphabetic())
        .take_while(|c| c.is_alphabetic())
        .flat_map(char::to_lowercase)
        .collect()
}
/// PM.3: one span divided into `lengths.len()` touching segments in the proportions of
/// `lengths`, in order from the span's start to its end. Fewer than two lengths, or lengths that
/// do not give a positive finite total, return the span itself (nothing guessed).
pub fn split_span(span: PartEnds, lengths: &[f64]) -> Vec<PartEnds> {
    let total: f64 = lengths.iter().sum();
    if lengths.len() < 2
        || !total.is_finite()
        || total <= 0.0
        || lengths.iter().any(|l| !l.is_finite() || *l < 0.0)
    {
        return vec![span];
    }
    let at = |t: f64| {
        (
            span.start.0 + (span.end.0 - span.start.0) * t,
            span.start.1 + (span.end.1 - span.start.1) * t,
        )
    };
    let mut out = Vec::with_capacity(lengths.len());
    let mut run = 0.0;
    let mut start = span.start;
    for (i, length) in lengths.iter().enumerate() {
        run += length;
        let end = if i + 1 == lengths.len() {
            span.end
        } else {
            at(run / total)
        };
        out.push(PartEnds { start, end });
        start = end;
    }
    out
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
/// first on that axis. PM.1: the key is `(name trimmed and lower case, side_word(side))`, so
/// "Extension" / "top, left to right" answers the question `extension` along the top.
pub fn accept_parts(
    mask: &Mask,
    answers: &[PartsAnswer],
) -> BTreeMap<(String, String), Vec<PartEnds>> {
    let mut out = BTreeMap::<(String, String), Vec<PartEnds>>::new();
    for answer in answers {
        let side = side_word(&answer.side);
        let vertical = matches!(side.as_str(), "left" | "right");
        let axis = |p: (f64, f64)| if vertical { p.1 } else { p.0 };
        let kept = out
            .entry((answer.name.trim().to_lowercase(), side))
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
