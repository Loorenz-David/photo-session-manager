import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { DimensionGuide, ShotGroup } from '@/services/dimensionGuide';
import type { Settings } from '@/services/settings';
import type { Template } from '@/services/templates';

// VA2 (plan VA2_measurements; book 08E VA-D3, VA-D5, VA-D6, MC-VA6; master_plan_settings.md §5 SH, UD): Dimensions'
// Level 2 and the Measurements page. Rows VA2·C1–C9, at `<SettingsPage />` opened on Dimensions or at
// `<MeasurementsPage itemType="Tables" setId={null} />`; the commands are mocked at `services/dimensionGuide.ts`.

vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(),
  dimensionGuideDimensionField: vi.fn(), dimensionGuideDimensionUsage: vi.fn(), dimensionGuideDimensionRemove: vi.fn(),
  dimensionGuideDimensionsReorder: vi.fn(), dimensionGuideViewAdd: vi.fn(), dimensionGuideViewUpdate: vi.fn(), dimensionGuideViewRemove: vi.fn(),
  dimensionGuideViewsReorder: vi.fn(), dimensionGuideLineAdd: vi.fn(), dimensionGuideLineSet: vi.fn(), dimensionGuideLineSumAdd: vi.fn(),
  dimensionGuideLineRemove: vi.fn(), dimensionGuideReferenceRemove: vi.fn(), dimensionGuideSetGet: vi.fn(), dimensionGuideSetLeaveOut: vi.fn(),
  dimensionGuideSetRestore: vi.fn(), dimensionGuideSetDimensionAdd: vi.fn(), dimensionGuideSetDimensionField: vi.fn(), dimensionGuideSetViewAdd: vi.fn(),
  dimensionGuideSetViewUpdate: vi.fn(), dimensionGuideSetLineAdd: vi.fn(), dimensionGuideSetLineSet: vi.fn(), dimensionGuideSetLineSumAdd: vi.fn(),
  dimensionGuideShots: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn().mockResolvedValue({ user: [], built_in: [] }) }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('../CameraSection', () => ({ CameraSection: () => <h2>Camera</h2> }));
