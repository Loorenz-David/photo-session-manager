//! SC3 (book `10M` MC-SR9 §1, `10L` SR8, MC-SR3; master plan §4.6, PC-5): the first build's
//! finders, neutral Rust on a photo's analysis rendition (sRGB RGBA8) and its Subject mask. Each
//! returns candidates `{region, foot_point, confidence, finders: [id]}` at analysis size; `location`
//! is the acceptance gate (`mechanisms::studio_cleanup::location_gate`), never a finder. A change
//! to what a finder finds bumps its `version()` and `DEVELOP_ENGINE_VERSION` (PC-5).
use std::collections::VecDeque;

use psm_core::{
    domain::{
        develop::{AnalysisRendition, Mask},
        studio::{ColourParams, FINDER_COLOUR, FINDER_SHAPE, Region, RollerKind, StudioCandidate},
    },
    mechanisms::studio_cleanup::bottom_segments,
    ports::studio::StudioFinder,
};

/// The lower part of the Subject mask the colour finder looks in: this share of the mask's
/// bounding-box height, from its bottom.
const LOWER_PART: f64 = 0.35;
/// The search window's margin around the mask's bounding box (share of the long edge).
const PAD: f64 = 0.02;
/// A region grows through pixels within this many degrees of the hue band (at half the least
/// saturation); its confidence is the share of its pixels inside the band itself.
const LOOSE_HUE_DEG: f64 = 10.0;
/// A region smaller than this share of the rendition (and than 9 px) is noise.
const MIN_AREA: f64 = 0.000_02;
/// The shape finder reports a bottom segment's best match only from this score up.
const SHAPE_MIN_SCORE: f64 = 0.7;

fn sized(image: &AnalysisRendition, subject: &Mask) -> bool {
    let n = image.width as usize * image.height as usize;
    image.width == subject.width
        && image.height == subject.height
        && n > 0
        && image.pixels.len() == n * 4
        && subject.pixels.len() == n
}

/// The bounding box of the mask's pixels `(x0, y0, x1, y1)`, ends exclusive.
fn mask_bounds(subject: &Mask) -> Option<(usize, usize, usize, usize)> {
    let w = subject.width as usize;
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for (i, &p) in subject.pixels.iter().enumerate() {
        if p != 0 {
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x + 1);
            y1 = y1.max(y + 1);
        }
    }
    (x0 < x1).then_some((x0, y0, x1, y1))
}

/// HSV hue (degrees) and saturation (0…1) of an 8-bit sRGB pixel (SC7's calibration measures a
/// roller's band with this same reading).
pub(crate) fn hue_saturation(p: &[u8]) -> (f64, f64) {
    let [r, g, b] = [p[0], p[1], p[2]].map(f64::from);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    if max <= 0.0 || max == min {
        return (0.0, 0.0);
    }
    let d = max - min;
    let hue = if max == r {
        60.0 * ((g - b) / d)
    } else if max == g {
        60.0 * ((b - r) / d) + 120.0
    } else {
        60.0 * ((r - g) / d) + 240.0
    };
    (hue.rem_euclid(360.0), d / max)
}

/// Degrees from `hue` to the band `from…to` (wrapping through 0 when `from > to`); 0 inside.
fn band_distance(hue: f64, from: f64, to: f64) -> f64 {
    let inside = if from <= to {
        (from..=to).contains(&hue)
    } else {
        hue >= from || hue <= to
    };
    if inside {
        return 0.0;
    }
    let circular = |a: f64, b: f64| {
        let d = (a - b).rem_euclid(360.0);
        d.min(360.0 - d)
    };
    circular(hue, from).min(circular(hue, to))
}

/// A region from pixel coordinates (any order).
fn region_of(width: u32, height: u32, mut pixels: Vec<(u32, u32)>) -> Region {
    pixels.sort_unstable_by_key(|&(x, y)| (y, x));
    let mut runs: Vec<[u32; 3]> = Vec::new();
    for (x, y) in pixels {
        match runs.last_mut() {
            Some(run) if run[0] == y && run[2] == x => run[2] = x + 1,
            _ => runs.push([y, x, x + 1]),
        }
    }
    Region {
        width,
        height,
        runs,
    }
}

/// MC-SR9 §1, 10L SR8: connected regions (8-neighbour) of the kind's colour in the lower part of
/// the Subject mask. A region grows through pixels within 10° of the hue band at half the least
/// saturation; its confidence is the share of its pixels inside the band at the least saturation.
pub struct ColourFinder;

