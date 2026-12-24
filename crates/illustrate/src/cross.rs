//! XG (CR40, book `08D` §24): where lines cross, the guide (extension) line is cut.
//!
//! Every composed drawing is first described as strokes (XG1): per line its extension lines, its
//! dimension segments, its two slash ticks and its number box. Crossings are found on the whole
//! strokes (XG2), the stroke that yields is chosen (XG3) and each cut extension is split into the
//! pieces `line_svg` draws (XG4). `pairs` (XG7) names the lines that cross for Settings, with a
//! suggested side. Pure geometry in the drawing's own pixels; no call, nothing stored.
use crate::{
    layer::{DrawnLine, Metrics, stacked_rows},
    lines::{
        Direction, DrawnLayout, Ends, LinePlacement, LineSpec, Origin, Placement, Rule, Side,
        drawn_layout, place,
    },
    mask::{Mask, PxBox},
    spots::SpotMap,
};
use std::collections::HashMap;

/// XG4 (a): line weights of clear space each side of the crossed stroke (plus its half weight).
pub const CROSSING_CLEARANCE: f64 = 2.0;
/// XG4 (d): a piece shorter than this many line weights is dropped (never the last one).
pub const MIN_PIECE: f64 = 4.0;
/// XG2 (b): two strokes closer to parallel than this (`|sin θ|`, about 10°) do not cross.
pub const MIN_CROSSING_SIN: f64 = 0.17;
/// XG3 (a): two extensions whose lengths differ by this many pixels or less are equally long.
pub const SAME_LENGTH: f64 = 1.0;

pub type Seg = ((f64, f64), (f64, f64));

/// XG1 (e): a number's halo box, in drawing pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumberBox {
    pub centre: (f64, f64),
    pub half: (f64, f64),
}
/// XG1 (b), XG4: one extension line: its whole stroke and the pieces drawn of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Extension {
    pub whole: Seg,
    pub pieces: Vec<Seg>,
}
/// XG1: what `line_svg` draws for one line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LineStrokes {
    pub extensions: Vec<Extension>,
    pub dimension: Vec<Seg>,
    pub ticks: Vec<Seg>,
    pub number: Option<NumberBox>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossingKind {
    ExtensionExtension,
    ExtensionDimension,
    ExtensionNumber,
    DimensionDimension,
}
/// XG2 (f): `lines` are the input indices, smaller first; `cut` the index whose extension is cut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    pub kind: CrossingKind,
    pub lines: (usize, usize),
    pub cut: Option<usize>,
    pub at: (f64, f64),
}
/// One `LineStrokes` per input line (empty for an unplaced one) and the crossings found.
#[derive(Debug, Clone, PartialEq)]
pub struct Strokes {
    pub lines: Vec<LineStrokes>,
    pub crossings: Vec<Crossing>,
}
/// XG7: two lines (by `spec.id`) that cross; `first` is the one cut more often.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinePair {
    pub first: String,
    pub second: String,
    pub side: Option<Side>,
}

fn sub(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 - b.0, a.1 - b.1)
}
fn cross2(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.1 - a.1 * b.0
}
fn length(s: Seg) -> f64 {
    (s.1.0 - s.0.0).hypot(s.1.1 - s.0.1)
}
const EPS: f64 = 1e-9;

/// XG1 (b): the drawn extension strokes of one laid-out line, exactly as `line_svg` drew them.
pub(crate) fn extension_wholes(l: &DrawnLayout, metrics: &Metrics, masked: bool) -> Vec<Seg> {
    l.extensions
        .iter()
        .map(|&(start, to)| {
            let dx = to.0 - start.0;
            let dy = to.1 - start.1;
            let len = dx.hypot(dy).max(1.0);
            let start = if !masked {
                (
                    start.0 + dx / len * metrics.tick * 0.25,
                    start.1 + dy / len * metrics.tick * 0.25,
                )
            } else {
                start
            };
            let end = (
                to.0 + dx / len * metrics.tick * 0.4,
                to.1 + dy / len * metrics.tick * 0.4,
            );
            (start, end)
        })
        .collect()
}

/// XG1 (a): the laid-out line at its stacked row, or `None` when it is not placed.
fn laid_out(
    line: &DrawnLine,
    row: u32,
    outline: PxBox,
    metrics: &Metrics,
    mask: Option<&Mask>,
) -> Option<DrawnLayout> {
    let Placement::Placed(e) = &line.placement else {
        return None;
    };
    let mut spec = line.spec.clone();
    spec.row = row;
    Some(drawn_layout(e, &spec, outline, metrics, mask))
}

