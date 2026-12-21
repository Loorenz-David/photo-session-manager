// NE17·C6(a) (`plans/NE17_perspective_compose.md`; book `10M` MC-ND13 §4, §5, `10K` ND10): on the phone a photo with
// a perspective is drawn through the same `matrix3d` as on the Mac (the composed picture and the reframe editor); a pan
// that would leave the valid region is held at its edge; the phone has no control for the points.
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { ComposedPicture } from '@/features/compose/ComposedPicture';
import { perspectiveFrame, rectInValidRegion, type Quad } from '@/features/compose/perspective';
import type { PhoneComposition, PhoneImage as PhoneImageData } from '../api';
import { PhotoImage } from '../components/PhotoImage';
import { ReframeEditor, type ReframeResult } from '../components/ReframeEditor';

const SOURCE = { w: 3000, h: 2000 };
const TRAPEZOID: Quad = [[0.3, 0.25], [0.7, 0.25], [0.85, 0.8], [0.15, 0.8]];
const PF = perspectiveFrame({ points: TRAPEZOID, aspect: 1 }, SOURCE, null)!;
/** A 1:1 framing at the rectangle's centre, half its height. */
const RECT = (() => {
  const { frame, rectangle } = PF;
  const [cx, cy] = [(rectangle[0][0] + rectangle[2][0]) / 2, (rectangle[0][1] + rectangle[2][1]) / 2];
  const side = 0.5 * (rectangle[3][1] - rectangle[0][1]);
  return { x: (cx - side / 2) / frame.w, y: (cy - side / 2) / frame.h, w: side / frame.w, h: side / frame.h };
})();
const COMPOSITION: PhoneComposition = {
  kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: RECT,
  frame: PF.frame, state: 'ok', perspective: { points: TRAPEZOID, aspect: 1 },
};
const IMAGE: PhoneImageData & { composition: PhoneComposition } = { photo_id: 31, revision: 3, ratio: 1, preview: 'v1', composition: COMPOSITION };
/** The layer's measured box (the turned frame's box as laid out). */
const BOX = { w: 476.3, h: 249.3 };

beforeEach(() => {
  const stage = (element: HTMLElement) => element.classList.contains('ph-reframe-stage');
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockImplementation(function (this: HTMLElement) { return stage(this) ? 390 : 0; });
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockImplementation(function (this: HTMLElement) { return stage(this) ? 520 : 0; });
  vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockImplementation(function (this: HTMLElement) { return this.classList.contains('perspective-layer') ? BOX.w : 0; });
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) { return this.classList.contains('perspective-layer') ? BOX.h : 0; });
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    const [width, height] = this.classList.contains('ph-reframe-stage') ? [390, 520] : [0, 0];
    return { left: 0, top: 0, width, height, right: width, bottom: height, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
  });
  Object.defineProperty(Element.prototype, 'setPointerCapture', { configurable: true, value: () => undefined });
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

/** The Mac's own drawing of the same photo (`ComposedPicture`), for its layer's transform. */
function macMatrix(): string {
  const { container, unmount } = render(<ComposedPicture values={COMPOSITION} frame={PF.frame} className="tile-composed" perspective={COMPOSITION.perspective}><img alt="" /></ComposedPicture>);
  const css = container.querySelector<HTMLElement>('.perspective-layer')!.style.transform;
  unmount();
  return css;
}
function finger(type: string, target: Element, x: number, y: number) {
  const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0 });
  Object.defineProperty(event, 'pointerId', { value: 1 });
  fireEvent(target, event);
}

it('ne17_c6a_the_phone_draws_the_macs_matrix_holds_a_pan_in_the_region_and_has_no_point_control', () => {
  const mac = macMatrix();
  expect(mac).toMatch(/^matrix3d\(/);

  // The composed picture (strip, Preview).
  const tile = render(<PhotoImage token="t" image={IMAGE} className="ph-photo" />);
  const tileLayer = tile.container.querySelector<HTMLElement>('.ph-composed-frame > .perspective-layer')!;
  expect(tileLayer.style.transform).toBe(mac);
  expect(tileLayer.querySelector('img')).not.toBeNull();
  tile.unmount();

  // The reframe editor.
  const done = vi.fn<(result: ReframeResult) => void>();
  render(<ReframeEditor token="t" image={IMAGE} defaultShape="1:1" onCancel={() => undefined} onDone={done} />);
  expect(screen.getByTestId('reframe-picture').querySelector<HTMLElement>(':scope > .perspective-layer')!.style.transform).toBe(mac);
  expect(screen.queryByRole('button', { name: /point|perspective/i })).toBeNull();
  expect(document.querySelector('.perspective-handle')).toBeNull();

  // One finger drags the photo far to the right: the rect moves left into the region's slanted left side.
  const stage = screen.getByTestId('reframe-stage');
  finger('pointerdown', stage, 195, 260);
  finger('pointermove', stage, 1600, 260);
  finger('pointerup', stage, 1600, 260);
  fireEvent.click(screen.getByRole('button', { name: 'Done' }));
  expect(done).toHaveBeenCalledTimes(1);
  const result = done.mock.calls[0][0];
  if (result.kind !== 'save') throw new Error('expected a save');
  const { frame, valid } = PF;
  // The Mac's region accepts it, and it is at the region's edge (5 px further left leaves it), not the frame's.
  expect(rectInValidRegion(result.values.rect, frame, valid, 0)).toBe(true);
  expect(rectInValidRegion({ ...result.values.rect, x: result.values.rect.x - 5 / frame.w }, frame, valid, 0)).toBe(false);
  expect(result.values.rect.x).toBeGreaterThan(5 / frame.w);
});