impl ColourFinder {
    fn search(
        image: &AnalysisRendition,
        subject: &Mask,
        params: &ColourParams,
        kind_id: i64,
    ) -> Vec<StudioCandidate> {
        let Some((bx0, by0, bx1, by1)) = mask_bounds(subject) else {
            return Vec::new();
        };
        let (w, h) = (image.width as usize, image.height as usize);
        let pad = (f64::from(image.width.max(image.height)) * PAD).round() as usize;
        let lower = ((by1 - by0) as f64 * LOWER_PART).ceil() as usize;
        let (x0, x1) = (bx0.saturating_sub(pad), (bx1 + pad).min(w));
        let (y0, y1) = (by1.saturating_sub(lower).max(by0), (by1 + pad).min(h));
        let (ww, wh) = (x1 - x0, y1 - y0);
        // 0 = not the colour, 1 = loose, 2 = in the band.
        let mut class = vec![0u8; ww * wh];
        let loose_saturation = (params.min_saturation / 2.0).max(0.05);
        for y in y0..y1 {
            for x in x0..x1 {
                let at = (y * w + x) * 4;
                let (hue, saturation) = hue_saturation(&image.pixels[at..at + 3]);
                let distance = band_distance(hue, params.hue_from, params.hue_to);
                class[(y - y0) * ww + (x - x0)] =
                    if saturation >= params.min_saturation && distance == 0.0 {
                        2
                    } else if saturation >= loose_saturation && distance <= LOOSE_HUE_DEG {
                        1
                    } else {
                        0
                    };
            }
        }
        let min_area = (MIN_AREA * (w * h) as f64).max(9.0);
        let mut seen = vec![false; ww * wh];
        let mut out = Vec::new();
        for start in 0..ww * wh {
            if class[start] == 0 || seen[start] {
                continue;
            }
            seen[start] = true;
            let mut queue = VecDeque::from([start]);
            let (mut pixels, mut strict) = (Vec::new(), 0usize);
            while let Some(i) = queue.pop_front() {
                let (lx, ly) = (i % ww, i / ww);
                pixels.push(((lx + x0) as u32, (ly + y0) as u32));
                strict += usize::from(class[i] == 2);
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let (nx, ny) = (lx as i64 + dx, ly as i64 + dy);
                        if nx < 0 || ny < 0 || nx >= ww as i64 || ny >= wh as i64 {
                            continue;
                        }
                        let j = ny as usize * ww + nx as usize;
                        if class[j] != 0 && !seen[j] {
                            seen[j] = true;
                            queue.push_back(j);
                        }
                    }
                }
            }
            if (strict as f64) < min_area {
                continue;
            }
            let confidence = strict as f64 / pixels.len() as f64;
            let region = region_of(image.width, image.height, pixels);
            let Some(foot_point) = region.foot_point() else {
                continue;
            };
            out.push(StudioCandidate {
                kind_id,
                region,
                foot_point,
                confidence,
                finders: vec![FINDER_COLOUR.to_owned()],
            });
        }
        out
    }
}

impl StudioFinder for ColourFinder {
    fn id(&self) -> &'static str {
        FINDER_COLOUR
    }
    fn version(&self) -> u32 {
        1
    }
    fn find(
        &self,
        image: &AnalysisRendition,
        subject: &Mask,
        kind: &RollerKind,
    ) -> Vec<StudioCandidate> {
        match &kind.params.colour {
            Some(params) if sized(image, subject) => Self::search(image, subject, params, kind.id),
            _ => Vec::new(),
        }
    }
}

