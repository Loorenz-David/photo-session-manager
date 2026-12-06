use crate::{
    lines::{LineSpec, Placement, Rule, layout},
    mask::PxBox,
};
use std::fmt::Write;
pub const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
pub const FONT_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
pub struct LineStyle;
impl LineStyle {
    pub const INK: &'static str = "#262626";
    pub const HIGHLIGHT: &'static str = "#B26B39";
    pub const HALO: &'static str = "#FFFFFF";
    pub const STROKE: f64 = 2.0;
    pub const FONT_SIZE: f64 = 28.0;
}
#[derive(Debug, Clone)]
pub struct DrawnLine {
    pub spec: LineSpec,
    pub placement: Placement,
    pub label: Option<String>,
    pub highlight: bool,
}
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
pub fn line_svg(
    width: u32,
    height: u32,
    margin: u32,
    lines: &[DrawnLine],
    numbers: bool,
) -> String {
    let cw = width + margin * 2;
    let ch = height + margin * 2;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{cw}" height="{ch}" viewBox="0 0 {cw} {ch}">"#
    );
    let mut bounds = None::<PxBox>;
    for l in lines {
        if matches!(l.spec.rule, Rule::Extent)
            && let Placement::Placed(e) = &l.placement
        {
            for (x, y) in [e.a, e.b] {
                let (x, y) = (x.max(0.0) as u32, y.max(0.0) as u32);
                bounds = Some(match bounds {
                    None => PxBox {
                        x0: x,
                        y0: y,
                        x1: x,
                        y1: y,
                    },
                    Some(b) => PxBox {
                        x0: b.x0.min(x),
                        y0: b.y0.min(y),
                        x1: b.x1.max(x),
                        y1: b.y1.max(y),
                    },
                });
            }
        }
    }
    let outline = bounds.unwrap_or(PxBox {
        x0: 0,
        y0: 0,
        x1: width.saturating_sub(1),
        y1: height.saturating_sub(1),
    });
    for line in lines {
        let Placement::Placed(e) = &line.placement else {
            continue;
        };
        let l = layout(e, &line.spec, outline);
        let col = if line.highlight {
            LineStyle::HIGHLIGHT
        } else {
            LineStyle::INK
        };
        let m = margin as f64;
        for (from, to) in l.extensions {
            let _ = write!(
                svg,
                r#"<path d="M{} {} L{} {}" fill="none" stroke="{col}" stroke-width="1.4"/>"#,
                from.0 + m,
                from.1 + m,
                to.0 + m,
                to.1 + m
            );
        }
        let (a, b) = l.line;
        let id = escape(&line.spec.id);
        let _ = write!(
            svg,
            r#"<path data-line-id="{id}" d="M{} {} L{} {}" fill="none" stroke="{col}" stroke-width="{}"/>"#,
            a.0 + m,
            a.1 + m,
            b.0 + m,
            b.1 + m,
            LineStyle::STROKE
        );
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = dx.hypot(dy);
        if len > 1.0 {
            let (ux, uy) = (dx / len, dy / len);
            for (tip, sgn) in [(a, 1.0), (b, -1.0)] {
                let (px, py) = (-uy, ux);
                let _ = write!(
                    svg,
                    r#"<path d="M{} {} L{} {} L{} {}" fill="none" stroke="{col}" stroke-width="2"/>"#,
                    tip.0 + m + sgn * ux * 12.0 + px * 4.0,
                    tip.1 + m + sgn * uy * 12.0 + py * 4.0,
                    tip.0 + m,
                    tip.1 + m,
                    tip.0 + m + sgn * ux * 12.0 - px * 4.0,
                    tip.1 + m + sgn * uy * 12.0 - py * 4.0
                );
            }
        }
        if numbers && let Some(label) = &line.label {
            let (x, y) = (l.label_at.0 + m, l.label_at.1 + m - 9.0);
            let _ = write!(
                svg,
                r#"<text x="{x}" y="{y}" transform="rotate({} {x} {y})" font-family="Inter" font-size="{}" fill="{col}" text-anchor="middle" paint-order="stroke" stroke="{}" stroke-width="5" stroke-linejoin="round">{}</text>"#,
                l.label_deg,
                LineStyle::FONT_SIZE,
                LineStyle::HALO,
                escape(label)
            );
        }
    }
    svg.push_str("</svg>");
    svg
}
