//! MC-ND13 §2–§7: the four-point perspective, shared with both editors through
//! `perspective_cases.json` (NE17 reads the same file).
//!
//! Points are fractions (0…1) of the source frame before turns, ordered top-left, top-right,
//! bottom-right, bottom-left. Angles, areas, the homography and the perspective frame are all in
//! source **pixels** (a fraction square is not a pixel square on a 3:2 frame). Coordinates have
//! their origin at the top left, `y` down, as in `mechanisms/composition.rs`.
//!
//! Order of maps (§5): source frame → `H` → perspective frame → quarter turns and flip →
//! straighten → rect. Everything after the perspective frame is 10D MC-27 unchanged.
use crate::domain::composition::{
    CompositionKind, CompositionValues, Flip, Frame, Orientation, Perspective, Rect, Shape,
};
use crate::mechanisms::composition::{shape_ratio, turned_frame};

pub type Point = [f64; 2];
pub type Matrix = [[f64; 3]; 3];

/// §2 limits.
pub const MIN_ANGLE_DEG: f64 = 20.0;
pub const MAX_ANGLE_DEG: f64 = 160.0;
pub const MIN_AREA_FRACTION: f64 = 0.05;
pub const ASPECT_RANGE: (f64, f64) = (0.5, 2.0);
/// §3: a pair of opposite sides this close to parallel leaves the formula undefined.
pub const PARALLEL_DEG: f64 = 0.5;
/// §6: the bisection on scale stops at this width.
pub const DEFAULT_SCALE_STEP: f64 = 1e-4;

/// The perspective frame of one perspective on one source frame (§4).
#[derive(Debug, Clone, PartialEq)]
pub struct PerspectiveFrame {
    /// Source pixels → perspective-frame pixels.
    pub h: Matrix,
    /// The frame's integer size (ceiling).
    pub frame: Frame,
    /// `H`(source frame) inside the frame, a convex polygon in frame pixels.
    pub valid: Vec<Point>,
    /// The rectangle the four points map to, in frame pixels (top-left, top-right,
    /// bottom-right, bottom-left).
    pub rectangle: [Point; 4],
}

impl PerspectiveFrame {
    /// The rectangle's centre in frame pixels (before turns).
    pub fn rectangle_centre(&self) -> Point {
        [
            (self.rectangle[0][0] + self.rectangle[2][0]) / 2.0,
            (self.rectangle[0][1] + self.rectangle[2][1]) / 2.0,
        ]
    }
}