vi.mock('../StockSection', () => ({ StockSection: () => <p>Stock for new products</p> }));
vi.mock('../DrawingsFieldPill', () => ({ DrawingsFieldPill: () => null }));
vi.mock('../StorageSection', () => ({ StorageSection: () => <h2>Storage</h2> }));
vi.mock('../PhoneSection', () => ({ PhoneSection: () => <h2>Phone</h2> }));
vi.mock('../PricingSection', () => ({ PricingSection: () => <h2>Pricing</h2> }));
vi.mock('../ResearchSection', () => ({ ResearchSection: () => <h2>Research</h2> }));
vi.mock('../WriterSection', () => ({ WriterSection: () => <h2>Writer</h2> }));
vi.mock('../SpendingSection', () => ({ SpendingSection: () => <h2>AI spending</h2> }));
vi.mock('../TemplatesSection', () => ({ TemplatesSection: () => <h2>Shooting templates</h2>, moved: () => null }));
vi.mock('../IllustratorSection', () => ({ IllustratorSection: () => <h2>Illustrator</h2> }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { Assistant, AssistantProvider } from '@/components/settings-kit';
import {
  dimensionGuideDimensionAdd, dimensionGuideDimensionField, dimensionGuideDimensionRemove, dimensionGuideDimensionUpdate,
  dimensionGuideDimensionUsage, dimensionGuideDimensionsReorder, dimensionGuideFields, dimensionGuideGet, dimensionGuideShots,
} from '@/services/dimensionGuide';
import { getSettings } from '@/services/settings';
import { templateRulesList } from '@/services/templateRules';
import { getTemplate, listTemplates } from '@/services/templates';
import { chooseValue, optionsOf } from '@/test/select';
import { MeasurementsPage } from '../dimensions/MeasurementsPage';
import { SettingsPage } from '../SettingsPage';

const TYPE = 'Tables';
/** The shop's eligible fields, in the fields' order. */
const FIELDS = [
  { key: 'width', label: 'Width', unit_names: '{}', core_type: 'dimension' },
  { key: 'height', label: 'Height', unit_names: 'null', core_type: 'decimal' },
  { key: 'depth', label: 'Depth', unit_names: 'null', core_type: 'decimal' },
  { key: 'extensions', label: 'Extensions', unit_names: 'null', core_type: 'decimal_list' },
  { key: 'floor_clearance', label: 'Floor clearance', unit_names: 'null', core_type: 'decimal' },
];
type Dimension = DimensionGuide['dimensions'][number];
const dim = (id: number, attribute_key: string, extra: Partial<Dimension> = {}): Dimension =>
  ({ id, attribute_key, label: null, hint: null, required: false, field_missing: false, ...extra });
const WIDTH = dim(1, 'width', { required: true });
const HEIGHT = dim(2, 'height');
const EXTENSIONS = dim(3, 'extensions');
const view = (id: number, name: string, container_id: number | null) => ({ id, name, container_id, detail_of: null });
const guide = (partial: Partial<DimensionGuide> = {}): DimensionGuide =>
  ({ item_type: TYPE, dimensions: [WIDTH, HEIGHT, EXTENSIONS], views: [view(1, 'Front', 11), view(2, 'Side', 12)], lines: [], references: [], ...partial });
const CHESTS: DimensionGuide = { item_type: 'Chests', dimensions: [dim(21, 'width'), dim(22, 'depth')], views: [view(31, 'Top', 41)], lines: [], references: [] };
const shot = (container_id: number, shoot_no: number, name: string | null) => ({ container_id, shoot_no, name, example_path: null });
const SHOTS: Record<string, ShotGroup[]> = {
  Tables: [{ set_id: null, name: 'Original', shots: [shot(11, 1, 'Front'), shot(12, 2, 'Side')] }],
  Chests: [{ set_id: null, name: 'Original', shots: [shot(41, 1, 'Lid')] }],
};
const TEMPLATES: Record<string, Template> = {
  Tables: { id: 8, item_type: 'Tables', containers: [] },
  Chests: { id: 9, item_type: 'Chests', containers: [] },
};
const settings = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
  preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
  output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
  effective_preview_delay_s: 15, theme: 'light', sku_prefix: null, integration: null, research: {},
} as unknown as Settings;

/** The Tables guide the mocked read answers; a test replaces it before the page opens. */
let tables: DimensionGuide;
beforeEach(() => {
  tables = guide();
  vi.mocked(getSettings).mockResolvedValue(settings);
  vi.mocked(listTemplates).mockResolvedValue([{ id: 8, item_type: 'Tables', container_count: 2 }, { id: 9, item_type: 'Chests', container_count: 1 }]);
  vi.mocked(getTemplate).mockImplementation(async type => TEMPLATES[type] ?? null);
  vi.mocked(templateRulesList).mockResolvedValue([]);
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
  vi.mocked(dimensionGuideGet).mockImplementation(async type => (type === 'Chests' ? CHESTS : tables));
  vi.mocked(dimensionGuideShots).mockImplementation(async type => SHOTS[type] ?? []);
});
afterEach(() => { cleanup(); vi.useRealTimers(); vi.clearAllMocks(); });

/** A click as the pointer makes it: Radix menus open on the press (jsdom has no PointerEvent). */
function press(element: HTMLElement) {
  fireEvent(element, new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }));
  fireEvent.click(element);
}
const nav = () => screen.getByRole('navigation', { name: 'Settings sections' });
const slot = () => screen.getByRole('main');
/** Settings opened on Dimensions (the shell, its nav and the page slot). */
async function openDimensions() {
  render(<SettingsPage />);
  await screen.findByRole('navigation', { name: 'Settings sections' });
  fireEvent.click(within(nav()).getByRole('button', { name: 'Dimensions' }));
}
/** The Measurements page of Tables alone, under the window's Assistant as `App` mounts it. */
async function showPage(loaded: DimensionGuide = guide()) {
  tables = loaded;
  render(<AssistantProvider><MeasurementsPage itemType={TYPE} setId={null} /><Assistant /></AssistantProvider>);
  await screen.findByText(`Measurements · ${loaded.dimensions.length}`);
}
/** The list's rows, in order: each row's title then its sub line. */
const rows = () => within(screen.getByRole('list', { name: 'Measurements' })).getAllByRole('listitem').map(item => within(item).getAllByRole('button')[0].textContent);
const row = (title: string) => screen.getByRole('button', { name: new RegExp(`^${title}`) });
const addMenu = async () => { press(screen.getByRole('button', { name: '+ Add from the shop' })); return screen.findByRole('menu'); };

