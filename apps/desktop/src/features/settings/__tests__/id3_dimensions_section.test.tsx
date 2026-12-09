import '@testing-library/jest-dom/vitest';
import { createElement, type ComponentProps } from 'react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { DimensionGuide } from '@/services/dimensionGuide';
import type { Settings } from '@/services/settings';
import type { Template } from '@/services/templates';

/** The list's drag end, captured from the real DndContext so a keyboard drop can be played without geometry (as T1 does). */
const drag = vi.hoisted(() => ({ end: null as null | ((event: unknown) => void) }));
vi.mock('@dnd-kit/core', async importOriginal => {
  const real = await importOriginal<typeof import('@dnd-kit/core')>();
  return {
    ...real,
    DndContext: (props: ComponentProps<typeof real.DndContext>) => {
      drag.end = props.onDragEnd as (event: unknown) => void;
      return createElement(real.DndContext, props);
    },
  };
});
vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(),
  dimensionGuideDimensionUsage: vi.fn(), dimensionGuideDimensionRemove: vi.fn(), dimensionGuideDimensionsReorder: vi.fn(),
  dimensionGuideViewAdd: vi.fn(), dimensionGuideViewUpdate: vi.fn(), dimensionGuideViewRemove: vi.fn(), dimensionGuideViewsReorder: vi.fn(),
  dimensionGuideLineSet: vi.fn(), dimensionGuideLineRemove: vi.fn(), dimensionGuideReferenceRemove: vi.fn(),
}));
vi.mock('@/services/illustrations', () => ({
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/templates', () => ({
  getTemplate: vi.fn(), listTemplates: vi.fn(), addContainer: vi.fn(), createTemplate: vi.fn(), deleteTemplate: vi.fn(), pickExampleFiles: vi.fn(),
  removeContainer: vi.fn(), reorderContainers: vi.fn(), setExample: vi.fn(), setPresets: vi.fn(), setShootingOrder: vi.fn(), setLabel: vi.fn(),
}));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn().mockResolvedValue({ user: [], built_in: [] }) }));
vi.mock('../CameraSection', () => ({ CameraSection: () => <h2>Camera</h2> }));
vi.mock('../StockSection', () => ({ StockSection: () => <p>Stock for new products</p> }));
vi.mock('../StorageSection', () => ({ StorageSection: () => <h2>Storage</h2> }));
vi.mock('../PricingSection', () => ({ PricingSection: () => <h2>Pricing</h2> }));
vi.mock('../PhoneSection', () => ({ PhoneSection: () => <h2>Phone</h2> }));
vi.mock('../ResearchSection', () => ({ ResearchSection: () => <h2>Research</h2> }));
vi.mock('../WriterSection', () => ({ WriterSection: () => <h2>Writer</h2> }));
vi.mock('../IllustratorSection', () => ({ IllustratorSection: () => <h2>Illustrator</h2> }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import {
  dimensionGuideDimensionAdd, dimensionGuideDimensionRemove, dimensionGuideDimensionUpdate, dimensionGuideDimensionUsage,
  dimensionGuideDimensionsReorder, dimensionGuideFields, dimensionGuideGet, dimensionGuideReferenceRemove, dimensionGuideViewAdd,
  dimensionGuideViewRemove, dimensionGuideViewUpdate, dimensionGuideViewsReorder,
} from '@/services/dimensionGuide';
import { illustrationReferenceRender } from '@/services/illustrations';
import { getSettings } from '@/services/settings';
import { getTemplate, listTemplates } from '@/services/templates';
import { chooseValue, optionsOf } from '@/test/select';
import { DimensionsSection } from '../DimensionsSection';
import { SettingsPage } from '../SettingsPage';

const TYPE = 'Dining tables';
const FIELDS = [
  { key: 'custom.width', label: 'Width Dimension', unit_names: '{}', core_type: 'dimension' },
  { key: 'custom.height', label: 'Height Dimension', unit_names: '{}', core_type: 'dimension' },
  { key: 'custom.seat_height', label: 'Seat height field', unit_names: '{}', core_type: 'dimension' },
];
const container = (id: number, shoot_no: number) => ({
  id, final_no: shoot_no, shoot_no, example_file: null, example_path: null,
  presets: { split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: null as string | null, description: null as string | null,
});
const TEMPLATE: Template = { id: 8, item_type: TYPE, containers: [container(11, 1), container(12, 2), container(13, 3)] };
const dim = (id: number, attribute_key: string, extra: Partial<DimensionGuide['dimensions'][number]> = {}) =>
  ({ id, attribute_key, label: null, hint: null, required: true, field_missing: false, ...extra });
const view = (id: number, name: string, container_id: number | null, detail_of: number | null = null) => ({ id, name, container_id, detail_of });
const line = (id: number, view_id: number, dimension_id: number, spec: Record<string, unknown>) => ({ id, view_id, dimension_id, spec: JSON.stringify(spec) });
const guide = (partial: Partial<DimensionGuide> = {}): DimensionGuide => ({ item_type: TYPE, dimensions: [], views: [], lines: [], references: [], ...partial });
const WIDTH = dim(1, 'custom.width');
const HEIGHT = dim(2, 'custom.height');
const FRONT = view(1, 'Front', 11);
const DETAILS = view(2, 'Front · details', 11, 1);
const SIDE = view(3, 'Side', 12);
const THREE_VIEWS = guide({ dimensions: [WIDTH, HEIGHT], views: [FRONT, DETAILS, SIDE] });

const settings = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
  preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
  output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
  effective_preview_delay_s: 15, theme: 'light', sku_prefix: null, integration: null, research: {},
} as unknown as Settings;

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([{ item_type: TYPE, container_count: 3 } as never]);
  vi.mocked(getTemplate).mockResolvedValue(TEMPLATE);
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
  vi.mocked(dimensionGuideGet).mockResolvedValue(guide());
  vi.mocked(getSettings).mockResolvedValue(settings);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** The section with `loaded` as the guide of "Dining tables". */
async function show(loaded: DimensionGuide = guide()) {
  vi.mocked(dimensionGuideGet).mockResolvedValue(loaded);
  render(<DimensionsSection />);
  fireEvent.change(screen.getByRole('combobox', { name: 'Item type' }), { target: { value: TYPE } });
  await screen.findByRole('region', { name: 'Dimensions list' });
}
const rows = () => within(screen.getByRole('region', { name: 'Dimensions list' })).queryAllByRole('listitem');
const row = (id: number) => screen.getByTestId(`guide-dimension-${id}`);
const segments = () => within(screen.getByRole('group', { name: 'Views' })).getAllByRole('button').filter(b => b.hasAttribute('aria-pressed'));
const nav = () => screen.getByRole('navigation', { name: 'Settings sections' });
const pane = () => document.querySelector('[data-section="dimensions"]') as HTMLElement;

it('id3_c1a_dimensions_listed_right_after_shooting_templates_and_opens', async () => {
  render(<SettingsPage />);
  await screen.findByLabelText('Preview recipe');
  const labels = within(nav()).getAllByRole('button').map(button => button.textContent);
  expect(labels.indexOf('Dimensions')).toBe(labels.indexOf('Shooting templates') + 1);
  expect(pane()).toHaveAttribute('data-active', 'false');
  fireEvent.click(within(nav()).getByRole('button', { name: 'Dimensions' }));
  expect(pane()).toHaveAttribute('data-active', 'true');
  expect(within(pane()).getByRole('heading', { name: 'Dimensions' })).toBeInTheDocument();
});

it('id3_c1b_no_template_says_make_one_first_with_a_link_to_shooting_templates', async () => {
  vi.mocked(getTemplate).mockResolvedValue(null);
  render(<SettingsPage />);
  await screen.findByLabelText('Preview recipe');
  fireEvent.click(within(nav()).getByRole('button', { name: 'Dimensions' }));
  fireEvent.change(within(pane()).getByRole('combobox', { name: 'Item type' }), { target: { value: 'Sideboards' } });
  expect(await within(pane()).findByText(/Make a shooting template first/)).toBeInTheDocument();
  expect(dimensionGuideGet).not.toHaveBeenCalled();
  fireEvent.click(within(pane()).getByRole('button', { name: 'Shooting templates' }));
  expect(within(nav()).getByRole('button', { name: 'Shooting templates' })).toHaveAttribute('aria-current', 'page');
  expect(pane()).toHaveAttribute('data-active', 'false');
});

it('id3_c1c_template_and_empty_guide_empty_list_with_add_and_no_views', async () => {
  await show(guide());
  expect(dimensionGuideGet).toHaveBeenCalledWith(TYPE);
  expect(rows()).toHaveLength(0);
  expect(screen.getByRole('combobox', { name: 'Add dimension' })).toBeEnabled();
  expect(segments()).toHaveLength(0);
  expect(screen.getByRole('button', { name: 'Add view' })).toBeInTheDocument();
});

it('id3_c2a_add_dimension_calls_the_command_and_shows_the_row_required_saved', async () => {
  await show(guide());
  expect(screen.queryByText('Saved')).toBeNull();
  vi.mocked(dimensionGuideDimensionAdd).mockResolvedValue(guide({ dimensions: [WIDTH] }));
  await chooseValue(screen.getByRole('combobox', { name: 'Add dimension' }), 'custom.width');
  await waitFor(() => expect(rows()).toHaveLength(1));
  expect(dimensionGuideDimensionAdd).toHaveBeenCalledTimes(1);
  expect(dimensionGuideDimensionAdd).toHaveBeenCalledWith(TYPE, 'custom.width');
  expect(within(row(1)).getByText('· Width Dimension')).toBeInTheDocument();
  expect(within(row(1)).getByRole('button', { name: 'Required' })).toBeInTheDocument();
  expect(screen.getByText('Saved')).toHaveAttribute('role', 'status');
});

it('id3_c2b_only_eligible_fields_not_yet_added_are_offered', async () => {
  await show(guide({ dimensions: [WIDTH] }));
  const add = screen.getByRole('combobox', { name: 'Add dimension' });
  expect(add).toHaveTextContent('＋ Add dimension');
  expect(await optionsOf(add)).toEqual(['Height Dimension', 'Seat height field']);
});

it('id3_c2c_label_hint_and_optional_are_saved_with_those_values', async () => {
  const seat = dim(3, 'custom.seat_height');
  await show(guide({ dimensions: [seat] }));
  vi.mocked(dimensionGuideDimensionUpdate).mockResolvedValueOnce(guide({ dimensions: [{ ...seat, label: 'Seat height' }] }));
  const label = within(row(3)).getByRole('textbox', { name: 'Label of Seat height field' });
  fireEvent.change(label, { target: { value: 'Seat height' } });
  fireEvent.blur(label);
  await waitFor(() => expect(dimensionGuideDimensionUpdate).toHaveBeenLastCalledWith(3, 'Seat height', null, true));
  vi.mocked(dimensionGuideDimensionUpdate).mockResolvedValueOnce(guide({ dimensions: [{ ...seat, label: 'Seat height', hint: 'Floor to seat top' }] }));
  const hint = await within(row(3)).findByRole('textbox', { name: 'Hint of Seat height' });
  fireEvent.change(hint, { target: { value: 'Floor to seat top' } });
  fireEvent.blur(hint);
  await waitFor(() => expect(dimensionGuideDimensionUpdate).toHaveBeenLastCalledWith(3, 'Seat height', 'Floor to seat top', true));
  vi.mocked(dimensionGuideDimensionUpdate).mockResolvedValueOnce(guide({ dimensions: [{ ...seat, label: 'Seat height', hint: 'Floor to seat top', required: false }] }));
  await waitFor(() => expect(within(row(3)).getByRole('textbox', { name: 'Hint of Seat height' })).toHaveValue('Floor to seat top'));
  fireEvent.click(within(row(3)).getByRole('button', { name: 'Required' }));
  await waitFor(() => expect(dimensionGuideDimensionUpdate).toHaveBeenLastCalledWith(3, 'Seat height', 'Floor to seat top', false));
  expect(await within(row(3)).findByRole('button', { name: 'Optional' })).toBeInTheDocument();
  expect(dimensionGuideDimensionUpdate).toHaveBeenCalledTimes(3);
});

it('id3_c2d_dropping_the_second_row_above_the_first_reorders', async () => {
  await show(guide({ dimensions: [WIDTH, HEIGHT] }));
  // The grip is a keyboard-reachable button (dnd-kit's keyboard sensor); the drop itself is played.
  expect(within(row(2)).getByRole('button', { name: 'Drag Height Dimension' })).toBeInTheDocument();
  vi.mocked(dimensionGuideDimensionsReorder).mockResolvedValue(guide({ dimensions: [HEIGHT, WIDTH] }));
  await act(async () => { drag.end?.({ active: { id: 2 }, over: { id: 1 } }); });
  expect(dimensionGuideDimensionsReorder).toHaveBeenCalledTimes(1);
  expect(dimensionGuideDimensionsReorder).toHaveBeenCalledWith(TYPE, [2, 1]);
  await waitFor(() => expect(rows().map(item => item.getAttribute('data-testid'))).toEqual(['guide-dimension-2', 'guide-dimension-1']));
});

it('id3_c3a_removing_a_used_dimension_names_both_views_first', async () => {
  await show(guide({ dimensions: [WIDTH, HEIGHT], views: [FRONT, SIDE] }));
  vi.mocked(dimensionGuideDimensionUsage).mockResolvedValue(['Front', 'Side']);
  vi.mocked(dimensionGuideDimensionRemove).mockResolvedValue(guide({ dimensions: [HEIGHT], views: [FRONT, SIDE] }));
  fireEvent.click(within(row(1)).getByRole('button', { name: 'Remove dimension Width Dimension' }));
  let dialog = await screen.findByRole('dialog', { name: 'Remove Width Dimension?' });
  expect(dimensionGuideDimensionUsage).toHaveBeenCalledWith(1);
  expect(dialog).toHaveTextContent('Front and Side');

  fireEvent.click(within(dialog).getByRole('button', { name: 'Keep' }));
  await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Remove Width Dimension?' })).toBeNull());
  expect(dimensionGuideDimensionRemove).not.toHaveBeenCalled();
  fireEvent.click(within(row(1)).getByRole('button', { name: 'Remove dimension Width Dimension' }));
  dialog = await screen.findByRole('dialog', { name: 'Remove Width Dimension?' });
  fireEvent.click(within(dialog).getByRole('button', { name: 'Remove' }));
  await waitFor(() => expect(dimensionGuideDimensionRemove).toHaveBeenCalledWith(1));
  expect(dimensionGuideDimensionRemove).toHaveBeenCalledTimes(1);
  await waitFor(() => expect(rows()).toHaveLength(1));
});

it('id3_c3b_a_missing_field_is_said_on_its_row', async () => {
  await show(guide({ dimensions: [WIDTH, dim(2, 'custom.gone', { field_missing: true })] }));
  expect(within(row(2)).getByText('This field is not in the shop')).toBeInTheDocument();
  expect(within(row(1)).queryByText('This field is not in the shop')).toBeNull();
});

it('id3_c4a_views_segment_names_each_view_with_its_shot_in_guide_order', async () => {
  await show(THREE_VIEWS);
  expect(segments().map(button => button.textContent)).toEqual(['Front · shot 1', 'Front · details · shot 1', 'Side · shot 2']);
});

it('id3_c4b_plus_offers_new_view_and_detail_view_of_the_selected_view', async () => {
  await show(guide({ dimensions: [WIDTH, HEIGHT], views: [FRONT, SIDE] }));
  fireEvent.click(screen.getByRole('button', { name: 'Add view' }));
  expect(await screen.findByRole('button', { name: 'New view' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Detail view of Front' })).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Detail view of Side' })).toBeNull();
});

it('id3_c4c_new_view_back_on_shot_3_is_added_and_shows_its_two_default_lines', async () => {
  await show(guide({ dimensions: [WIDTH, HEIGHT], views: [FRONT] }));
  const back = view(4, 'Back', 13);
  vi.mocked(dimensionGuideViewAdd).mockResolvedValue(guide({
    dimensions: [WIDTH, HEIGHT], views: [FRONT, back],
    lines: [line(41, 4, 1, { rule: 'extent', side: 'bottom', row: 0, direction: 'straight', flip: false }), line(42, 4, 2, { rule: 'extent', side: 'right', row: 0, direction: 'straight', flip: false })],
  }));
  fireEvent.click(screen.getByRole('button', { name: 'Add view' }));
  fireEvent.click(await screen.findByRole('button', { name: 'New view' }));
  fireEvent.change(screen.getByRole('textbox', { name: 'New view name' }), { target: { value: 'Back' } });
  await chooseValue(screen.getByRole('combobox', { name: 'New view shot' }), '13');
  fireEvent.click(within(screen.getByRole('form', { name: 'New view' })).getByRole('button', { name: 'Add view' }));
  await waitFor(() => expect(dimensionGuideViewAdd).toHaveBeenCalledWith(TYPE, 'Back', 13, null));
  const lines = await screen.findByRole('region', { name: 'Lines on Back' });
  expect(within(lines).getByText('Width Dimension')).toBeInTheDocument();
  expect(within(lines).getByText('Height Dimension')).toBeInTheDocument();
  expect(segments().map(button => button.textContent)).toEqual(['Front · shot 1', 'Back · shot 3']);
});

it('id3_c4d_detail_view_of_front_shares_fronts_shot', async () => {
  await show(guide({ dimensions: [WIDTH, HEIGHT], views: [FRONT, SIDE] }));
  vi.mocked(dimensionGuideViewAdd).mockResolvedValue(THREE_VIEWS);
  fireEvent.click(screen.getByRole('button', { name: 'Add view' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Detail view of Front' }));
  await waitFor(() => expect(dimensionGuideViewAdd).toHaveBeenCalledTimes(1));
  const [itemType, , containerId, detailOf] = vi.mocked(dimensionGuideViewAdd).mock.calls[0];
  expect([itemType, containerId, detailOf]).toEqual([TYPE, 11, 1]);
});

it('id3_c5a_rename_change_shot_and_reorder_views', async () => {
  await show(THREE_VIEWS);
  const renamed = { ...FRONT, name: 'Front straight' };
  vi.mocked(dimensionGuideViewUpdate).mockResolvedValueOnce({ ...THREE_VIEWS, views: [renamed, DETAILS, SIDE] });
  const name = screen.getByRole('textbox', { name: 'View name' });
  fireEvent.change(name, { target: { value: 'Front straight' } });
  fireEvent.blur(name);
  await waitFor(() => expect(dimensionGuideViewUpdate).toHaveBeenLastCalledWith(1, 'Front straight', 11));
  await waitFor(() => expect(segments()[0]).toHaveTextContent('Front straight · shot 1'));
  vi.mocked(dimensionGuideViewUpdate).mockResolvedValueOnce({ ...THREE_VIEWS, views: [{ ...renamed, container_id: 12 }, DETAILS, SIDE] });
  await chooseValue(screen.getByRole('combobox', { name: 'View shot' }), '12');
  await waitFor(() => expect(dimensionGuideViewUpdate).toHaveBeenLastCalledWith(1, 'Front straight', 12));
  await waitFor(() => expect(segments()[0]).toHaveTextContent('Front straight · shot 2'));
  vi.mocked(dimensionGuideViewsReorder).mockResolvedValue({ ...THREE_VIEWS, views: [DETAILS, { ...renamed, container_id: 12 }, SIDE] });
  fireEvent.click(screen.getByRole('button', { name: 'Move later' }));
  await waitFor(() => expect(dimensionGuideViewsReorder).toHaveBeenCalledWith(TYPE, [2, 1, 3]));
});

it('id3_c5b_removing_a_view_says_its_drawings_go_too', async () => {
  await show(THREE_VIEWS);
  vi.mocked(dimensionGuideViewRemove).mockResolvedValue({ ...THREE_VIEWS, views: [FRONT, DETAILS] });
  fireEvent.click(segments()[2]);
  fireEvent.click(screen.getByRole('button', { name: 'Remove view' }));
  const dialog = await screen.findByRole('dialog', { name: 'Remove the Side view?' });
  expect(dialog).toHaveTextContent('Its drawings in sessions are removed too.');
  expect(dimensionGuideViewRemove).not.toHaveBeenCalled();
  fireEvent.click(within(dialog).getByRole('button', { name: 'Remove view' }));
  await waitFor(() => expect(dimensionGuideViewRemove).toHaveBeenCalledWith(3));
  await waitFor(() => expect(segments()).toHaveLength(2));
});

const KEPT = { view_id: 1, drawing_sha: 'ab12', kept_at: new Date(2026, 11, 4, 12, 0).getTime() };

it('id3_c6a_a_kept_reference_shows_the_drawing_and_kept_4_dec', async () => {
  await show({ ...THREE_VIEWS, references: [KEPT] });
  const block = screen.getByRole('region', { name: 'Reference drawing' });
  expect(await within(block).findByRole('img', { name: 'Front reference drawing' })).toHaveAttribute('src', 'asset:///data/illustrations/render/ref-1.webp');
  expect(illustrationReferenceRender).toHaveBeenCalledWith(1, null);
  expect(within(block).getByText('Kept 4 Dec')).toBeInTheDocument();
});

it('id3_c6b_removing_the_reference_calls_the_command_and_shows_none', async () => {
  await show({ ...THREE_VIEWS, references: [KEPT] });
  vi.mocked(dimensionGuideReferenceRemove).mockResolvedValue(THREE_VIEWS);
  const block = screen.getByRole('region', { name: 'Reference drawing' });
  fireEvent.click(within(block).getByRole('button', { name: 'Remove reference drawing' }));
  await waitFor(() => expect(dimensionGuideReferenceRemove).toHaveBeenCalledWith(1));
  expect(await within(screen.getByRole('region', { name: 'Reference drawing' })).findByText(/None kept yet/)).toBeInTheDocument();
  expect(within(screen.getByRole('region', { name: 'Reference drawing' })).queryByRole('img')).toBeNull();
});

it('id3_c6c_a_view_without_a_reference_says_none_is_kept_yet', async () => {
  await show({ ...THREE_VIEWS, references: [KEPT] });
  fireEvent.click(segments()[2]);
  const block = screen.getByRole('region', { name: 'Reference drawing' });
  expect(within(block).getByText(/None kept yet/)).toBeInTheDocument();
  expect(within(block).queryByText(/^Kept /)).toBeNull();
});
