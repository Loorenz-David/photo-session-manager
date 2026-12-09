import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { DimensionGuide, GuideSetView, ShotGroup } from '@/services/dimensionGuide';
import type { Rule } from '@/services/templateRules';
import type { Template } from '@/services/templates';

// IC2·U3 (plan IC2_guide_sets C10–C12; master plan illustrator §5 GS.3, GS.4, GS.9): Settings → Dimensions with the
// template's sets. The services are mocked at `services/dimensionGuide.ts` and `services/templateRules.ts`.
// VA2 re-derived these on `OldViewsPage` (the views editor; its item type comes from the shell). A set's measurements
// are on the Measurements page now: `va2_measurements_sets.test.tsx` covers what was retired here (ic2_c11a →
// VA2·C10(c); ic2_c11b → VA2·C7(b); the measurement parts of ic2_c11c → VA2·C10(b), C10(d); of ic2_c10c → VA2·C10(a);
// the drag of ic2_c10b → VA2·C6(a)).

vi.mock('@/services/dimensionGuide', () => ({
  dimensionGuideGet: vi.fn(), dimensionGuideFields: vi.fn(), dimensionGuideDimensionAdd: vi.fn(), dimensionGuideDimensionUpdate: vi.fn(),
  dimensionGuideDimensionUsage: vi.fn(), dimensionGuideDimensionRemove: vi.fn(), dimensionGuideDimensionsReorder: vi.fn(),
  dimensionGuideViewAdd: vi.fn(), dimensionGuideViewUpdate: vi.fn(), dimensionGuideViewRemove: vi.fn(), dimensionGuideViewsReorder: vi.fn(),
  dimensionGuideLineAdd: vi.fn(), dimensionGuideLineSet: vi.fn(), dimensionGuideLineRemove: vi.fn(), dimensionGuideReferenceRemove: vi.fn(),
  dimensionGuideSetGet: vi.fn(), dimensionGuideSetLeaveOut: vi.fn(), dimensionGuideSetRestore: vi.fn(), dimensionGuideSetDimensionAdd: vi.fn(),
  dimensionGuideSetViewAdd: vi.fn(), dimensionGuideSetViewUpdate: vi.fn(), dimensionGuideSetLineAdd: vi.fn(), dimensionGuideSetLineSet: vi.fn(),
  dimensionGuideShots: vi.fn(),
}));
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/illustrations', () => ({
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/items', () => ({ listItemTypes: vi.fn().mockResolvedValue([]) }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));

import {
  dimensionGuideDimensionAdd, dimensionGuideFields, dimensionGuideGet, dimensionGuideLineAdd, dimensionGuideLineSet, dimensionGuideSetGet,
  dimensionGuideSetLineAdd, dimensionGuideSetLineSet, dimensionGuideSetRestore, dimensionGuideSetViewUpdate, dimensionGuideShots,
  dimensionGuideViewUpdate,
} from '@/services/dimensionGuide';
import { templateRulesList } from '@/services/templateRules';
import { getTemplate, listTemplates } from '@/services/templates';
import { chooseValue } from '@/test/select';
import { OldViewsPage } from '../DimensionsSection';