fn length(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// Positive when `a → b → c` turns clockwise on screen (`y` down).
fn turn(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
}
fn shoelace(q: &[Point]) -> f64 {
    let n = q.len();
    (0..n)
        .map(|i| q[i][0] * q[(i + 1) % n][1] - q[(i + 1) % n][0] * q[i][1])
        .sum::<f64>()
        / 2.0
}
/// The four points in source pixels.
pub fn source_points(p: &Perspective, frame: Frame) -> [Point; 4] {
    p.points
        .map(|q| [q[0] * frame.w as f64, q[1] * frame.h as f64])
}
/// The interior angle at `b` of the corner `a → b → c`, in degrees.
fn interior_angle(a: Point, b: Point, c: Point) -> f64 {
    let u = [a[0] - b[0], a[1] - b[1]];
    let v = [c[0] - b[0], c[1] - b[1]];
    let cosine =
        ((u[0] * v[0] + u[1] * v[1]) / (u[0].hypot(u[1]) * v[0].hypot(v[1]))).clamp(-1.0, 1.0);
    cosine.acos().to_degrees()
}

/// §2: the four points form a convex quadrilateral (in the stated order) with every interior
/// angle in 20°…160° and an area of at least 5 % of the frame, measured in source pixels; the
/// fine tune lies in 0.5…2.0. Limits are inclusive (1e-9° and 1e-12 of the frame for rounding).
pub fn validate_points(p: &Perspective, frame: Frame) -> bool {
    if frame.w <= 0
        || frame.h <= 0
        || !p.aspect.is_finite()
        || !(ASPECT_RANGE.0..=ASPECT_RANGE.1).contains(&p.aspect)
        || p.points
            .iter()
            .flatten()
            .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
    {
        return false;
    }
    let q = source_points(p, frame);
    for i in 0..4 {
        if turn(q[i], q[(i + 1) % 4], q[(i + 2) % 4]) <= 0.0 {
            return false;
        }
        let angle = interior_angle(q[(i + 3) % 4], q[i], q[(i + 1) % 4]);
        if !(MIN_ANGLE_DEG - 1e-9..=MAX_ANGLE_DEG + 1e-9).contains(&angle) {
            return false;
        }
    }
    shoelace(&q) / (frame.w as f64 * frame.h as f64) >= MIN_AREA_FRACTION - 1e-12
}

/// The angle between the lines `a→b` and `c→d`, 0…90°.
fn line_angle(a: Point, b: Point, c: Point, d: Point) -> f64 {
    let u = [b[0] - a[0], b[1] - a[1]];
    let v = [d[0] - c[0], d[1] - c[1]];
    ((u[0] * v[1] - u[1] * v[0]).abs() / (u[0].hypot(u[1]) * v[0].hypot(v[1])))
        .clamp(0.0, 1.0)
        .asin()
        .to_degrees()
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// §3's fallback: mean of the top and bottom side lengths ÷ mean of the left and right ones.
pub fn side_ratio(q: [Point; 4]) -> f64 {
    ((length(q[0], q[1]) + length(q[3], q[2])) / 2.0)
        / ((length(q[0], q[3]) + length(q[1], q[2])) / 2.0)
}

/// §3: the surface aspect `a = a0 · t`. `a0` by Zhang and He's whiteboard rectification (2007)
/// with `f = f35 · hypot(W, H) / hypot(36, 24)` and the principal point at the frame centre;
/// the side ratio when `f35` is missing, when a pair of opposite sides is parallel within 0.5°,
/// or when the formula's own `f²` is not positive.
pub fn surface_aspect(p: &Perspective, frame: Frame, f35: Option<f64>) -> f64 {
    let q = source_points(p, frame);
    let fallback = side_ratio(q) * p.aspect;
    let Some(f35) = f35.filter(|v| v.is_finite() && *v > 0.0) else {
        return fallback;
    };
    if line_angle(q[0], q[1], q[3], q[2]) <= PARALLEL_DEG
        || line_angle(q[0], q[3], q[1], q[2]) <= PARALLEL_DEG
    {
        return fallback;
    }
    // Zhang and He's corner names: m1 (0,0), m2 (w,0), m3 (0,h), m4 (w,h) of the rectangle.
    let m = |i: usize| [q[i][0], q[i][1], 1.0];
    let (m1, m2, m3, m4) = (m(0), m(1), m(3), m(2));
    let k2 = dot3(cross3(m1, m4), m3) / dot3(cross3(m2, m4), m3);
    let k3 = dot3(cross3(m1, m4), m2) / dot3(cross3(m3, m4), m2);
    let n2 = [k2 * m2[0] - m1[0], k2 * m2[1] - m1[1], k2 * m2[2] - m1[2]];
    let n3 = [k3 * m3[0] - m1[0], k3 * m3[1] - m1[1], k3 * m3[2] - m1[2]];
    let (u0, v0) = (frame.w as f64 / 2.0, frame.h as f64 / 2.0);
    let f_squared = -(n2[0] * n3[0] - (n2[0] * n3[2] + n2[2] * n3[0]) * u0
        + n2[2] * n3[2] * u0 * u0
        + n2[1] * n3[1]
        - (n2[1] * n3[2] + n2[2] * n3[1]) * v0
        + n2[2] * n3[2] * v0 * v0)
        / (n2[2] * n3[2]);
    if !f_squared.is_finite() || f_squared <= 0.0 {
        return fallback;
    }
    let f = f35 * (frame.w as f64).hypot(frame.h as f64) / 36f64.hypot(24.0);
    // A⁻¹ n for A = [[f, 0, u0], [0, f, v0], [0, 0, 1]].
    let unprojected = |n: [f64; 3]| [(n[0] - u0 * n[2]) / f, (n[1] - v0 * n[2]) / f, n[2]];
    let (a2, a3) = (unprojected(n2), unprojected(n3));
    let a0 = (dot3(a2, a2) / dot3(a3, a3)).sqrt();
    if a0.is_finite() && a0 > 0.0 {
        a0 * p.aspect
    } else {
        fallback
    }
}

/// The homography taking `from[i]` to `to[i]`: the direct solve of the eight linear equations
/// of the four correspondences with `H[2][2] = 1` (Gaussian elimination, partial pivoting).
pub fn homography(from: [Point; 4], to: [Point; 4]) -> Option<Matrix> {
    let mut a = [[0.0; 9]; 8];
    for i in 0..4 {
        let ([x, y], [u, v]) = (from[i], to[i]);
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    for col in 0..8 {
        let pivot = (col..8).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, pivot);
        let d = a[col][col];
        for value in &mut a[col][col..] {
            *value /= d;
        }
        let pivot_row = a[col];
        for (row, equation) in a.iter_mut().enumerate() {
            if row != col {
                let d = equation[col];
                for (value, p) in equation[col..].iter_mut().zip(&pivot_row[col..]) {
                    *value -= d * p;
                }
            }
        }
    }
    let h = [
        [a[0][8], a[1][8], a[2][8]],
        [a[3][8], a[4][8], a[5][8]],
        [a[6][8], a[7][8], 1.0],
    ];
    h.iter().flatten().all(|v| v.is_finite()).then_some(h)
}
/// `H` applied to a point (homogeneous divide).
pub fn map(h: Matrix, p: Point) -> Point {
    let d = h[2][0] * p[0] + h[2][1] * p[1] + h[2][2];
    [
        (h[0][0] * p[0] + h[0][1] * p[1] + h[0][2]) / d,
        (h[1][0] * p[0] + h[1][1] * p[1] + h[1][2]) / d,
    ]
}
pub fn inverse(h: Matrix) -> Option<Matrix> {
    let a = h;
    let c = [
        [
            a[1][1] * a[2][2] - a[1][2] * a[2][1],
            a[0][2] * a[2][1] - a[0][1] * a[2][2],
            a[0][1] * a[1][2] - a[0][2] * a[1][1],
        ],
        [
            a[1][2] * a[2][0] - a[1][0] * a[2][2],
            a[0][0] * a[2][2] - a[0][2] * a[2][0],
            a[0][2] * a[1][0] - a[0][0] * a[1][2],
        ],
        [
            a[1][0] * a[2][1] - a[1][1] * a[2][0],
            a[0][1] * a[2][0] - a[0][0] * a[2][1],
            a[0][0] * a[1][1] - a[0][1] * a[1][0],
        ],
    ];
    let det = a[0][0] * c[0][0] + a[0][1] * c[1][0] + a[0][2] * c[2][0];
    (det.abs() > 1e-300 && det.is_finite()).then(|| c.map(|r| r.map(|v| v / det)))
}

/// Sutherland–Hodgman: the part of a convex polygon where `plane · [x, y, 1] ≥ 0`.
fn clip(poly: &[Point], plane: [f64; 3]) -> Vec<Point> {
    let value = |p: Point| plane[0] * p[0] + plane[1] * p[1] + plane[2];
    let mut out: Vec<Point> = Vec::with_capacity(poly.len() + 1);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (fa, fb) = (value(a), value(b));
        if fa >= 0.0 {
            out.push(a);
        }
        if (fa >= 0.0) != (fb >= 0.0) {
            let t = fa / (fa - fb);
            out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    out.dedup_by(|a, b| length(*a, *b) < 1e-9);
    if out.len() > 1 && length(out[0], out[out.len() - 1]) < 1e-9 {
        out.pop();
    }
    out
}
fn bounds(points: &[Point]) -> (f64, f64, f64, f64) {
    points.iter().fold(
        (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ),
        |b, p| (b.0.min(p[0]), b.1.min(p[1]), b.2.max(p[0]), b.3.max(p[1])),
    )
}

/// §4: `H` maps the quadrilateral onto an axis-aligned rectangle of aspect `a` and the
/// quadrilateral's area (source pixels). The frame is the bounding box of `H`(source frame)
/// clipped to the box three times the rectangle's width and height centred on it, with integer
/// (ceiling) size; the valid region is `H`(source frame) inside that box. When the horizon of
/// `H` crosses the source frame, `H`(source frame) has no bounding box; the frame is then the
/// bounding box of the valid region. `None` for a point set §2 refuses.
pub fn perspective_frame(
    p: &Perspective,
    frame: Frame,
    f35: Option<f64>,
) -> Option<PerspectiveFrame> {
    if !validate_points(p, frame) {
        return None;
    }
    let q = source_points(p, frame);
    let area = shoelace(&q);
    let aspect = surface_aspect(p, frame, f35);
    let rw = (area * aspect).sqrt();
    let rh = area / rw;
    let target = [[0.0, 0.0], [rw, 0.0], [rw, rh], [0.0, rh]];
    let h = homography(q, target)?;
    let (w0, h0) = (frame.w as f64, frame.h as f64);
    let corners = [[0.0, 0.0], [w0, 0.0], [w0, h0], [0.0, h0]];
    let box3 = [
        [-rw, -rh],
        [2.0 * rw, -rh],
        [2.0 * rw, 2.0 * rh],
        [-rw, 2.0 * rh],
    ];
    // H(source frame) = the points whose inverse image (X, Y, D) has 0 ≤ X ≤ W·D, 0 ≤ Y ≤ H·D,
    // with the sign that makes D positive at the rectangle (which is inside it).
    let inv = inverse(h)?;
    let centre = [rw / 2.0, rh / 2.0];
    let sign = (inv[2][0] * centre[0] + inv[2][1] * centre[1] + inv[2][2]).signum();
    let [x, y, d] = inv.map(|row| row.map(|v| sign * v));
    let minus = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let mut valid = box3.to_vec();
    for plane in [
        x,
        minus(d.map(|v| v * w0), x),
        y,
        minus(d.map(|v| v * h0), y),
    ] {
        valid = clip(&valid, plane);
    }
    if valid.len() < 3 {
        return None;
    }
    let bounded = corners
        .iter()
        .all(|c| h[2][0] * c[0] + h[2][1] * c[1] + h[2][2] > 0.0);
    let (x0, y0, x1, y1) = if bounded {
        let b = bounds(&corners.map(|c| map(h, c)));
        (
            b.0.max(-rw),
            b.1.max(-rh),
            b.2.min(2.0 * rw),
            b.3.min(2.0 * rh),
        )
    } else {
        bounds(&valid)
    };
    let (fw, fh) = ((x1 - x0).ceil(), (y1 - y0).ceil());
    if !(fw.is_finite() && fh.is_finite() && fw >= 1.0 && fh >= 1.0) {
        return None;
    }
    // Translate so the frame starts at (0, 0): H' = T(−x0, −y0) · H.
    let mut moved = h;
    for j in 0..3 {
        moved[0][j] -= x0 * h[2][j];
        moved[1][j] -= y0 * h[2][j];
    }
    Some(PerspectiveFrame {
        h: moved,
        frame: Frame {
            w: fw as i64,
            h: fh as i64,
        },
        valid: valid.iter().map(|v| [v[0] - x0, v[1] - y0]).collect(),
        rectangle: target.map(|t| [t[0] - x0, t[1] - y0]),
    })
}
/// §4: the valid region alone.
pub fn valid_region(p: &Perspective, frame: Frame, f35: Option<f64>) -> Option<Vec<Point>> {
    perspective_frame(p, frame, f35).map(|f| f.valid)
}

/// A point of a frame (before turns) in the turned and flipped frame (10D MC-27: quarter turns
/// clockwise, then the horizontal flip in the turned frame; the inverse of `source_box`).
pub fn turned_point(p: Point, frame: Frame, turns: u8, flip: Flip) -> Point {
    let (w, h) = (frame.w as f64, frame.h as f64);
    let [u, v] = match turns % 4 {
        0 => [p[0], p[1]],
        1 => [h - p[1], p[0]],
        2 => [w - p[0], h - p[1]],
        _ => [p[1], w - p[0]],
    };
    let tw = turned_frame(frame, turns).w as f64;
    if flip == Flip::Horizontal {
        [tw - u, v]
    } else {
        [u, v]
    }
}
/// The inverse of [`turned_point`].
pub fn unturned_point(p: Point, frame: Frame, turns: u8, flip: Flip) -> Point {
    let (w, h) = (frame.w as f64, frame.h as f64);
    let tw = turned_frame(frame, turns).w as f64;
    let u = if flip == Flip::Horizontal {
        tw - p[0]
    } else {
        p[0]
    };
    let v = p[1];
    match turns % 4 {
        0 => [u, v],
        1 => [v, h - u],
        2 => [w - u, h - v],
        _ => [w - v, u],
    }
}
pub fn turned_region(region: &[Point], frame: Frame, turns: u8, flip: Flip) -> Vec<Point> {
    region
        .iter()
        .map(|&p| turned_point(p, frame, turns, flip))
        .collect()
}

/// `q` inside the convex polygon, or within `tolerance` pixels of it.
fn contains(poly: &[Point], q: Point, tolerance: f64) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let orientation = shoelace(poly).signum();
    (0..poly.len()).all(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let side = length(a, b);
        side < 1e-12 || orientation * turn(a, b, q) / side >= -tolerance
    })
}
/// §4: the rect (fractions of the turned frame) lies inside the valid region (pixels of the
/// turned frame) after straighten, with a tolerance of 1e-6 of the turned frame's long side.
/// Straighten maps a corner as 10D's `inside_after_straighten` does.
pub fn rect_in_valid_region(rect: Rect, turned: Frame, valid: &[Point], straighten: f64) -> bool {
    let (w, h) = (turned.w as f64, turned.h as f64);
    let (sin, cos) = straighten.to_radians().sin_cos();
    let tolerance = 1e-6 * w.max(h);
    [rect.x * w, (rect.x + rect.w) * w].iter().all(|&px| {
        [rect.y * h, (rect.y + rect.h) * h].iter().all(|&py| {
            let (dx, dy) = (px - w / 2.0, py - h / 2.0);
            contains(
                valid,
                [w / 2.0 + cos * dx + sin * dy, h / 2.0 - sin * dx + cos * dy],
                tolerance,
            )
        })
    })
}

/// §6: the largest rect of the default shape centred on `centre` (turned-frame pixels, the
/// rectangle's centre) that lies in the valid region: bisection on scale to 1e-4, where scale 1
/// is 10D's `default_rect` size in the turned frame (a free shape keeps the frame's ratio).
pub fn default_rect_in(
    kind: CompositionKind,
    shape: Shape,
    orientation: Orientation,
    turned: Frame,
    valid: &[Point],
    centre: Point,
) -> Rect {
    let (fw, fh) = (turned.w as f64, turned.h as f64);
    let frame_ratio = fw / fh;
    let ratio = shape_ratio(kind, shape, orientation, turned).unwrap_or(frame_ratio);
    let at = |scale: f64| {
        let (w, h) = if ratio >= frame_ratio {
            (scale, scale * frame_ratio / ratio)
        } else {
            (scale * ratio / frame_ratio, scale)
        };
        Rect {
            x: centre[0] / fw - w / 2.0,
            y: centre[1] / fh - h / 2.0,
            w,
            h,
        }
    };
    let fits = |r: Rect| {
        r.x >= -1e-12
            && r.y >= -1e-12
            && r.x + r.w <= 1.0 + 1e-12
            && r.y + r.h <= 1.0 + 1e-12
            && rect_in_valid_region(r, turned, valid, 0.0)
    };
    if fits(at(1.0)) {
        return at(1.0);
    }
    let (mut low, mut high) = (0.0_f64, 1.0_f64);
    while high - low > DEFAULT_SCALE_STEP {
        let mid = (low + high) / 2.0;
        if fits(at(mid)) {
            low = mid;
        } else {
            high = mid;
        }
    }
    at(low)
}

/// §7 row 1's proposal: the four corners of the old rect (as seen: after straighten) carried
/// through the old perspective frame back to the source frame and into the new perspective
/// frame (`None` = no perspective, the source frame itself), then boxed: their bounding box
/// clipped to the new turned frame. `None` when that box is empty. The caller refits it.
pub fn map_rect_corners(
    values: &CompositionValues,
    old: Option<&PerspectiveFrame>,
    new: Option<&PerspectiveFrame>,
    source: Frame,
) -> Option<Rect> {
    let (turns, flip) = (values.quarter_turns, values.flip);
    let old_frame = old.map_or(source, |p| p.frame);
    let new_frame = new.map_or(source, |p| p.frame);
    let (ot, nt) = (
        turned_frame(old_frame, turns),
        turned_frame(new_frame, turns),
    );
    let old_inverse = match old {
        Some(p) => Some(inverse(p.h)?),
        None => None,
    };
    let (sin, cos) = values.straighten.to_radians().sin_cos();
    let r = values.rect;
    let mut mapped = Vec::with_capacity(4);
    for fx in [r.x, r.x + r.w] {
        for fy in [r.y, r.y + r.h] {
            // As seen → the turned image (inside_after_straighten's rotation).
            let (cx, cy) = (ot.w as f64 / 2.0, ot.h as f64 / 2.0);
            let (dx, dy) = (fx * ot.w as f64 - cx, fy * ot.h as f64 - cy);
            let image = [cx + cos * dx + sin * dy, cy - sin * dx + cos * dy];
            let framed = unturned_point(image, old_frame, turns, flip);
            let src = old_inverse.map_or(framed, |inv| map(inv, framed));
            let next = new.map_or(src, |p| map(p.h, src));
            let image = turned_point(next, new_frame, turns, flip);
            // The turned image → as seen in the new frame (the inverse rotation).
            let (cx, cy) = (nt.w as f64 / 2.0, nt.h as f64 / 2.0);
            let (dx, dy) = (image[0] - cx, image[1] - cy);
            mapped.push([
                (cx + cos * dx - sin * dy) / nt.w as f64,
                (cy + sin * dx + cos * dy) / nt.h as f64,
            ]);
        }
    }
    let (x0, y0, x1, y1) = bounds(&mapped);
    if ![x0, y0, x1, y1].iter().all(|v| v.is_finite()) {
        return None;
    }
    let (x0, y0, x1, y1) = (x0.max(0.0), y0.max(0.0), x1.min(1.0), y1.min(1.0));
    (x1 > x0 && y1 > y0).then_some(Rect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    })
}

