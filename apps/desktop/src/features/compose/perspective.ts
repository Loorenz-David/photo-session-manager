/**
 * NE17 (book `10M` MC-ND13 §2–§6): the four-point perspective in TypeScript — the twin of
 * `psm_core::mechanisms::perspective`, proven on the same `perspective_cases.json` — and what the editors need to draw
 * it: the perspective as the stored frame draws it (`drawnPerspective`) and the CSS `matrix3d` of a picture warped
 * through `H`.
 *
 * Points are fractions (0…1) of the source frame before turns, ordered top-left, top-right, bottom-right, bottom-left.
 * Angles, areas, the homography and the perspective frame are in source **pixels**. Origin top left, `y` down.
 *
 * Order of maps (§5): source frame → `H` → perspective frame → quarter turns and flip → straighten → rect.
 */
import type { CompositionValues, Frame, Perspective, Rect } from '@/services/compositions';

export type Point = [number, number];
export type Quad = [Point, Point, Point, Point];
export type Matrix = [[number, number, number], [number, number, number], [number, number, number]];
export type Size = { w: number; h: number };
/** The perspective's values with every number present (the DTO allows nulls). */
export type PerspectiveValues = { points: Quad; aspect: number };

/** §2 limits. */
export const MIN_ANGLE_DEG = 20;
export const MAX_ANGLE_DEG = 160;
export const MIN_AREA_FRACTION = 0.05;
export const ASPECT_RANGE: readonly [number, number] = [0.5, 2.0];
/** §3: a pair of opposite sides this close to parallel leaves the formula undefined. */
export const PARALLEL_DEG = 0.5;
/** NE17 task 3: the handles' default place on a photo without a perspective, 20 % in from each edge. */
export const DEFAULT_POINTS: Quad = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]];

/** The perspective frame of one perspective on one source frame (§4). */
export type PerspectiveFrame = {
  /** Source pixels → perspective-frame pixels. */
  h: Matrix;
  /** The frame's integer size (ceiling). */
  frame: Frame;
  /** `H`(source frame) inside the frame, a convex polygon in frame pixels. */
  valid: Point[];
  /** The rectangle the four points map to, in frame pixels (top-left, top-right, bottom-right, bottom-left). */
  rectangle: Quad;
};

/** The DTO's perspective with every number present, else null. */
export function perspectiveOf(dto: Perspective | null | undefined): PerspectiveValues | null {
  if (!dto || dto.aspect === null) return null;
  const points = dto.points.map(([x, y]) => [x, y]);
  if (points.some(([x, y]) => x === null || y === null)) return null;
  return { points: points as Quad, aspect: dto.aspect };
}

