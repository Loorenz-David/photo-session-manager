// CR10·U3 — a crop drag right after the zoom slider is kept, and the zoom save carries the latest presets (corrections
// master plan §5 ZD; CR7 backlog note; FP5): rows CR10·C16. As `cr7_frame_position.test.tsx`, the example's box
// (`.preset-source`) is stubbed to 300 × 200 at (0, 0); card A has no shape, so at zoom 30 the crop leaves 90 px across.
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

const plain: Presets = { split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } };
const c = (id: number, name: string, presets: Presets = plain) => ({
  id, final_no: id, shoot_no: id, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets, name, description: null,
});
/** Armchairs with card A (`Front`) holding `a`. */
const t = (a: Presets = plain): Template => ({ id: 8, item_type: 'Armchairs', containers: [c(1, 'Front', a), c(2, 'Side'), c(3, 'Detail')] });

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockResolvedValue(t());
  vi.mocked(setPresets).mockImplementation(async (_id, presets) => t(presets));
  const real = Element.prototype.getBoundingClientRect;
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function rect(this: Element) {
    if (this.classList.contains('preset-source')) {
      return { left: 0, top: 0, width: 300, height: 200, right: 300, bottom: 200, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
    }
    return real.call(this);
  });
});
afterEach(() => { vi.useRealTimers(); cleanup(); vi.clearAllMocks(); vi.restoreAllMocks(); });

async function show(): Promise<HTMLElement> {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  return screen.findByTestId('template-card-1');
}
// jsdom has no PointerEvent: a mouse event of the pointer type carries the coordinates and the pointer id.
function pointer(type: string, target: Element, x: number, y: number): void {
  const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0 });
  Object.defineProperty(event, 'pointerId', { value: 1 });
  fireEvent(target, event);
}
const elapse = (ms: number) => act(async () => { await vi.advanceTimersByTimeAsync(ms); });
/** Picks an option of a styled dropdown by its value, as `@/test/select` does but without polling (the timers are fake). */
async function pick(trigger: Element, value: string): Promise<void> {
  await act(async () => { fireEvent.click(trigger); });
  const option = document.querySelector(`[role="option"][data-value="${CSS.escape(value)}"]`);
  if (!option) throw new Error(`no option ${value}`);
  await act(async () => { fireEvent.click(option); });
}

it('cr10_c16a_a_crop_drag_right_after_the_zoom_slider_is_kept', async () => {
  const card = await show();
  vi.useFakeTimers();
  fireEvent.change(screen.getByRole('slider', { name: 'Zoom container 1' }), { target: { value: '30' } });
  await elapse(50);
  const crop = card.querySelector('.preset-crop') as HTMLElement;
  pointer('pointerdown', crop, 150, 100);
  pointer('pointermove', crop, 50, 100);
  pointer('pointerup', crop, 50, 100);
  await elapse(300);
  expect(setPresets).toHaveBeenCalledTimes(1);
  expect(setPresets).toHaveBeenCalledWith(1, { split: false, shape: null, zoom: 30, frame_position: { x: 0, y: 50 } }, expect.any(String));
});

it('cr10_c16b_the_zoom_save_carries_the_latest_presets', async () => {
  vi.mocked(setPresets).mockResolvedValue(t({ ...plain, shape: '1:1' }));
  await show();
  vi.useFakeTimers();
  fireEvent.change(screen.getByRole('slider', { name: 'Zoom container 1' }), { target: { value: '30' } });
  await elapse(50);
  await pick(screen.getByRole('combobox', { name: 'Shape container 1' }), '1:1');
  await elapse(300);
  expect(setPresets).toHaveBeenCalledTimes(2);
  expect(vi.mocked(setPresets).mock.calls[0]).toEqual([1, { split: false, shape: '1:1', zoom: 0, frame_position: { x: 50, y: 50 } }, expect.any(String)]);
  expect(vi.mocked(setPresets).mock.calls[1]).toEqual([1, { split: false, shape: '1:1', zoom: 30, frame_position: { x: 50, y: 50 } }, expect.any(String)]);
});
