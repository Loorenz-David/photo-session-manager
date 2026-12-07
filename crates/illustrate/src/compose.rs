use crate::{
    encode::{MAX_COLOURS, reduce_colours},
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
    let mut canvas = RgbaImage::new(w, h);
    for y in 0..drawing.height() {
        for x in 0..drawing.width() {
            canvas.put_pixel(x + margin, y + margin, *drawing.get_pixel(x, y));
        }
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
    // Reserve room for the line layer in the final 16-colour image. The drawing is
    // reduced before the lines are rendered, so its greys cannot become line ink.
    let line_colours = if lines.iter().any(|line| line.highlight) {
        3
    } else {
        2
    };
    let mut out = reduce_colours(
        &imageops::resize(&canvas, ow, oh, imageops::FilterType::Lanczos3),
        MAX_COLOURS - line_colours,
    );
    let mut layer = resvg::tiny_skia::Pixmap::new(ow, oh).expect("line canvas");
    let scale_x = ow as f32 / w as f32;
    let scale_y = oh as f32 / h as f32;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale_x, scale_y),
        &mut layer.as_mut(),
    );
    let ink = [38, 38, 38, 255];
    let halo = [255, 255, 255, 255];
    let highlight = [178, 107, 57, 255];
    let colours = if lines.iter().any(|line| line.highlight) {
        &[ink, halo, highlight][..]
    } else {
        &[ink, halo][..]
    };
    for (index, pixel) in layer.pixels().iter().enumerate() {
        let pixel = pixel.demultiply();
        if pixel.alpha() <= 127 {
            continue;
        }
        let rgb = [pixel.red(), pixel.green(), pixel.blue()];
        let nearest = colours
            .iter()
            .min_by_key(|colour| {
                (0..3)
                    .map(|channel| (rgb[channel] as i32 - colour[channel] as i32).pow(2))
                    .sum::<i32>()
            })
            .expect("line palette");
        out.put_pixel(index as u32 % ow, index as u32 / ow, Rgba(*nearest));
    }
    out
}