const length = (a: Point, b: Point) => Math.hypot(a[0] - b[0], a[1] - b[1]);
/** Positive when `a → b → c` turns clockwise on screen (`y` down). */
const turn = (a: Point, b: Point, c: Point) => (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
function shoelace(q: readonly Point[]): number {
  let sum = 0;
  for (let i = 0; i < q.length; i += 1) {
    const next = q[(i + 1) % q.length];
    sum += q[i][0] * next[1] - next[0] * q[i][1];
  }
  return sum / 2;
}
/** The four points in source pixels. */
export function sourcePoints(p: PerspectiveValues, frame: Frame): Quad {
  return p.points.map(([x, y]) => [x * frame.w, y * frame.h]) as Quad;
}
/** The interior angle at `b` of the corner `a → b → c`, in degrees. */
function interiorAngle(a: Point, b: Point, c: Point): number {
  const u = [a[0] - b[0], a[1] - b[1]];
  const v = [c[0] - b[0], c[1] - b[1]];
  const cosine = Math.min(1, Math.max(-1, (u[0] * v[0] + u[1] * v[1]) / (Math.hypot(u[0], u[1]) * Math.hypot(v[0], v[1]))));
  return (Math.acos(cosine) * 180) / Math.PI;
}

/**
 * §2: the four points form a convex quadrilateral (in the stated order) with every interior angle in 20°…160° and an
 * area of at least 5 % of the frame, measured in source pixels; the fine tune lies in 0.5…2.0. Limits are inclusive
 * (1e-9° and 1e-12 of the frame for rounding).
 */
export function validatePoints(p: PerspectiveValues, frame: Frame): boolean {
  if (frame.w <= 0 || frame.h <= 0 || !Number.isFinite(p.aspect) || p.aspect < ASPECT_RANGE[0] || p.aspect > ASPECT_RANGE[1]) return false;
  if (p.points.flat().some(v => !Number.isFinite(v) || v < 0 || v > 1)) return false;
  const q = sourcePoints(p, frame);
  for (let i = 0; i < 4; i += 1) {
    if (turn(q[i], q[(i + 1) % 4], q[(i + 2) % 4]) <= 0) return false;
    const angle = interiorAngle(q[(i + 3) % 4], q[i], q[(i + 1) % 4]);
    if (angle < MIN_ANGLE_DEG - 1e-9 || angle > MAX_ANGLE_DEG + 1e-9) return false;
  }
  return shoelace(q) / (frame.w * frame.h) >= MIN_AREA_FRACTION - 1e-12;
}

/** The angle between the lines `a→b` and `c→d`, 0…90°. */
function lineAngle(a: Point, b: Point, c: Point, d: Point): number {
  const u = [b[0] - a[0], b[1] - a[1]];
  const v = [d[0] - c[0], d[1] - c[1]];
  const sine = Math.min(1, Math.max(0, Math.abs(u[0] * v[1] - u[1] * v[0]) / (Math.hypot(u[0], u[1]) * Math.hypot(v[0], v[1]))));
  return (Math.asin(sine) * 180) / Math.PI;
}
type Vec3 = [number, number, number];
const cross3 = (a: Vec3, b: Vec3): Vec3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot3 = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** §3's fallback: mean of the top and bottom side lengths ÷ mean of the left and right ones. */
export function sideRatio(q: Quad): number {
  return ((length(q[0], q[1]) + length(q[3], q[2])) / 2) / ((length(q[0], q[3]) + length(q[1], q[2])) / 2);
}

/**
 * §3: the surface aspect `a = a0 · t`. `a0` by Zhang and He's whiteboard rectification (2007) with
 * `f = f35 · hypot(W, H) / hypot(36, 24)` and the principal point at the frame centre; the side ratio when `f35` is
 * missing, when a pair of opposite sides is parallel within 0.5°, or when the formula's own `f²` is not positive.
 */
export function surfaceAspect(p: PerspectiveValues, frame: Frame, f35: number | null): number {
  const q = sourcePoints(p, frame);
  const fallback = sideRatio(q) * p.aspect;
  if (f35 === null || !Number.isFinite(f35) || f35 <= 0) return fallback;
  if (lineAngle(q[0], q[1], q[3], q[2]) <= PARALLEL_DEG || lineAngle(q[0], q[3], q[1], q[2]) <= PARALLEL_DEG) return fallback;
  // Zhang and He's corner names: m1 (0,0), m2 (w,0), m3 (0,h), m4 (w,h) of the rectangle.
  const m = (i: number): Vec3 => [q[i][0], q[i][1], 1];
  const [m1, m2, m3, m4] = [m(0), m(1), m(3), m(2)];
  const k2 = dot3(cross3(m1, m4), m3) / dot3(cross3(m2, m4), m3);
  const k3 = dot3(cross3(m1, m4), m2) / dot3(cross3(m3, m4), m2);
  const n2: Vec3 = [k2 * m2[0] - m1[0], k2 * m2[1] - m1[1], k2 * m2[2] - m1[2]];
  const n3: Vec3 = [k3 * m3[0] - m1[0], k3 * m3[1] - m1[1], k3 * m3[2] - m1[2]];
  const [u0, v0] = [frame.w / 2, frame.h / 2];
  const fSquared = -(n2[0] * n3[0] - (n2[0] * n3[2] + n2[2] * n3[0]) * u0 + n2[2] * n3[2] * u0 * u0
    + n2[1] * n3[1] - (n2[1] * n3[2] + n2[2] * n3[1]) * v0 + n2[2] * n3[2] * v0 * v0) / (n2[2] * n3[2]);
  if (!Number.isFinite(fSquared) || fSquared <= 0) return fallback;
  const f = (f35 * Math.hypot(frame.w, frame.h)) / Math.hypot(36, 24);
  // A⁻¹ n for A = [[f, 0, u0], [0, f, v0], [0, 0, 1]].
  const unprojected = (n: Vec3): Vec3 => [(n[0] - u0 * n[2]) / f, (n[1] - v0 * n[2]) / f, n[2]];
  const [a2, a3] = [unprojected(n2), unprojected(n3)];
  const a0 = Math.sqrt(dot3(a2, a2) / dot3(a3, a3));
  return Number.isFinite(a0) && a0 > 0 ? a0 * p.aspect : fallback;
}

/**
 * The homography taking `from[i]` to `to[i]`: the direct solve of the eight linear equations of the four
 * correspondences with `H[2][2] = 1` (Gaussian elimination, partial pivoting).
 */
export function homography(from: readonly Point[], to: readonly Point[]): Matrix | null {
  const a: number[][] = [];
  for (let i = 0; i < 4; i += 1) {
    const [[x, y], [u, v]] = [from[i], to[i]];
    a.push([x, y, 1, 0, 0, 0, -u * x, -u * y, u]);
    a.push([0, 0, 0, x, y, 1, -v * x, -v * y, v]);
  }
  for (let col = 0; col < 8; col += 1) {
    let pivot = col;
    for (let row = col + 1; row < 8; row += 1) if (Math.abs(a[row][col]) > Math.abs(a[pivot][col])) pivot = row;
    if (Math.abs(a[pivot][col]) < 1e-12) return null;
    [a[col], a[pivot]] = [a[pivot], a[col]];
    const d = a[col][col];
    for (let k = col; k < 9; k += 1) a[col][k] /= d;
    for (let row = 0; row < 8; row += 1) {
      if (row === col) continue;
      const factor = a[row][col];
      for (let k = col; k < 9; k += 1) a[row][k] -= factor * a[col][k];
    }
  }
  const h: Matrix = [[a[0][8], a[1][8], a[2][8]], [a[3][8], a[4][8], a[5][8]], [a[6][8], a[7][8], 1]];
  return h.flat().every(Number.isFinite) ? h : null;
}
/** `H` applied to a point (homogeneous divide). */
export function mapPoint(h: Matrix, p: Point): Point {
  const d = h[2][0] * p[0] + h[2][1] * p[1] + h[2][2];
  return [(h[0][0] * p[0] + h[0][1] * p[1] + h[0][2]) / d, (h[1][0] * p[0] + h[1][1] * p[1] + h[1][2]) / d];
}
export function inverse(a: Matrix): Matrix | null {
  const c: Matrix = [
    [a[1][1] * a[2][2] - a[1][2] * a[2][1], a[0][2] * a[2][1] - a[0][1] * a[2][2], a[0][1] * a[1][2] - a[0][2] * a[1][1]],
    [a[1][2] * a[2][0] - a[1][0] * a[2][2], a[0][0] * a[2][2] - a[0][2] * a[2][0], a[0][2] * a[1][0] - a[0][0] * a[1][2]],
    [a[1][0] * a[2][1] - a[1][1] * a[2][0], a[0][1] * a[2][0] - a[0][0] * a[2][1], a[0][0] * a[1][1] - a[0][1] * a[1][0]],
  ];
  const det = a[0][0] * c[0][0] + a[0][1] * c[1][0] + a[0][2] * c[2][0];
  if (!(Math.abs(det) > 1e-300 && Number.isFinite(det))) return null;
  return c.map(row => row.map(v => v / det)) as Matrix;
}
function multiply(a: Matrix, b: Matrix): Matrix {
  return [0, 1, 2].map(i => [0, 1, 2].map(j => a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j])) as Matrix;
}
const diagonal = (x: number, y: number): Matrix => [[x, 0, 0], [0, y, 0], [0, 0, 1]];

