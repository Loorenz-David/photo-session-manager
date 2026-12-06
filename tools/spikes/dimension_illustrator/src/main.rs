//! Dimension-illustrator spike (2026-12-06). Not production code.
//!   dimspike run <photo.jpg> <out_dir> <name> <width_cm>
//!   dimspike iou <generated.png|webp> <mask.png>

mod refine;
mod vision;

use image::{GrayImage, ImageEncoder, Luma, Rgba, RgbaImage};
use imageproc::contours::{BorderType, find_contours};
use imageproc::geometry::approximate_polygon_dp;
use imageproc::point::Point;
use imageproc::region_labelling::{Connectivity, connected_components};
use std::fmt::Write as _;
use std::time::Instant;

const FONT: &str = "/private/tmp/claude-501/-Users-davidloorenz-Desktop-Developer-Photo-Session-Manager/b3674f71-a76b-496d-9019-7ae7c3ba1c0e/scratchpad/spike/dl/inter/extras/ttf/Inter-Regular.ttf";
const INK: &str = "#262626";
const FILL: &str = "#EFEBE5";

#[derive(Debug, Clone, Copy)]
struct BBox {
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
}
impl BBox {
    fn w(&self) -> u32 {
        self.x1 - self.x0 + 1
    }
    fn h(&self) -> u32 {
        self.y1 - self.y0 + 1
    }
}