#[cfg(test)]
mod tests {
    //! MC-ND13 §2–§6 on the shared cases (`perspective_cases.json`), criterion rows NE16·C1–C4.
    use super::*;
    use serde_json::Value;

    fn cases() -> Value {
        serde_json::from_str(include_str!("perspective_cases.json")).unwrap()
    }
    fn frame_of(v: &Value) -> Frame {
        serde_json::from_value(v.clone()).unwrap()
    }
    fn set(points: &Value, aspect: f64) -> Perspective {
        Perspective {
            points: serde_json::from_value(points.clone()).unwrap(),
            aspect,
        }
    }
    fn point_case(c: &Value, id: &str) -> Perspective {
        let row = c["points"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("case {id}"));
        set(&row["points"], 1.0)
    }
    fn projected(c: &Value) -> Perspective {
        set(&c["aspect"]["projected"]["points"], 1.0)
    }
    fn close(a: f64, b: f64, relative: f64) -> bool {
        (a - b).abs() <= relative * b.abs()
    }

    #[test]
    fn mc_nd13_c1a_convex_thirty_percent_is_accepted() {
        let c = cases();
        assert!(validate_points(
            &point_case(&c, "convex_30"),
            frame_of(&c["frame"])
        ));
    }

    #[test]
    fn mc_nd13_c1b_concave_crossed_sharp_flat_and_small_sets_are_refused() {
        let c = cases();
        let frame = frame_of(&c["frame"]);
        for id in ["concave", "crossed", "angle_19", "angle_161", "area_4_9"] {
            assert!(
                !validate_points(&point_case(&c, id), frame),
                "{id} accepted"
            );
        }
    }