/// XG1: the whole strokes of one line (each extension's `pieces` = `[whole]`).
fn line_strokes(
    line: &DrawnLine,
    l: &DrawnLayout,
    metrics: &Metrics,
    numbers: bool,
    masked: bool,
) -> LineStrokes {
    let extensions = extension_wholes(l, metrics, masked)
        .into_iter()
        .map(|whole| Extension {
            whole,
            pieces: vec![whole],
        })
        .collect();
    let (a, b) = l.line;
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = dx.hypot(dy);
    if len <= 1.0 {
        return LineStrokes {
            extensions,
            ..Default::default()
        };
    }
    let ux = dx / len;
    let uy = dy / len;
    // XG1 (c): today's number gap around the middle.
    let gap = if numbers && line.spec.number_side.is_none() {
        line.label
            .as_ref()
            .map(|label| {
                (label.chars().count() as f64 * metrics.font * 0.70 + metrics.font * 0.75)
                    .min(len * 0.8)
            })
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let dimension = if gap > 0.0 {
        let mid = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
        let left = (mid.0 - ux * gap * 0.5, mid.1 - uy * gap * 0.5);
        let right = (mid.0 + ux * gap * 0.5, mid.1 + uy * gap * 0.5);
        vec![(a, left), (right, b)]
    } else {
        vec![(a, b)]
    };
    // XG1 (d): today's slash ticks.
    let ticks = slash_ticks(a, b, (ux, uy), metrics.tick);
    // XG1 (e): the halo box `compose` already whitens.
    let number = match &line.label {
        Some(label) if numbers && label.chars().any(|c| !c.is_whitespace()) => {
            let n = label.chars().count() as f64;
            let along = n * metrics.font * 0.42 + metrics.font * 0.15;
            let across = metrics.font * 0.55;
            Some(NumberBox {
                centre: l.label_at,
                half: if l.label_deg.abs() > 45.0 {
                    (across, along)
                } else {
                    (along, across)
                },
            })
        }
        _ => None,
    };
    LineStrokes {
        extensions,
        dimension,
        ticks,
        number,
    }
}

/// XG1 (d): the slash ticks at both ends of the dimension line `a`–`b` (unit direction `u`).
pub(crate) fn slash_ticks(a: (f64, f64), b: (f64, f64), u: (f64, f64), tick: f64) -> Vec<Seg> {
    let (ux, uy) = u;
    [a, b]
        .into_iter()
        .map(|e| {
            let vx = (ux - uy) * tick;
            let vy = (uy + ux) * tick;
            ((e.0 - vx, e.1 + vy), (e.0 + vx, e.1 - vy))
        })
        .collect()
}

/// XG2 (b): where `e` and `o` cross: the point, the distance along `e` from its start, `|sin θ|`.
fn segments_cross(e: Seg, o: Seg) -> Option<((f64, f64), f64, f64)> {
    let r = sub(e.1, e.0);
    let s = sub(o.1, o.0);
    let (lr, ls) = (r.0.hypot(r.1), s.0.hypot(s.1));
    if lr <= EPS || ls <= EPS {
        return None;
    }
    let denom = cross2(r, s);
    let sin = denom.abs() / (lr * ls);
    if sin < MIN_CROSSING_SIN {
        return None;
    }
    let qp = sub(o.0, e.0);
    let t = cross2(qp, s) / denom;
    let u = cross2(qp, r) / denom;
    if !(-EPS..=1.0 + EPS).contains(&t) || !(-EPS..=1.0 + EPS).contains(&u) {
        return None;
    }
    let t = t.clamp(0.0, 1.0);
    Some(((e.0.0 + t * r.0, e.0.1 + t * r.1), t * lr, sin))
}

/// XG2 (c), XG4 (c): the stretch of `e` inside the box (grown by `grow` on every side), as
/// distances from `e`'s start; `None` when it does not meet the closed box.
pub(crate) fn box_stretch(e: Seg, b: NumberBox, grow: f64) -> Option<(f64, f64)> {
    let r = sub(e.1, e.0);
    let lr = r.0.hypot(r.1);
    if lr <= EPS {
        return None;
    }
    let (x0, x1) = (b.centre.0 - b.half.0 - grow, b.centre.0 + b.half.0 + grow);
    let (y0, y1) = (b.centre.1 - b.half.1 - grow, b.centre.1 + b.half.1 + grow);
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for (p, q) in [
        (-r.0, e.0.0 - x0),
        (r.0, x1 - e.0.0),
        (-r.1, e.0.1 - y0),
        (r.1, y1 - e.0.1),
    ] {
        if p.abs() <= EPS {
            if q < -EPS {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                lo = lo.max(t);
            } else {
                hi = hi.min(t);
            }
        }
    }
    (lo <= hi + EPS).then_some((lo * lr, hi.max(lo) * lr))
}

/// Point-to-segment distance.
fn distance_to(p: (f64, f64), s: Seg) -> f64 {
    let r = sub(s.1, s.0);
    let l2 = r.0 * r.0 + r.1 * r.1;
    let t = if l2 <= EPS {
        0.0
    } else {
        (((p.0 - s.0.0) * r.0 + (p.1 - s.0.1) * r.1) / l2).clamp(0.0, 1.0)
    };
    (p.0 - (s.0.0 + t * r.0)).hypot(p.1 - (s.0.1 + t * r.1))
}

/// XG2 (e): `e` is a guide of one end of the other line's dimension line too.
fn shared_guide(e: Seg, dimension: Option<Seg>, tick: f64) -> bool {
    let Some((a, b)) = dimension else {
        return false;
    };
    let r = sub(e.1, e.0);
    let s = sub(b, a);
    let (lr, ls) = (r.0.hypot(r.1), s.0.hypot(s.1));
    if lr <= EPS || ls <= EPS {
        return false;
    }
    let cos = (r.0 * s.0 + r.1 * s.1).abs() / (lr * ls);
    cos < MIN_CROSSING_SIN && (distance_to(a, e) <= tick || distance_to(b, e) <= tick)
}

/// XG4 (d): the pieces of `whole` left by the removed stretches (distances from its start).
fn cut_pieces(whole: Seg, removed: &[(f64, f64)], lw: f64) -> Vec<Seg> {
    if removed.is_empty() {
        return vec![whole];
    }
    let l = length(whole);
    let mut spans: Vec<(f64, f64)> = removed
        .iter()
        .map(|&(a, b)| (a.max(0.0), b.min(l)))
        .filter(|(a, b)| a < b)
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (a, b) in spans {
        match merged.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    let mut left = Vec::new();
    let mut from = 0.0;
    for (a, b) in &merged {
        left.push((from, *a));
        from = *b;
    }
    left.push((from, l));
    let at = |t: f64| {
        if t <= 0.0 {
            whole.0
        } else if t >= l {
            whole.1
        } else {
            (
                whole.0.0 + (whole.1.0 - whole.0.0) * t / l,
                whole.0.1 + (whole.1.1 - whole.0.1) * t / l,
            )
        }
    };
    left.into_iter()
        .filter(|&(a, b)| b - a > EPS && (b - a >= MIN_PIECE * lw || b >= l))
        .map(|(a, b)| (at(a), at(b)))
        .collect()
}

/// XG1–XG4: the strokes of a composed drawing, the crossings and the cut extensions.
pub fn strokes(
    width: u32,
    height: u32,
    lines: &[DrawnLine],
    numbers: bool,
    outline: PxBox,
    mask: Option<&Mask>,
) -> Strokes {
    let metrics = Metrics::for_drawing(width, height);
    let rows = stacked_rows(lines);
    let layouts: Vec<Option<DrawnLayout>> = lines
        .iter()
        .zip(&rows)
        .map(|(line, row)| laid_out(line, *row, outline, &metrics, mask))
        .collect();
    let out: Vec<LineStrokes> = lines
        .iter()
        .zip(&layouts)
        .map(|(line, l)| {
            l.as_ref().map_or_else(LineStrokes::default, |l| {
                line_strokes(line, l, &metrics, numbers, mask.is_some())
            })
        })
        .collect();
    let boxes: Vec<Option<NumberBox>> = out.iter().map(|s| s.number).collect();
    let ids: Vec<&str> = lines.iter().map(|l| l.spec.id.as_str()).collect();
    let dimensions: Vec<Option<Seg>> = layouts.iter().map(|l| l.as_ref().map(|l| l.line)).collect();
    cut(
        &ids,
        &dimensions,
        out,
        metrics.line_width,
        metrics.tick,
        &|k, e, grow| boxes[k].and_then(|b| box_stretch(e, b, grow)),
    )
}

/// XG2–XG4 on strokes laid out by the caller: `ids` are the lines' ids (two strokes of one id
/// never cut each other), `dimensions` each line's whole dimension line (`None` = not placed),
/// `lw` and `tick` the line weight and tick reach. `number_stretch(k, e, grow)` is the stretch of
/// `e` inside line `k`'s number box grown by `grow`, as distances from `e`'s start (the old
/// composition's axis-aligned box, the sheet's turned one).
pub(crate) fn cut(
    ids: &[&str],
    dimensions: &[Option<Seg>],
    mut out: Vec<LineStrokes>,
    lw: f64,
    tick: f64,
    number_stretch: &dyn Fn(usize, Seg, f64) -> Option<(f64, f64)>,
) -> Strokes {
    let h = (0.5 + CROSSING_CLEARANCE) * lw;
    let mut crossings = Vec::new();
    // [line][extension] → removed stretches.
    let mut removed: Vec<Vec<Vec<(f64, f64)>>> = out
        .iter()
        .map(|s| vec![Vec::new(); s.extensions.len()])
        .collect();
    let dimension_of = |k: usize| dimensions[k];
    for i in 0..ids.len() {
        for j in i + 1..ids.len() {
            if dimensions[i].is_none() || dimensions[j].is_none() || ids[i] == ids[j] {
                continue;
            }
            let (si, sj) = (&out[i], &out[j]);
            // E of i, then E of j (XG2 (f)).
            for (own, other) in [(i, j), (j, i)] {
                let (so, sx) = if own == i { (si, sj) } else { (sj, si) };
                let other_dimension = (!sx.dimension.is_empty())
                    .then(|| dimension_of(other))
                    .flatten();
                for (k, e) in so.extensions.iter().enumerate() {
                    let e = e.whole;
                    if own == i {
                        for (m, o) in sx.extensions.iter().enumerate() {
                            let Some((at, t_e, sin)) = segments_cross(e, o.whole) else {
                                continue;
                            };
                            let (le, lo) = (length(e), length(o.whole));
                            let cut_i = if (le - lo).abs() <= SAME_LENGTH {
                                false
                            } else {
                                le > lo
                            };
                            let half = h / sin;
                            if cut_i {
                                removed[i][k].push((t_e - half, t_e + half));
                            } else {
                                let t_o = (at.0 - o.whole.0.0).hypot(at.1 - o.whole.0.1);
                                removed[j][m].push((t_o - half, t_o + half));
                            }
                            crossings.push(Crossing {
                                kind: CrossingKind::ExtensionExtension,
                                lines: (i, j),
                                cut: Some(if cut_i { i } else { j }),
                                at,
                            });
                        }
                    }
                    let mut push = |kind, at, span: (f64, f64)| {
                        removed[own][k].push(span);
                        crossings.push(Crossing {
                            kind,
                            lines: (i, j),
                            cut: Some(own),
                            at,
                        });
                    };
                    if !shared_guide(e, other_dimension, tick) {
                        for o in sx.dimension.iter().chain(&sx.ticks) {
                            if let Some((at, t, sin)) = segments_cross(e, *o) {
                                let half = h / sin;
                                push(CrossingKind::ExtensionDimension, at, (t - half, t + half));
                            }
                        }
                    }
                    if let Some((a, z)) = number_stretch(other, e, 0.0) {
                        let l = length(e);
                        let mid = (a + z) * 0.5 / l;
                        let at = (e.0.0 + (e.1.0 - e.0.0) * mid, e.0.1 + (e.1.1 - e.0.1) * mid);
                        let span =
                            number_stretch(other, e, CROSSING_CLEARANCE * lw).unwrap_or((a, z));
                        push(CrossingKind::ExtensionNumber, at, span);
                    }
                }
            }
            for d in &out[i].dimension {
                for o in &out[j].dimension {
                    if let Some((at, _, _)) = segments_cross(*d, *o) {
                        crossings.push(Crossing {
                            kind: CrossingKind::DimensionDimension,
                            lines: (i, j),
                            cut: None,
                            at,
                        });
                    }
                }
            }
        }
    }
    for (line, cuts) in out.iter_mut().zip(&removed) {
        for (extension, cut) in line.extensions.iter_mut().zip(cuts) {
            extension.pieces = cut_pieces(extension.whole, cut, lw);
        }
    }
    Strokes {
        lines: out,
        crossings,
    }
}

fn opposite(side: Side) -> Side {
    match side {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

/// XG7 (b): the summed `whole` length of the extensions of `first`'s lines laid out on `side` at
/// `row` (an `extent` line whose ends came from its rule placed again on that side first).
fn guides_total(
    members: &[(&DrawnLine, &Ends)],
    side: Side,
    row: u32,
    outline: PxBox,
    metrics: &Metrics,
    mask: Option<&Mask>,
) -> f64 {
    members
        .iter()
        .map(|(line, ends)| {
            let spec = LineSpec {
                side,
                row,
                ..line.spec.clone()
            };
            let ends = match (&spec.rule, ends.origin, mask) {
                (Rule::Extent, Origin::Rule, Some(mask)) => {
                    match place(mask, &spec, &SpotMap::new(), None) {
                        Placement::Placed(e) => e,
                        Placement::Unplaced(_) => (*ends).clone(),
                    }
                }
                _ => (*ends).clone(),
            };
            let l = drawn_layout(&ends, &spec, outline, metrics, mask);
            extension_wholes(&l, metrics, mask.is_some())
                .into_iter()
                .map(length)
                .sum::<f64>()
        })
        .sum()
}

/// XG7: the lines that cross, the one cut more often first, with a side that would shorten its
/// guide lines by more than a tick.
pub fn pairs(
    width: u32,
    height: u32,
    lines: &[DrawnLine],
    numbers: bool,
    outline: PxBox,
    mask: Option<&Mask>,
) -> Vec<LinePair> {
    let s = strokes(width, height, lines, numbers, outline, mask);
    let metrics = Metrics::for_drawing(width, height);
    let rows = stacked_rows(lines);
    let first_index = |id: &str| lines.iter().position(|l| l.spec.id == id).unwrap_or(0);
    // Unordered pair (earlier id first) → cuts per id, in order of first appearance.
    let mut order: Vec<(String, String)> = Vec::new();
    let mut cuts: HashMap<(String, String), (usize, usize)> = HashMap::new();
    for c in &s.crossings {
        let (a, b) = (&lines[c.lines.0].spec.id, &lines[c.lines.1].spec.id);
        let key = if first_index(a) <= first_index(b) {
            (a.clone(), b.clone())
        } else {
            (b.clone(), a.clone())
        };
        let entry = cuts.entry(key.clone()).or_insert_with(|| {
            order.push(key.clone());
            (0, 0)
        });
        if let Some(cut) = c.cut {
            if lines[cut].spec.id == key.0 {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }
    let mut out: Vec<LinePair> = order
        .into_iter()
        .map(|key| {
            let (n0, n1) = cuts[&key];
            let (first, second) = if n1 > n0 {
                (key.1, key.0)
            } else {
                (key.0, key.1)
            };
            let side = suggested_side(lines, &rows, &s, &first, outline, &metrics, mask);
            LinePair {
                first,
                second,
                side,
            }
        })
        .collect();
    out.sort_by_key(|p| (first_index(&p.first), first_index(&p.second)));
    out
}

fn suggested_side(
    lines: &[DrawnLine],
    rows: &[u32],
    s: &Strokes,
    first: &str,
    outline: PxBox,
    metrics: &Metrics,
    mask: Option<&Mask>,
) -> Option<Side> {
    let members: Vec<(usize, &DrawnLine, &Ends)> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.spec.id == first)
        .filter_map(|(k, l)| match &l.placement {
            Placement::Placed(e) => Some((k, l, e)),
            Placement::Unplaced(_) => None,
        })
        .collect();
    let spec = &members.first()?.1.spec;
    if spec.placement != LinePlacement::Outside || spec.direction != Direction::Straight {
        return None;
    }
    let side = opposite(spec.side);
    // The lowest row of the other side no other drawn Outside line holds (as `stacked_rows`).
    let held: Vec<u32> = lines
        .iter()
        .zip(rows)
        .filter(|(l, _)| {
            l.spec.id != first
                && matches!(l.placement, Placement::Placed(_))
                && l.label.is_some()
                && l.spec.placement == LinePlacement::Outside
                && l.spec.side == side
        })
        .map(|(_, r)| *r)
        .collect();
    let row = (0..).find(|r| !held.contains(r)).unwrap_or(0);
    let now: f64 = members
        .iter()
        .flat_map(|(k, _, _)| &s.lines[*k].extensions)
        .map(|e| length(e.whole))
        .sum();
    let there = guides_total(
        &members.iter().map(|(_, l, e)| (*l, *e)).collect::<Vec<_>>(),
        side,
        row,
        outline,
        metrics,
        mask,
    );
    (there < now - metrics.tick).then_some(side)
}