// ── C1: Dimensions' Level 2 (SH.3, SH.6, VA-D5) ─────────────────────────────────────────────────────────

it('va2_c1a_dimensions_opens_its_level_two', async () => {
  await openDimensions();
  expect(nav()).toHaveAttribute('data-level', '2');
  await waitFor(() => expect(within(nav()).getByRole('combobox', { name: 'Item type' })).toHaveTextContent('Tables'));
  const measurements = await within(nav()).findByRole('button', { name: 'Measurements 3' });
  expect(within(measurements).getByText('3')).toBeInTheDocument();
  expect(within(nav()).getByText('Views').closest('button')).toBeNull();
  const front = within(nav()).getByRole('button', { name: /^Front/ });
  expect(within(front).getByText('Front')).toBeInTheDocument();
  expect(within(front).getByText('Shot 1 · Front')).toBeInTheDocument();
  const side = within(nav()).getByRole('button', { name: /^Side/ });
  expect(within(side).getByText('Side')).toBeInTheDocument();
  expect(within(side).getByText('Shot 2 · Side')).toBeInTheDocument();
  expect(within(nav()).getByRole('button', { name: '+ New view' })).toBeInTheDocument();
  expect(within(slot()).getByRole('heading', { name: 'Measurements' })).toBeInTheDocument();
});

it('va2_c1b_another_item_type', async () => {
  await openDimensions();
  await within(nav()).findByRole('button', { name: 'Measurements 3' });
  await chooseValue(within(nav()).getByRole('combobox', { name: 'Item type' }), 'Chests');
  await waitFor(() => expect(dimensionGuideGet).toHaveBeenCalledWith('Chests'));
  expect(await within(nav()).findByRole('button', { name: 'Measurements 2' })).toBeInTheDocument();
  const top = within(nav()).getByRole('button', { name: /^Top/ });
  expect(within(top).getByText('Shot 1 · Lid')).toBeInTheDocument();
  expect(within(nav()).queryByRole('button', { name: /^Front/ })).toBeNull();
  expect(within(nav()).queryByRole('button', { name: /^Side/ })).toBeNull();
});

it('va2_c1c_no_template_yet', async () => {
  vi.mocked(listTemplates).mockResolvedValue([]);
  await openDimensions();
  expect(await within(slot()).findByText('Make a shooting template first.')).toBeInTheDocument();
  expect(dimensionGuideGet).not.toHaveBeenCalled();
  fireEvent.click(within(slot()).getByRole('button', { name: 'Shooting templates' }));
  expect(within(nav()).getByRole('button', { name: 'Shooting templates' })).toHaveAttribute('aria-current', 'page');
  expect(within(nav()).getByRole('button', { name: 'Dimensions' })).not.toHaveAttribute('aria-current');
});

// ── C2: the list (VA-D6, 08D §19) ───────────────────────────────────────────────────────────────────────

it('va2_c2a_the_list', async () => {
  await showPage();
  expect(screen.getByText('Measurements · 3')).toBeInTheDocument();
  expect(rows()).toEqual(['WidthWidth · Dimension', 'HeightHeight · Decimal', 'ExtensionsExtensions · List of decimals']);
  expect(screen.queryByText(/This field is not in the shop/)).toBeNull();
  cleanup();

  await showPage(guide({ dimensions: [WIDTH, dim(4, 'gone', { field_missing: true })] }));
  expect(rows()).toEqual(['WidthWidth · Dimension', 'goneThis field is not in the shop']);
});

