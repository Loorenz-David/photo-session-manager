//! MC-DI9 "Number box": the real extent of a number as the renderer shapes it with the bundled
//! Inter Medium, halo included, turned with its line. The estimates of the old composition (0.42,
//! 0.55 and 0.70 of the font size per letter) are not used here.
//!
//! The box is the stroke bounding box of `Text::flattened()` (usvg 0.50): the glyph outlines
//! with the halo's stroke, measured at 0°. A number is drawn so that this box is centred on the
//! number's centre; turning it turns the box about that centre.
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

use resvg::usvg;

use super::lines::SheetMetrics;
use crate::layer::{FONT_MEDIUM, FONT_REGULAR};

/// A box turned with its line: `half` are the half-extents along the line (`.0`) and across it
/// (`.1`), `angle` the line's angle in degrees (clockwise on the sheet, y down).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrientedBox {
    pub centre: (f64, f64),
    pub half: (f64, f64),
    pub angle: f64,
}

impl OrientedBox {
    /// The unit vectors of the box's own axes: along the line, across it.
    pub fn axes(&self) -> ((f64, f64), (f64, f64)) {
        let (sin, cos) = self.angle.to_radians().sin_cos();
        ((cos, sin), (-sin, cos))
    }

    /// A point in the box's own axes, relative to its centre.
    pub fn local(&self, p: (f64, f64)) -> (f64, f64) {
        let (u, v) = self.axes();
        let d = (p.0 - self.centre.0, p.1 - self.centre.1);
        (d.0 * u.0 + d.1 * u.1, d.0 * v.0 + d.1 * v.1)
    }

    /// Whether `p` lies in the box grown by `grow` on every side (edges included).
    pub fn contains(&self, p: (f64, f64), grow: f64) -> bool {
        let l = self.local(p);
        l.0.abs() <= self.half.0 + grow && l.1.abs() <= self.half.1 + grow
    }

    /// The four corners of the box grown by `grow`.
    pub fn corners(&self, grow: f64) -> [(f64, f64); 4] {
        let (u, v) = self.axes();
        let (a, b) = (self.half.0 + grow, self.half.1 + grow);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, t)| {
            (
                self.centre.0 + s * a * u.0 + t * b * v.0,
                self.centre.1 + s * a * u.1 + t * b * v.1,
            )
        })
    }

    /// The axis-aligned bounds `(x0, y0, x1, y1)` of the box grown by `grow`.
    pub fn bounds(&self, grow: f64) -> (f64, f64, f64, f64) {
        let c = self.corners(grow);
        let xs = c.map(|p| p.0);
        let ys = c.map(|p| p.1);
        (
            xs.iter().copied().fold(f64::INFINITY, f64::min),
            ys.iter().copied().fold(f64::INFINITY, f64::min),
            xs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            ys.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    }
}

/// The measured shape of one number at 0°: the half-extents of its box and where the box's
/// centre lies from the text's anchor (`x`, `y` of a `text-anchor="middle"` text, y on the
/// baseline).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Measure {
    pub half: (f64, f64),
    pub offset: (f64, f64),
}

/// The bundled fonts only (MC-DI13), loaded once.
pub(crate) fn fonts() -> Arc<usvg::fontdb::Database> {
    static FONTS: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_font_data(FONT_REGULAR.to_vec());
            db.load_font_data(FONT_MEDIUM.to_vec());
            Arc::new(db)
        })
        .clone()
}

/// usvg options that see the bundled fonts only.
pub(crate) fn options() -> usvg::Options<'static> {
    usvg::Options {
        fontdb: fonts(),
        ..usvg::Options::default()
    }
}

pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The `<text>` element of a number on the sheet, its anchor at `(x, y)` and turned by `angle`
/// about it. One writer for the drawing and the measurement, so both shape the same text.
pub(crate) fn text_element(label: &str, x: f64, y: f64, angle: f64, fill: &str) -> String {
    let m = SheetMetrics::SHEET;
    format!(
        r#"<text x="{x}" y="{y}" transform="rotate({angle} {x} {y})" font-family="Inter" font-weight="{}" font-size="{}" fill="{fill}" text-anchor="middle" paint-order="stroke" stroke="{}" stroke-width="{}" stroke-linejoin="round">{}</text>"#,
        m.weight,
        m.font,
        crate::layer::LineStyle::HALO,
        m.halo,
        escape(label)
    )
}

fn find_text(group: &usvg::Group) -> Option<&usvg::Text> {
    group.children().iter().find_map(|node| match node {
        usvg::Node::Text(text) => Some(text.as_ref()),
        usvg::Node::Group(g) => find_text(g),
        _ => None,
    })
}

/// The shape of `label` at 0°, measured once per label.
pub(crate) fn measure(label: &str) -> Measure {
    static CACHE: OnceLock<Mutex<HashMap<String, Measure>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(m) = cache.lock().expect("number cache").get(label) {
        return *m;
    }
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1600" viewBox="0 0 1600 1600">{}</svg>"#,
        text_element(label, 0.0, 0.0, 0.0, crate::layer::LineStyle::TEXT)
    );
    let tree = usvg::Tree::from_str(&svg, &options()).expect("engine-produced SVG");
    let measured = find_text(tree.root())
        .map(|text| text.stroke_bounding_box())
        .filter(|r| r.width() > 0.0 && r.height() > 0.0)
        .map(|r| Measure {
            half: (f64::from(r.width()) / 2.0, f64::from(r.height()) / 2.0),
            offset: (
                f64::from(r.left() + r.right()) / 2.0,
                f64::from(r.top() + r.bottom()) / 2.0,
            ),
        })
        .unwrap_or(Measure {
            half: (0.0, 0.0),
            offset: (0.0, 0.0),
        });
    cache
        .lock()
        .expect("number cache")
        .insert(label.to_string(), measured);
    measured
}

/// The box of `label` drawn with its centre at `centre` on a line at `angle` degrees: the real
/// extent of the shaped text with its halo, measured at 0° and turned with the line.
pub fn number_box(label: &str, centre: (f64, f64), angle: f64) -> OrientedBox {
    OrientedBox {
        centre,
        half: measure(label).half,
        angle,
    }
}

/// Where the text's anchor goes so that the box of `label` is centred on `centre` at `angle`.
pub(crate) fn anchor(label: &str, centre: (f64, f64), angle: f64) -> (f64, f64) {
    let o = measure(label).offset;
    let (sin, cos) = angle.to_radians().sin_cos();
    (
        centre.0 - (o.0 * cos - o.1 * sin),
        centre.1 - (o.0 * sin + o.1 * cos),
    )
}