    #[test]
    fn mc_nd13_c1c_exact_limits_are_accepted() {
        let c = cases();
        let frame = frame_of(&c["frame"]);
        for id in ["angle_20_160", "area_5"] {
            assert!(validate_points(&point_case(&c, id), frame), "{id} refused");
        }
    }

    #[test]
    fn mc_nd13_c1_every_case_row_has_its_outcome() {
        let c = cases();
        let frame = frame_of(&c["frame"]);
        for row in c["points"].as_array().unwrap() {
            let accepted = row["accepted"].as_bool().unwrap();
            assert_eq!(
                validate_points(&set(&row["points"], 1.0), frame),
                accepted,
                "{}",
                row["id"]
            );
        }
    }

    #[test]
    fn mc_nd13_c2a_projected_rectangle_recovers_its_aspect() {
        let c = cases();
        let a = surface_aspect(&projected(&c), frame_of(&c["frame"]), c["f35"].as_f64());
        let expected = c["aspect"]["expected"].as_f64().unwrap();
        assert!(
            close(a, expected, c["aspect"]["tolerance"].as_f64().unwrap()),
            "a0 = {a}"
        );
    }

    #[test]
    fn mc_nd13_c2b_missing_focal_length_and_parallel_sides_use_the_side_ratio() {
        let c = cases();
        let frame = frame_of(&c["frame"]);
        let side = |p: &Perspective| {
            let q = source_points(p, frame);
            let len = |a: Point, b: Point| (a[0] - b[0]).hypot(a[1] - b[1]);
            ((len(q[0], q[1]) + len(q[3], q[2])) / 2.0)
                / ((len(q[0], q[3]) + len(q[1], q[2])) / 2.0)
        };
        let missing = projected(&c);
        assert_eq!(surface_aspect(&missing, frame, None), side(&missing));
        assert!(close(
            side(&missing),
            c["aspect"]["fallback_projected"].as_f64().unwrap(),
            1e-12
        ));
        let parallel = set(&c["aspect"]["parallel"]["points"], 1.0);
        assert_eq!(
            surface_aspect(&parallel, frame, c["f35"].as_f64()),
            side(&parallel)
        );
        assert!(close(
            side(&parallel),
            c["aspect"]["parallel"]["fallback"].as_f64().unwrap(),
            1e-12
        ));
    }