it('va2_c2b_nothing_to_save_by_hand_and_no_assistant', async () => {
  await showPage();
  fireEvent.click(row('Height'));
  await screen.findByRole('textbox', { name: 'Name' });
  expect(screen.queryByRole('button', { name: /save/i })).toBeNull();
  expect(screen.queryByRole('button', { name: 'Assistant' })).toBeNull();
});

// ── C3: add from the shop (VA-D6, LC8 (a)) ──────────────────────────────────────────────────────────────

it('va2_c3a_add_from_the_shop', async () => {
  await showPage();
  expect(screen.queryByRole('textbox', { name: 'Name' })).toBeNull();
  const menu = await addMenu();
  expect(within(menu).getAllByRole('menuitem').map(item => item.textContent)).toEqual(['Depth', 'Floor clearance']);
  vi.mocked(dimensionGuideDimensionAdd).mockResolvedValue(guide({ dimensions: [WIDTH, HEIGHT, EXTENSIONS, dim(9, 'depth', { required: true })] }));
  fireEvent.click(within(menu).getByRole('menuitem', { name: 'Depth' }));
  await waitFor(() => expect(dimensionGuideDimensionAdd).toHaveBeenCalledTimes(1));
  expect(dimensionGuideDimensionAdd).toHaveBeenCalledWith(TYPE, 'depth');
  await waitFor(() => expect(row('Depth')).toHaveAttribute('aria-current', 'true'));
  expect(screen.getByRole('textbox', { name: 'Name' })).toHaveAttribute('placeholder', 'Depth');
});

it('va2_c3b_nothing_left_to_add', async () => {
  await showPage(guide({ dimensions: [WIDTH, HEIGHT, EXTENSIONS, dim(4, 'depth'), dim(5, 'floor_clearance')] }));
  const menu = await addMenu();
  expect(within(menu).getByText('All shop fields are added.')).toBeInTheDocument();
  expect(within(menu).queryByRole('menuitem')).toBeNull();
});

// VA3b, carried from the VA2 review (note 4; master_plan_settings.md §4.9): with no eligible shop field the menu says why.
it('va3b_carried_va2_2_no_shop_fields_yet', async () => {
  vi.mocked(dimensionGuideFields).mockResolvedValue([]);
  await showPage(guide({ dimensions: [] }));
  const menu = await addMenu();
  expect(within(menu).getByText('No shop fields yet: set up Shopify first.')).toBeInTheDocument();
  expect(within(menu).queryByText('All shop fields are added.')).toBeNull();
  expect(within(menu).queryByRole('menuitem')).toBeNull();
});

// ── C4: the selected measurement's form and the order controls (VA-D6, LC8 (a), KT.4) ───────────────────

it('va2_c4a_the_selected_measurements_form', async () => {
  await showPage();
  fireEvent.click(row('Height'));
  const name = await screen.findByRole('textbox', { name: 'Name' });
  expect(name).toHaveValue('');
  expect(name).toHaveAttribute('placeholder', 'Height');
  const field = screen.getByRole('combobox', { name: 'Field' });
  expect(field).toHaveTextContent('Height');
  expect(await optionsOf(field)).toEqual(['Height', 'Depth', 'Floor clearance']);
  expect(screen.getByRole('textbox', { name: 'Hint' })).toHaveValue('');
  expect(screen.getByRole('switch', { name: 'Required' })).toHaveAttribute('aria-checked', 'false');
  expect(screen.getByRole('button', { name: 'Remove measurement' })).toBeInTheDocument();
});

it('va2_c4b_order_controls', async () => {
  await showPage();
  const move = (title: string, way: 'up' | 'down') => screen.getByRole('button', { name: `Move ${title} ${way}` });
  expect(move('Width', 'up')).toBeDisabled();
  expect(move('Width', 'down')).toBeEnabled();
  expect(move('Height', 'up')).toBeEnabled();
  expect(move('Height', 'down')).toBeEnabled();
  expect(move('Extensions', 'up')).toBeEnabled();
  expect(move('Extensions', 'down')).toBeDisabled();
});

// ── U2: always saved, with undo (UD.1–UD.6, MC-VA6) ─────────────────────────────────────────────────────