fn bbox(mask: &GrayImage) -> Option<BBox> {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, p) in mask.enumerate_pixels() {
        if p[0] > 0 {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    (x0 != u32::MAX).then_some(BBox { x0, y0, x1, y1 })
}

/// Keeps the largest 8-connected component (drops specks Vision leaves behind).
fn largest_component(mask: &GrayImage) -> GrayImage {
    let labels = connected_components(mask, Connectivity::Eight, Luma([0u8]));
    let mut count = std::collections::HashMap::<u32, usize>::new();
    for p in labels.pixels() {
        if p[0] != 0 {
            *count.entry(p[0]).or_default() += 1;
        }
    }
    let best = count.iter().max_by_key(|(_, c)| **c).map(|(l, _)| *l).unwrap_or(0);
    GrayImage::from_fn(mask.width(), mask.height(), |x, y| {
        Luma([if labels.get_pixel(x, y)[0] == best && best != 0 { 255 } else { 0 }])
    })
}

/// S2 gap rule: scan the mask row at `frac` of the height above the bottom; the widest empty
/// span between the first and the last solid run. Returns (x_left_inner, x_right_inner, y).
fn gap_at(mask: &GrayImage, b: BBox, frac: f32) -> Option<(u32, u32, u32)> {
    let y = b.y1 - ((b.h() as f32) * frac) as u32;
    let row: Vec<bool> = (b.x0..=b.x1).map(|x| mask.get_pixel(x, y)[0] > 0).collect();
    let first = row.iter().position(|s| *s)?;
    let last = row.iter().rposition(|s| *s)?;
    let (mut best, mut start) = (None::<(usize, usize)>, None::<usize>);
    for i in first..=last {
        match (row[i], start) {
            (false, None) => start = Some(i),
            (true, Some(s)) => {
                let len = i - s;
                if best.map_or(true, |(a, c)| c - a < len) {
                    best = Some((s, i));
                }
                start = None;
            }
            _ => {}
        }
    }
    let (s, e) = best?;
    // Ignore slivers: a real gap is at least 15% of the piece's width.
    ((e - s) as f32 >= 0.15 * b.w() as f32).then(|| (b.x0 + s as u32, b.x0 + e as u32 - 1, y))
}

fn outer_contour(mask: &GrayImage, eps: f64) -> Vec<Point<i32>> {
    let contours = find_contours::<i32>(mask);
    let outer = contours
        .into_iter()
        .filter(|c| c.border_type == BorderType::Outer && c.parent.is_none())
        .max_by_key(|c| c.points.len())
        .map(|c| c.points)
        .unwrap_or_default();
    approximate_polygon_dp(&outer, eps, true)
}

/// Holes of the mask (the open space of a shelf, between a chair's rails) as simplified paths.
fn hole_contours(mask: &GrayImage, eps: f64, min_len: usize) -> Vec<Vec<Point<i32>>> {
    find_contours::<i32>(mask)
        .into_iter()
        .filter(|c| c.border_type == BorderType::Hole && c.points.len() >= min_len)
        .map(|c| approximate_polygon_dp(&c.points, eps, true))
        .collect()
}

fn path_d(pts: &[Point<i32>], dx: i32, dy: i32) -> String {
    let mut d = String::new();
    for (i, p) in pts.iter().enumerate() {
        let _ = write!(d, "{}{} {} ", if i == 0 { "M" } else { "L" }, p.x - dx, p.y - dy);
    }
    d.push('Z');
    d
}

/// S4-prep (a): the strongest long interior edges, each fitted to a straight segment (PCA), kept
/// only when it is clearly a line, snapped to horizontal/vertical within 4 degrees.
fn interior_segments(photo: &GrayImage, inner: &GrayImage, b: BBox) -> Vec<(f32, f32, f32, f32)> {
    let blurred = imageproc::filter::gaussian_blur_f32(photo, 2.5);
    let edges = imageproc::edges::canny(&blurred, 12.0, 30.0);
    let masked = GrayImage::from_fn(edges.width(), edges.height(), |x, y| {
        Luma([if edges.get_pixel(x, y)[0] > 0 && inner.get_pixel(x, y)[0] > 0 { 255 } else { 0 }])
    });
    let labels = connected_components(&masked, Connectivity::Eight, Luma([0u8]));
    let mut groups = std::collections::HashMap::<u32, Vec<(f32, f32)>>::new();
    for (x, y, p) in labels.enumerate_pixels() {
        if p[0] != 0 {
            groups.entry(p[0]).or_default().push((x as f32, y as f32));
        }
    }
    let min_len = 0.12 * b.w().max(b.h()) as f32;
    let mut segs = vec![];
    for pts in groups.values() {
        if pts.len() < min_len as usize {
            continue;
        }
        let n = pts.len() as f32;
        let (mx, my) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n));
        let (mut sxx, mut syy, mut sxy) = (0.0f32, 0.0f32, 0.0f32);
        for p in pts {
            sxx += (p.0 - mx).powi(2);
            syy += (p.1 - my).powi(2);
            sxy += (p.0 - mx) * (p.1 - my);
        }
        let tr = sxx + syy;
        let det = sxx * syy - sxy * sxy;
        let l1 = tr / 2.0 + ((tr * tr / 4.0 - det).max(0.0)).sqrt();
        let l2 = tr - l1;
        if l2 / l1.max(1e-6) > 0.004 {
            continue; // curved or blobby, not a line
        }
        let mut ang = (2.0 * sxy).atan2(sxx - syy) / 2.0;
        let deg = ang.to_degrees();
        if deg.abs() < 4.0 {
            ang = 0.0;
        } else if (deg.abs() - 90.0).abs() < 4.0 {
            ang = std::f32::consts::FRAC_PI_2;
        }
        let (c, s) = (ang.cos(), ang.sin());
        let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |a, p| {
            let t = (p.0 - mx) * c + (p.1 - my) * s;
            (a.0.min(t), a.1.max(t))
        });
        if hi - lo < min_len {
            continue;
        }
        segs.push((mx + lo * c, my + lo * s, mx + hi * c, my + hi * s, hi - lo));
    }
    segs.sort_by(|a, b| b.4.partial_cmp(&a.4).unwrap());
    segs.into_iter().take(20).map(|s| (s.0, s.1, s.2, s.3)).collect()
}

struct Dims {
    width_cm: f32,
    height_cm: f32,
    gap: Option<(u32, u32, u32, f32)>,
}