    #[test]
    fn mc_nd13_c2c_fine_tune_multiplies_the_recovered_aspect() {
        let c = cases();
        let frame = frame_of(&c["frame"]);
        let t = c["aspect"]["fine_tune"].as_f64().unwrap();
        let a0 = surface_aspect(&projected(&c), frame, c["f35"].as_f64());
        let mut tuned = projected(&c);
        tuned.aspect = t;
        assert!(close(
            surface_aspect(&tuned, frame, c["f35"].as_f64()),
            a0 * t,
            1e-12
        ));
    }

    #[test]
    fn mc_nd13_c3a_rectangle_has_aspect_and_area_and_frame_is_the_ceiled_box() {
        let c = cases();
        let frame = frame_of(&c["frame"]);
        let p = projected(&c);
        let f35 = c["f35"].as_f64();
        let pf = perspective_frame(&p, frame, f35).unwrap();
        let q = source_points(&p, frame);
        let mapped = q.map(|point| map(pf.h, point));
        // An axis-aligned rectangle: equal ys along the top and bottom, equal xs along the sides.
        assert!(
            (mapped[0][1] - mapped[1][1]).abs() < 1e-6
                && (mapped[3][1] - mapped[2][1]).abs() < 1e-6
        );
        assert!(
            (mapped[0][0] - mapped[3][0]).abs() < 1e-6
                && (mapped[1][0] - mapped[2][0]).abs() < 1e-6
        );
        let (w, h) = (mapped[1][0] - mapped[0][0], mapped[3][1] - mapped[0][1]);
        assert!(close(w / h, surface_aspect(&p, frame, f35), 1e-9));
        assert!(close(w * h, shoelace(&q), 0.001));
        let expected = &c["perspective_frame"]["projected"]["expected_frame"];
        assert_eq!(
            (pf.frame.w, pf.frame.h),
            (expected[0].as_i64().unwrap(), expected[1].as_i64().unwrap())
        );
        // The frame is the box of H(source frame): its corners reach each side of the frame.
        let corners = [
            [0.0, 0.0],
            [frame.w as f64, 0.0],
            [frame.w as f64, frame.h as f64],
            [0.0, frame.h as f64],
        ]
        .map(|corner| map(pf.h, corner));
        let (x0, y0, x1, y1) = bounds(&corners);
        assert!(x0.abs() < 1e-6 && y0.abs() < 1e-6);
        assert_eq!(
            ((x1 - x0).ceil() as i64, (y1 - y0).ceil() as i64),
            (pf.frame.w, pf.frame.h)
        );
        // Every point of the valid region is inside the frame and maps back inside the source.
        for v in &pf.valid {
            assert!(
                v[0] >= -1e-6
                    && v[1] >= -1e-6
                    && v[0] <= pf.frame.w as f64 + 1e-6
                    && v[1] <= pf.frame.h as f64 + 1e-6
            );
            let back = map(inverse(pf.h).unwrap(), *v);
            assert!(
                back[0] >= -1e-6
                    && back[1] >= -1e-6
                    && back[0] <= frame.w as f64 + 1e-6
                    && back[1] <= frame.h as f64 + 1e-6
            );
        }
    }