/** The commands answer as the Mac does: the guide after the change (`tables`). A new measurement gets `nextId`. */
function serve(nextId = 9) {
  const answer = (dimensions: Dimension[]) => (tables = { ...tables, dimensions });
  vi.mocked(dimensionGuideDimensionUpdate).mockImplementation(async (id, label, hint, required) =>
    answer(tables.dimensions.map(d => (d.id === id ? { ...d, label, hint, required } : d))));
  vi.mocked(dimensionGuideDimensionField).mockImplementation(async (id, attribute_key) =>
    answer(tables.dimensions.map(d => (d.id === id ? { ...d, attribute_key } : d))));
  vi.mocked(dimensionGuideDimensionsReorder).mockImplementation(async (_type, ids) => answer(ids.map(id => tables.dimensions.find(d => d.id === id)!)));
  vi.mocked(dimensionGuideDimensionRemove).mockImplementation(async id => answer(tables.dimensions.filter(d => d.id !== id)));
  vi.mocked(dimensionGuideDimensionAdd).mockImplementation(async (_type, key) => answer([...tables.dimensions, dim(nextId, key, { required: true })]));
  vi.mocked(dimensionGuideDimensionUsage).mockResolvedValue([]);
}
/** Lets a change that was asked for reach its command (several turns: the page's changes run one after the other). */
const settle = () => act(async () => { for (let turn = 0; turn < 8; turn += 1) await Promise.resolve(); });
const status = () => screen.getByRole('status').textContent;
const undoButton = () => screen.getByRole('button', { name: 'Undo' });
/** ⌘Z on the page (not in a field). */
const commandZ = () => fireEvent.keyDown(document.body, { key: 'z', metaKey: true });
const nameField = () => screen.getByRole('textbox', { name: 'Name' });
/** The rows' titles: each row's text without its sub line (the shop field and its kind). */
const titles = () => rows().map(text => text!.replace(/(Width|Height|Depth|Extensions|Floor clearance) · (Dimension|Decimal|List of decimals)$/, ''));
/** Selects a row and answers its Name field. */
async function select(title: string) {
  fireEvent.click(row(title));
  return screen.findByRole('textbox', { name: 'Name' });
}
/** C5(a): Width renamed to "Top width" with Enter. */
async function renameWidth() {
  const name = await select('Width');
  fireEvent.change(name, { target: { value: 'Top width' } });
  fireEvent.keyDown(name, { key: 'Enter' });
  await waitFor(() => expect(status()).toBe('Saved'));
}
/** C6(a): Height moved up. */
async function moveHeightUp() {
  fireEvent.click(screen.getByRole('button', { name: 'Move Height up' }));
  await waitFor(() => expect(status()).toBe('Saved'));
}

it('va2_c5a_a_name_saves_by_itself', async () => {
  serve();
  await showPage();
  expect(status()).toBe('');
  await renameWidth();
  expect(vi.mocked(dimensionGuideDimensionUpdate).mock.calls).toEqual([[1, 'Top width', null, true]]);
  expect(rows()[0]).toBe('Top widthWidth · Dimension');
  // Leaving the field after Enter saves nothing more.
  fireEvent.blur(nameField());
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(dimensionGuideDimensionUpdate).toHaveBeenCalledTimes(1);
});

it('va2_c5b_unchanged_and_empty', async () => {
  serve();
  await showPage(guide({ dimensions: [{ ...WIDTH, label: 'Top width' }, HEIGHT, EXTENSIONS] }));
  const name = await select('Top width');
  expect(name).toHaveValue('Top width');
  fireEvent.focus(name);
  fireEvent.blur(name);
  await settle();
  expect(dimensionGuideDimensionUpdate).not.toHaveBeenCalled();
  fireEvent.change(name, { target: { value: '' } });
  fireEvent.blur(name);
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(vi.mocked(dimensionGuideDimensionUpdate).mock.calls).toEqual([[1, null, null, true]]);
  expect(rows()[0]).toBe('WidthWidth · Dimension');
});

