/**
 * MTC2·C2(a)–(c) (`plans/MTC2_mac_corrections.md` U1, a core mechanism; book 10I §Corrections 3, the design's
 * `renderVals`): the frame's zoom onto a line — context box, scale clamped to [1, 2.5], letterbox. Input → output on
 * the real function.
 */
import { describe, expect, it } from 'vitest';
import { ZOOM_FILL, contextBox, inFrame, letterbox, zoomToLine, type Point, type Zoom } from '../zoom';

const SIZE = 520;
/** Where a point of the drawing lands in the frame after the zoom. */
const shownAt = (point: Point, drawing: { width: number; height: number }, zoom: Zoom) => {
  const p = inFrame(point, letterbox(drawing, SIZE));
  return { x: p.x * zoom.scale + zoom.x, y: p.y * zoom.scale + zoom.y };
};
const inside = (p: Point) => p.x >= 0 && p.x <= SIZE && p.y >= 0 && p.y <= SIZE;

describe('MTC2·C2 the design\'s zoom', () => {
  it('mtc2_c2a_a_standing_line_on_a_wide_drawing_zooms_through_the_letterbox', () => {
    const drawing = { width: 1600, height: 1235 };
    const line = { a: { x: 0.91, y: 0.26 }, b: { x: 0.91, y: 0.87 } };
    const box = letterbox(drawing, SIZE);
    // Letterboxed: full width, its own height, centred.
    expect(box.width).toBe(520);
    expect(box.height).toBeCloseTo(1235 * 520 / 1600, 6);
    const a = inFrame(line.a, box);
    expect(a.y).toBeCloseTo(box.y + 0.26 * box.height, 6);
    expect(a.y).not.toBeCloseTo(0.26 * 520, 1);
    const context = contextBox(a, inFrame(line.b, box), box);
    const zoom = zoomToLine(line, drawing, SIZE);
    expect(zoom.scale).toBeCloseTo(Math.min(SIZE / context.width, SIZE / context.height) * ZOOM_FILL, 9);
    expect(zoom.scale).toBeGreaterThanOrEqual(1.35);
    expect(inside(shownAt(line.a, drawing, zoom))).toBe(true);
    expect(inside(shownAt(line.b, drawing, zoom))).toBe(true);
    // No empty band at an edge: the zoomed drawing still covers the frame.
    expect(zoom.x).toBeLessThanOrEqual(0);
    expect(zoom.x + 520 * zoom.scale).toBeGreaterThanOrEqual(SIZE - 1e-9);
    expect(zoom.y + box.y * zoom.scale).toBeLessThanOrEqual(1e-9);
    expect(zoom.y + (box.y + box.height) * zoom.scale).toBeGreaterThanOrEqual(SIZE - 1e-9);
  });

  it('mtc2_c2b_a_short_line_zooms_to_the_cap_centred', () => {
    const drawing = { width: 1000, height: 1000 };
    const line = { a: { x: 0.46, y: 0.5 }, b: { x: 0.54, y: 0.5 } };
    const zoom = zoomToLine(line, drawing, SIZE);
    expect(zoom.scale).toBe(2.5);
    const middle = shownAt({ x: 0.5, y: 0.5 }, drawing, zoom);
    expect(middle.x).toBeCloseTo(SIZE / 2, 9);
    expect(middle.y).toBeCloseTo(SIZE / 2, 9);
  });

  it('mtc2_c2c_a_line_across_the_drawing_barely_zooms_and_nothing_is_cut_off', () => {
    const drawing = { width: 1000, height: 1000 };
    const line = { a: { x: 0.05, y: 0.4 }, b: { x: 0.95, y: 0.4 } };
    const zoom = zoomToLine(line, drawing, SIZE);
    expect(zoom.scale).toBeGreaterThanOrEqual(1);
    expect(zoom.scale).toBeLessThanOrEqual(1.1);
    expect(inside(shownAt(line.a, drawing, zoom))).toBe(true);
    expect(inside(shownAt(line.b, drawing, zoom))).toBe(true);
    expect(zoom).toEqual({ scale: 1, x: 0, y: 0 });
  });
});
