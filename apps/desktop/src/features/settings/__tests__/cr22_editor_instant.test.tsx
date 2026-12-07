/**
 * CR22·U4 — the template editor on the template's lane (`plans/CR22_instant_everywhere.md` rows CR22·C12–C13;
 * `master_plan_corrections.md` §5 IA1, IA2, IA5 (a) by answer and (b), IA12; book 11 "Instant actions, one standard"
 * decision 3, "the template editor's saves"). `TemplatesSection` with its services mocked (CR10's fixture): the template
 * "Armchairs" with Front, Back and Side, and one set. Each write's mock is held until the test answers it, from a small
 * fake store, so what is checked "at once" is the editor's own prediction.
 */
import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { TemplatesSection } from '../TemplatesSection';
import { getTemplate, listTemplates, setLabel, setPresets, type Presets, type Template } from '@/services/templates';
import { templateRuleFields, templateRuleShotSet, templateRuleShotsOrderSet, templateRulesList, type Rule, type RuleShot } from '@/services/templateRules';

const drag = vi.hoisted(() => ({ cards: null as null | ((event: unknown) => void) }));
vi.mock('@dnd-kit/core', async importOriginal => {
  const real = await importOriginal<typeof import('@dnd-kit/core')>();
  return {
    ...real,
    DndContext: (props: ComponentProps<typeof real.DndContext>) => {
      if (props.id !== 'template-sets') drag.cards = props.onDragEnd as (event: unknown) => void;
      return createElement(real.DndContext, props);
    },
  };
});
vi.mock('@/services/templates', () => ({
  addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), getTemplate: vi.fn(), listTemplates: vi.fn(),
  pickExampleFiles: vi.fn(), removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(),
  setShootingOrder: vi.fn(), setLabel: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({
  templateRulesList: vi.fn(), templateRuleAdd: vi.fn(), templateRuleDelete: vi.fn(), templateRulesReorder: vi.fn(),
  templateRuleNameSet: vi.fn(), templateRuleConditionsSet: vi.fn(), templateRuleShotSet: vi.fn(), templateRuleShotAdd: vi.fn(),
  templateRuleShotRemove: vi.fn(), templateRuleShotExampleSet: vi.fn(), templateRuleShotPresetsSet: vi.fn(),
  templateRuleShotLabelSet: vi.fn(), templateRuleShotsOrderSet: vi.fn(), templateRuleFields: vi.fn(), templateRuleKeys: vi.fn(),
  templateRuleOrderReset: vi.fn(), templateRuleTypeExampleReset: vi.fn(), templateRuleTypeLabelSet: vi.fn(), templateRuleTypeExampleSet: vi.fn(),
}));
vi.mock('@/services/templateComparisons', () => ({ templateComparisonsList: vi.fn(async () => []), templateComparisonSet: vi.fn(), templateComparisonRemove: vi.fn() }));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset:${path}` }));

const FRONT = 1;
const BACK = 2;
const SIDE = 3;
const SET = 41;
const presets = (zoom = 0): Presets => ({ split: false, shape: null, zoom, frame_position: { x: 50, y: 50 } });
const container = (id: number, name: string) => ({
  id, final_no: id, shoot_no: id, example_file: `${id}.jpg`, example_path: `/tmp/${id}.jpg`, presets: presets(), name, description: null as string | null,
});
const shot = (id: number, name: string): RuleShot => ({ container: container(id, name), mark: 'template', final_index: id, shoot_index: id, own_example: false, own_name: null, own_description: null });

/** The fake store: the template and its one set, changed only when a test answers a write. */
const store: { template: Template; rules: Rule[] } = { template: null as unknown as Template, rules: [] };
function reset() {
  store.template = { id: 8, item_type: 'Armchairs', containers: [container(FRONT, 'Front'), container(BACK, 'Back'), container(SIDE, 'Side')] };
  store.rules = [{
    id: SET, position: 1, name: 'Sets', display_name: 'Sets', sentence: 'Armchairs where Quantity is 1–5', usable: true, own_final: false, own_shooting: false,
    conditions: [], shots: [shot(FRONT, 'Front'), shot(BACK, 'Back'), shot(SIDE, 'Side')],
  }];
}

/** Every write the editor sent, in order, with the way to answer or refuse it. */
const sent: { command: string; args: unknown[]; answer: () => void; refuse: (error: unknown) => void }[] = [];
function held<T>(command: string, args: unknown[], act: () => T): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    sent.push({ command, args, answer: () => resolve(act()), refuse: reject });
  });
}
const withContainer = (id: number, patch: Partial<ReturnType<typeof container>>) => {
  store.template = { ...store.template, containers: store.template.containers.map(c => (c.id === id ? { ...c, ...patch } : c)) };
  return structuredClone(store.template);
};

beforeEach(() => {
  reset();
  sent.length = 0;
  vi.mocked(listTemplates).mockResolvedValue([]);
  vi.mocked(getTemplate).mockImplementation(async () => structuredClone(store.template));
  vi.mocked(templateRuleFields).mockResolvedValue([]);
  vi.mocked(templateRulesList).mockImplementation(async () => structuredClone(store.rules));
  vi.mocked(setPresets).mockImplementation((id, value) => held('setPresets', [id, value], () => withContainer(id, { presets: value as ReturnType<typeof presets> })));
  vi.mocked(setLabel).mockImplementation((id, name, description) => held('setLabel', [id, name, description], () => withContainer(id, { name, description: description || null })));
  vi.mocked(templateRuleShotSet).mockImplementation(() => new Promise(() => undefined));
  vi.mocked(templateRuleShotsOrderSet).mockImplementation(() => new Promise(() => undefined));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); drag.cards = null; });

async function open() {
  render(<TemplatesSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: 'Armchairs' } });
  await screen.findByTestId(`template-card-${FRONT}`);
  await screen.findByRole('button', { name: '+ Set' });
}
const card = (id: number) => screen.getByTestId(`template-card-${id}`);
const cardIds = () => screen.getAllByTestId(/template-card-/).map(element => Number(element.getAttribute('data-testid')!.replace('template-card-', '')));
const zoomOf = (id: number) => screen.getByRole('status', { hidden: true, name: `Zoom of container ${id}` }).textContent;
const nameOf = (id: number) => (screen.getByRole('textbox', { name: `Name of container ${id}` }) as HTMLInputElement).value;
/** The zoom slider moved to `zoom`, then left to rest so it saves. */
async function zoomTo(id: number, zoom: number) {
  fireEvent.change(screen.getByRole('slider', { name: `Zoom container ${id}` }), { target: { value: String(zoom) } });
  await act(() => new Promise(resolve => setTimeout(resolve, 340)));
}
function rename(id: number, name: string) {
  const input = screen.getByRole('textbox', { name: `Name of container ${id}` });
  fireEvent.change(input, { target: { value: name } });
  fireEvent.blur(input);
}

describe('CR22·C12 an editor save shows at the tap', () => {
  it('cr22_c12a_split_on_the_originals_card_shows_at_once', async () => {
    await open();
    fireEvent.click(screen.getByRole('checkbox', { name: `Split container ${FRONT}` }));
    expect(screen.getByRole('checkbox', { name: `Split container ${FRONT}` })).toBeChecked();
    expect(setPresets).toHaveBeenCalledExactlyOnceWith(FRONT, { ...presets(), split: true }, expect.any(String));
  });

  it('cr22_c12b_leaving_back_out_of_a_set_shows_at_once', async () => {
    await open();
    fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
    fireEvent.click(screen.getByRole('button', { name: 'Leave out Back in this set' }));
    expect(within(card(BACK)).getByText('Left out')).toBeInTheDocument();
    expect(within(card(BACK)).getByRole('button', { name: 'Bring back Back' })).toBeInTheDocument();
    expect(templateRuleShotSet).toHaveBeenCalledExactlyOnceWith(SET, BACK, { left_out: true, ...presets() }, expect.any(String));
  });

  it('cr22_c12c_a_sets_new_order_shows_at_once', async () => {
    await open();
    fireEvent.click(screen.getByRole('button', { name: 'Next set' }));
    expect(cardIds()).toEqual([FRONT, BACK, SIDE]);
    act(() => drag.cards!({ active: { id: SIDE }, over: { id: FRONT } }));
    expect(cardIds()).toEqual([SIDE, FRONT, BACK]);
    expect(templateRuleShotsOrderSet).toHaveBeenCalledExactlyOnceWith(SET, false, [SIDE, FRONT, BACK], expect.any(String));
  });
});

describe('CR22·C13 the editor\'s writes go one at a time', () => {
  it('cr22_c13a_two_writes_show_at_once_and_go_in_order', async () => {
    await open();
    await zoomTo(FRONT, 10);
    rename(BACK, 'Back, low');
    expect(zoomOf(FRONT)).toMatch(/^10 %/);
    expect(nameOf(BACK)).toBe('Back, low');
    expect(sent.map(write => write.command)).toEqual(['setPresets']);
    await act(async () => { sent[0].answer(); });
    await waitFor(() => expect(sent).toHaveLength(2));
    expect(sent[1]).toMatchObject({ command: 'setLabel', args: [BACK, 'Back, low', ''] });
    expect(zoomOf(FRONT)).toMatch(/^10 %/);
    expect(nameOf(BACK)).toBe('Back, low');
  });

  it('cr22_c13b_a_refused_write_goes_back_and_the_first_stays', async () => {
    await open();
    await zoomTo(FRONT, 10);
    rename(BACK, 'Back, low');
    await act(async () => { sent[0].answer(); });
    await waitFor(() => expect(sent).toHaveLength(2));
    await act(async () => { sent[1].refuse({ message: 'name is too long' }); });
    expect(await screen.findByRole('alert')).toHaveTextContent('name is too long');
    await waitFor(() => expect(nameOf(BACK)).toBe('Back'));
    expect(zoomOf(FRONT)).toMatch(/^10 %/);
  });

  it('cr22_c13c_the_newest_zoom_replaces_the_unsent_one', async () => {
    await open();
    await zoomTo(FRONT, 10);
    await zoomTo(FRONT, 20);
    await zoomTo(FRONT, 30);
    expect(zoomOf(FRONT)).toMatch(/^30 %/);
    expect(sent).toHaveLength(1);
    await act(async () => { sent[0].answer(); });
    await waitFor(() => expect(sent).toHaveLength(2));
    expect(zoomOf(FRONT)).toMatch(/^30 %/);
    expect(sent.map(write => (write.args[1] as Presets).zoom)).toEqual([10, 30]);
    await act(async () => { sent[1].answer(); });
    expect(zoomOf(FRONT)).toMatch(/^30 %/);
    expect(setPresets).toHaveBeenCalledTimes(2);
  });
});
