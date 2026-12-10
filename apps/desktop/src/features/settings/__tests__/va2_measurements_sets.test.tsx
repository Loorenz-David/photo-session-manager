import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { DimensionGuide, GuideSetView, ShotGroup } from '@/services/dimensionGuide';
import type { Settings } from '@/services/settings';
import type { Rule } from '@/services/templateRules';
import type { Template } from '@/services/templates';

// VA2·U3 (plan VA2_measurements; book 08E VA-D2, VA-D16, VA-D19; master plan illustrator §5 GS.3, GS.9): a template
// set's measurements on the Measurements page, the old list gone from the views editor, and no old Dimensions section
// in the shell. Rows VA2·C10–C12, at `<SettingsPage />` opened on Dimensions; the commands are mocked at
// `services/dimensionGuide.ts`.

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
// VA3b: a Views row opens the Views page, which reads the view's example drawing.
vi.mock('@/services/viewSetup', () => ({
  viewExampleGet: vi.fn(async () => null), viewExampleSources: vi.fn(async () => []), viewExampleOutline: vi.fn(), viewLinesOnExample: vi.fn(async () => []),
  viewDrafts: vi.fn(async () => []), viewExampleMake: vi.fn(), viewExampleUse: vi.fn(), viewExampleRender: vi.fn(), viewDraftAdd: vi.fn(), viewDraftUpdate: vi.fn(),
  viewDraftRemove: vi.fn(), viewDraftConfirm: vi.fn(), viewLineMove: vi.fn(),
  onGuideExampleChanged: vi.fn(async () => () => undefined), onGuideDraftsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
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
vi.mock('../TemplatesSection', () => ({ TemplatesSection: () => <h2>Shooting templates</h2> }));
vi.mock('../IllustratorSection', () => ({ IllustratorSection: () => <h2>Illustrator</h2> }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import {
  dimensionGuideDimensionAdd, dimensionGuideDimensionRemove, dimensionGuideFields, dimensionGuideGet, dimensionGuideSetDimensionAdd,
  dimensionGuideSetDimensionField, dimensionGuideSetGet, dimensionGuideSetLeaveOut, dimensionGuideSetRestore, dimensionGuideShots,
} from '@/services/dimensionGuide';
import { getSettings } from '@/services/settings';
import { templateRulesList } from '@/services/templateRules';
import { getTemplate, listTemplates } from '@/services/templates';
import { chooseValue, optionsOf } from '@/test/select';
import { SettingsPage } from '../SettingsPage';

const TYPE = 'Tables';
const SET = 7;
/** A set's own entries have ids of their own range. */
const OWN = 2 ** 40;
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
const FLOOR = dim(OWN + 1, 'floor_clearance', { required: true });
const VIEWS = [{ id: 1, name: 'Front', container_id: 11, detail_of: null }, { id: 2, name: 'Side', container_id: 12, detail_of: null }];
const guide = (dimensions: Dimension[], views = VIEWS): DimensionGuide => ({ item_type: TYPE, dimensions, views, lines: [], references: [] });
const ORIGINAL = guide([WIDTH, HEIGHT, EXTENSIONS]);
type Mark = 'original' | 'changed' | 'added' | 'left_out';
/** The set's guide: these measurements in it, these Original ones left out. */
const setView = (dimensions: Dimension[], leftOut: Dimension[]): GuideSetView => ({
  set_id: SET, set_name: '2 ext', guide: guide(dimensions), left_out: guide(leftOut, []),
  marks: [
    ...dimensions.map(d => ({ entity: 'dimension', id: d.id, mark: (d.id >= OWN ? 'added' : 'original') as Mark })),
    ...leftOut.map(d => ({ entity: 'dimension', id: d.id, mark: 'left_out' as Mark })),
  ],
});
/** "2 ext": adds Floor clearance and leaves out Height. */
const TWO_EXT = setView([WIDTH, EXTENSIONS, FLOOR], [HEIGHT]);
const container = (id: number, shoot_no: number, name: string) => ({
  id, final_no: shoot_no, shoot_no, example_file: null, example_path: null,
  presets: { split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 } }, name, description: null as string | null,
});
const TEMPLATE: Template = { id: 8, item_type: TYPE, containers: [container(11, 1, 'Front'), container(12, 2, 'Side')] };
const GROUPS: ShotGroup[] = [{ set_id: null, name: 'Original', shots: [
  { container_id: 11, shoot_no: 1, name: 'Front', example_path: null }, { container_id: 12, shoot_no: 2, name: 'Side', example_path: null },
] }];
const RULE = { id: SET, position: 1, name: '2 ext', display_name: '2 ext', sentence: 'Tables with two extensions', usable: true, conditions: [], shots: [], own_final: false, own_shooting: false } as unknown as Rule;
const settings = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
  preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
  output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
  effective_preview_delay_s: 15, theme: 'light', sku_prefix: null, integration: null, research: {},
} as unknown as Settings;

/** The set's guide as the mocked Mac holds it. */
let inSet: GuideSetView;
beforeEach(() => {
  inSet = TWO_EXT;
  vi.mocked(getSettings).mockResolvedValue(settings);
  vi.mocked(listTemplates).mockResolvedValue([{ id: 8, item_type: TYPE, container_count: 2 }]);
  vi.mocked(getTemplate).mockResolvedValue(TEMPLATE);
  vi.mocked(templateRulesList).mockResolvedValue([RULE]);
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
  vi.mocked(dimensionGuideGet).mockResolvedValue(ORIGINAL);
  vi.mocked(dimensionGuideShots).mockResolvedValue(GROUPS);
  vi.mocked(dimensionGuideSetGet).mockImplementation(async () => inSet);
  // The set's commands answer the set's guide after the change.
  const all = [WIDTH, HEIGHT, EXTENSIONS, FLOOR];
  const answer = (dimensions: Dimension[], leftOut: Dimension[]) => (inSet = setView(dimensions, leftOut));
  vi.mocked(dimensionGuideSetLeaveOut).mockImplementation(async (_set, _entity, id) => {
    const out = inSet.guide.dimensions.find(d => d.id === id)!;
    // The left-out ones come in the Original's order.
    const leftOut = id >= OWN ? inSet.left_out.dimensions : all.filter(d => d.id === out.id || inSet.left_out.dimensions.some(other => other.id === d.id));
    return answer(inSet.guide.dimensions.filter(d => d.id !== id), leftOut);
  });
  vi.mocked(dimensionGuideSetRestore).mockImplementation(async (_set, _entity, id) => {
    const back = inSet.left_out.dimensions.filter(d => d.id === id);
    const ids = new Set([...inSet.guide.dimensions, ...back].map(d => d.id));
    return answer(all.filter(d => ids.has(d.id)), inSet.left_out.dimensions.filter(d => d.id !== id));
  });
  vi.mocked(dimensionGuideSetDimensionField).mockImplementation(async (_set, id, attribute_key) =>
    answer(inSet.guide.dimensions.map(d => (d.id === id ? { ...d, attribute_key } : d)), inSet.left_out.dimensions));
  vi.mocked(dimensionGuideSetDimensionAdd).mockImplementation(async (_set, key) =>
    answer([...inSet.guide.dimensions, dim(OWN + 2, key, { required: true })], inSet.left_out.dimensions));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

function press(element: HTMLElement) {
  fireEvent(element, new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }));
  fireEvent.click(element);
}
const nav = () => screen.getByRole('navigation', { name: 'Settings sections' });
const slot = () => screen.getByRole('main');
const status = () => within(slot()).getByRole('status').textContent;
const items = () => within(screen.getByRole('list', { name: 'Measurements' })).getAllByRole('listitem');
/** The list's rows, in order: each row's title, its sub line and its mark. */
const rows = () => items().map(item => within(item).getAllByRole('button')[0].textContent);
const row = (title: string) => screen.getByRole('button', { name: new RegExp(`^${title}`) });
const setSelect = () => screen.getByRole('combobox', { name: 'Set' });
/** Settings opened on Dimensions (Measurements of Tables, the Original). */
async function openDimensions() {
  render(<SettingsPage />);
  await screen.findByRole('navigation', { name: 'Settings sections' });
  fireEvent.click(within(nav()).getByRole('button', { name: 'Dimensions' }));
  await screen.findByText('Measurements · 3');
}
/** The same, with the set "2 ext" chosen in the page header. */
async function openSet() {
  await openDimensions();
  await chooseValue(await screen.findByRole('combobox', { name: 'Set' }), String(SET));
  await waitFor(() => expect(rows()).toHaveLength(4));
}

// ── C10: a set's measurements (GS.3, GS.9, VA-D16, UD.4) ────────────────────────────────────────────────

it('va2_c10a_a_sets_measurements', async () => {
  await openDimensions();
  expect(await optionsOf(await screen.findByRole('combobox', { name: 'Set' }))).toEqual(['Original', '2 ext']);
  expect(setSelect()).toHaveTextContent('Original');
  await chooseValue(setSelect(), String(SET));
  await waitFor(() => expect(dimensionGuideSetGet).toHaveBeenCalledWith(TYPE, SET));
  await waitFor(() => expect(rows()).toEqual([
    'WidthWidth · Dimension',
    'ExtensionsExtensions · List of decimals',
    'Floor clearanceFloor clearance · Decimal · Added in this set',
    'HeightHeight · Decimal · Left out of this set',
  ]));
  expect(setSelect()).toHaveTextContent('2 ext');
  const ghost = items()[3];
  expect(within(ghost).getAllByRole('button')[0]).toHaveAttribute('data-ghost', 'true');
  expect(within(ghost).getByRole('button', { name: 'Restore' })).toBeInTheDocument();
  for (const item of items().slice(0, 3)) {
    expect(within(item).getAllByRole('button')[0]).not.toHaveAttribute('data-ghost');
    expect(within(item).queryByRole('button', { name: 'Restore' })).toBeNull();
  }
  cleanup();

  // A type whose template has no sets: no Set select.
  const { forgetViews } = await import('@/lib/instant/changes');
  forgetViews();
  vi.mocked(templateRulesList).mockResolvedValue([]);
  await openDimensions();
  await waitFor(() => expect(templateRulesList).toHaveBeenCalledWith(8));
  await act(async () => { await Promise.resolve(); });
  expect(screen.queryByRole('combobox', { name: 'Set' })).toBeNull();
});

const ORIGINAL_ONLY = "A measurement's name is changed in the Original";

it('va2_c10b_what_a_set_may_change', async () => {
  await openSet();
  fireEvent.click(row('Width'));
  const name = await screen.findByRole('textbox', { name: 'Name' });
  for (const control of [name, screen.getByRole('textbox', { name: 'Hint' }), screen.getByRole('switch', { name: 'Required' })]) {
    expect(control).toBeDisabled();
    expect(control).toHaveAttribute('title', ORIGINAL_ONLY);
  }
  expect(screen.getByRole('combobox', { name: 'Field' })).toBeDisabled();
  expect(screen.queryByRole('button', { name: /^Move / })).toBeNull();

  fireEvent.click(row('Floor clearance'));
  await waitFor(() => expect(screen.getByRole('textbox', { name: 'Name' })).toHaveAttribute('placeholder', 'Floor clearance'));
  expect(screen.getByRole('textbox', { name: 'Name' })).toBeDisabled();
  const field = screen.getByRole('combobox', { name: 'Field' });
  expect(field).toBeEnabled();
  await chooseValue(field, 'depth');
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(vi.mocked(dimensionGuideSetDimensionField).mock.calls).toEqual([[SET, FLOOR.id, 'depth']]);
  expect(screen.queryByRole('button', { name: /^Move / })).toBeNull();
});

it('va2_c10c_leave_out_restore_and_undo', async () => {
  await openSet();
  fireEvent.click(row('Width'));
  fireEvent.click(await screen.findByRole('button', { name: 'Leave out of this set' }));
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(vi.mocked(dimensionGuideSetLeaveOut).mock.calls).toEqual([[SET, 'dimension', 1]]);
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(dimensionGuideDimensionRemove).not.toHaveBeenCalled();
  expect(rows()[2]).toBe('WidthWidth · Dimension · Left out of this set');

  fireEvent.keyDown(document.body, { key: 'z', metaKey: true });
  await waitFor(() => expect(status()).toBe('Undone'));
  expect(vi.mocked(dimensionGuideSetRestore).mock.calls).toEqual([[SET, 'dimension', 1]]);
  expect(rows()[0]).toBe('WidthWidth · Dimension');

  fireEvent.click(within(items()[3]).getByRole('button', { name: 'Restore' }));
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(vi.mocked(dimensionGuideSetRestore).mock.calls).toEqual([[SET, 'dimension', 1], [SET, 'dimension', 2]]);
  expect(rows()).toEqual(['WidthWidth · Dimension', 'HeightHeight · Decimal', 'ExtensionsExtensions · List of decimals', 'Floor clearanceFloor clearance · Decimal · Added in this set']);
  expect(dimensionGuideSetLeaveOut).toHaveBeenCalledTimes(1);
});

// Candidate row (the measurement part of the retired ic2_c11c has no VA2 row): adding in a set uses the set's command.
it('va2_c10d_candidate_add_in_a_set_uses_the_sets_command', async () => {
  await openSet();
  press(screen.getByRole('button', { name: '+ Add from the shop' }));
  const menu = await screen.findByRole('menu');
  expect(within(menu).getAllByRole('menuitem').map(item => item.textContent)).toEqual(['Height', 'Depth']);
  fireEvent.click(within(menu).getByRole('menuitem', { name: 'Depth' }));
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(vi.mocked(dimensionGuideSetDimensionAdd).mock.calls).toEqual([[SET, 'depth']]);
  expect(dimensionGuideDimensionAdd).not.toHaveBeenCalled();
  expect(rows()[3]).toBe('DepthDepth · Decimal · Added in this set');
});

// VA3b, carried from the VA2 review (note 1; UD.4's set row, UD.5): a measurement the set added is deleted when it
// is left out, and the set's lines that draw it go with it; nothing here can bring those back, so the history goes.
it('va3b_carried_va2_5_leaving_out_a_drawn_measurement_the_set_added_clears_undo', async () => {
  // The set draws its own Floor clearance on Front.
  inSet = { ...TWO_EXT, guide: { ...TWO_EXT.guide, lines: [{ id: 50, view_id: 1, dimension_id: FLOOR.id, spec: '{"rule":"extent","side":"bottom","row":0}' }] } };
  await openSet();
  fireEvent.click(row('Floor clearance'));
  fireEvent.click(await screen.findByRole('button', { name: 'Leave out of this set' }));
  await waitFor(() => expect(status()).toBe('Saved'));
  expect(vi.mocked(dimensionGuideSetLeaveOut).mock.calls).toEqual([[SET, 'dimension', FLOOR.id]]);
  expect(rows()).toEqual(['WidthWidth · Dimension', 'ExtensionsExtensions · List of decimals', 'HeightHeight · Decimal · Left out of this set']);
  expect(screen.getByRole('button', { name: 'Undo' })).toBeDisabled();
  fireEvent.keyDown(document.body, { key: 'z', metaKey: true });
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(dimensionGuideSetDimensionAdd).not.toHaveBeenCalled();
  expect(dimensionGuideSetRestore).not.toHaveBeenCalled();
});

// ── C11: the old list is gone from the views editor (VA-D19) ────────────────────────────────────────────

it('va2_c11a_the_old_list_is_gone', async () => {
  await openDimensions();
  fireEvent.click(within(nav()).getByRole('button', { name: /^Front/ }));
  // VA3b (VA-D19): the old views editor is gone too; a Views row opens the Views page of that view.
  await waitFor(() => expect(slot().querySelector('.sk-page-title')).toHaveTextContent('Front'));
  expect(within(slot()).queryByRole('group', { name: 'Views' })).toBeNull();
  expect(screen.queryByRole('combobox', { name: 'Add dimension' })).toBeNull();
  expect(document.querySelector('[data-testid^="guide-dimension-"]')).toBeNull();
  expect(within(slot()).queryByRole('heading', { name: 'Measurements' })).toBeNull();
});

// ── C12: the shell has no old Dimensions section (VA-D2, SH.4) ──────────────────────────────────────────

it('va2_c12a_the_shell_has_no_old_dimensions_section', async () => {
  render(<SettingsPage />);
  await screen.findByRole('navigation', { name: 'Settings sections' });
  expect(document.querySelectorAll('[data-section]').length).toBeGreaterThan(0);
  expect(document.querySelector('[data-section="dimensions"]')).toBeNull();
  expect(within(slot()).queryByRole('heading', { name: 'Measurements' })).toBeNull();
  fireEvent.click(within(nav()).getByRole('button', { name: 'Dimensions' }));
  expect(await within(slot()).findByRole('heading', { name: 'Measurements' })).toBeInTheDocument();
  expect(await screen.findByText('Measurements · 3')).toBeInTheDocument();
  expect(document.querySelector('[data-section="dimensions"]')).toBeNull();
});
