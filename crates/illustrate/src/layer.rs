use crate::{
    lines::{LinePlacement, LineSpec, Placement, drawn_layout},
    mask::{Mask, PxBox},
};
use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
};

pub const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
pub const FONT_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
pub struct LineStyle;
impl LineStyle {
    pub const LINE: &'static str = "#C8C1B9";
    pub const TICK: &'static str = "#3B3430";
    pub const TEXT: &'static str = "#5C5550";
    pub const HALO: &'static str = "#FFFFFF";
    pub const HIGHLIGHT: &'static str = "#B26B39";
}
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub font: f64,
    pub base: f64,
    pub step: f64,
    pub tick: f64,
    pub line_width: f64,
}
impl Metrics {
    pub fn for_drawing(width: u32, height: u32) -> Self {
        let d = width.max(height) as f64;
        Self {
            font: d * 0.04,
            base: d * 0.06,
            step: d * 0.06,
            tick: d * 0.01,
            line_width: (d * 0.0025).max(1.5),
        }
    }
}
#[derive(Debug, Clone)]
pub struct DrawnLine {
    pub spec: LineSpec,
    pub placement: Placement,
    pub label: Option<String>,
    pub highlight: bool,
    /// LC6 (g): the parts line a segment (or its total) belongs to; `None` for any other line.
    pub group: Option<String>,
    /// LC6 (g): the sum of a parts line, drawn one row past its segments.
    pub total: bool,
}
fn drawn(line: &DrawnLine) -> bool {
    matches!(line.placement, Placement::Placed(_)) && line.label.is_some()
}
/// LS.7: two drawn lines sharing a side and row move apart. A group (one parts line) counts as
/// one line: its segments share the row its first segment takes; its total takes the next row
/// out from there.
pub fn stacked_rows(lines: &[DrawnLine]) -> Vec<u32> {
    let mut occupied = HashSet::new();
    let mut groups = HashMap::<&str, u32>::new();
    let mut result: Vec<u32> = lines.iter().map(|line| line.spec.row).collect();
    for moved in [false, true] {
        for (i, line) in lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.spec.moved == moved)
        {
            let mut row = if moved { 0 } else { line.spec.row };
            if !drawn(line) || line.spec.placement == LinePlacement::Across {
                continue;
            }
            let group = line.group.as_deref();
            if let Some(g) = group {
                match (groups.get(g), line.total) {
                    (Some(taken), false) => {
                        result[i] = *taken;
                        continue;
                    }
                    (Some(taken), true) => row = taken + 1,
                    (None, _) => {}
                }
            }
            while occupied.contains(&(line.spec.side, row)) {
                row += 1;
            }
            occupied.insert((line.spec.side, row));
            if let Some(g) = group
                && !line.total
            {
                groups.insert(g, row);
            }
            result[i] = row;
        }
    }
    result
}
pub fn canvas_margin(width: u32, height: u32, lines: &[DrawnLine]) -> u32 {
    let d = width.max(height) as f64;
    let metrics = Metrics::for_drawing(width, height);
    let row = lines
        .iter()
        .zip(stacked_rows(lines))
        .filter(|(line, _)| drawn(line) && line.spec.placement == LinePlacement::Outside)
        .map(|(line, row)| row as f64 + line.spec.distance)
        .fold(0.0, f64::max);
    (d * 0.16)
        .max(metrics.base + metrics.step * row + d * 0.05)
        .ceil() as u32
}
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn path(
    svg: &mut String,
    a: (f64, f64),
    b: (f64, f64),
    margin: f64,
    colour: &str,
    width: f64,
    extra: &str,
) {
    let _ = write!(
        svg,
        r#"<path {extra}d="M{} {} L{} {}" fill="none" stroke="{colour}" stroke-width="{width}"/>"#,
        a.0 + margin,
        a.1 + margin,
        b.0 + margin,
        b.1 + margin
    );
}
pub fn line_svg(
    width: u32,
    height: u32,
    margin: u32,
    lines: &[DrawnLine],
    numbers: bool,
    outline: PxBox,
    mask: Option<&Mask>,
) -> String {
    let cw = width + margin * 2;
    let ch = height + margin * 2;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{cw}" height="{ch}" viewBox="0 0 {cw} {ch}">"#
    );
    let metrics = Metrics::for_drawing(width, height);
    let rows = stacked_rows(lines);
    for (line, row) in lines.iter().zip(rows) {
        let Placement::Placed(e) = &line.placement else {
            continue;
        };
        let mut spec = line.spec.clone();
        spec.row = row;
        let l = drawn_layout(e, &spec, outline, &metrics, mask);
        let highlight = line.highlight;
        let line_colour = if highlight {
            LineStyle::HIGHLIGHT
        } else {
            LineStyle::LINE
        };
        let tick_colour = if highlight {
            LineStyle::HIGHLIGHT
        } else {
            LineStyle::TICK
        };
        let text_colour = if highlight {
            LineStyle::HIGHLIGHT
        } else {
            LineStyle::TEXT
        };
        let m = margin as f64;
        for (start, to) in l.extensions {
            let dx = to.0 - start.0;
            let dy = to.1 - start.1;
            let len = dx.hypot(dy).max(1.0);
            let start = if mask.is_none() {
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
            path(&mut svg, start, end, m, line_colour, metrics.line_width, "");
        }
        let (a, b) = l.line;
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = dx.hypot(dy);
        if len <= 1.0 {
            continue;
        }
        let ux = dx / len;
        let uy = dy / len;
        let id = escape(&line.spec.id);
        let gap = if numbers && line.spec.number_side.is_none() {
            line.label
                .as_ref()
                .map(|label| {
                    // Inter's ordinary glyphs average roughly half an em wide.
                    (label.chars().count() as f64 * metrics.font * 0.70 + metrics.font * 0.75)
                        .min(len * 0.8)
                })
                .unwrap_or(0.0)
        } else {
            0.0
        };
        let mid = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
        let left = (mid.0 - ux * gap * 0.5, mid.1 - uy * gap * 0.5);
        let right = (mid.0 + ux * gap * 0.5, mid.1 + uy * gap * 0.5);
        path(
            &mut svg,
            a,
            left,
            m,
            line_colour,
            metrics.line_width,
            &format!(r#"data-line-id="{id}" "#),
        );
        path(&mut svg, right, b, m, line_colour, metrics.line_width, "");
        // Rotate the horizontal slash basis with the line direction.
        for end in [a, b] {
            let vx = (ux - uy) * metrics.tick;
            let vy = (uy + ux) * metrics.tick;
            path(
                &mut svg,
                (end.0 - vx, end.1 + vy),
                (end.0 + vx, end.1 - vy),
                m,
                tick_colour,
                metrics.line_width,
                "",
            );
        }
        if numbers && let Some(label) = &line.label {
            let x = l.label_at.0 + m;
            let y = l.label_at.1 + m + metrics.font * 0.35;
            let _ = write!(
                svg,
                r#"<text x="{x}" y="{y}" transform="rotate({} {} {})" font-family="Inter" font-size="{}" fill="{text_colour}" text-anchor="middle" paint-order="stroke" stroke="{}" stroke-width="{}" stroke-linejoin="round">{}</text>"#,
                l.label_deg,
                l.label_at.0 + m,
                l.label_at.1 + m,
                metrics.font,
                LineStyle::HALO,
                metrics.line_width * 1.5,
                escape(label)
            );
        }
    }
    svg.push_str("</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::{Direction, Rule};
    fn line(side: crate::lines::Side, row: u32) -> DrawnLine {
        DrawnLine {
            spec: LineSpec {
                id: format!("{side:?}{row}"),
                rule: Rule::Extent,
                side,
                beside: false,
                moved: false,
                row,
                direction: Direction::Straight,
                flip: false,
                placement: LinePlacement::Outside,
                across_height: 0.5,
                distance: 0.0,
                number_side: None,
            },
            placement: Placement::Placed(crate::lines::Ends {
                a: (0.0, 0.0),
                b: (10.0, 0.0),
                origin: crate::lines::Origin::Rule,
            }),
            label: Some("1 cm".into()),
            highlight: false,
            group: None,
            total: false,
        }
    }
    #[test]
    fn ic1_c3b_stacked_rows() {
        use crate::lines::Side::{Bottom, Left, Right};
        assert_eq!(
            stacked_rows(&[line(Bottom, 0), line(Bottom, 2), line(Bottom, 0)]),
            [0, 2, 1]
        );
        assert_eq!(stacked_rows(&[line(Bottom, 0), line(Right, 0)]), [0, 0]);
        assert_eq!(
            stacked_rows(&[line(Left, 1), line(Left, 1), line(Left, 1)]),
            [1, 2, 3]
        );
    }
}