/// S3: the dimension layer in SVG: extension lines, dimension lines with open arrowheads,
/// centred labels. Coordinates are crop pixels (origin at the canvas corner).
fn dimension_svg(b: BBox, ox: f32, oy: f32, d: &Dims, fs: f32) -> String {
    let sw = (fs * 0.09).max(1.5);
    let ah = fs * 0.55; // arrow length
    let gap = fs * 0.4; // gap between piece and extension line
    let off = fs * 2.2; // dimension line distance from the piece
    let (x0, x1) = (b.x0 as f32 - ox, b.x1 as f32 - ox);
    let (y0, y1) = (b.y0 as f32 - oy, b.y1 as f32 - oy);
    let mut s = String::new();
    let arrow = |s: &mut String, x: f32, y: f32, dx: f32, dy: f32| {
        // open arrowhead pointing along (dx, dy) to the tip (x, y)
        let (px, py) = (-dy, dx);
        let _ = write!(
            s,
            r#"<path d="M{} {} L{} {} L{} {}" fill="none" stroke="{INK}" stroke-width="{sw}" stroke-linejoin="round" stroke-linecap="round"/>"#,
            x - dx * ah + px * ah * 0.35,
            y - dy * ah + py * ah * 0.35,
            x,
            y,
            x - dx * ah - px * ah * 0.35,
            y - dy * ah - py * ah * 0.35
        );
    };
    let line = |s: &mut String, a: (f32, f32), b: (f32, f32), w: f32| {
        let _ = write!(
            s,
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{INK}" stroke-width="{w}" stroke-linecap="round"/>"#,
            a.0, a.1, b.0, b.1
        );
    };
    let text = |s: &mut String, x: f32, y: f32, rot: f32, t: &str| {
        let _ = write!(
            s,
            r#"<text x="{x}" y="{y}" transform="rotate({rot} {x} {y})" font-family="Inter" font-size="{fs}" fill="{INK}" text-anchor="middle">{t}</text>"#
        );
    };
    // Width, below the piece.
    let yd = y1 + off;
    line(&mut s, (x0, y1 + gap), (x0, yd + fs * 0.4), sw * 0.7);
    line(&mut s, (x1, y1 + gap), (x1, yd + fs * 0.4), sw * 0.7);
    line(&mut s, (x0, yd), (x1, yd), sw);
    arrow(&mut s, x0, yd, -1.0, 0.0);
    arrow(&mut s, x1, yd, 1.0, 0.0);
    text(&mut s, (x0 + x1) / 2.0, yd + fs * 1.25, 0.0, &format!("{:.0} cm", d.width_cm));
    // Height, right of the piece.
    let xd = x1 + off;
    line(&mut s, (x1 + gap, y0), (xd + fs * 0.4, y0), sw * 0.7);
    line(&mut s, (x1 + gap, y1), (xd + fs * 0.4, y1), sw * 0.7);
    line(&mut s, (xd, y0), (xd, y1), sw);
    arrow(&mut s, xd, y0, 0.0, -1.0);
    arrow(&mut s, xd, y1, 0.0, 1.0);
    text(&mut s, xd + fs * 1.0, (y0 + y1) / 2.0, 90.0, &format!("{:.0} cm", d.height_cm));
    // Gap between the legs, in place.
    if let Some((gx0, gx1, gy, cm)) = d.gap {
        let (gx0, gx1, gy) = (gx0 as f32 - ox, gx1 as f32 - ox, gy as f32 - oy);
        line(&mut s, (gx0, gy), (gx1, gy), sw);
        arrow(&mut s, gx0, gy, -1.0, 0.0);
        arrow(&mut s, gx1, gy, 1.0, 0.0);
        text(&mut s, (gx0 + gx1) / 2.0, gy - fs * 0.45, 0.0, &format!("{:.0} cm", cm));
    }
    s
}

