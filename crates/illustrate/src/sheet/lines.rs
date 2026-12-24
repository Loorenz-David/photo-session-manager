//! MC-DI9: lines and numbers on the sheet. Sizes are fixed on the 1600 px sheet, never relative
//! to the drawing (§32 point 8): numbers 68 px Inter Medium, lines 4 px, ticks 12 px; Outside
//! lines in fixed rows (80 px above and below the box, 60 px left and right, 90 px per further
//! row); the guide's `distance` is not used here. Numbers never touch the piece or each other
//! (§32 point 9): each one takes the first clear place in a fixed order of tries. Crossings are
//! cut on the final positions (§24).
//!
//! The old composition (`compose`, `layer`) is unchanged beside it (PC-6); its helpers are
//! called, not copied: `drawn_layout` for each line's geometry and extension lines, and the
//! crossing cut of `cross`.
use std::{collections::HashMap, fmt::Write};

use image::{Rgba, RgbaImage};
use resvg::{tiny_skia, usvg};

use super::{
    Fit, MARGIN, Position, SHEET,
    text::{self, OrientedBox, number_box},
};
use crate::{
    cross::{self, Extension, LineStrokes, NumberBox, Seg},
    frame::DrawingFrame,
    layer::{DrawnLine, LineStyle, Metrics},
    lines::{
        Direction, DrawnLayout, Ends, LinePlacement, NUMBER_GAP, NumberSide, Origin, Placement,
        Rule, Side, drawn_layout,
    },
    mask::{Mask, PxBox},
};

/// The fixed sizes on the sheet (MC-DI9), in sheet pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetMetrics {
    /// Number size.
    pub font: f64,
    /// Number weight: 500 asks for Inter Medium (without it the renderer draws Regular).
    pub weight: u16,
    /// Dimension, extension and tick stroke.
    pub line: f64,
    /// Tick reach.
    pub tick: f64,
    /// Number halo stroke: `line × 1.5`, the old formula with the sheet's line.
    pub halo: f64,
    /// First row of a top or bottom line, and of every aligned line, from the box.
    pub first_top_bottom: f64,
    /// First row of a left or right line from the box.
    pub first_left_right: f64,
    /// Each further row.
    pub step: f64,
    /// A number is clear when its box grown by this touches nothing (§32 point 9).
    pub clear: f64,
}

impl SheetMetrics {
    pub const SHEET: Self = Self {
        font: 68.0,
        weight: 500,
        line: 4.0,
        tick: 12.0,
        halo: 6.0,
        first_top_bottom: 80.0,
        first_left_right: 60.0,
        step: 90.0,
        clear: 8.0,
    };

    /// The distance of the first row from the box for a line on `side`.
    pub fn first(&self, side: Side, direction: Direction) -> f64 {
        match (direction, side) {
            (Direction::Aligned, _) | (_, Side::Top | Side::Bottom) => self.first_top_bottom,
            (_, Side::Left | Side::Right) => self.first_left_right,
        }
    }

    /// The distance of `row` from the box: `80 or 60 + 90 · row`.
    pub fn offset(&self, side: Side, direction: Direction, row: u32) -> f64 {
        self.first(side, direction) + self.step * f64::from(row)
    }

    /// The old `Metrics` with the sheet's values, for `drawn_layout` and the crossing cut.
    fn old(&self, side: Side, direction: Direction) -> Metrics {
        Metrics {
            font: self.font,
            base: self.first(side, direction),
            step: self.step,
            tick: self.tick,
            line_width: self.line,
        }
    }
}

/// A number placed on the sheet: its centre (the centre of its box), its angle in degrees, its
/// box, and whether it stands in its line (then the line has a gap around it).
#[derive(Debug, Clone, PartialEq)]
pub struct SheetNumber {
    pub label: String,
    pub centre: (f64, f64),
    pub angle: f64,
    pub on_line: bool,
    pub extent: OrientedBox,
}

/// One line on the sheet, in the input's order. `row` is the sheet row and side of a placed
/// Outside line; `line` the whole dimension line (`None`: not placed); `dimension` its drawn
/// segments (the gap around its number left out); `extensions` with their pieces after the
/// crossing cut.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetLine {
    pub id: String,
    pub placement: LinePlacement,
    pub highlight: bool,
    pub row: Option<(Side, u32)>,
    pub line: Option<Seg>,
    pub dimension: Vec<Seg>,
    pub extensions: Vec<Extension>,
    pub ticks: Vec<Seg>,
    pub number: Option<SheetNumber>,
}

