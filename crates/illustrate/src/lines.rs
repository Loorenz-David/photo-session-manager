use crate::{
    mask::{Mask, PxBox},
    spots::SpotMap,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Straight,
    Aligned,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GapPick {
    Outermost,
    Widest,
    Nth(u32),
}
impl Serialize for GapPick {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Outermost => s.serialize_str("outermost"),
            Self::Widest => s.serialize_str("widest"),
            Self::Nth(n) => serde_json::json!({"nth":n}).serialize(s),
        }
    }
}
impl<'de> Deserialize<'de> for GapPick {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        match &v {
            serde_json::Value::String(s) if s == "outermost" => Ok(Self::Outermost),
            serde_json::Value::String(s) if s == "widest" => Ok(Self::Widest),
            serde_json::Value::Object(o) if o.len() == 1 => o
                .get("nth")
                .and_then(|v| v.as_u64())
                .filter(|n| *n > 0 && *n <= u32::MAX as u64)
                .map(|n| Self::Nth(n as u32))
                .ok_or_else(|| serde::de::Error::custom("invalid gap pick")),
            _ => Err(serde::de::Error::custom("invalid gap pick")),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpotRef {
    Named(String),
    Floor,
}
impl Serialize for SpotRef {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Floor => s.serialize_str("floor"),
            Self::Named(name) => serde_json::json!({"spot":name}).serialize(s),
        }
    }
}
impl<'de> Deserialize<'de> for SpotRef {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        match v {
            serde_json::Value::String(s) if s == "floor" => Ok(Self::Floor),
            serde_json::Value::Object(o) if o.len() == 1 => o
                .get("spot")
                .and_then(|v| v.as_str())
                .map(|s| Self::Named(s.into()))
                .ok_or_else(|| serde::de::Error::custom("invalid spot")),
            _ => Err(serde::de::Error::custom("invalid spot")),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum Rule {
    Extent,
    Example,
    Gap {
        at: f64,
        pick: GapPick,
    },
    Spots {
        a: SpotRef,
        b: SpotRef,
    },
    /// LC6: one segment per entry of a list field, each part found by the spots call or
    /// placed by hand (`place_parts`); `place` never places it.
    Parts {
        part: String,
        total: bool,
    },
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineSpec {
    pub id: String,
    #[serde(flatten)]
    pub rule: Rule,
    pub side: Side,
    #[serde(default)]
    pub beside: bool,
    #[serde(default)]
    pub moved: bool,
    #[serde(default)]
    pub row: u32,
    #[serde(default = "default_direction")]
    pub direction: Direction,
    #[serde(default)]
    pub flip: bool,
    #[serde(default)]
    pub placement: LinePlacement,
    #[serde(default = "half")]
    pub across_height: f64,
    #[serde(default)]
    pub distance: f64,
    #[serde(default)]
    pub number_side: Option<NumberSide>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumberSide {
    Above,
    Below,
    Left,
    Right,
}
pub const NUMBER_GAP: f64 = 0.75;
fn half() -> f64 {
    0.5
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinePlacement {
    #[default]
    Outside,
    Across,
}
pub const EXTENSION_GAP: f64 = 0.25;
fn default_direction() -> Direction {
    Direction::Straight
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Rule,
    Model,
    Human,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Ends {
    pub a: (f64, f64),
    pub b: (f64, f64),
    pub origin: Origin,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Unplaced {
    NoEmptySpan,
    SpotNotFound(String),
    NoOutline,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Placement {
    Placed(Ends),
    Unplaced(Unplaced),
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormEnds {
    pub a: (f64, f64),
    pub b: (f64, f64),
}
/// LC6 (e): one part the spots call found, normalised, its start before its end along the side.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PartEnds {
    pub start: (f64, f64),
    pub end: (f64, f64),
}
#[derive(Debug, Clone, PartialEq)]
pub enum PartsUnplaced {
    Count { found: usize, wanted: usize },
    NotFound,
    NoOutline,
}
#[derive(Debug, Clone, PartialEq)]
pub enum PartsPlacement {
    Placed(Vec<Ends>),
    Unplaced(PartsUnplaced),
}
#[derive(Debug, Clone, PartialEq)]
pub struct LineLayout {
    pub line: ((f64, f64), (f64, f64)),
    pub extensions: [((f64, f64), (f64, f64)); 2],
    pub label_at: (f64, f64),
    pub label_deg: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct DrawnLayout {
    pub line: ((f64, f64), (f64, f64)),
    pub extensions: Vec<((f64, f64), (f64, f64))>,
    pub label_at: (f64, f64),
    pub label_deg: f64,
}

/// Layout of the visible strokes. Measured ends remain those of `layout`.
pub fn drawn_layout(
    ends: &Ends,
    spec: &LineSpec,
    outline: PxBox,
    metrics: &crate::layer::Metrics,
    mask: Option<&Mask>,
) -> DrawnLayout {
    if spec.placement == LinePlacement::Across {
        let (a, b) = match (&spec.rule, ends.origin, mask) {
            (Rule::Gap { .. }, Origin::Rule, Some(mask)) => {
                let xm = ((ends.a.0 + ends.b.0) / 2.0).round() as i64;
                let yg = ends.a.1.round() as i64;
                let inside = |x: i64, y: i64| -> bool {
                    x >= 0
                        && y >= 0
                        && x < mask.width as i64
                        && y < mask.height as i64
                        && mask.get(x as u32, y as u32)
                };
                if inside(xm, yg) {
                    (ends.a, ends.b)
                } else {
                    let underside = ((outline.y0 as i64)..yg)
                        .rev()
                        .find(|&y| inside(xm, y))
                        .map_or(outline.y0 as i64, |y| y + 1);
                    let floor = outline.y1 as f64;
                    let y =
                        (floor - spec.across_height * (floor - underside as f64)).round() as i64;
                    if inside(xm, y) {
                        (ends.a, ends.b)
                    } else {
                        let left = (outline.x0 as i64..xm).rev().find(|&x| inside(x, y));
                        let right = (xm + 1..=outline.x1 as i64).find(|&x| inside(x, y));
                        match (left, right) {
                            (Some(l), Some(r)) if l + 1 < r => {
                                (((l + 1) as f64, y as f64), ((r - 1) as f64, y as f64))
                            }
                            _ => (ends.a, ends.b),
                        }
                    }
                }
            }
            _ => (ends.a, ends.b),
        };
        let mut angle = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
        if angle < -90.0 {
            angle += 180.0;
        }
        if angle >= 90.0 {
            angle -= 180.0;
        }
        let mut label_at = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        match spec.number_side {
            Some(NumberSide::Above) => label_at.1 -= NUMBER_GAP * metrics.font,
            Some(NumberSide::Below) => label_at.1 += NUMBER_GAP * metrics.font,
            Some(NumberSide::Left) => label_at.0 -= NUMBER_GAP * metrics.font,
            Some(NumberSide::Right) => label_at.0 += NUMBER_GAP * metrics.font,
            None => {}
        }
        return DrawnLayout {
            line: (a, b),
            extensions: Vec::new(),
            label_at,
            label_deg: angle,
        };
    }
    let l = layout(ends, spec, outline, metrics);
    if mask.is_none() {
        return DrawnLayout {
            line: l.line,
            extensions: l.extensions.to_vec(),
            label_at: l.label_at,
            label_deg: l.label_deg,
        };
    }
    let mut extensions = Vec::new();
    for (from, to) in l.extensions {
        let dx = to.0 - from.0;
        let dy = to.1 - from.1;
        let len = dx.hypot(dy);
        if len <= 0.0 {
            continue;
        }
        let dir = (dx / len, dy / len);
        let last = mask.and_then(|m| {
            // LA1 (a): the largest opaque sample, searched from the far end.
            (0..=len.floor() as i64).rev().find(|&s| {
                let x = (from.0 + s as f64 * dir.0).round() as i64;
                let y = (from.1 + s as f64 * dir.1).round() as i64;
                x >= 0
                    && y >= 0
                    && x < m.width as i64
                    && y < m.height as i64
                    && m.get(x as u32, y as u32)
            })
        });
        let distance = last.map_or(0.0, |s| s as f64) + EXTENSION_GAP * metrics.tick;
        if distance >= len {
            continue;
        }
        extensions.push(((from.0 + dir.0 * distance, from.1 + dir.1 * distance), to));
    }
    DrawnLayout {
        line: l.line,
        extensions,
        label_at: l.label_at,
        label_deg: l.label_deg,
    }
}

pub fn place(mask: &Mask, spec: &LineSpec, model: &SpotMap, human: Option<NormEnds>) -> Placement {
    let Some(b) = mask.bbox() else {
        return Placement::Unplaced(Unplaced::NoOutline);
    };
    if let Some(h) = human {
        return Placement::Placed(Ends {
            a: (h.a.0 * mask.width as f64, h.a.1 * mask.height as f64),
            b: (h.b.0 * mask.width as f64, h.b.1 * mask.height as f64),
            origin: Origin::Human,
        });
    }
    let points = match &spec.rule {
        Rule::Example => {
            let a = model.get(&format!("example:{}:a", spec.id));
            let b = model.get(&format!("example:{}:b", spec.id));
            match (a, b) {
                (Some(a), Some(b)) => (*a, *b),
                _ => return Placement::Unplaced(Unplaced::SpotNotFound(spec.id.clone())),
            }
        }
        Rule::Parts { .. } => return Placement::Unplaced(Unplaced::NoOutline),
        Rule::Extent => match spec.side {
            Side::Top => ((b.x0 as f64, b.y0 as f64), (b.x1 as f64, b.y0 as f64)),
            Side::Bottom => ((b.x0 as f64, b.y1 as f64), (b.x1 as f64, b.y1 as f64)),
            Side::Left => ((b.x0 as f64, b.y0 as f64), (b.x0 as f64, b.y1 as f64)),
            Side::Right => ((b.x1 as f64, b.y0 as f64), (b.x1 as f64, b.y1 as f64)),
        },
        Rule::Gap { at, pick } => {
            if !(*at > 0.0 && *at < 1.0) {
                return Placement::Unplaced(Unplaced::NoEmptySpan);
            }
            let y = b.y1 - (*at * (b.y1 - b.y0) as f64).round() as u32;
            let mut runs = Vec::<(u32, u32)>::new();
            let mut start = None;
            for x in b.x0..=b.x1 + 1 {
                let solid = x <= b.x1 && mask.get(x, y);
                match (solid, start) {
                    (true, None) => start = Some(x),
                    (false, Some(a)) => {
                        runs.push((a, x - 1));
                        start = None
                    }
                    _ => {}
                }
            }
            if runs.len() < 2 {
                return Placement::Unplaced(Unplaced::NoEmptySpan);
            }
            let spans: Vec<_> = runs
                .windows(2)
                .filter_map(|r| (r[0].1 + 1 < r[1].0).then_some((r[0].1 + 1, r[1].0 - 1)))
                .collect();
            let span = match pick {
                GapPick::Outermost => {
                    Some((runs.first().unwrap().1 + 1, runs.last().unwrap().0 - 1))
                }
                GapPick::Widest => spans
                    .iter()
                    .copied()
                    .max_by_key(|(a, z)| (z - a, u32::MAX - *a)),
                GapPick::Nth(n) => spans.get(*n as usize - 1).copied(),
            };
            let Some((a, z)) = span else {
                return Placement::Unplaced(Unplaced::NoEmptySpan);
            };
            ((a as f64, y as f64), (z as f64, y as f64))
        }
        Rule::Spots { a, b: second } => {
            let get = |spot: &SpotRef| -> Option<(f64, f64)> {
                match spot {
                    SpotRef::Named(n) => model.get(n).copied(),
                    SpotRef::Floor => None,
                }
            };
            let pa = get(a);
            let pb = get(second);
            let missing = |s: &SpotRef| match s {
                SpotRef::Named(n) => n.clone(),
                SpotRef::Floor => "floor".into(),
            };
            if pa.is_none() && *a != SpotRef::Floor {
                return Placement::Unplaced(Unplaced::SpotNotFound(missing(a)));
            }
            if pb.is_none() && *second != SpotRef::Floor {
                return Placement::Unplaced(Unplaced::SpotNotFound(missing(second)));
            }
            match (pa, pb) {
                (Some(p), Some(q)) => (p, q),
                (Some(p), None) => (p, (p.0, b.y1 as f64)),
                (None, Some(q)) => ((q.0, b.y1 as f64), q),
                _ => return Placement::Unplaced(Unplaced::SpotNotFound("floor".into())),
            }
        }
    };
    Placement::Placed(Ends {
        a: points.0,
        b: points.1,
        origin: if matches!(spec.rule, Rule::Spots { .. } | Rule::Example) {
            Origin::Model
        } else {
            Origin::Rule
        },
    })
}

/// LC6 (f): the `count` segments of a parts line. Human points for every part win outright;
/// otherwise the model's sorted parts must number exactly `count` (a part with human points
/// still takes them); none found, or the call could not run → `NotFound`. Each segment runs from
/// the part's start to its end; `layout` puts it on the line's side at its row.
pub fn place_parts(
    mask: &Mask,
    spec: &LineSpec,
    model: Option<&[PartEnds]>,
    human: &[Option<NormEnds>],
    count: usize,
) -> PartsPlacement {
    let _ = spec;
    if mask.bbox().is_none() {
        return PartsPlacement::Unplaced(PartsUnplaced::NoOutline);
    }
    let (w, h) = (mask.width as f64, mask.height as f64);
    let human_at = |i: usize| human.get(i).copied().flatten();
    let from_human = |n: NormEnds| Ends {
        a: (n.a.0 * w, n.a.1 * h),
        b: (n.b.0 * w, n.b.1 * h),
        origin: Origin::Human,
    };
    if (0..count).all(|i| human_at(i).is_some()) {
        return PartsPlacement::Placed((0..count).filter_map(human_at).map(from_human).collect());
    }
    let parts = match model {
        Some(parts) if !parts.is_empty() => parts,
        _ => return PartsPlacement::Unplaced(PartsUnplaced::NotFound),
    };
    if parts.len() != count {
        return PartsPlacement::Unplaced(PartsUnplaced::Count {
            found: parts.len(),
            wanted: count,
        });
    }
    PartsPlacement::Placed(
        parts
            .iter()
            .enumerate()
            .map(|(i, part)| match human_at(i) {
                Some(n) => from_human(n),
                None => Ends {
                    a: (part.start.0 * w, part.start.1 * h),
                    b: (part.end.0 * w, part.end.1 * h),
                    origin: Origin::Model,
                },
            })
            .collect(),
    )
}

pub fn layout(
    ends: &Ends,
    spec: &LineSpec,
    outline: PxBox,
    metrics: &crate::layer::Metrics,
) -> LineLayout {
    let off = metrics.base + metrics.step * (spec.row as f64 + spec.distance);
    let (a, b) = ends.a;
    let (c, d) = ends.b;
    let (u, v) = if spec.direction == Direction::Aligned {
        let dx = c - a;
        let dy = d - b;
        let len = dx.hypot(dy).max(1e-9);
        let mut n = (-dy / len, dx / len);
        let mid = ((a + c) / 2.0, (b + d) / 2.0);
        let centre = (
            (outline.x0 + outline.x1) as f64 / 2.0,
            (outline.y0 + outline.y1) as f64 / 2.0,
        );
        if n.0 * (mid.0 - centre.0) + n.1 * (mid.1 - centre.1) < 0.0 {
            n = (-n.0, -n.1);
        }
        if spec.flip {
            n = (-n.0, -n.1);
        }
        (
            (a + n.0 * off, b + n.1 * off),
            (c + n.0 * off, d + n.1 * off),
        )
    } else {
        match spec.side {
            Side::Top => ((a, outline.y0 as f64 - off), (c, outline.y0 as f64 - off)),
            Side::Bottom => ((a, outline.y1 as f64 + off), (c, outline.y1 as f64 + off)),
            Side::Left => ((outline.x0 as f64 - off, b), (outline.x0 as f64 - off, d)),
            Side::Right => ((outline.x1 as f64 + off, b), (outline.x1 as f64 + off, d)),
        }
    };
    let mut angle = (v.1 - u.1).atan2(v.0 - u.0).to_degrees();
    if angle < -90.0 {
        angle += 180.0;
    }
    if angle >= 90.0 {
        angle -= 180.0;
    }
    let mut label_at = ((u.0 + v.0) / 2.0, (u.1 + v.1) / 2.0);
    match spec.number_side {
        Some(NumberSide::Above) => label_at.1 -= NUMBER_GAP * metrics.font,
        Some(NumberSide::Below) => label_at.1 += NUMBER_GAP * metrics.font,
        Some(NumberSide::Left) => label_at.0 -= NUMBER_GAP * metrics.font,
        Some(NumberSide::Right) => label_at.0 += NUMBER_GAP * metrics.font,
        None => {}
    }
    LineLayout {
        line: (u, v),
        extensions: [(ends.a, u), (ends.b, v)],
        label_at,
        label_deg: angle,
    }
}

/// Inverse of the Across gap's underside-to-floor placement. Only points in an
/// opening, with solid material at both ends, have a useful inverse height. Two drawn
/// ends that differ in y take their mean y (RC.4, as RC.2 (c) does for `at`).
pub fn across_height_of(mask: &Mask, ends: ((f64, f64), (f64, f64))) -> Option<f64> {
    let b = mask.bbox()?;
    let x = ((ends.0.0 + ends.1.0) * 0.5).round() as u32;
    let y = ((ends.0.1 + ends.1.1) * 0.5).round() as u32;
    if x >= mask.width || y >= mask.height || mask.get(x, y) {
        return None;
    }
    let underside = (b.y0..y)
        .rev()
        .find(|&r| mask.get(x, r))
        .map_or(b.y0, |r| r + 1);
    let floor = b.y1 as f64;
    let span = floor - underside as f64;
    (span > 0.0 && y as f64 > underside as f64 && (y as f64) < floor)
        .then_some((floor - y as f64) / span)
}