fn render(svg: &str, base: Option<&RgbaImage>, w: u32, h: u32, out_w: u32) -> RgbaImage {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_font_file(FONT).expect("font");
    let tree = resvg::usvg::Tree::from_str(svg, &opt).expect("svg");
    let scale = out_w as f32 / w as f32;
    let (ow, oh) = (out_w, (h as f32 * scale).round() as u32);
    let mut pm = resvg::tiny_skia::Pixmap::new(ow, oh).unwrap();
    if let Some(base) = base {
        let small = image::imageops::resize(base, ow, oh, image::imageops::FilterType::Triangle);
        for (i, px) in pm.pixels_mut().iter_mut().enumerate() {
            let p = small.as_raw()[i * 4..i * 4 + 4].to_vec();
            *px = resvg::tiny_skia::ColorU8::from_rgba(p[0], p[1], p[2], p[3]).premultiply();
        }
    }
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pm.as_mut());
    let mut img = RgbaImage::new(ow, oh);
    for (i, px) in pm.pixels().iter().enumerate() {
        let c = px.demultiply();
        img.put_pixel((i as u32) % ow, (i as u32) / ow, Rgba([c.red(), c.green(), c.blue(), c.alpha()]));
    }
    img
}

fn save_webp(img: &RgbaImage, path: &str) -> usize {
    let f = std::fs::File::create(path).unwrap();
    image::codecs::webp::WebPEncoder::new_lossless(std::io::BufWriter::new(f))
        .write_image(img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgba8)
        .unwrap();
    std::fs::metadata(path).unwrap().len() as usize
}

/// S4 guard: IoU between a generated image's alpha (its own bounding box scaled onto the
/// source mask's bounding box) and the Vision mask. Both shapes are compared in the mask's
/// bbox frame, so a model that moved or rescaled the piece is not punished, only one that
/// changed its shape.
fn iou(generated: &RgbaImage, mask: &GrayImage) -> f32 {
    let alpha = GrayImage::from_fn(generated.width(), generated.height(), |x, y| {
        Luma([if generated.get_pixel(x, y)[3] >= 128 { 255 } else { 0 }])
    });
    let ga = largest_component(&alpha);
    let (Some(gb), Some(mb)) = (bbox(&ga), bbox(mask)) else { return 0.0 };
    let gcrop = image::imageops::crop_imm(&ga, gb.x0, gb.y0, gb.w(), gb.h()).to_image();
    let g = image::imageops::resize(&gcrop, mb.w(), mb.h(), image::imageops::FilterType::Nearest);
    let (mut inter, mut uni) = (0u64, 0u64);
    for y in 0..mb.h() {
        for x in 0..mb.w() {
            let a = g.get_pixel(x, y)[0] > 0;
            let b = mask.get_pixel(mb.x0 + x, mb.y0 + y)[0] > 0;
            inter += (a && b) as u64;
            uni += (a || b) as u64;
        }
    }
    inter as f32 / uni.max(1) as f32
}

/// S4 guard, part 2: IoU cannot see a missing leg (a leg is 1-2 % of the area). Compare the
/// number of solid runs on 19 rows (5 %..95 % of the height) between the generated shape and
/// the mask; returns the rows that differ.
fn profile_mismatch(generated: &RgbaImage, mask: &GrayImage) -> Vec<u32> {
    let alpha = GrayImage::from_fn(generated.width(), generated.height(), |x, y| {
        Luma([if generated.get_pixel(x, y)[3] >= 128 { 255 } else { 0 }])
    });
    let ga = largest_component(&alpha);
    let (Some(gb), Some(mb)) = (bbox(&ga), bbox(mask)) else { return vec![] };
    let gcrop = image::imageops::crop_imm(&ga, gb.x0, gb.y0, gb.w(), gb.h()).to_image();
    let g = image::imageops::resize(&gcrop, mb.w(), mb.h(), image::imageops::FilterType::Nearest);
    let runs = |f: &dyn Fn(u32) -> bool| {
        let mut n = 0;
        let mut prev = false;
        let mut len = 0u32;
        for x in 0..mb.w() {
            let s = f(x);
            if s { len += 1; } else { len = 0; }
            // a run counts once it is 0.5 % of the width (ignores jaggies)
            if s && !prev && false { n += 1; }
            if s && len == (mb.w() / 200).max(2) { n += 1; }
            prev = s;
        }
        n
    };
    (1..20u32)
        .filter_map(|k| {
            let y = (mb.h() * k) / 20;
            let a = runs(&|x| g.get_pixel(x, y)[0] > 0);
            let b = runs(&|x| mask.get_pixel(mb.x0 + x, mb.y0 + y)[0] > 0);
            (a != b).then_some(k * 5)
        })
        .collect()
}

