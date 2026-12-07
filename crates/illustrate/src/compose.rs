use crate::{
    layer::{DrawnLine, FONT_MEDIUM, FONT_REGULAR, line_svg},
    mask::PxBox,
};
use image::{Rgba, RgbaImage, imageops};
#[derive(Debug, Clone, Copy)]
pub struct ComposeOptions {
    pub numbers: bool,
    pub max_edge: u32,
}
impl Default for ComposeOptions {
    fn default() -> Self {
        Self {
            numbers: true,
            max_edge: 1600,
        }
    }
}
pub fn compose(drawing: &RgbaImage, lines: &[DrawnLine], opts: ComposeOptions) -> RgbaImage {
    let mut outline: Option<PxBox> = None;
    for (x, y, pixel) in drawing.enumerate_pixels() {
        if pixel[3] > 0 {
            outline = Some(match outline {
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
    let outline = outline.unwrap_or(PxBox {
        x0: 0,
        y0: 0,
        x1: 0,
        y1: 0,
    });
    let margin = (drawing.width().max(drawing.height()) as f64 * 0.16).ceil() as u32;
    let (w, h) = (drawing.width() + margin * 2, drawing.height() + margin * 2);
    let svg = line_svg(
        drawing.width(),
        drawing.height(),
        margin,
        lines,
        opts.numbers,
        outline,
    );
    let mut options = resvg::usvg::Options::default();
    options.fontdb_mut().load_font_data(FONT_REGULAR.to_vec());
    options.fontdb_mut().load_font_data(FONT_MEDIUM.to_vec());
    let tree = resvg::usvg::Tree::from_str(&svg, &options).expect("engine-produced SVG");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h).expect("canvas");
    for y in 0..drawing.height() {
        for x in 0..drawing.width() {
            let p = drawing.get_pixel(x, y);
            let c = resvg::tiny_skia::ColorU8::from_rgba(p[0], p[1], p[2], p[3]).premultiply();
            pixmap.pixels_mut()[((y + margin) * w + x + margin) as usize] = c;
        }
    }
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );
    let mut out = RgbaImage::new(w, h);
    for (i, p) in pixmap.pixels().iter().enumerate() {
        let c = p.demultiply();
        out.put_pixel(
            i as u32 % w,
            i as u32 / w,
            Rgba([c.red(), c.green(), c.blue(), c.alpha()]),
        );
    }
    let edge = opts.max_edge.max(1);
    let (ow, oh) = if w >= h {
        (
            edge,
            (h as f64 * edge as f64 / w as f64).round().max(1.0) as u32,
        )
    } else {
        (
            (w as f64 * edge as f64 / h as f64).round().max(1.0) as u32,
            edge,
        )
    };
    imageops::resize(&out, ow, oh, imageops::FilterType::Lanczos3)
}