/// The layout of one view on the sheet (MC-DI9): the piece's box and every line.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetLayout {
    pub fit: Fit,
    pub position: Position,
    pub lines: Vec<SheetLine>,
}

fn placed(line: &DrawnLine) -> bool {
    matches!(line.placement, Placement::Placed(_))
}

/// MC-DI9 "Rows": the sheet row of each placed Outside line (`None` for Across and unplaced
/// lines), from landed specs (`beside` already settled). Per side the lines are ordered by (not
/// moved before moved, guide `row`, guide line order) and take rows 0, 1, 2… without holes; the
/// guide's `distance` is ignored. The parts of one `parts` line share a row. On a standing view
/// the bottom keeps its first line only; the other bottom lines go to the top, after the top's
/// own lines, in the same order.
pub fn sheet_rows(lines: &[DrawnLine], position: Position) -> Vec<Option<(Side, u32)>> {
    // A unit is one line, or all the parts of one parts line; its key is its first member's.
    struct Unit {
        side: Side,
        key: (bool, u32, usize),
        members: Vec<usize>,
    }
    let mut units: Vec<Unit> = Vec::new();
    let mut groups: HashMap<&str, usize> = HashMap::new();
    for (i, line) in lines.iter().enumerate() {
        if !placed(line) || line.spec.placement != LinePlacement::Outside {
            continue;
        }
        if let Some(group) = line.group.as_deref().filter(|_| !line.total) {
            if let Some(&u) = groups.get(group) {
                units[u].members.push(i);
                continue;
            }
            groups.insert(group, units.len());
        }
        units.push(Unit {
            side: line.spec.side,
            key: (line.spec.moved, line.spec.row, i),
            members: vec![i],
        });
    }
    let side = |side: Side| {
        let mut list: Vec<&Unit> = units.iter().filter(|u| u.side == side).collect();
        list.sort_by_key(|u| u.key);
        list
    };
    let mut bottom = side(Side::Bottom);
    let mut top = side(Side::Top);
    if position == Position::Standing && bottom.len() > 1 {
        top.extend(bottom.split_off(1));
    }
    let mut out = vec![None; lines.len()];
    for (s, list) in [
        (Side::Bottom, bottom),
        (Side::Top, top),
        (Side::Left, side(Side::Left)),
        (Side::Right, side(Side::Right)),
    ] {
        for (row, unit) in list.iter().enumerate() {
            for &i in &unit.members {
                out[i] = Some((s, row as u32));
            }
        }
    }
    out
}

/// Lines whose ends are normalised on the unframed drawing (stored geometry), carried onto the
/// sheet through the framing and the fit (MC-DI8 `to_sheet`). A line with an end the crop
/// removed is left unplaced. An `extent` line placed by its rule keeps placeholder ends:
/// `lay_out` takes them from the box.
pub fn lines_on_sheet(
    lines: &[DrawnLine],
    framing: &DrawingFrame,
    drawing_size: (u32, u32),
    fit: &Fit,
) -> Vec<DrawnLine> {
    lines
        .iter()
        .map(|line| {
            let mut out = line.clone();
            if let Placement::Placed(e) = &line.placement {
                if is_rule_extent(line, e) {
                    return out;
                }
                let a = super::fit::to_sheet(framing, drawing_size, fit, e.a);
                let b = super::fit::to_sheet(framing, drawing_size, fit, e.b);
                out.placement = match (a, b) {
                    (Some(a), Some(b)) => Placement::Placed(Ends {
                        a,
                        b,
                        origin: e.origin,
                    }),
                    _ => Placement::Unplaced(crate::lines::Unplaced::NoOutline),
                };
            }
            out
        })
        .collect()
}

fn is_rule_extent(line: &DrawnLine, e: &Ends) -> bool {
    line.spec.rule == Rule::Extent && e.origin == Origin::Rule
}

/// The mask "clear" tests against: the placed piece's pixels with alpha > 127 (MC-DI8).
fn sheet_mask(piece: &RgbaImage) -> Mask {
    let mut mask = Mask::new(piece.width(), piece.height());
    for (x, y, p) in piece.enumerate_pixels() {
        mask.set(x, y, p[3] > 127);
    }
    mask
}