const TYPE = 'Sideboards';
const BASE = 2 ** 40;
const FIELDS = [
  { key: 'custom.height_dimension', label: 'Height Dimension', unit_names: '{}', core_type: 'dimension' },
  { key: 'custom.width_dimension', label: 'Width Dimension', unit_names: '{}', core_type: 'dimension' },
  { key: 'custom.depth_dimension', label: 'Depth Dimension', unit_names: '{}', core_type: 'dimension' },
  { key: 'custom.extension_dimension', label: 'Extension Dimension', unit_names: '{}', core_type: 'dimension' },
];
const container = (id: number, shoot_no: number) => ({
  id, final_no: shoot_no, shoot_no, example_file: null, example_path: `/t/ex${shoot_no}.jpg`,
  presets: { split: false, shape: null as string | null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: null as string | null, description: null as string | null,
});
const TEMPLATE: Template = { id: 8, item_type: TYPE, containers: [container(11, 1), container(12, 2)] };
const rule = (id: number, name: string, sentence: string) => ({
  id, position: id, name, display_name: name, sentence, usable: true, conditions: [], shots: [], own_final: false, own_shooting: false,
}) as unknown as Rule;
const WIDE = rule(40, 'Wide', 'Sideboards where Width Dimension is greater than 180 cm');
const NARROW = rule(41, 'Narrow', 'Sideboards where Width Dimension is less than 100 cm');
const WIDE_SHOT = BASE + 100;

const dim = (id: number, attribute_key: string) => ({ id, attribute_key, label: null, hint: null, required: true, field_missing: false });
const HEIGHT = dim(1, 'custom.height_dimension');
const WIDTH = dim(2, 'custom.width_dimension');
const DEPTH = dim(3, 'custom.depth_dimension');
const EXT = dim(BASE + 1, 'custom.extension_dimension');
const view = (id: number, name: string, container_id: number | null) => ({ id, name, container_id, detail_of: null });
const FRONT = view(1, 'Front', 11);
const SIDE = view(2, 'Side', 12);
const line = (id: number, view_id: number, dimension_id: number, side: string, row = 0) =>
  ({ id, view_id, dimension_id, spec: JSON.stringify({ rule: 'extent', side, row, direction: 'straight', flip: false }) });
const FRONT_WIDTH = line(10, 1, 2, 'bottom');
const FRONT_HEIGHT = line(11, 1, 1, 'right');
const SIDE_DEPTH = line(12, 2, 3, 'bottom');
const SIDE_HEIGHT = line(13, 2, 1, 'right');
const guide = (partial: Partial<DimensionGuide> = {}): DimensionGuide => ({ item_type: TYPE, dimensions: [], views: [], lines: [], references: [], ...partial });
const ORIGINAL = guide({ dimensions: [HEIGHT, WIDTH, DEPTH], views: [FRONT, SIDE], lines: [FRONT_WIDTH, FRONT_HEIGHT, SIDE_DEPTH, SIDE_HEIGHT] });

type Mark = 'original' | 'changed' | 'added' | 'left_out';
const marks = (entries: [string, number, Mark][]) => entries.map(([entity, id, mark]) => ({ entity, id, mark }));
/** "Wide" with no differences: the Original, every entry unmarked. */
const WIDE_PLAIN: GuideSetView = {
  set_id: 40, set_name: 'Wide', guide: ORIGINAL, left_out: guide(),
  marks: marks([['dimension', 1, 'original'], ['dimension', 2, 'original'], ['dimension', 3, 'original'], ['view', 1, 'original'], ['view', 2, 'original'],
    ['line', 10, 'original'], ['line', 11, 'original'], ['line', 12, 'original'], ['line', 13, 'original']]),
};
/** C2(f)'s set: Width line changed, Extension and its Front line added, Depth and Front's Height line left out. */
const EXT_LINE = line(BASE + 2, 1, EXT.id, 'bottom');
const WIDE_MARKED: GuideSetView = {
  set_id: 40, set_name: 'Wide',
  guide: guide({ dimensions: [HEIGHT, WIDTH, EXT], views: [FRONT, SIDE], lines: [line(10, 1, 2, 'bottom', 1), SIDE_HEIGHT, EXT_LINE] }),
  left_out: guide({ dimensions: [DEPTH], lines: [FRONT_HEIGHT] }),
  marks: marks([['dimension', 1, 'original'], ['dimension', 2, 'original'], ['dimension', 3, 'left_out'], ['view', 1, 'original'], ['view', 2, 'original'],
    ['line', 10, 'changed'], ['line', 11, 'left_out'], ['line', 13, 'original'], ['dimension', EXT.id, 'added'], ['line', EXT_LINE.id, 'added']]),
};
const shot = (container_id: number, shoot_no: number, name: string | null, example_path: string | null) => ({ container_id, shoot_no, name, example_path });
const GROUPS: ShotGroup[] = [
  { set_id: null, name: 'Original', shots: [shot(11, 1, null, '/t/ex1.jpg'), shot(12, 2, null, '/t/ex2.jpg')] },
  { set_id: 40, name: 'Wide', shots: [shot(11, 1, null, '/t/wide-front.jpg'), shot(12, 2, null, '/t/ex2.jpg'), shot(WIDE_SHOT, 3, 'Side wide', '/t/side-wide.jpg')] },
];

beforeEach(() => {
  vi.mocked(listTemplates).mockResolvedValue([{ id: 8, item_type: TYPE, container_count: 2 } as never]);
  vi.mocked(getTemplate).mockResolvedValue(TEMPLATE);
  vi.mocked(dimensionGuideFields).mockResolvedValue(FIELDS);
  vi.mocked(dimensionGuideGet).mockResolvedValue(ORIGINAL);
  vi.mocked(templateRulesList).mockResolvedValue([WIDE]);
  vi.mocked(dimensionGuideShots).mockResolvedValue(GROUPS);
  vi.mocked(dimensionGuideSetGet).mockResolvedValue(WIDE_PLAIN);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

async function show() {
  render(<OldViewsPage itemType={TYPE} />);
  await screen.findByRole('region', { name: 'Views' });
}
const bar = () => screen.getByRole('region', { name: 'Guide sets' });
/** Opens the set's guide through the bar's list. */
async function openSet(name: string, loaded: GuideSetView) {
  vi.mocked(dimensionGuideSetGet).mockResolvedValue(loaded);
  fireEvent.click(await within(await screen.findByRole('region', { name: 'Guide sets' })).findByRole('button', { name: /Choose set/ }));
  fireEvent.click(within(await screen.findByRole('list', { name: 'Sets' })).getByRole('button', { name }));
  await screen.findByTestId('guide-set-note');
}
const lineRow = (id: number) => screen.getByTestId(`guide-line-${id}`);
const markIn = (element: HTMLElement) => element.querySelector('.template-card-mark')?.textContent ?? null;
const segment = (name: RegExp) => within(screen.getByRole('group', { name: 'Views' })).getByRole('button', { name });
async function openPicker() {
  fireEvent.click(screen.getByRole('button', { name: 'View shot' }));
  return screen.findAllByRole('region', { name: /^Shots of / });
}

// ---- C10: the set bar ----------------------------------------------------------------------------

it('ic2_c10a_set_bar_lists_original_then_sets_and_opens_one', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([WIDE, NARROW]);
  await show();
  expect(templateRulesList).toHaveBeenCalledWith(8);
  expect(within(bar()).getByTestId('guide-set-current')).toHaveTextContent('Original');
  fireEvent.click(within(bar()).getByRole('button', { name: /Choose set/ }));
  const list = await screen.findByRole('list', { name: 'Sets' });
  expect(within(list).getAllByRole('button').map(b => b.getAttribute('aria-label'))).toEqual(['Original', 'Wide', 'Narrow']);
  fireEvent.click(within(list).getByRole('button', { name: 'Wide' }));
  await waitFor(() => expect(dimensionGuideSetGet).toHaveBeenCalledWith(TYPE, 40));
  expect(await screen.findByTestId('guide-set-note')).toHaveTextContent(
    'Editing set Wide: changes apply only to Sideboards where Width Dimension is greater than 180 cm',
  );
});

it('ic2_c10b_no_sets_no_bar_and_the_id3_screen', async () => {
  vi.mocked(templateRulesList).mockResolvedValue([]);
  await show();
  expect(screen.queryByRole('region', { name: 'Guide sets' })).toBeNull();
  expect(dimensionGuideShots).not.toHaveBeenCalled();
  // As in ID3: the view's shot is the plain list.
  expect(screen.getByRole('combobox', { name: 'View shot' })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Move later' })).toBeInTheDocument();
});

it('ic2_c10c_marks_changed_added_and_left_out_with_bring_back', async () => {
  await show();
  await openSet('Wide', WIDE_MARKED);
  await screen.findByTestId('guide-line-10');
  expect(markIn(lineRow(10))).toBe('Changed');
  expect(markIn(lineRow(EXT_LINE.id))).toBe('Added');
  const height = screen.getByTestId('guide-line-left-out-11');
  expect(height).toHaveClass('guide-faded');
  expect(markIn(height)).toBe('Left out');
  expect(within(height).getByRole('button', { name: 'Bring back line Height Dimension' })).toBeInTheDocument();
  expect(segment(/^Front/)).toHaveTextContent('Front · shot 1');
  expect(segment(/^Side/)).toHaveTextContent('Side · shot 2');
  // Ordering inside a set is not offered.
  expect(screen.queryByRole('button', { name: /^Drag / })).toBeNull();
  expect(screen.queryByRole('button', { name: 'Move later' })).toBeNull();
});

// ---- C11: add and change a line in a set -----------------------------------------------------------

it('ic2_c11c_add_and_change_in_a_set_use_the_set_commands', async () => {
  await show();
  // The set already has the measurement it added (adding it is on Measurements: VA2·C10(d)).
  const withExt: GuideSetView = { ...WIDE_PLAIN, guide: guide({ ...ORIGINAL, dimensions: [HEIGHT, WIDTH, DEPTH, EXT] }), marks: [...WIDE_PLAIN.marks, ...marks([['dimension', EXT.id, 'added']])] };
  await openSet('Wide', withExt);
  vi.mocked(dimensionGuideSetLineAdd).mockResolvedValue({ ...withExt, guide: guide({ ...withExt.guide, lines: [...ORIGINAL.lines, EXT_LINE] }) });
  await chooseValue(screen.getByRole('combobox', { name: 'Add line' }), String(EXT.id));
  await waitFor(() => expect(dimensionGuideSetLineAdd).toHaveBeenCalledWith(40, 1, EXT.id));
  fireEvent.click(segment(/^Side/));
  fireEvent.click(within(await screen.findByTestId('guide-line-13')).getByRole('button', { pressed: false }));
  vi.mocked(dimensionGuideSetLineSet).mockResolvedValue(withExt);
  fireEvent.click(within(screen.getByRole('group', { name: 'Side' })).getByRole('button', { name: 'Top' }));
  await waitFor(() => expect(dimensionGuideSetLineSet).toHaveBeenCalledWith(40, 2, 1, { rule: 'extent', side: 'top', row: 0, direction: 'straight', flip: false }));
  expect(dimensionGuideDimensionAdd).not.toHaveBeenCalled();
  expect(dimensionGuideLineAdd).not.toHaveBeenCalled();
  expect(dimensionGuideLineSet).not.toHaveBeenCalled();
});

// ---- C12: the shot picker -------------------------------------------------------------------------

it('ic2_c12a_picker_in_the_original_groups_shots_by_set_with_the_sets_photo', async () => {
  await show();
  const groups = await openPicker();
  expect(groups.map(g => g.getAttribute('aria-label'))).toEqual(['Shots of Original', 'Shots of Wide']);
  expect(within(groups[0]).getAllByRole('button').map(b => b.getAttribute('aria-label'))).toEqual(['Shot 1', 'Shot 2']);
  expect(within(groups[1]).getAllByRole('button').map(b => b.getAttribute('aria-label'))).toEqual(['Shot 1', 'Shot 2', 'Shot 3 · Side wide']);
  expect(within(groups[0]).getByRole('img', { name: 'Original Shot 1' })).toHaveAttribute('src', 'asset:///t/ex1.jpg');
  expect(within(groups[1]).getByRole('img', { name: 'Wide Shot 1' })).toHaveAttribute('src', 'asset:///t/wide-front.jpg');
  expect(within(groups[1]).getByText('Side wide')).toBeInTheDocument();
});

it('ic2_c12b_picking_the_sets_shot_changes_side_in_the_set', async () => {
  await show();
  await openSet('Wide', WIDE_PLAIN);
  fireEvent.click(segment(/^Side/));
  const changed: GuideSetView = {
    ...WIDE_PLAIN, guide: guide({ ...ORIGINAL, views: [FRONT, { ...SIDE, container_id: WIDE_SHOT }] }),
    marks: WIDE_PLAIN.marks.map(m => (m.entity === 'view' && m.id === 2 ? { ...m, mark: 'changed' } : m)),
  };
  vi.mocked(dimensionGuideSetViewUpdate).mockResolvedValue(changed);
  const [wide] = await openPicker();
  await act(async () => { fireEvent.click(within(wide).getByRole('button', { name: 'Shot 3 · Side wide' })); });
  await waitFor(() => expect(dimensionGuideSetViewUpdate).toHaveBeenCalledWith(40, 2, 'Side', WIDE_SHOT));
  expect(dimensionGuideViewUpdate).not.toHaveBeenCalled();
  await waitFor(() => expect(segment(/^Side/)).toHaveTextContent('Side · shot 3 · Changed'));
  expect(screen.getByRole('button', { name: "Use the Original's shot for Side" })).toBeInTheDocument();
});

it('ic2_c12c_picker_in_a_set_offers_only_that_sets_group', async () => {
  await show();
  await openSet('Wide', WIDE_PLAIN);
  const groups = await openPicker();
  expect(groups.map(g => g.getAttribute('aria-label'))).toEqual(['Shots of Wide']);
});

it('ic2_c12d_use_the_originals_shot_restores_the_view', async () => {
  await show();
  const changed: GuideSetView = {
    ...WIDE_PLAIN, guide: guide({ ...ORIGINAL, views: [FRONT, { ...SIDE, container_id: WIDE_SHOT }] }),
    marks: WIDE_PLAIN.marks.map(m => (m.entity === 'view' && m.id === 2 ? { ...m, mark: 'changed' } : m)),
  };
  await openSet('Wide', changed);
  fireEvent.click(segment(/^Side/));
  vi.mocked(dimensionGuideSetRestore).mockResolvedValue(WIDE_PLAIN);
  fireEvent.click(await screen.findByRole('button', { name: "Use the Original's shot for Side" }));
  await waitFor(() => expect(dimensionGuideSetRestore).toHaveBeenCalledWith(40, 'view', 2));
});