it('va2_c5c_required_and_field', async () => {
  serve();
  await showPage();
  await select('Width');
  fireEvent.click(screen.getByRole('switch', { name: 'Required' }));
  await waitFor(() => expect(screen.getByRole('switch', { name: 'Required' })).toHaveAttribute('aria-checked', 'false'));
  expect(vi.mocked(dimensionGuideDimensionUpdate).mock.calls).toEqual([[1, null, null, false]]);
  await select('Height');
  await chooseValue(screen.getByRole('combobox', { name: 'Field' }), 'depth');
  await waitFor(() => expect(screen.getByRole('combobox', { name: 'Field' })).toHaveTextContent('Depth'));
  expect(vi.mocked(dimensionGuideDimensionField).mock.calls).toEqual([[2, 'depth']]);
  expect(dimensionGuideDimensionUpdate).toHaveBeenCalledTimes(1);
});

it('va2_c5d_candidate_a_name_saves_after_a_pause_in_typing', async () => {
  serve();
  await showPage();
  const name = await select('Width');
  vi.useFakeTimers();
  fireEvent.change(name, { target: { value: 'Top' } });
  await act(async () => { vi.advanceTimersByTime(599); await Promise.resolve(); });
  expect(dimensionGuideDimensionUpdate).not.toHaveBeenCalled();
  await act(async () => { vi.advanceTimersByTime(1); await Promise.resolve(); await Promise.resolve(); });
  expect(vi.mocked(dimensionGuideDimensionUpdate).mock.calls).toEqual([[1, 'Top', null, true]]);
});

it('va2_c6a_order', async () => {
  serve();
  await showPage();
  let answer!: (next: DimensionGuide) => void;
  vi.mocked(dimensionGuideDimensionsReorder).mockImplementationOnce(() => new Promise(resolve => { answer = resolve; }));
  fireEvent.click(screen.getByRole('button', { name: 'Move Height up' }));
  // The new order shows at once, before the Mac answers.
  await waitFor(() => expect(titles()).toEqual(['Height', 'Width', 'Extensions']));
  expect(status()).toBe('Saving…');
  expect(vi.mocked(dimensionGuideDimensionsReorder).mock.calls).toEqual([[TYPE, [2, 1, 3]]]);
  await act(async () => { answer((tables = guide({ dimensions: [HEIGHT, WIDTH, EXTENSIONS] }))); });
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(titles()).toEqual(['Height', 'Width', 'Extensions']);
  expect(dimensionGuideDimensionsReorder).toHaveBeenCalledTimes(1);
});

it('va2_c7a_remove_an_unused_one', async () => {
  serve();
  await showPage();
  expect(undoButton()).toBeDisabled();
  await select('Extensions');
  fireEvent.click(screen.getByRole('button', { name: 'Remove measurement' }));
  await waitFor(() => expect(titles()).toEqual(['Width', 'Height']));
  expect(vi.mocked(dimensionGuideDimensionUsage).mock.calls).toEqual([[3]]);
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(vi.mocked(dimensionGuideDimensionRemove).mock.calls).toEqual([[3]]);
  expect(undoButton()).toBeEnabled();
});

it('va2_c7b_remove_a_used_one', async () => {
  serve();
  vi.mocked(dimensionGuideDimensionUsage).mockResolvedValue(['Front', 'Side']);
  await showPage();
  await moveHeightUp();
  expect(undoButton()).toBeEnabled();
  await select('Width');
  fireEvent.click(screen.getByRole('button', { name: 'Remove measurement' }));
  let dialog = await screen.findByRole('dialog', { name: 'Remove Width?' });
  expect(vi.mocked(dimensionGuideDimensionUsage).mock.calls).toEqual([[1]]);
  expect(within(dialog).getByText('Its lines on Front, Side go too.')).toBeInTheDocument();
  fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(dimensionGuideDimensionRemove).not.toHaveBeenCalled();
  expect(undoButton()).toBeEnabled();

  fireEvent.click(screen.getByRole('button', { name: 'Remove measurement' }));
  dialog = await screen.findByRole('dialog', { name: 'Remove Width?' });
  fireEvent.click(within(dialog).getByRole('button', { name: 'Remove' }));
  await waitFor(() => expect(titles()).toEqual(['Height', 'Extensions']));
  expect(vi.mocked(dimensionGuideDimensionRemove).mock.calls).toEqual([[1]]);
  expect(undoButton()).toBeDisabled();
});

