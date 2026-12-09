use crate::{
    layer::{DrawnLine, FONT_MEDIUM, FONT_REGULAR, Metrics, canvas_margin, line_svg},
    lines::{Placement, layout},
    mask::PxBox,
    palette::snap_house,
};
use image::{Rgba, RgbaImage, imageops};
#[derive(Debug, Clone, Copy)]
pub struct ComposeOptions {
    pub numbers: bool,
    pub max_edge: u32,
    pub frame: Frame,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    AsDrawn,
    Ratio { width: u32, height: u32 },
}
pub fn frame_size(width: u32, height: u32, max_edge: u32) -> (u32, u32) {
    let edge = max_edge.max(1);
    if width >= height {
        (
            edge,
            (edge as f64 * height as f64 / width.max(1) as f64)
                .round()
                .max(1.0) as u32,
        )
    } else {
        (
            (edge as f64 * width as f64 / height.max(1) as f64)
                .round()
                .max(1.0) as u32,
            edge,
        )
    }
}
impl Default for ComposeOptions {
    fn default() -> Self {
        Self {
            numbers: true,
            max_edge: 1600,
            frame: Frame::AsDrawn,
        }
    }
}
pub fn compose(drawing: &RgbaImage, lines: &[DrawnLine], opts: ComposeOptions) -> RgbaImage {
    if let Frame::Ratio { width, height } = opts.frame {
        let margin = canvas_margin(drawing.width(), drawing.height(), lines);
        let (cw, ch) = (drawing.width() + margin * 2, drawing.height() + margin * 2);
        let (fw, fh) = frame_size(width, height, opts.max_edge);
        let scale = (fw as f64 / cw as f64).min(fh as f64 / ch as f64);
        let edge = ((cw.max(ch) as f64 * scale + 1e-9).floor() as u32).max(1);
        let inner = compose(
            drawing,
            lines,
            ComposeOptions {
                max_edge: edge,
                frame: Frame::AsDrawn,
                ..opts
            },
        );
        let mut framed = RgbaImage::new(fw, fh);
        imageops::overlay(
            &mut framed,
            &inner,
            ((fw - inner.width()) / 2) as i64,
            ((fh - inner.height()) / 2) as i64,
        );
        return framed;
    }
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
    let margin = canvas_margin(drawing.width(), drawing.height(), lines);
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
    let mut out = snap_house(&imageops::resize(
        &canvas,
        ow,
        oh,
        imageops::FilterType::Lanczos3,
    ));
    let mut layer = resvg::tiny_skia::Pixmap::new(ow, oh).expect("line canvas");
    let scale_x = ow as f32 / w as f32;
    let scale_y = oh as f32 / h as f32;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale_x, scale_y),
        &mut layer.as_mut(),
    );
    let line = [200, 193, 185, 255];
    let tick = [59, 52, 48, 255];
    let text = [92, 85, 80, 255];
    let halo = [255, 255, 255, 255];
    let highlight = [178, 107, 57, 255];
    let colours = if lines.iter().any(|line| line.highlight) {
        &[line, tick, text, halo, highlight][..]
    } else {
        &[line, tick, text, halo][..]
    };
    let metrics = Metrics::for_drawing(drawing.width(), drawing.height());
    let rows = crate::layer::stacked_rows(lines);
    let label_regions: Vec<_> = if opts.numbers {
        lines
            .iter()
            .zip(rows)
            .filter_map(|(line, row)| {
                let (Placement::Placed(ends), Some(label)) = (&line.placement, &line.label) else {
                    return None;
                };
                let mut spec = line.spec.clone();
                spec.row = row;
                let l = layout(ends, &spec, outline, &metrics);
                let cx = (l.label_at.0 + margin as f64) * scale_x as f64;
                let cy = (l.label_at.1 + margin as f64) * scale_y as f64;
                let half_width = (label.chars().count() as f64 * metrics.font * 0.42
                    + metrics.font * 0.15)
                    * scale_x as f64;
                let half_height = metrics.font * 0.55 * scale_y as f64;
                Some((
                    cx,
                    cy,
                    if l.label_deg.abs() > 45.0 {
                        half_height
                    } else {
                        half_width
                    },
                    if l.label_deg.abs() > 45.0 {
                        half_width
                    } else {
                        half_height
                    },
                ))
            })
            .collect()
    } else {
        Vec::new()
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
        let x = index as u32 % ow;
        let y = index as u32 / ow;
        let colour = if *nearest == line
            && label_regions.iter().any(|(cx, cy, hw, hh)| {
                (x as f64 - *cx).abs() <= *hw && (y as f64 - *cy).abs() <= *hh
            }) {
            halo
        } else {
            *nearest
        };
        out.put_pixel(x, y, Rgba(colour));
    }
    out
}