    #[test]
    fn mc_nd13_c3b_strong_tilt_is_clipped_to_three_rectangles() {
        let c = cases();
        let case = &c["perspective_frame"]["strong_tilt"];
        let frame = frame_of(&case["frame"]);
        let pf = perspective_frame(&set(&case["points"], 1.0), frame, c["f35"].as_f64()).unwrap();
        let rw = pf.rectangle[1][0] - pf.rectangle[0][0];
        let rh = pf.rectangle[3][1] - pf.rectangle[0][1];
        let unclipped = case["unclipped_box"][0].as_f64().unwrap();
        assert!(unclipped > 3.0 * rw, "the case must exceed the 3 × box");
        // The 3 × box centred on the rectangle: it starts one width left of it.
        assert!((pf.rectangle[0][0] - rw).abs() < 1e-6);
        assert_eq!(pf.frame.w, (3.0 * rw).ceil() as i64);
        let expected = &case["expected_frame"];
        assert_eq!(
            (pf.frame.w, pf.frame.h),
            (expected[0].as_i64().unwrap(), expected[1].as_i64().unwrap())
        );
        assert!(pf.frame.h as f64 <= (3.0 * rh).ceil());
    }

    #[test]
    fn mc_nd13_c3b_horizon_across_the_photo_still_gives_a_bounded_frame() {
        // The left and right sides meet inside the photo: H sends part of it to infinity.
        let p = Perspective {
            points: [[0.47, 0.3], [0.53, 0.3], [0.95, 0.95], [0.05, 0.95]],
            aspect: 1.0,
        };
        let frame = Frame { w: 1000, h: 1000 };
        assert!(validate_points(&p, frame));
        let pf = perspective_frame(&p, frame, None).unwrap();
        let rw = pf.rectangle[1][0] - pf.rectangle[0][0];
        let rh = pf.rectangle[3][1] - pf.rectangle[0][1];
        assert!(pf.frame.w as f64 <= (3.0 * rw).ceil() && pf.frame.h as f64 <= (3.0 * rh).ceil());
        let inv = inverse(pf.h).unwrap();
        for v in &pf.valid {
            let d = inv[2][0] * v[0] + inv[2][1] * v[1] + inv[2][2];
            let back = map(inv, *v);
            assert!(
                d.signum()
                    == (inv[2][0] * pf.rectangle_centre()[0]
                        + inv[2][1] * pf.rectangle_centre()[1]
                        + inv[2][2])
                        .signum()
            );
            assert!(back[1] >= -1e-6 && back[1] <= 1000.0 + 1e-6);
        }
    }