/** Sutherland–Hodgman: the part of a convex polygon where `plane · [x, y, 1] ≥ 0`. */
function clip(poly: Point[], plane: Vec3): Point[] {
  const value = (p: Point) => plane[0] * p[0] + plane[1] * p[1] + plane[2];
  const out: Point[] = [];
  for (let i = 0; i < poly.length; i += 1) {
    const [a, b] = [poly[i], poly[(i + 1) % poly.length]];
    const [fa, fb] = [value(a), value(b)];
    if (fa >= 0) out.push(a);
    if ((fa >= 0) !== (fb >= 0)) {
      const t = fa / (fa - fb);
      out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
    }
  }
  const deduped: Point[] = [];
  for (const p of out) if (deduped.length === 0 || length(p, deduped[deduped.length - 1]) >= 1e-9) deduped.push(p);
  if (deduped.length > 1 && length(deduped[0], deduped[deduped.length - 1]) < 1e-9) deduped.pop();
  return deduped;
}
function bounds(points: readonly Point[]): [number, number, number, number] {
  return points.reduce<[number, number, number, number]>(
    (b, p) => [Math.min(b[0], p[0]), Math.min(b[1], p[1]), Math.max(b[2], p[0]), Math.max(b[3], p[1])],
    [Infinity, Infinity, -Infinity, -Infinity],
  );
}

