// CR7·U3 — the editor card's crop can be dragged (master_plan_corrections §5 FP5, FP2; book 10G §3 "Frame
// position"): rows CR7·C11. jsdom gives the example no natural size, so the card's frame stays 3:2; the example's
// box (`.preset-source`) is stubbed to 300 × 200 at (0, 0). Card 3 is split, zoom 20: the default split rect of a
// 3:2 frame is {0, 0.125, 1, 0.75}, the crop 0.8 × 0.6, so the room is 60 px across and 30 px down.
import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { presetRect } from '../PresetPreview';
import { getTemplate, listTemplates, pickExampleFiles, setPresets, type Presets, type Template } from '@/services/templates';

vi.mock('@dnd-kit/core', async importOriginal => {
  const real = await importOriginal<typeof import('@dnd-kit/core')>();
  return { ...real, DndContext: (props: ComponentProps<typeof real.DndContext>) => createElement(real.DndContext, props) };
});
vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

const CENTRED = { x: 50, y: 50 };
const plain: Presets = { split: false, shape: null, zoom: 0, frame_position: CENTRED };
const c = (id: number, presets: Presets = plain) => ({
  id, final_no: id, shoot_no: id, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets, name: null, description: null,
});
const t = (third: Presets): Template => ({ id: 8, item_type: 'Dining chair', containers: [c(1), c(2), c(3, third)] });
const zoomed = (frame_position = CENTRED): Presets => ({ split: true, shape: null, zoom: 20, frame_position });

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(pickExampleFiles).mockResolvedValue([]);
  const real = Element.prototype.getBoundingClientRect;
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function rect(this: Element) {
    if (this.classList.contains('preset-source')) {
      return { left: 0, top: 0, width: 300, height: 200, right: 300, bottom: 200, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
    }
    return real.call(this);
  });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); });

async function show(third: Presets): Promise<HTMLElement> {
  vi.mocked(getTemplate).mockResolvedValue(t(third));
  vi.mocked(setPresets).mockImplementation(async (_id, presets) => t(presets));
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Dining chair' } });
  const card = await screen.findByTestId('template-card-3');
  return card.querySelector('.preset-crop') as HTMLElement;
}
// jsdom has no PointerEvent: a mouse event of the pointer type carries the coordinates and the pointer id.
function pointer(type: string, target: Element, x: number, y: number): void {
  const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0 });
  Object.defineProperty(event, 'pointerId', { value: 1 });
  fireEvent(target, event);
}
const box = (crop: HTMLElement) => ['left', 'top', 'width', 'height'].map(side => parseFloat(crop.style.getPropertyValue(side)));

it('cr7_c11a_a_drag_moves_the_crop_saves_once_and_never_opens_replace', async () => {
  const crop = await show(zoomed());
  pointer('pointerdown', crop, 150, 100);
  pointer('pointermove', crop, -850, 100);
  pointer('pointerup', crop, -850, 100);
  // The browser's click after a drag lands on the crop, inside the Replace photo button.
  fireEvent.click(crop);
  await waitFor(() => expect(setPresets).toHaveBeenCalledTimes(1));
  expect(setPresets).toHaveBeenCalledWith(3, { split: true, shape: null, zoom: 20, frame_position: { x: 0, y: 50 } }, expect.any(String));
  expect(pickExampleFiles).not.toHaveBeenCalled();
});

it('cr7_c11b_the_drag_maps_pixels_to_percent_of_the_room', async () => {
  const crop = await show(zoomed());
  pointer('pointerdown', crop, 150, 100);
  pointer('pointermove', crop, 165, 94);
  // 0.2 of room × 75 % = 15 %, before the release.
  expect(box(crop)[0]).toBeCloseTo(15, 6);
  expect(setPresets).not.toHaveBeenCalled();
  pointer('pointerup', crop, 165, 94);
  await waitFor(() => expect(setPresets).toHaveBeenCalledTimes(1));
  expect(setPresets).toHaveBeenCalledWith(3, { split: true, shape: null, zoom: 20, frame_position: { x: 75, y: 30 } }, expect.any(String));
});

it('cr7_c11c_a_zoom_of_0_has_nothing_to_move', async () => {
  const crop = await show({ split: true, shape: null, zoom: 0, frame_position: CENTRED });
  pointer('pointerdown', crop, 150, 100);
  pointer('pointermove', crop, 50, 100);
  pointer('pointerup', crop, 50, 100);
  await new Promise(resolve => setTimeout(resolve, 50));
  expect(setPresets).not.toHaveBeenCalled();
});

it('cr7_c11d_the_card_and_preset_rect_draw_the_moved_crop', async () => {
  const crop = await show(zoomed({ x: 0, y: 100 }));
  const [left, top, width, height] = box(crop);
  expect(left).toBeCloseTo(0, 6);
  expect(top).toBeCloseTo(27.5, 6);
  expect(width).toBeCloseTo(80, 6);
  expect(height).toBeCloseTo(60, 6);
  const rect = presetRect(zoomed({ x: 0, y: 100 }), { w: 6000, h: 4000 });
  expect(rect.x).toBeCloseTo(0, 9);
  expect(rect.y).toBeCloseTo(0.275, 9);
  expect(rect.w).toBeCloseTo(0.8, 9);
  expect(rect.h).toBeCloseTo(0.6, 9);
});