    #[test]
    fn mc_nd13_c4b_default_square_is_the_largest_at_the_rectangle_centre() {
        let c = cases();
        let pf =
            perspective_frame(&projected(&c), frame_of(&c["frame"]), c["f35"].as_f64()).unwrap();
        let centre = pf.rectangle_centre();
        let r = default_rect_in(
            CompositionKind::Normal,
            Shape::Square,
            Orientation::Named,
            pf.frame,
            &pf.valid,
            centre,
        );
        // 1:1 in pixels, centred on the rectangle's centre, inside the region.
        assert!((r.w * pf.frame.w as f64 - r.h * pf.frame.h as f64).abs() < 1e-6);
        assert!((r.x + r.w / 2.0 - centre[0] / pf.frame.w as f64).abs() < 1e-12);
        assert!((r.y + r.h / 2.0 - centre[1] / pf.frame.h as f64).abs() < 1e-12);
        assert!(rect_in_valid_region(r, pf.frame, &pf.valid, 0.0));
        let grow = c["default_rect"]["grow"].as_f64().unwrap();
        let larger = Rect {
            x: r.x - grow / 2.0,
            y: r.y - grow * pf.frame.w as f64 / pf.frame.h as f64 / 2.0,
            w: r.w + grow,
            h: r.h + grow * pf.frame.w as f64 / pf.frame.h as f64,
        };
        assert!(!rect_in_valid_region(larger, pf.frame, &pf.valid, 0.0));
    }