fn clamp_u32(v: i64) -> u32 {
    v.clamp(0, i64::from(u32::MAX)) as u32
}

fn sub(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
fn along(p: (f64, f64), d: (f64, f64), t: f64) -> (f64, f64) {
    (p.0 + d.0 * t, p.1 + d.1 * t)
}

/// The pixels (row-major indices on the sheet) whose centres lie in `b` grown by `grow`;
/// `visit` returns `true` to stop. Answers whether it stopped.
fn any_pixel(b: &OrientedBox, grow: f64, mut visit: impl FnMut(usize) -> bool) -> bool {
    let (x0, y0, x1, y1) = b.bounds(grow);
    let last = i64::from(SHEET) - 1;
    let xa = ((x0 - 0.5).ceil() as i64).max(0);
    let xb = ((x1 - 0.5).floor() as i64).min(last);
    let ya = ((y0 - 0.5).ceil() as i64).max(0);
    let yb = ((y1 - 0.5).floor() as i64).min(last);
    for y in ya..=yb {
        for x in xa..=xb {
            if b.contains((x as f64 + 0.5, y as f64 + 0.5), grow)
                && visit((y * i64::from(SHEET) + x) as usize)
            {
                return true;
            }
        }
    }
    false
}

/// The sheet's pixels taken by the piece and the numbers placed so far.
struct Taken(Vec<bool>);

impl Taken {
    fn new(mask: &Mask) -> Self {
        let mut bits = vec![false; (SHEET * SHEET) as usize];
        for y in 0..mask.height.min(SHEET) {
            for x in 0..mask.width.min(SHEET) {
                bits[(y * SHEET + x) as usize] = mask.get(x, y);
            }
        }
        Self(bits)
    }
    /// MC-DI9 "Clear": the box grown by 8 px touches no silhouette pixel and no earlier box.
    fn clear(&self, b: &OrientedBox) -> bool {
        !any_pixel(b, SheetMetrics::SHEET.clear, |i| self.0[i])
    }
    fn take(&mut self, b: &OrientedBox) {
        any_pixel(b, 0.0, |i| {
            self.0[i] = true;
            false
        });
    }
}

/// The box lies inside the safe area (100 px from every edge, MC-DI10).
fn safe(b: &OrientedBox) -> bool {
    let (x0, y0, x1, y1) = b.bounds(0.0);
    let (lo, hi) = (f64::from(MARGIN), f64::from(SHEET - MARGIN));
    x0 >= lo && y0 >= lo && x1 <= hi && y1 <= hi
}

/// How far `p` can go along unit `d` before leaving the sheet.
fn to_edge(p: (f64, f64), d: (f64, f64)) -> f64 {
    let edge = f64::from(SHEET);
    let axis = |p: f64, d: f64| {
        if d > 1e-12 {
            (edge - p) / d
        } else if d < -1e-12 {
            -p / d
        } else {
            f64::INFINITY
        }
    };
    axis(p.0, d.0).min(axis(p.1, d.1))
}

fn on_sheet(p: (f64, f64)) -> bool {
    let edge = f64::from(SHEET);
    (0.0..=edge).contains(&p.0) && (0.0..=edge).contains(&p.1)
}

/// One line laid out: its spec on the sheet, its geometry, and the direction "outwards".
struct Laid {
    layout: DrawnLayout,
    outward: (f64, f64),
    number_side: Option<NumberSide>,
    metrics: Metrics,
}

/// The ends of an `extent` line placed by its rule: the target box's edges (MC-DI8).
fn box_ends(side: Side, x0: f64, y0: f64, x1: f64, y1: f64) -> ((f64, f64), (f64, f64)) {
    match side {
        Side::Top => ((x0, y0), (x1, y0)),
        Side::Bottom => ((x0, y1), (x1, y1)),
        Side::Left => ((x0, y0), (x0, y1)),
        Side::Right => ((x1, y0), (x1, y1)),
    }
}

/// MC-DI9: the layout of one view on the sheet. `piece` is the sheet from `place_piece`, `fit`
/// its box; `lines` have their ends in sheet pixels (`lines_on_sheet`) and `beside` landed.
/// Order: rows → each line's geometry → numbers in MC-DI9's order → the dimension lines' gaps →
/// crossings cut on the final positions.
pub fn lay_out(
    piece: &RgbaImage,
    fit: &Fit,
    position: Position,
    lines: &[DrawnLine],
) -> SheetLayout {
    let m = SheetMetrics::SHEET;
    let mask = sheet_mask(piece);
    let rows = sheet_rows(lines, position);
    let (x0, y0) = (fit.x0 as f64, fit.y0 as f64);
    let (x1, y1) = (x0 + f64::from(fit.width), y0 + f64::from(fit.height));
    // Outside lines measure from the box's edges (A3); Across lines read the piece's pixel rows.
    let edges = PxBox {
        x0: clamp_u32(fit.x0),
        y0: clamp_u32(fit.y0),
        x1: clamp_u32(fit.x0 + i64::from(fit.width)),
        y1: clamp_u32(fit.y0 + i64::from(fit.height)),
    };
    let pixels = PxBox {
        x0: edges.x0,
        y0: edges.y0,
        x1: clamp_u32(fit.x0 + i64::from(fit.width) - 1),
        y1: clamp_u32(fit.y0 + i64::from(fit.height) - 1),
    };

    let laid: Vec<Option<Laid>> = lines
        .iter()
        .zip(&rows)
        .map(|(line, row)| {
            let Placement::Placed(e) = &line.placement else {
                return None;
            };
            let mut spec = line.spec.clone();
            spec.distance = 0.0;
            if let Some((side, r)) = *row {
                if side != spec.side {
                    // A standing view's further bottom line, now on the top (as `land` turns a
                    // line that changes side).
                    spec.side = side;
                    spec.number_side = match spec.number_side {
                        Some(NumberSide::Above) => Some(NumberSide::Below),
                        Some(NumberSide::Below) => Some(NumberSide::Above),
                        other => other,
                    };
                }
                spec.row = r;
            }
            let mut ends = e.clone();
            if is_rule_extent(line, e) {
                (ends.a, ends.b) = box_ends(spec.side, x0, y0, x1, y1);
            }
            let metrics = m.old(spec.side, spec.direction);
            let outline = if spec.placement == LinePlacement::Across {
                pixels
            } else {
                edges
            };
            let layout = drawn_layout(&ends, &spec, outline, &metrics, Some(&mask));
            let outward = match (spec.direction, spec.side) {
                (Direction::Aligned, _) => {
                    let d = sub(layout.line.0, ends.a);
                    let l = d.0.hypot(d.1).max(1e-9);
                    (d.0 / l, d.1 / l)
                }
                (_, Side::Top) => (0.0, -1.0),
                (_, Side::Bottom) => (0.0, 1.0),
                (_, Side::Left) => (-1.0, 0.0),
                (_, Side::Right) => (1.0, 0.0),
            };
            Some(Laid {
                layout,
                outward,
                number_side: spec.number_side,
                metrics,
            })
        })
        .collect();

    // Numbers, in MC-DI9's order: Outside lines by side (bottom, top, left, right), row, guide
    // line order, part; then Across lines in guide line order.
    let side_rank = |s: Side| match s {
        Side::Bottom => 0,
        Side::Top => 1,
        Side::Left => 2,
        Side::Right => 3,
    };
    let has_number = |i: usize| {
        lines[i].label.is_some()
            && laid[i].as_ref().is_some_and(|l| {
                let (a, b) = l.layout.line;
                (b.0 - a.0).hypot(b.1 - a.1) > 1.0
            })
    };
    let mut outside: Vec<usize> = (0..lines.len())
        .filter(|&i| rows[i].is_some() && has_number(i))
        .collect();
    outside.sort_by_key(|&i| {
        let (s, r) = rows[i].expect("outside row");
        (side_rank(s), r, i)
    });
    let across = (0..lines.len()).filter(|&i| {
        rows[i].is_none() && lines[i].spec.placement == LinePlacement::Across && has_number(i)
    });
    let mut taken = Taken::new(&mask);
    let mut numbers: Vec<Option<SheetNumber>> = vec![None; lines.len()];
    for i in outside.into_iter().chain(across) {
        let l = laid[i].as_ref().expect("laid out");
        let label = lines[i].label.clone().expect("label");
        let number = place_number(&label, l, lines[i].spec.placement, &taken);
        taken.take(&number.extent);
        numbers[i] = Some(number);
    }

    // Strokes on the final positions, then the crossing cut (§24).
    let strokes: Vec<LineStrokes> = laid
        .iter()
        .zip(&numbers)
        .map(|(l, number)| match l {
            None => LineStrokes::default(),
            Some(l) => line_strokes(l, number.as_ref()),
        })
        .collect();
    let ids: Vec<&str> = lines.iter().map(|l| l.spec.id.as_str()).collect();
    let dimensions: Vec<Option<Seg>> = laid
        .iter()
        .map(|l| l.as_ref().map(|l| l.layout.line))
        .collect();
    let boxes: Vec<Option<OrientedBox>> = numbers
        .iter()
        .map(|n| n.as_ref().map(|n| n.extent))
        .collect();
    let cut = cross::cut(&ids, &dimensions, strokes, m.line, m.tick, &|k, e, grow| {
        boxes[k].and_then(|b| turned_stretch(e, &b, grow))
    });

    let out = lines
        .iter()
        .zip(rows)
        .zip(cut.lines)
        .zip(numbers)
        .zip(&dimensions)
        .map(|((((line, row), strokes), number), whole)| SheetLine {
            id: line.spec.id.clone(),
            placement: line.spec.placement,
            highlight: line.highlight,
            row,
            line: *whole,
            dimension: strokes.dimension,
            extensions: strokes.extensions,
            ticks: strokes.ticks,
            number,
        })
        .collect();
    SheetLayout {
        fit: *fit,
        position,
        lines: out,
    }
}

/// XG2 (c) with a turned box: the stretch of `e` inside `b` grown by `grow`, as distances from
/// `e`'s start (distances do not change when the segment is turned into the box's axes).
fn turned_stretch(e: Seg, b: &OrientedBox, grow: f64) -> Option<(f64, f64)> {
    cross::box_stretch(
        (b.local(e.0), b.local(e.1)),
        NumberBox {
            centre: (0.0, 0.0),
            half: b.half,
        },
        grow,
    )
}

/// MC-DI9 "Where a number goes".
fn place_number(label: &str, l: &Laid, placement: LinePlacement, taken: &Taken) -> SheetNumber {
    let (a, b) = l.layout.line;
    let start = l.layout.label_at;
    let angle = l.layout.label_deg;
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    // "+" is towards the right, or down on a vertical line.
    let mut plus = ((b.0 - a.0) / len, (b.1 - a.1) / len);
    if plus.0 < -1e-12 || (plus.0.abs() <= 1e-12 && plus.1 < 0.0) {
        plus = (-plus.0, -plus.1);
    }
    let at = |c: (f64, f64)| number_box(label, c, angle);
    let found = |c: (f64, f64), on_line: bool| SheetNumber {
        label: label.to_string(),
        centre: c,
        angle,
        on_line,
        extent: at(c),
    };
    let on_line = l.number_side.is_none();

    // Along the line in 1 px steps, 0, +1, −1, +2, −2 … up to the ends.
    let s0 = dot(sub(start, a), plus);
    let s_b = dot(sub(b, a), plus);
    let (lo, hi) = (s_b.min(0.0), s_b.max(0.0));
    let within = |t: f64| (lo..=hi).contains(&(s0 + t));
    if taken.clear(&at(start)) {
        return found(start, on_line);
    }
    let mut n = 1.0;
    while within(n) || within(-n) {
        for t in [n, -n] {
            let c = along(start, plus, t);
            if within(t) && taken.clear(&at(c)) {
                return found(c, on_line);
            }
        }
        n += 1.0;
    }

    if placement == LinePlacement::Outside {
        // Straight outwards in steps of 90 px, from the starting position.
        let mut k = 1.0;
        loop {
            let c = along(start, l.outward, SheetMetrics::SHEET.step * k);
            if !on_sheet(c) {
                return found(start, on_line);
            }
            if taken.clear(&at(c)) {
                return found(c, false);
            }
            k += 1.0;
        }
    }

    // Across: past the end nearer the sheet's edge, along the axis; the other end when that
    // place is outside the safe area; the first kept when both are.
    let shift = sub(start, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
    let (high, low) = if s_b >= 0.0 { (b, a) } else { (a, b) };
    let minus = (-plus.0, -plus.1);
    let ends = if to_edge(low, minus) < to_edge(high, plus) {
        [(low, minus), (high, plus)]
    } else {
        [(high, plus), (low, minus)]
    };
    let past = |end: (f64, f64), dir: (f64, f64)| {
        let mut t = 1.0;
        loop {
            let c = along(along(end, dir, t), shift, 1.0);
            if !on_sheet(c) {
                return None;
            }
            if taken.clear(&at(c)) {
                return Some(c);
            }
            t += 1.0;
        }
    };
    let first = past(ends[0].0, ends[0].1);
    if let Some(c) = first
        && safe(&at(c))
    {
        return found(c, false);
    }
    let second = past(ends[1].0, ends[1].1);
    match (first, second) {
        (_, Some(c)) if safe(&at(c)) => found(c, false),
        (Some(c), _) | (None, Some(c)) => found(c, false),
        (None, None) => found(start, on_line),
    }
}

/// What is drawn of one line: extension lines as `drawn_layout` trims them, the dimension line
/// with a gap around a number that stands in it, and the slash ticks.
fn line_strokes(l: &Laid, number: Option<&SheetNumber>) -> LineStrokes {
    let extensions = cross::extension_wholes(&l.layout, &l.metrics, true)
        .into_iter()
        .map(|whole| Extension {
            whole,
            pieces: vec![whole],
        })
        .collect();
    let (a, b) = l.layout.line;
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    if len <= 1.0 {
        return LineStrokes {
            extensions,
            ..Default::default()
        };
    }
    let u = ((b.0 - a.0) / len, (b.1 - a.1) / len);
    let m = SheetMetrics::SHEET;
    let dimension = match number {
        Some(n) if n.on_line => {
            // The box's length along the line + 0.75 × 68, at most 0.8 × the line, centred on
            // the number's final centre (A6).
            let gap = (2.0 * n.extent.half.0 + NUMBER_GAP * m.font).min(0.8 * len);
            let c = dot(sub(n.centre, a), u);
            let (from, to) = (c - gap / 2.0, c + gap / 2.0);
            let mut parts = Vec::new();
            if from > 0.0 {
                parts.push((a, along(a, u, from.min(len))));
            }
            if to < len {
                parts.push((along(a, u, to.max(0.0)), b));
            }
            parts
        }
        _ => vec![(a, b)],
    };
    LineStrokes {
        extensions,
        dimension,
        ticks: cross::slash_ticks(a, b, u, m.tick),
        number: None,
    }
}

fn path(svg: &mut String, s: Seg, colour: &str, width: f64, extra: &str) {
    let _ = write!(
        svg,
        r#"<path {extra}d="M{} {} L{} {}" fill="none" stroke="{colour}" stroke-width="{width}"/>"#,
        s.0.0, s.0.1, s.1.0, s.1.1
    );
}

/// The sheet's line layer as SVG, 1600 × 1600: every line's extension pieces, dimension
/// segments and ticks, then every number on top, Inter weight 500 at 68 px with its halo.
pub fn sheet_svg(layout: &SheetLayout) -> String {
    let m = SheetMetrics::SHEET;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{SHEET}" height="{SHEET}" viewBox="0 0 {SHEET} {SHEET}">"#
    );
    let colour = |line: &SheetLine, normal: &'static str| {
        if line.highlight {
            LineStyle::HIGHLIGHT
        } else {
            normal
        }
    };
    for line in &layout.lines {
        let stroke = colour(line, LineStyle::LINE);
        for piece in line.extensions.iter().flat_map(|e| &e.pieces) {
            path(&mut svg, *piece, stroke, m.line, "");
        }
        for (k, segment) in line.dimension.iter().enumerate() {
            let extra = if k == 0 {
                format!(r#"data-line-id="{}" "#, text::escape(&line.id))
            } else {
                String::new()
            };
            path(&mut svg, *segment, stroke, m.line, &extra);
        }
        for tick in &line.ticks {
            path(&mut svg, *tick, colour(line, LineStyle::TICK), m.line, "");
        }
    }
    for line in &layout.lines {
        if let Some(n) = &line.number {
            let (x, y) = text::anchor(&n.label, n.centre, n.angle);
            svg.push_str(&text::text_element(
                &n.label,
                x,
                y,
                n.angle,
                colour(line, LineStyle::TEXT),
            ));
        }
    }
    svg.push_str("</svg>");
    svg
}

const LINE: [u8; 4] = [200, 193, 185, 255];
const TICK: [u8; 4] = [59, 52, 48, 255];
const TEXT: [u8; 4] = [92, 85, 80, 255];
const HALO: [u8; 4] = [255, 255, 255, 255];
const HIGHLIGHT: [u8; 4] = [178, 107, 57, 255];

/// The drawn sheet: `piece` (from `place_piece`) with the line layer over it, snapped as the old
/// composition snaps it (house look §16): pixels with alpha ≤ 127 dropped, the rest the nearest
/// line colour, and a line pixel under a number's box turned into halo.
pub fn draw_sheet(piece: &RgbaImage, layout: &SheetLayout) -> RgbaImage {
    let tree = usvg::Tree::from_str(&sheet_svg(layout), &text::options()).expect("engine SVG");
    let mut layer = tiny_skia::Pixmap::new(SHEET, SHEET).expect("line canvas");
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut layer.as_mut());
    let colours = if layout.lines.iter().any(|l| l.highlight) {
        &[LINE, TICK, TEXT, HALO, HIGHLIGHT][..]
    } else {
        &[LINE, TICK, TEXT, HALO][..]
    };
    let boxes: Vec<OrientedBox> = layout
        .lines
        .iter()
        .filter_map(|l| l.number.as_ref().map(|n| n.extent))
        .collect();
    let mut out = piece.clone();
    for (index, pixel) in layer.pixels().iter().enumerate() {
        let pixel = pixel.demultiply();
        if pixel.alpha() <= 127 {
            continue;
        }
        let rgb = [pixel.red(), pixel.green(), pixel.blue()];
        let nearest = *colours
            .iter()
            .min_by_key(|c| {
                (0..3)
                    .map(|i| (i32::from(rgb[i]) - i32::from(c[i])).pow(2))
                    .sum::<i32>()
            })
            .expect("line palette");
        let (x, y) = (index as u32 % SHEET, index as u32 / SHEET);
        let centre = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        let colour = if nearest == LINE && boxes.iter().any(|b| b.contains(centre, 0.0)) {
            HALO
        } else {
            nearest
        };
        if x < out.width() && y < out.height() {
            out.put_pixel(x, y, Rgba(colour));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::LineSpec;

    fn line(id: &str, side: Side, row: u32, moved: bool, group: Option<&str>) -> DrawnLine {
        DrawnLine {
            spec: LineSpec {
                id: id.into(),
                rule: Rule::Example,
                side,
                beside: moved,
                moved,
                row,
                direction: Direction::Straight,
                flip: false,
                placement: LinePlacement::Outside,
                across_height: 0.5,
                distance: 0.0,
                number_side: None,
            },
            placement: Placement::Placed(Ends {
                a: (0.0, 0.0),
                b: (10.0, 0.0),
                origin: Origin::Model,
            }),
            label: Some("1 cm".into()),
            highlight: false,
            group: group.map(String::from),
            total: false,
        }
    }

    #[test]
    fn sheet_rows_orders_sides_without_holes() {
        let mut across = line("x", Side::Bottom, 0, false, None);
        across.spec.placement = LinePlacement::Across;
        let lines = [
            line("moved", Side::Top, 0, true, None),
            line("p", Side::Bottom, 4, false, Some("p")),
            line("t", Side::Top, 5, false, None),
            line("b", Side::Bottom, 2, false, None),
            line("p", Side::Bottom, 4, false, Some("p")),
            across,
            line("l", Side::Left, 7, false, None),
        ];
        // Standing: the bottom keeps "b" (guide row 2 before the parts' 4); the parts go to the
        // top after the top's own lines ("t", then the moved line), sharing one row.
        assert_eq!(
            sheet_rows(&lines, Position::Standing),
            [
                Some((Side::Top, 1)),
                Some((Side::Top, 2)),
                Some((Side::Top, 0)),
                Some((Side::Bottom, 0)),
                Some((Side::Top, 2)),
                None,
                Some((Side::Left, 0)),
            ]
        );
        // From above: both stay below.
        assert_eq!(
            sheet_rows(&lines, Position::FromAbove)[..5],
            [
                Some((Side::Top, 1)),
                Some((Side::Bottom, 1)),
                Some((Side::Top, 0)),
                Some((Side::Bottom, 0)),
                Some((Side::Bottom, 1)),
            ]
        );
    }
}
