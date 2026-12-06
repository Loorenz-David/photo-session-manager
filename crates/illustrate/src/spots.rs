use crate::{
    lines::{LineSpec, Rule, SpotRef},
    mask::Mask,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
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
pub fn accept(mask: &Mask, answers: &[SpotAnswer]) -> SpotMap {
    let mut out = SpotMap::new();
    let tolerance = SPOT_TOLERANCE_SHARE * mask.width.max(mask.height) as f64;
    let radius = tolerance.ceil() as i32;
    for a in answers {
        if !a.found
            || !a.x.is_finite()
            || !a.y.is_finite()
            || !(0.0..=1.0).contains(&a.x)
            || !(0.0..=1.0).contains(&a.y)
        {
            continue;
        }
        let x = a.x * mask.width as f64;
        let y = a.y * mask.height as f64;
        let mut valid = false;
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
                    valid = true;
                    break;
                }
            }
            if valid {
                break;
            }
        }
        if valid {
            out.insert(a.name.clone(), (x, y));
        }
    }
    out
}