/**
 * §4 before the frame's ceiling: `H` onto the axis-aligned rectangle `rw × rh` from the quadrilateral `q` (pixels of a
 * `w0 × h0` source), translated so that the box starts at (0, 0); the box's real extent; the valid region and the
 * rectangle in it. `None` when the solve or the region fails.
 */
function project(q: Quad, rw: number, rh: number, w0: number, h0: number) {
  const target: Quad = [[0, 0], [rw, 0], [rw, rh], [0, rh]];
  const h = homography(q, target);
  if (!h) return null;
  const corners: Point[] = [[0, 0], [w0, 0], [w0, h0], [0, h0]];
  const box3: Point[] = [[-rw, -rh], [2 * rw, -rh], [2 * rw, 2 * rh], [-rw, 2 * rh]];
  // H(source frame) = the points whose inverse image (X, Y, D) has 0 ≤ X ≤ W·D, 0 ≤ Y ≤ H·D, with the sign that
  // makes D positive at the rectangle (which is inside it).
  const inv = inverse(h);
  if (!inv) return null;
  const centre: Point = [rw / 2, rh / 2];
  const sign = Math.sign(inv[2][0] * centre[0] + inv[2][1] * centre[1] + inv[2][2]);
  const [x, y, d] = inv.map(row => row.map(v => sign * v)) as [Vec3, Vec3, Vec3];
  const minus = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
  let valid = box3;
  for (const plane of [x, minus(d.map(v => v * w0) as Vec3, x), y, minus(d.map(v => v * h0) as Vec3, y)]) valid = clip(valid, plane);
  if (valid.length < 3) return null;
  const bounded = corners.every(c => h[2][0] * c[0] + h[2][1] * c[1] + h[2][2] > 0);
  let [x0, y0, x1, y1] = bounded ? bounds(corners.map(c => mapPoint(h, c))) : bounds(valid);
  if (bounded) [x0, y0, x1, y1] = [Math.max(x0, -rw), Math.max(y0, -rh), Math.min(x1, 2 * rw), Math.min(y1, 2 * rh)];
  // Translate so the frame starts at (0, 0): H' = T(−x0, −y0) · H.
  const moved = h.map(row => [...row]) as Matrix;
  for (let j = 0; j < 3; j += 1) {
    moved[0][j] -= x0 * h[2][j];
    moved[1][j] -= y0 * h[2][j];
  }
  return {
    h: moved,
    extent: { w: x1 - x0, h: y1 - y0 },
    valid: valid.map(v => [v[0] - x0, v[1] - y0] as Point),
    rectangle: target.map(t => [t[0] - x0, t[1] - y0]) as Quad,
  };
}