it('va2_c8a_undo_a_rename', async () => {
  serve();
  await showPage();
  await renameWidth();
  commandZ();
  await waitFor(() => expect(status()).toBe('Undone'));
  expect(vi.mocked(dimensionGuideDimensionUpdate).mock.calls).toEqual([[1, 'Top width', null, true], [1, null, null, true]]);
  expect(rows()[0]).toBe('WidthWidth · Dimension');
});

it('va2_c8b_undo_the_order', async () => {
  serve();
  await showPage();
  await moveHeightUp();
  fireEvent.click(undoButton());
  await waitFor(() => expect(status()).toBe('Undone'));
  expect(vi.mocked(dimensionGuideDimensionsReorder).mock.calls).toEqual([[TYPE, [2, 1, 3]], [TYPE, [1, 2, 3]]]);
  expect(titles()).toEqual(['Width', 'Height', 'Extensions']);
});

it('va2_c8c_undo_a_field_change', async () => {
  serve();
  await showPage();
  await select('Height');
  await chooseValue(screen.getByRole('combobox', { name: 'Field' }), 'depth');
  await waitFor(() => expect(status()).toBe('Saved'));
  fireEvent.click(undoButton());
  await waitFor(() => expect(status()).toBe('Undone'));
  expect(vi.mocked(dimensionGuideDimensionField).mock.calls).toEqual([[2, 'depth'], [2, 'height']]);
});

it('va2_c8d_undo_an_add', async () => {
  serve(9);
  await showPage();
  fireEvent.click(within(await addMenu()).getByRole('menuitem', { name: 'Depth' }));
  await waitFor(() => expect(titles()).toEqual(['Width', 'Height', 'Extensions', 'Depth']));
  fireEvent.click(undoButton());
  await waitFor(() => expect(status()).toBe('Undone'));
  expect(vi.mocked(dimensionGuideDimensionRemove).mock.calls).toEqual([[9]]);
  expect(titles()).toEqual(['Width', 'Height', 'Extensions']);
});

it('va2_c8e_undo_a_removal', async () => {
  serve(12);
  await showPage(guide({ dimensions: [WIDTH, HEIGHT, { ...EXTENSIONS, label: 'Leaves', hint: 'Each leaf' }] }));
  await select('Leaves');
  fireEvent.click(screen.getByRole('button', { name: 'Remove measurement' }));
  await waitFor(() => expect(titles()).toEqual(['Width', 'Height']));
  fireEvent.click(undoButton());
  await waitFor(() => expect(status()).toBe('Undone'));
  expect(vi.mocked(dimensionGuideDimensionAdd).mock.calls).toEqual([[TYPE, 'extensions']]);
  expect(vi.mocked(dimensionGuideDimensionUpdate).mock.calls).toEqual([[12, 'Leaves', 'Each leaf', false]]);
  expect(vi.mocked(dimensionGuideDimensionsReorder).mock.calls).toEqual([[TYPE, [1, 2, 12]]]);
  const order = [dimensionGuideDimensionAdd, dimensionGuideDimensionUpdate, dimensionGuideDimensionsReorder].map(command => vi.mocked(command).mock.invocationCallOrder[0]);
  expect(order).toEqual([...order].sort((a, b) => a - b));
  expect(rows()).toEqual(['WidthWidth · Dimension', 'HeightHeight · Decimal', 'LeavesExtensions · List of decimals']);
});