/// Even-odd test of the point against the polygon.
fn inside_polygon(points: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let (a, b) = (points[i], points[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// An outline's bitmap: `(width, height, cells inside as (column, row))`.
type Template = (usize, usize, Vec<(usize, usize)>);

/// The kind's outline as a bitmap.
fn template(outline: &[[f64; 2]]) -> Option<Template> {
    let fold =
        |f: fn(f64, f64) -> f64, i: usize, start: f64| outline.iter().map(|p| p[i]).fold(start, f);
    let (min_x, max_x) = (
        fold(f64::min, 0, f64::INFINITY).floor(),
        fold(f64::max, 0, f64::NEG_INFINITY).ceil(),
    );
    let (min_y, max_y) = (
        fold(f64::min, 1, f64::INFINITY).floor(),
        fold(f64::max, 1, f64::NEG_INFINITY).ceil(),
    );
    let (tw, th) = ((max_x - min_x) as usize, (max_y - min_y) as usize);
    if tw == 0 || th == 0 || tw > 4096 || th > 4096 {
        return None;
    }
    let cells: Vec<(usize, usize)> = (0..th)
        .flat_map(|j| (0..tw).map(move |i| (i, j)))
        .filter(|&(i, j)| inside_polygon(outline, min_x + i as f64 + 0.5, min_y + j as f64 + 0.5))
        .collect();
    (!cells.is_empty()).then_some((tw, th, cells))
}

/// MC-SR9 §1: the kind's outline matched in the strip under each bottom segment of the Subject
/// mask. The outline is slid over the strip; a placement's score is the overlap of the outline
/// with the mask over their union inside a window of the outline widened by half its width on
/// each side and half its height below (so a solid bottom or a thin leg scores low). Each
/// segment's best placement from 0.7 up is a candidate: the matched pixels, confidence = score.
pub struct ShapeFinder;

impl ShapeFinder {
    fn search(subject: &Mask, outline: &[[f64; 2]], kind_id: i64) -> Vec<StudioCandidate> {
        let Some((tw, th, cells)) = template(outline) else {
            return Vec::new();
        };
        let (w, h) = (subject.width as usize, subject.height as usize);
        if tw > w || th > h {
            return Vec::new();
        }
        let on = |x: usize, y: usize| subject.pixels[y * w + x] != 0;
        // Summed-area table of the mask.
        let mut sum = vec![0u32; (w + 1) * (h + 1)];
        for y in 0..h {
            let mut row = 0;
            for x in 0..w {
                row += u32::from(on(x, y));
                sum[(y + 1) * (w + 1) + x + 1] = sum[y * (w + 1) + x + 1] + row;
            }
        }
        let count = |x0: usize, y0: usize, x1: usize, y1: usize| {
            u64::from(
                sum[y1 * (w + 1) + x1] + sum[y0 * (w + 1) + x0]
                    - sum[y1 * (w + 1) + x0]
                    - sum[y0 * (w + 1) + x1],
            )
        };
        let (side, below) = (tw.div_ceil(2), th.div_ceil(2));
        let score = |x: usize, y: usize| {
            let both = cells.iter().filter(|&&(i, j)| on(x + i, y + j)).count() as u64;
            let window = count(
                x.saturating_sub(side),
                y,
                (x + tw + side).min(w),
                (y + th + below).min(h),
            );
            let either = cells.len() as u64 + window - both;
            if either == 0 {
                0.0
            } else {
                both as f64 / either as f64
            }
        };
        let mut out = Vec::new();
        for segment in bottom_segments(subject) {
            let cy = segment.contact[1] as usize;
            let xs = (segment.x0 as usize).saturating_sub(tw)..=(segment.x1 as usize).min(w - tw);
            let ys = (cy + 1).saturating_sub(2 * th)..=(cy + 3).saturating_sub(th).min(h - th);
            let mut best: Option<(f64, usize, usize)> = None;
            let consider = |x: usize, y: usize, best: &mut Option<(f64, usize, usize)>| {
                let s = score(x, y);
                if best.is_none_or(|(b, _, _)| s > b) {
                    *best = Some((s, x, y));
                }
            };
            for y in ys.clone().step_by(2) {
                for x in xs.clone().step_by(2) {
                    consider(x, y, &mut best);
                }
            }
            let Some((_, bx, by)) = best else {
                continue;
            };
            for y in by.saturating_sub(1)..=(by + 1).min(*ys.end()) {
                for x in bx.saturating_sub(1)..=(bx + 1).min(*xs.end()) {
                    consider(x, y, &mut best);
                }
            }
            let Some((s, bx, by)) = best else {
                continue;
            };
            if s < SHAPE_MIN_SCORE {
                continue;
            }
            let pixels = cells
                .iter()
                .filter(|&&(i, j)| on(bx + i, by + j))
                .map(|&(i, j)| ((bx + i) as u32, (by + j) as u32))
                .collect();
            let region = region_of(subject.width, subject.height, pixels);
            let Some(foot_point) = region.foot_point() else {
                continue;
            };
            out.push(StudioCandidate {
                kind_id,
                region,
                foot_point,
                confidence: s,
                finders: vec![FINDER_SHAPE.to_owned()],
            });
        }
        out
    }
}

impl StudioFinder for ShapeFinder {
    fn id(&self) -> &'static str {
        FINDER_SHAPE
    }
    fn version(&self) -> u32 {
        1
    }
    fn find(
        &self,
        image: &AnalysisRendition,
        subject: &Mask,
        kind: &RollerKind,
    ) -> Vec<StudioCandidate> {
        match &kind.params.shape {
            Some(shape) if sized(image, subject) => Self::search(subject, &shape.outline, kind.id),
            _ => Vec::new(),
        }
    }
}