/**
 * §4: `H` maps the quadrilateral onto an axis-aligned rectangle of aspect `a` and the quadrilateral's area (source
 * pixels). The frame is the bounding box of `H`(source frame) clipped to the box three times the rectangle's width and
 * height centred on it, with integer (ceiling) size; the valid region is `H`(source frame) inside that box. When the
 * horizon of `H` crosses the source frame, the frame is the bounding box of the valid region. `null` for a point set §2
 * refuses.
 */
export function perspectiveFrame(p: PerspectiveValues, frame: Frame, f35: number | null): PerspectiveFrame | null {
  if (!validatePoints(p, frame)) return null;
  const q = sourcePoints(p, frame);
  const area = shoelace(q);
  const rw = Math.sqrt(area * surfaceAspect(p, frame, f35));
  const projected = project(q, rw, area / rw, frame.w, frame.h);
  if (!projected) return null;
  const [fw, fh] = [Math.ceil(projected.extent.w), Math.ceil(projected.extent.h)];
  if (!(Number.isFinite(fw) && Number.isFinite(fh) && fw >= 1 && fh >= 1)) return null;
  return { h: projected.h, frame: { w: fw, h: fh }, valid: projected.valid, rectangle: projected.rectangle };
}
/** §4: the valid region alone. */
export function validRegion(p: PerspectiveValues, frame: Frame, f35: number | null): Point[] | null {
  return perspectiveFrame(p, frame, f35)?.valid ?? null;
}

/**
 * The editors' perspective (NE17): the map from the source frame's **fractions** onto the `stored` perspective frame
 * (the composition's `frame`, which the Mac made with the photo's focal length), and the valid region in its pixels.
 * In fractions of the frame, §4's map does not depend on the source frame's size, the focal length or the fine tune
 * (they set only the frame's size, which `stored` gives); it differs from the Mac's by the frame's ceiling, under one
 * pixel of the frame. `h` maps fractions of the source (`{ w: 1, h: 1 }`) to pixels of `stored`.
 */
export function drawnPerspective(points: Quad, stored: Frame): PerspectiveFrame | null {
  const projected = project(points, 1, 1, 1, 1);
  if (!projected || !(projected.extent.w > 0 && projected.extent.h > 0)) return null;
  const [sx, sy] = [stored.w / projected.extent.w, stored.h / projected.extent.h];
  const scale = (p: Point): Point => [p[0] * sx, p[1] * sy];
  return {
    h: multiply(diagonal(sx, sy), projected.h),
    frame: stored,
    valid: projected.valid.map(scale),
    rectangle: projected.rectangle.map(scale) as Quad,
  };
}

/** A point of a frame (before turns) in the turned and flipped frame (10D MC-27: quarter turns clockwise, then the flip). */
export function turnedPoint(p: Point, frame: Frame, turns: number, flip: string): Point {
  const { w, h } = frame;
  const t = ((turns % 4) + 4) % 4;
  const [u, v]: Point = t === 0 ? [p[0], p[1]] : t === 1 ? [h - p[1], p[0]] : t === 2 ? [w - p[0], h - p[1]] : [p[1], w - p[0]];
  const tw = t % 2 === 1 ? h : w;
  return flip === 'horizontal' ? [tw - u, v] : [u, v];
}
export function turnedRegion(region: readonly Point[], frame: Frame, turns: number, flip: string): Point[] {
  return region.map(p => turnedPoint(p, frame, turns, flip));
}

