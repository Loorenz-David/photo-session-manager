// NE17·C1 (`plans/NE17_perspective_compose.md`; book `10M` MC-ND13 §2–§6, M-ND13): the editors' perspective arithmetic
// gives the answers of the shared case file the Rust mechanism is proven on, and its `matrix3d` draws the four points
// on the perspective frame's rectangle.
import { describe, expect, it } from 'vitest';
import cases from '../../../../../../crates/core/src/mechanisms/perspective_cases.json';
import {
  matrix3d,
  perspectiveFrame,
  rectInValidRegion,
  sideRatio,
  sourcePoints,
  surfaceAspect,
  validatePoints,
  validRegion,
  type PerspectiveValues,
  type Point,
  type Quad,
} from '../perspective';

const frame = cases.frame;
const set = (points: number[][], aspect = 1): PerspectiveValues => ({ points: points as Quad, aspect });
const projected = set(cases.aspect.projected.points);
const close = (a: number, b: number, relative: number) => Math.abs(a - b) <= relative * Math.abs(b);

describe('NE17·C1(a) the case file', () => {
  it('ne17_c1a_every_point_set_is_accepted_or_refused_as_the_file_states', () => {
    for (const row of cases.points) expect([row.id, validatePoints(set(row.points), frame)]).toEqual([row.id, row.accepted]);
  });

  it('ne17_c1a_the_projected_rectangle_recovers_its_aspect_and_the_fine_tune_multiplies_it', () => {
    const a0 = surfaceAspect(projected, frame, cases.f35);
    expect(close(a0, cases.aspect.expected, cases.aspect.tolerance)).toBe(true);
    // The aspect agrees with the Rust answer the file records (the perspective frame's own aspect) to 1e-9.
    expect(close(a0, cases.perspective_frame.projected.aspect, 1e-9)).toBe(true);
    const tuned = surfaceAspect({ ...projected, aspect: cases.aspect.fine_tune }, frame, cases.f35);
    expect(close(tuned, a0 * cases.aspect.fine_tune, 1e-12)).toBe(true);
  });

  it('ne17_c1a_missing_focal_length_and_parallel_sides_use_the_side_ratio', () => {
    expect(surfaceAspect(projected, frame, null)).toBe(sideRatio(sourcePoints(projected, frame)));
    expect(close(surfaceAspect(projected, frame, null), cases.aspect.fallback_projected, 1e-12)).toBe(true);
    const parallel = set(cases.aspect.parallel.points);
    expect(close(surfaceAspect(parallel, frame, cases.f35), cases.aspect.parallel.fallback, 1e-12)).toBe(true);
  });

  it('ne17_c1a_the_frame_sizes_are_the_files', () => {
    const pf = perspectiveFrame(projected, frame, cases.f35)!;
    expect([pf.frame.w, pf.frame.h]).toEqual(cases.perspective_frame.projected.expected_frame);
    const [rw, rh] = cases.perspective_frame.projected.rectangle;
    expect(close(pf.rectangle[1][0] - pf.rectangle[0][0], rw, 1e-9)).toBe(true);
    expect(close(pf.rectangle[3][1] - pf.rectangle[0][1], rh, 1e-9)).toBe(true);
    const tilt = cases.perspective_frame.strong_tilt;
    const clipped = perspectiveFrame(set(tilt.points), tilt.frame, cases.f35)!;
    expect([clipped.frame.w, clipped.frame.h]).toEqual(tilt.expected_frame);
    expect(perspectiveFrame(set(cases.points.find(row => row.id === 'concave')!.points), frame, cases.f35)).toBeNull();
  });

  it('ne17_c1a_containment_the_default_square_is_in_and_grown_by_the_files_step_it_is_out', () => {
    const pf = perspectiveFrame(projected, frame, cases.f35)!;
    const valid = validRegion(projected, frame, cases.f35)!;
    // The largest square centred on the rectangle (bisection on scale to 1e-4, as the file's default row says).
    const [cx, cy] = [(pf.rectangle[0][0] + pf.rectangle[2][0]) / 2, (pf.rectangle[0][1] + pf.rectangle[2][1]) / 2];
    const at = (scale: number) => {
      const h = scale;
      const w = (scale * pf.frame.h) / pf.frame.w;
      return { x: cx / pf.frame.w - w / 2, y: cy / pf.frame.h - h / 2, w, h };
    };
    let [low, high] = [0, 1];
    while (high - low > 1e-4) {
      const mid = (low + high) / 2;
      if (rectInValidRegion(at(mid), pf.frame, valid, 0)) low = mid;
      else high = mid;
    }
    const square = at(low);
    expect(rectInValidRegion(square, pf.frame, valid, 0)).toBe(true);
    const grow = cases.default_rect.grow;
    const ratio = pf.frame.w / pf.frame.h;
    const larger = { x: square.x - grow / 2, y: square.y - (grow * ratio) / 2, w: square.w + grow, h: square.h + grow * ratio };
    expect(rectInValidRegion(larger, pf.frame, valid, 0)).toBe(false);
  });
});

/** The 4 × 4 matrix of a CSS `matrix3d(…)` (column-major) applied to a 2-D point. */
function applyCss(css: string, p: Point): Point {
  const m = /matrix3d\(([^)]+)\)/.exec(css)![1].split(',').map(Number);
  const x = m[0] * p[0] + m[4] * p[1] + m[12];
  const y = m[1] * p[0] + m[5] * p[1] + m[13];
  const w = m[3] * p[0] + m[7] * p[1] + m[15];
  return [x / w, y / w];
}

describe('NE17·C1(b) matrix3d', () => {
  it('ne17_c1b_the_four_corners_land_on_the_rectangle_corners_at_2560_px', () => {
    // `H` of the known quadrilateral: the perspective frame's own map (source pixels → frame pixels).
    const pf = perspectiveFrame(projected, frame, cases.f35)!;
    // The preview at 2560 px on the long edge stands for the source frame; the drawn frame at 2560 px for the perspective frame.
    const from = { frame, drawn: { w: 2560, h: (2560 * frame.h) / frame.w } };
    const to = { frame: pf.frame, drawn: { w: 2560, h: (2560 * pf.frame.h) / pf.frame.w } };
    const css = matrix3d(pf.h, from, to);
    sourcePoints(projected, frame).forEach((corner, i) => {
      const drawn = applyCss(css, [(corner[0] * from.drawn.w) / frame.w, (corner[1] * from.drawn.h) / frame.h]);
      const target = [(pf.rectangle[i][0] * to.drawn.w) / pf.frame.w, (pf.rectangle[i][1] * to.drawn.h) / pf.frame.h];
      expect(Math.abs(drawn[0] - target[0])).toBeLessThanOrEqual(0.01);
      expect(Math.abs(drawn[1] - target[1])).toBeLessThanOrEqual(0.01);
    });
  });
});
