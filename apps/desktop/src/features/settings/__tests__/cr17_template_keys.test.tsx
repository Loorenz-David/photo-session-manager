// CR17·U5 — arrow keys on a template card (corrections master plan §5 TK1; book 10G §13): rows CR17·C16. As
// `cr10_zoom_then_drag.test.tsx`, the example's box (`.preset-source`) is stubbed, here to 150 × 150, so card A (no
// shape, the 3:2 frame's whole photo) zoomed to 40 leaves 60 px of room on each axis: one press moves
// max(1, round(1 × 100 / 60)) = 2 %, Shift max(1, round(10 × 100 / 60)) = 17 %.
import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, setPresets, type Presets, type Template } from '@/services/templates';

vi.mock('@dnd-kit/core', async importOriginal => {
  const real = await importOriginal<typeof import('@dnd-kit/core')>();
  return { ...real, DndContext: (props: ComponentProps<typeof real.DndContext>) => createElement(real.DndContext, props) };
});
vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({
  templateRulesList: vi.fn().mockResolvedValue([]), templateRuleAdd: vi.fn(), templateRuleDelete: vi.fn(), templateRulesReorder: vi.fn(),
  templateRuleNameSet: vi.fn(), templateRuleConditionsSet: vi.fn(), templateRuleShotSet: vi.fn(), templateRuleShotAdd: vi.fn(),
  templateRuleShotRemove: vi.fn(), templateRuleShotExampleSet: vi.fn(), templateRuleShotPresetsSet: vi.fn(),
  templateRuleShotLabelSet: vi.fn(), templateRuleShotsOrderSet: vi.fn(), templateRuleFields: vi.fn().mockResolvedValue([]),
  templateRuleKeys: vi.fn(), templateRuleOrderReset: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

const at = (x: number, y: number): Presets => ({ split: false, shape: null, zoom: 40, frame_position: { x, y } });
const c = (id: number, presets: Presets) => ({
  id, final_no: id, shoot_no: id, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets, name: null, description: null,
});
const t = (a: Presets): Template => ({ id: 8, item_type: 'Armchairs', containers: [c(1, a), c(2, at(50, 50))] });

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(setPresets).mockImplementation(async (_id, presets) => t(presets));
  const real = Element.prototype.getBoundingClientRect;
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function rect(this: Element) {
    if (this.classList.contains('preset-source')) {
      return { left: 0, top: 0, width: 150, height: 150, right: 150, bottom: 150, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
    }
    return real.call(this);
  });
});
afterEach(() => { vi.useRealTimers(); cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); });

/** Card A with `a`; its crop, focused; fake timers from here on. */
async function crop(a: Presets): Promise<HTMLElement> {
  vi.mocked(getTemplate).mockResolvedValue(t(a));
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  const card = await screen.findByTestId('template-card-1');
  vi.useFakeTimers();
  const element = card.querySelector('.preset-crop') as HTMLElement;
  act(() => element.focus());
  return element;
}
const elapse = (ms: number) => act(async () => { await vi.advanceTimersByTimeAsync(ms); });
/** The shown position from the crop's box: left = (1 − 0.6) × x % of the frame, top likewise. */
const shown = (element: HTMLElement) => {
  const left = parseFloat(element.style.getPropertyValue('left'));
  const top = parseFloat(element.style.getPropertyValue('top'));
  return { x: Math.round(left / 0.4), y: Math.round(top / 0.4) };
};

it('cr17_c16a_an_arrow_moves_the_focused_crop_at_once', async () => {
  const element = await crop(at(50, 50));
  expect(document.activeElement).toBe(element);
  fireEvent.keyDown(element, { key: 'ArrowRight' });
  expect(shown(element)).toEqual({ x: 52, y: 50 });
  expect(setPresets).not.toHaveBeenCalled();
});

it('cr17_c16b_shift_moves_ten_pixels_and_the_moves_are_saved_once_they_rest', async () => {
  const element = await crop(at(50, 50));
  fireEvent.keyDown(element, { key: 'ArrowRight' });
  fireEvent.keyDown(element, { key: 'ArrowRight' });
  fireEvent.keyDown(element, { key: 'ArrowRight' });
  fireEvent.keyDown(element, { key: 'ArrowDown', shiftKey: true });
  expect(shown(element)).toEqual({ x: 56, y: 67 });
  await elapse(299);
  expect(setPresets).not.toHaveBeenCalled();
  await elapse(1);
  expect(setPresets).toHaveBeenCalledTimes(1);
  expect(setPresets).toHaveBeenCalledWith(1, { split: false, shape: null, zoom: 40, frame_position: { x: 56, y: 67 } }, expect.any(String));
});

it('cr17_c16c_the_crop_stops_at_the_limit', async () => {
  const element = await crop(at(100, 50));
  fireEvent.keyDown(element, { key: 'ArrowRight' });
  expect(shown(element)).toEqual({ x: 100, y: 50 });
  await elapse(300);
  expect(setPresets).not.toHaveBeenCalled();
});

it('cr17_c16d_a_crop_that_is_not_zoomed_does_not_move', async () => {
  const element = await crop({ split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } });
  const card = screen.getByTestId('template-card-1');
  act(() => card.focus());
  const notPrevented = fireEvent.keyDown(element, { key: 'ArrowRight' });
  expect(notPrevented).toBe(true);
  expect(element).not.toHaveAttribute('tabindex');
  await elapse(300);
  expect(setPresets).not.toHaveBeenCalled();
});

it('cr17_c16e_the_arrows_save_carries_the_zoom_draft_and_drops_the_sliders_save', async () => {
  const element = await crop(at(50, 50));
  fireEvent.change(screen.getByRole('slider', { name: 'Zoom container 1' }), { target: { value: '50' } });
  await elapse(100);
  act(() => element.focus());
  // Zoom 50 leaves 75 px: one press is max(1, round(100 / 75)) = 1 %.
  fireEvent.keyDown(element, { key: 'ArrowRight' });
  await elapse(300);
  expect(setPresets).toHaveBeenCalledTimes(1);
  expect(setPresets).toHaveBeenCalledWith(1, { split: false, shape: null, zoom: 50, frame_position: { x: 51, y: 50 } }, expect.any(String));
});