/** `q` inside the convex polygon, or within `tolerance` pixels of it (a negative tolerance asks for that much room). */
function contains(poly: readonly Point[], q: Point, tolerance: number): boolean {
  if (poly.length < 3) return false;
  const orientation = Math.sign(shoelace(poly));
  return poly.every((a, i) => {
    const b = poly[(i + 1) % poly.length];
    const side = length(a, b);
    return side < 1e-12 || (orientation * turn(a, b, q)) / side >= -tolerance;
  });
}
/**
 * §4: the rect (fractions of the turned frame) lies inside the valid region (pixels of the turned frame) after
 * straighten, with a tolerance of 1e-6 of the turned frame's long side. `inset` (pixels, NE17) asks for that much room
 * inside the region instead (the editors keep a margin for the ceiling of `drawnPerspective`).
 */
export function rectInValidRegion(rect: Rect, turned: Frame, valid: readonly Point[], straighten: number, inset = 0): boolean {
  const { w, h } = turned;
  const rad = (straighten * Math.PI) / 180;
  const [sin, cos] = [Math.sin(rad), Math.cos(rad)];
  const tolerance = inset > 0 ? -inset : 1e-6 * Math.max(w, h);
  for (const px of [rect.x * w, (rect.x + rect.w) * w]) {
    for (const py of [rect.y * h, (rect.y + rect.h) * h]) {
      const [dx, dy] = [px - w / 2, py - h / 2];
      if (!contains(valid, [w / 2 + cos * dx + sin * dy, h / 2 - sin * dx + cos * dy], tolerance)) return false;
    }
  }
  return true;
}

/**
 * NE17: how far inside the valid region (pixels of the perspective frame) the editors hold a rect. Their region is the
 * Mac's to within the frame's ceiling (under 1.5 px, `drawnPerspective`), so a held rect is one the Mac accepts.
 */
export const REGION_INSET_PX = 2;
/** Bisection steps of a hold or a shrink into the region. */
const REGION_STEPS = 24;

/**
 * NE17: `rect`, with `values`' turns, flip and straighten, lies `REGION_INSET_PX` inside the valid region (`region`:
 * pixels of `frame`, the perspective frame, before turns); true without a region.
 */
export function rectInRegion(values: Pick<CompositionValues, 'quarter_turns' | 'flip' | 'straighten'>, rect: Rect, frame: Frame, region: readonly Point[] | null | undefined): boolean {
  if (!region) return true;
  const turned = values.quarter_turns % 2 === 1 ? { w: frame.h, h: frame.w } : frame;
  return rectInValidRegion(rect, turned, turnedRegion(region, frame, values.quarter_turns, values.flip), values.straighten ?? 0, REGION_INSET_PX);
}

/**
 * NE17: the values with their rect shrunk about its centre until it lies in the region (bisection on the scale down to
 * the smallest rect 10D allows); unchanged when it already does, or when even that smallest rect does not.
 */
export function shrinkIntoRegion(values: CompositionValues, frame: Frame, region: readonly Point[] | null | undefined, minScale: number): CompositionValues {
  if (rectInRegion(values, values.rect, frame, region)) return values;
  const { rect } = values;
  const scaled = (k: number): CompositionValues => ({ ...values, rect: { x: rect.x + (rect.w * (1 - k)) / 2, y: rect.y + (rect.h * (1 - k)) / 2, w: rect.w * k, h: rect.h * k } });
  const low0 = Math.min(1, minScale);
  if (!rectInRegion(values, scaled(low0).rect, frame, region)) return values;
  let [low, high] = [low0, 1];
  for (let step = 0; step < REGION_STEPS; step += 1) {
    const middle = (low + high) / 2;
    if (rectInRegion(values, scaled(middle).rect, frame, region)) low = middle;
    else high = middle;
  }
  return scaled(low);
}

/** NE17: `to`, or as far along the move from `from` as stays in the region (`from` when even that is outside). */
export function holdInRegion(values: Pick<CompositionValues, 'quarter_turns' | 'flip' | 'straighten'>, from: Rect, to: Rect, frame: Frame, region: readonly Point[] | null | undefined): Rect {
  if (rectInRegion(values, to, frame, region)) return to;
  if (!rectInRegion(values, from, frame, region)) return from;
  const along = (t: number): Rect => ({ x: from.x + (to.x - from.x) * t, y: from.y + (to.y - from.y) * t, w: from.w + (to.w - from.w) * t, h: from.h + (to.h - from.h) * t });
  let [low, high] = [0, 1];
  for (let step = 0; step < REGION_STEPS; step += 1) {
    const middle = (low + high) / 2;
    if (rectInRegion(values, along(middle), frame, region)) low = middle;
    else high = middle;
  }
  return along(low);
}