    #[test]
    fn mc_nd13_map_rect_corners_is_identity_between_equal_frames() {
        let source = Frame { w: 600, h: 400 };
        for turns in 0..4 {
            for flip in [Flip::None, Flip::Horizontal] {
                for straighten in [0.0, 7.5] {
                    let values = CompositionValues {
                        kind: CompositionKind::Normal,
                        shape: Shape::Free,
                        orientation: Orientation::Named,
                        quarter_turns: turns,
                        flip,
                        straighten,
                        rect: Rect {
                            x: 0.1,
                            y: 0.2,
                            w: 0.3,
                            h: 0.4,
                        },
                    };
                    let got = map_rect_corners(&values, None, None, source).unwrap();
                    for (a, b) in [(got.x, 0.1), (got.y, 0.2), (got.w, 0.3), (got.h, 0.4)] {
                        assert!(
                            (a - b).abs() < 1e-9,
                            "{turns} {flip:?} {straighten}: {got:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn mc_nd13_map_rect_corners_carries_the_surface_into_the_new_frame() {
        let c = cases();
        let frame = frame_of(&c["frame"]);
        let p = projected(&c);
        let pf = perspective_frame(&p, frame, c["f35"].as_f64()).unwrap();
        // The rect around the four points, in the source frame → their box in the new frame.
        let (x0, y0, x1, y1) = bounds(&p.points);
        let values = CompositionValues {
            kind: CompositionKind::Normal,
            shape: Shape::Free,
            orientation: Orientation::Named,
            quarter_turns: 1,
            flip: Flip::None,
            straighten: 0.0,
            rect: Rect {
                x: 1.0 - y1,
                y: x0,
                w: y1 - y0,
                h: x1 - x0,
            },
        };
        let got = map_rect_corners(&values, None, Some(&pf), frame).unwrap();
        // The four points land on the rectangle, so their source box maps onto a box holding it.
        let turned = turned_frame(pf.frame, 1);
        let rectangle: Vec<Point> = pf
            .rectangle
            .iter()
            .map(|&r| turned_point(r, pf.frame, 1, Flip::None))
            .collect();
        let (rx0, ry0, rx1, ry1) = bounds(&rectangle);
        assert!(got.x <= rx0 / turned.w as f64 + 1e-9 && got.y <= ry0 / turned.h as f64 + 1e-9);
        assert!(
            got.x + got.w >= rx1 / turned.w as f64 - 1e-9
                && got.y + got.h >= ry1 / turned.h as f64 - 1e-9
        );
    }
}
