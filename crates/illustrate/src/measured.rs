//! MV (08D §28.2): measured values check and complete model points. Within one view, a line
//! placed by rule (`extent`, `gap`) whose value is known gives the scale in pixels per cm; with
//! that scale a model point pair more than `MEASURED_TOLERANCE` off its measured value is
//! corrected, and a straight `spots` line with one named end found is completed. Without a scale
//! nothing changes. Points are drawing pixels, as `lines::place` gives them.
use crate::{
    lines::{Direction, Ends, LineSpec, Origin, Rule, Side, SpotRef},
    mask::Mask,
};

pub const MEASURED_TOLERANCE: f64 = 0.08;

/// Pixels per cm along each axis of one view; `None` when no rule line gives it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Scale {
    pub horizontal: Option<f64>,
    pub vertical: Option<f64>,
}

/// One placed line and its measured value in cm, offered as a scale source.
#[derive(Debug, Clone, PartialEq)]
pub struct ScaleSource {
    pub ends: Ends,
    pub cm: f64,
}

/// The end a model answered, the other one missing (MV.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpotEnd {
    A((f64, f64)),
    B((f64, f64)),
}

fn horizontal(a: (f64, f64), b: (f64, f64)) -> bool {
    (b.0 - a.0).abs() >= (b.1 - a.1).abs()
}

fn length(a: (f64, f64), b: (f64, f64)) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// The silhouette's bbox centre in the pixel coordinates of placed ends (as `lines::layout`).
fn centre(mask: &Mask) -> Option<(f64, f64)> {
    let b = mask.bbox()?;
    Some((f64::from(b.x0 + b.x1) / 2.0, f64::from(b.y0 + b.y1) / 2.0))
}

/// MV.1: the first rule-placed source along each axis (a horizontal pair gives `horizontal`, a
/// vertical one `vertical`); model and human sources, and sources with no positive length or cm,
/// give nothing. The caller passes the view's lines in order.
pub fn scale_of(sources: &[ScaleSource]) -> Scale {
    let mut scale = Scale::default();
    for source in sources {
        let (a, b) = (source.ends.a, source.ends.b);
        let px = length(a, b);
        if source.ends.origin != Origin::Rule
            || !(source.cm.is_finite() && source.cm > 0.0)
            || !(px.is_finite() && px > 0.0)
        {
            continue;
        }
        let slot = if horizontal(a, b) {
            &mut scale.horizontal
        } else {
            &mut scale.vertical
        };
        if slot.is_none() {
            *slot = Some(px / source.cm);
        }
    }
    scale
}

fn expected(cm: f64, per_cm: Option<f64>) -> Option<f64> {
    let px = cm * per_cm?;
    (cm.is_finite() && px.is_finite() && px > 0.0).then_some(px)
}

/// MV.2: a model-placed `spots`/`example` pair whose length differs from `cm × scale` by more
/// than `MEASURED_TOLERANCE` keeps its surer end (a `floor` end; else the end farther from the
/// silhouette's bbox centre, a tie keeping `a`) and moves the other along the pair's direction to
/// the expected length. `None` = unchanged (within tolerance, no scale, not a model pair).
pub fn correct(ends: &Ends, spec: &LineSpec, cm: f64, scale: &Scale, mask: &Mask) -> Option<Ends> {
    if ends.origin != Origin::Model {
        return None;
    }
    let floor = match &spec.rule {
        Rule::Spots { a, b } => (*a == SpotRef::Floor, *b == SpotRef::Floor),
        Rule::Example => (false, false),
        _ => return None,
    };
    let is_horizontal = horizontal(ends.a, ends.b);
    let want = expected(
        cm,
        if is_horizontal {
            scale.horizontal
        } else {
            scale.vertical
        },
    )?;
    let model = length(ends.a, ends.b);
    if model.is_nan() || model <= 0.0 || (model - want).abs() / want <= MEASURED_TOLERANCE {
        return None;
    }
    let keep_a = match floor {
        (true, _) => true,
        (_, true) => false,
        _ => {
            let c = centre(mask)?;
            length(ends.b, c) <= length(ends.a, c)
        }
    };
    let (kept, other) = if keep_a {
        (ends.a, ends.b)
    } else {
        (ends.b, ends.a)
    };
    let dir = ((other.0 - kept.0) / model, (other.1 - kept.1) / model);
    let moved = (kept.0 + dir.0 * want, kept.1 + dir.1 * want);
    let (a, b) = if keep_a { (kept, moved) } else { (moved, kept) };
    Some(Ends {
        a,
        b,
        origin: Origin::Model,
    })
}

/// MV.3: a straight `spots` line naming both ends, with one found (`found`) and the other not,
/// gets the missing end at `cm × scale` along the side's axis (x for top and bottom, y for left
/// and right), toward the silhouette's bbox centre (a centre level with the found end counts as
/// toward larger coordinates). `None` for an aligned line, a `floor` end, or no matching scale.
pub fn complete(
    spec: &LineSpec,
    found: SpotEnd,
    cm: f64,
    scale: &Scale,
    mask: &Mask,
) -> Option<Ends> {
    if spec.direction != Direction::Straight {
        return None;
    }
    let Rule::Spots {
        a: SpotRef::Named(_),
        b: SpotRef::Named(_),
    } = &spec.rule
    else {
        return None;
    };
    let along_x = matches!(spec.side, Side::Top | Side::Bottom);
    let want = expected(
        cm,
        if along_x {
            scale.horizontal
        } else {
            scale.vertical
        },
    )?;
    let c = centre(mask)?;
    let p = match found {
        SpotEnd::A(p) | SpotEnd::B(p) => p,
    };
    let toward = |from: f64, to: f64| if to >= from { want } else { -want };
    let derived = if along_x {
        (p.0 + toward(p.0, c.0), p.1)
    } else {
        (p.0, p.1 + toward(p.1, c.1))
    };
    let (a, b) = match found {
        SpotEnd::A(_) => (p, derived),
        SpotEnd::B(_) => (derived, p),
    };
    Some(Ends {
        a,
        b,
        origin: Origin::Model,
    })
}