it('va2_c9a_a_failed_save', async () => {
  serve();
  vi.mocked(dimensionGuideDimensionUpdate).mockRejectedValueOnce(new Error('database is locked'));
  await showPage();
  const name = await select('Width');
  fireEvent.change(name, { target: { value: 'Top' } });
  fireEvent.keyDown(name, { key: 'Enter' });
  await waitFor(() => expect(status()).toBe('Not saved'));
  expect(nameField()).toHaveValue('Top');
  expect(undoButton()).toBeDisabled();
  fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(vi.mocked(dimensionGuideDimensionUpdate).mock.calls).toEqual([[1, 'Top', null, true], [1, 'Top', null, true]]);
  expect(nameField()).toHaveValue('Top');
  expect(rows()[0]).toBe('TopWidth · Dimension');
});

it('va2_c9b_another_item_type_clears_undo', async () => {
  serve();
  await openDimensions();
  await screen.findByText('Measurements · 3');
  fireEvent.click(screen.getByRole('button', { name: 'Move Height up' }));
  await waitFor(() => expect(undoButton()).toBeEnabled());
  await chooseValue(within(nav()).getByRole('combobox', { name: 'Item type' }), 'Chests');
  await screen.findByText('Measurements · 2');
  expect(undoButton()).toBeDisabled();
  commandZ();
  await settle();
  expect(vi.mocked(dimensionGuideDimensionsReorder).mock.calls).toEqual([[TYPE, [2, 1, 3]]]);
});

// VA3b, carried from the VA2 review (note 3), re-derived by VA4b (carried from the VA3b review, note 4; UD.1 v5): a
// change still waiting its turn when the page goes to another item type is not made and not followed at all: the
// header never reads "Not saved" and offers no Retry; it settles on the save that was made (the order's).
it('va4b_carried_va3b_3_a_change_dropped_by_another_item_type_is_not_reported', async () => {
  serve();
  // The order's save stays pending until the test answers it.
  const answerAsTheMac = vi.mocked(dimensionGuideDimensionsReorder).getMockImplementation()!;
  let answerOrder: () => void = () => undefined;
  vi.mocked(dimensionGuideDimensionsReorder).mockImplementation(async (type, ids) => {
    await new Promise<void>(resolve => { answerOrder = resolve; });
    return answerAsTheMac(type, ids);
  });
  await openDimensions();
  await screen.findByText('Measurements · 3');
  const seen = new Set<string>();
  const watch = new MutationObserver(() => seen.add(within(slot()).getByRole('status').textContent ?? ''));
  watch.observe(slot(), { subtree: true, childList: true, characterData: true });

  fireEvent.click(screen.getByRole('button', { name: 'Move Height up' }));
  const name = await select('Width');
  fireEvent.change(name, { target: { value: 'Top width' } });
  fireEvent.blur(name);
  await chooseValue(within(nav()).getByRole('combobox', { name: 'Item type' }), 'Chests');
  await screen.findByText('Measurements · 2');
  answerOrder();
  await settle();

  await waitFor(() => expect(within(slot()).getByRole('status').textContent).toBe('Saved'));
  watch.disconnect();
  expect(seen.has('Not saved')).toBe(false);
  expect(screen.queryByRole('button', { name: 'Retry' })).toBeNull();
  expect(dimensionGuideDimensionUpdate).not.toHaveBeenCalled();
  expect(dimensionGuideDimensionsReorder).toHaveBeenCalledTimes(1);
});

// Task 6 (master_plan_settings.md §5 UD.2; VA1 reviewer note 5): ⌘Z does nothing while a dialog is open.
it('va2_task6_command_z_does_nothing_while_a_dialog_is_open', async () => {
  serve();
  vi.mocked(dimensionGuideDimensionUsage).mockResolvedValue(['Front']);
  await showPage();
  await moveHeightUp();
  await select('Width');
  fireEvent.click(screen.getByRole('button', { name: 'Remove measurement' }));
  const dialog = await screen.findByRole('dialog', { name: 'Remove Width?' });
  commandZ();
  await settle();
  expect(dimensionGuideDimensionsReorder).toHaveBeenCalledTimes(1);
  fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  // The change is still there to undo once the dialog is closed.
  expect(undoButton()).toBeEnabled();
  commandZ();
  await waitFor(() => expect(vi.mocked(dimensionGuideDimensionsReorder).mock.calls).toEqual([[TYPE, [2, 1, 3]], [TYPE, [1, 2, 3]]]));
});