/** A frame (`frame`, in the units of `H`) as drawn on screen (`drawn`, CSS pixels). */
export type Scaled = { frame: Size; drawn: Size };

/**
 * The CSS transform (`transform-origin: 0 0`) that draws a picture laid out in a box of `from.drawn` CSS pixels, which
 * shows the frame `from.frame`, through `H` (pixels of `from.frame` → pixels of `to.frame`) into a box of `to.drawn`
 * CSS pixels showing `to.frame`.
 */
export function matrix3d(h: Matrix, from: Scaled, to: Scaled): string {
  const m = multiply(multiply(diagonal(to.drawn.w / to.frame.w, to.drawn.h / to.frame.h), h), diagonal(from.frame.w / from.drawn.w, from.frame.h / from.drawn.h));
  const n = m[2][2];
  const [a, b, c] = m.map(row => row.map(v => v / n));
  return `matrix3d(${[a[0], b[0], 0, c[0], a[1], b[1], 0, c[1], 0, 0, 1, 0, a[2], b[2], 0, c[2]].join(', ')})`;
}

/** Fractions of the frame before turns → fractions of the turned, flipped frame (an affine map). */
function turnMatrix(turns: number, flip: string): Matrix {
  const t = ((turns % 4) + 4) % 4;
  const turned: Matrix = t === 0 ? [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
    : t === 1 ? [[0, -1, 1], [1, 0, 0], [0, 0, 1]]
      : t === 2 ? [[-1, 0, 1], [0, -1, 1], [0, 0, 1]]
        : [[0, 1, 0], [-1, 0, 1], [0, 0, 1]];
  return flip === 'horizontal' ? multiply([[-1, 0, 1], [0, 1, 0], [0, 0, 1]], turned) : turned;
}

/**
 * The transform of the layer that holds a picture already laid out, turned and flipped into the turned frame's box of
 * `box` CSS pixels (as every editor draws it), so that it shows the photo warped by `pf` **before** the turns and the
 * flip (§5): `T · N · T⁻¹` in fractions of the turned frame, `N` the warp in fractions and `T` the turn and flip.
 */
export function layerTransform(pf: PerspectiveFrame, turns: number, flip: string, box: Size): string {
  const n = multiply(diagonal(1 / pf.frame.w, 1 / pf.frame.h), pf.h);
  const t = turnMatrix(turns, flip);
  const conjugated = multiply(multiply(t, n), inverse(t)!);
  const unit = { w: 1, h: 1 };
  return matrix3d(conjugated, { frame: unit, drawn: box }, { frame: unit, drawn: box });
}

/**
 * The four points in the order the book stores them (MC-ND13 §2): top-left, top-right, bottom-right, bottom-left of
 * the quadrilateral **as seen** — clockwise on screen around their centre, starting at the point nearest the top-left
 * (smallest `x + y` in source pixels), whatever order the handles were placed in.
 */
export function orderAsSeen(points: readonly Point[], source: Frame): Quad {
  const px = points.map(([x, y]) => [x * source.w, y * source.h] as Point);
  const cx = px.reduce((s, p) => s + p[0], 0) / 4;
  const cy = px.reduce((s, p) => s + p[1], 0) / 4;
  const order = [0, 1, 2, 3].sort((i, j) => Math.atan2(px[i][1] - cy, px[i][0] - cx) - Math.atan2(px[j][1] - cy, px[j][0] - cx));
  let first = 0;
  order.forEach((index, k) => {
    if (px[index][0] + px[index][1] < px[order[first]][0] + px[order[first]][1]) first = k;
  });
  return [0, 1, 2, 3].map(k => points[order[(first + k) % 4]]) as Quad;
}