fn run(photo_path: &str, out: &str, name: &str, width_cm: f32) {
    let t = Instant::now();
    let cut = vision::cutout(photo_path).expect("vision");
    let t_vision = t.elapsed();
    let t = Instant::now();
    let vmask = largest_component(&cut.mask);
    vmask.save(format!("{out}/{name}_mask_vision.png")).unwrap();
    let vb = bbox(&vmask).expect("empty mask");
    let photo_rgb = image::open(photo_path).unwrap().to_rgb8();
    let t_ref = Instant::now();
    let refined = refine::refine(&photo_rgb, &vmask, vb.w().max(vb.h()));
    let t_refine = t_ref.elapsed();
    let mask = largest_component(&refined.mask);
    let b = bbox(&mask).expect("empty mask");
    let touches_frame = b.x0 == 0 || b.y0 == 0 || b.x1 + 1 == mask.width() || b.y1 + 1 == mask.height();
    println!("{name}: refine {:?}, removed {:.1}% of the Vision mask, touches frame edge: {}", t_refine, refined.removed_share * 100.0, touches_frame);
    mask.save(format!("{out}/{name}_mask.png")).unwrap();
    cut.soft.save(format!("{out}/{name}_soft.png")).unwrap();
    let photo = image::open(photo_path).unwrap();
    let gray = photo.to_luma8();
    let cm_per_px = width_cm / b.w() as f32;
    let gap = gap_at(&mask, b, 0.10).map(|(a, c, y)| (a, c, y, (c - a + 1) as f32 * cm_per_px));
    let dims = Dims { width_cm, height_cm: b.h() as f32 * cm_per_px, gap };
    let size = b.w().max(b.h()) as f32;
    let fs = size * 0.045;
    // Canvas: the piece plus room for the dimension lines.
    let (ml, mt, mr, mbm) = (fs * 1.5, fs * 1.5, fs * 4.6, fs * 4.6);
    let (ox, oy) = (b.x0 as f32 - ml, b.y0 as f32 - mt);
    let (cw, ch) = ((b.w() as f32 + ml + mr) as u32, (b.h() as f32 + mt + mbm) as u32);
    let dim = dimension_svg(b, ox, oy, &dims, fs);
    let out_w = 1600;
    let t_geom = t.elapsed();

    // Variant A: "outline from the picture": raw contour + every Canny edge inside the mask.
    let t = Instant::now();
    let eps_a = 1.0;
    let outline = outer_contour(&mask, eps_a);
    let edges = imageproc::edges::canny(&imageproc::filter::gaussian_blur_f32(&gray, 1.2), 15.0, 40.0);
    let mut base = RgbaImage::new(cw, ch);
    for y in 0..ch {
        for x in 0..cw {
            let (sx, sy) = (x as i64 + ox as i64, y as i64 + oy as i64);
            if sx < 0 || sy < 0 || sx >= mask.width() as i64 || sy >= mask.height() as i64 {
                continue;
            }
            let (sx, sy) = (sx as u32, sy as u32);
            if mask.get_pixel(sx, sy)[0] > 0 && edges.get_pixel(sx, sy)[0] > 0 {
                base.put_pixel(x, y, Rgba([38, 38, 38, 255]));
            }
        }
    }
    let sw = (fs * 0.09).max(1.5);
    let svg_a = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{cw}" height="{ch}" viewBox="0 0 {cw} {ch}"><path d="{}" fill="none" stroke="{INK}" stroke-width="{}" stroke-linejoin="round"/>{dim}</svg>"#,
        path_d(&outline, ox as i32, oy as i32),
        sw * 1.4
    );
    let img_a = render(&svg_a, Some(&base), cw, ch, out_w);
    let size_a = save_webp(&img_a, &format!("{out}/{name}_A_outline.webp"));
    let t_a = t.elapsed();

    // Variant B: "simplified": smoothed silhouette, flat fill, one uniform outline, holes,
    // strongest straight interior lines.
    let t = Instant::now();
    let sigma = (size * 0.004).max(2.0);
    let smooth = imageproc::filter::gaussian_blur_f32(&mask, sigma);
    let smooth = GrayImage::from_fn(smooth.width(), smooth.height(), |x, y| {
        Luma([if smooth.get_pixel(x, y)[0] >= 128 { 255 } else { 0 }])
    });
    let smooth = largest_component(&smooth);
    let eps_b = (size * 0.0025) as f64;
    let outline_b = outer_contour(&smooth, eps_b);
    let holes = hole_contours(&smooth, eps_b, (size * 0.15) as usize);
    let inner = imageproc::morphology::erode(&smooth, imageproc::distance_transform::Norm::LInf, (size * 0.012) as u8);
    let segs = interior_segments(&gray, &inner, b);
    let mut body = String::new();
    let mut d_all = path_d(&outline_b, ox as i32, oy as i32);
    for h in &holes {
        d_all.push(' ');
        d_all.push_str(&path_d(h, ox as i32, oy as i32));
    }
    let _ = write!(
        body,
        r#"<path d="{d_all}" fill="{FILL}" fill-rule="evenodd" stroke="{INK}" stroke-width="{}" stroke-linejoin="round"/>"#,
        sw * 1.4
    );
    for (ax, ay, bx, by) in &segs {
        let _ = write!(
            body,
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{INK}" stroke-width="{}" stroke-linecap="round"/>"#,
            ax - ox, ay - oy, bx - ox, by - oy, sw
        );
    }
    let svg_b = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{cw}" height="{ch}" viewBox="0 0 {cw} {ch}">{body}{dim}</svg>"#
    );
    std::fs::write(format!("{out}/{name}_B_simplified.svg"), &svg_b).unwrap();
    let img_b = render(&svg_b, None, cw, ch, out_w);
    let size_b = save_webp(&img_b, &format!("{out}/{name}_B_simplified.webp"));
    img_b.save(format!("{out}/{name}_B_simplified.png")).unwrap();
    let size_b_png = std::fs::metadata(format!("{out}/{name}_B_simplified.png")).unwrap().len();
    let t_b = t.elapsed();

    // Self-check of the guard: B without the dimension layer against the mask.
    let svg_b_only = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{cw}" height="{ch}" viewBox="0 0 {cw} {ch}">{body}</svg>"#
    );
    let b_only = render(&svg_b_only, None, cw, ch, cw);
    let iou_b = iou(&b_only, &mask);
    println!("{name}: B profile mismatch rows {:?}", profile_mismatch(&b_only, &mask));

    println!(
        "{name}: image {}x{} | instances {} chosen share {:.2} | bbox {}x{} | gap {} | vision {:?} geom {:?} A {:?} B {:?} | A.webp {} B.webp {} B.png {} | B outline pts {} holes {} lines {} | IoU(B,mask) {:.3}",
        mask.width(), mask.height(), cut.instances, cut.chosen_area_share, b.w(), b.h(),
        gap.map_or("none".into(), |g| format!("x {}..{} at y {} ({:.0} cm)", g.0, g.1, g.2, g.3)),
        t_vision, t_geom, t_a, t_b, size_a, size_b, size_b_png,
        outline_b.len(), holes.len(), segs.len(), iou_b
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("run") => run(&args[2], &args[3], &args[4], args[5].parse().unwrap()),
        Some("iou") => {
            let g = image::open(&args[2]).unwrap().to_rgba8();
            let m = image::open(&args[3]).unwrap().to_luma8();
            println!("IoU {:.3}, rows whose solid runs differ (% height): {:?}", iou(&g, &m), profile_mismatch(&g, &m));
        }
        Some("vision-twice") => {
            // first call includes model load; second is the steady-state cost
            for _ in 0..2 {
                let t = Instant::now();
                let c = vision::cutout(&args[2]).unwrap();
                println!("vision {:?} instances {}", t.elapsed(), c.instances);
            }
        }
        _ => eprintln!("usage: run <photo> <out> <name> <width_cm> | iou <gen> <mask> | vision-twice <photo>"),
    }
}
