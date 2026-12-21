// NE17·C5(a) (`plans/NE17_perspective_compose.md`; book `10M` MC-ND13 §5): a photo with a perspective is drawn through
// its `matrix3d` before the turns, the flip, the straighten and the rect (grid tiles, the stage, the page view); a photo
// without one is drawn exactly as before.
import '@testing-library/jest-dom/vitest';
import { cleanup, render } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { CompositionValues } from '@/services/compositions';
import { ComposedPicture } from '../ComposedPicture';
import { perspectiveFrame, type Point, type Quad } from '../perspective';

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const SOURCE = { w: 3000, h: 2000 };
const TRAPEZOID: Quad = [[0.3, 0.25], [0.7, 0.25], [0.85, 0.8], [0.15, 0.8]];
const PF = perspectiveFrame({ points: TRAPEZOID, aspect: 1 }, SOURCE, null)!;
/** The picture as every caller lays it out: turned (here a quarter turn right) and flipped into the turned frame's box. */
const picture = <img src="asset://preview.jpg" alt="" data-swapped style={{ transform: 'rotate(90deg) scaleX(-1)' }} />;
const values: CompositionValues = { kind: 'normal', shape: 'free', orientation: 'named', quarter_turns: 1, flip: 'horizontal', straighten: 2.5, rect: { x: 0.3, y: 0.3, w: 0.4, h: 0.3 } };

/** The column-major 4 × 4 matrix of a CSS `matrix3d(…)` applied to a 2-D point. */
function applyCss(css: string, p: Point): Point {
  const m = /matrix3d\(([^)]+)\)/.exec(css)![1].split(',').map(Number);
  const w = m[3] * p[0] + m[7] * p[1] + m[15];
  return [(m[0] * p[0] + m[4] * p[1] + m[12]) / w, (m[1] * p[0] + m[5] * p[1] + m[13]) / w];
}

it('ne17_c5a_the_picture_carries_the_perspective_matrix_inside_the_composed_transform', () => {
  // The turned frame's box as laid out (the frame is 4763 × 2493, so turned it is 2493 × 4763).
  const box = { w: 249.3, h: 476.3 };
  vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockImplementation(function (this: HTMLElement) { return this.classList.contains('perspective-layer') ? box.w : 0; });
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) { return this.classList.contains('perspective-layer') ? box.h : 0; });
  const { container } = render(<ComposedPicture values={values} frame={PF.frame} className="tile-composed" perspective={{ points: TRAPEZOID, aspect: 1 }}>{picture}</ComposedPicture>);

  const layer = container.querySelector<HTMLElement>('.tile-composed > .composed-frame > .perspective-layer')!;
  expect(container.querySelector('.composed-frame')).toHaveStyle({ transform: 'rotate(2.5deg)' });
  expect(layer.querySelector(':scope > img')).toHaveAttribute('src', 'asset://preview.jpg');
  const css = layer.style.transform;
  expect(css).toMatch(/^matrix3d\(/);
  // Each of the four points, where the turned and flipped picture shows it, lands where the turned and flipped
  // perspective frame has the rectangle's corner: the warp comes before the turn and the flip (MC-ND13 §5).
  // A quarter turn right takes (u, v) to (1 − v, u); the flip then takes x to 1 − x: (v, u) of the box.
  const turnFlip = ([u, v]: Point): Point => [v * box.w, u * box.h];
  TRAPEZOID.forEach((point, i) => {
    const drawn = applyCss(css, turnFlip(point));
    const corner = turnFlip([PF.rectangle[i][0] / PF.frame.w, PF.rectangle[i][1] / PF.frame.h]);
    expect(Math.abs(drawn[0] - corner[0])).toBeLessThanOrEqual(0.5);
    expect(Math.abs(drawn[1] - corner[1])).toBeLessThanOrEqual(0.5);
  });
});

it('ne17_c5a_a_photo_without_a_perspective_has_todays_markup', () => {
  const { container } = render(<ComposedPicture values={{ ...values, kind: 'split', rect: { x: 0.1, y: 0.2, w: 0.5, h: 0.4 } }} frame={SOURCE} className="tile-composed" perspective={null}>{picture}</ComposedPicture>);
  expect(container.innerHTML).toBe(
    '<div class="tile-composed" style="aspect-ratio: 1000 / 1200; --composed-ratio: 0.8333333333333334;">'
    + '<div class="composed-frame" style="width: 200%; height: 250%; left: -20%; top: -50%; transform: rotate(2.5deg);">'
    + '<img alt="" data-swapped="true" style="transform: rotate(90deg) scaleX(-1);" src="asset://preview.jpg"></div>'
    + '<span class="composed-split" style="left: 50%;" aria-hidden="true"></span></div>',
  );
  expect(container.querySelector('.perspective-layer')).toBeNull();
});
