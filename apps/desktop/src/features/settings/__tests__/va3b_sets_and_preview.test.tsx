import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { GuideSetView } from '@/services/dimensionGuide';
import type { Rule } from '@/services/templateRules';

// VA3b·U5 (plan VA3b_views_by_hand; book 08E VA-D14, VA-D16, VA-D19, MC-VA6; master_plan_settings.md §4.9, §5 SV.2, GS,
// UD.4, UD.5, OE): As published, a set on the Views page, undo over the page, and the old section gone. Rows
// VA3b·C17–C20, at `<ViewsPage itemType="Tables" viewId={3} />` under `<Assistant />`, or at `<SettingsPage />` opened
// on Dimensions; the commands are mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`.

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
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
vi.mock('../dimensions/useStageSize', () => ({ useStageSize: () => ({ width: 800, height: 520 }) }));

import { Assistant, AssistantProvider } from '@/components/settings-kit';
import {
  dimensionGuideLineRemove, dimensionGuideLineSet, dimensionGuideSetLeaveOut, dimensionGuideSetLineSet, dimensionGuideSetRestore, dimensionGuideShots,
  dimensionGuideViewUpdate,
} from '@/services/dimensionGuide';
import { viewDraftAdd, viewDraftConfirm, viewExampleMake, viewExampleRender, viewLineMove } from '@/services/viewSetup';
import { chooseValue } from '@/test/select';
import { ViewsPage } from '../dimensions/ViewsPage';
import { SettingsPage } from '../SettingsPage';
import {
  HEIGHT_LINE, HEIGHT_SPEC, SHOTS, TYPE, WIDTH_LINE, WIDTH_SPEC, canvas, commandZ, dim, draft, example, guide, install, line, lineRow, lineRows, showViews, status,
  stubStage, undoButton, view, world,
} from './va3b_fixture';

beforeEach(() => { install(); stubStage(); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

const card = () => screen.getByRole('region', { name: 'Assistant' });
const title = () => document.querySelector('.sk-page-title') as HTMLElement;
/** The lines drawn on the canvas (confirmed ones and drafts), by their list id. */
const drawn = () => Array.from(document.querySelectorAll('.sk-lines g[data-line]')).map(node => node.getAttribute('data-line'));
/** The page with a line selected from the list: its card is open. */
async function selectLine(name: string) {
  fireEvent.click(lineRow(name));
  return screen.findByRole('region', { name: 'Assistant' });
}

// ── C17: As published (VA-D14, SV.2) ────────────────────────────────────────────────────────────────────

it('va3b_c17a_as_published_shows_the_published_drawing_and_no_lines', async () => {
  install(world({ drafts: [draft(40)] }));
  await showViews();
  await canvas();
  fireEvent.click(lineRow('Width'));
  await waitFor(() => expect(document.querySelectorAll('[data-handle]')).toHaveLength(2));
  expect(drawn()).toEqual(['line:11', 'line:12', 'draft:40']);

  fireEvent.click(screen.getByRole('switch', { name: 'As published' }));

  const published = await screen.findByRole('img', { name: 'Front as published' });
  expect(published).toHaveAttribute('src', 'asset:///data/render/published-3.png');
  expect(viewExampleRender).toHaveBeenCalledTimes(1);
  expect(viewExampleRender).toHaveBeenCalledWith(3, null, null);
  expect(screen.queryByRole('img', { name: 'Front example drawing' })).toBeNull();
  expect(drawn()).toEqual([]);
  expect(document.querySelectorAll('[data-handle]')).toHaveLength(0);

  fireEvent.click(screen.getByRole('switch', { name: 'As published' }));

  expect(await screen.findByRole('img', { name: 'Front example drawing' })).toBeInTheDocument();
  expect(screen.queryByRole('img', { name: 'Front as published' })).toBeNull();
  expect(drawn()).toEqual(['line:11', 'line:12', 'draft:40']);
  expect(document.querySelectorAll('[data-handle]')).toHaveLength(2);
  expect(viewExampleRender).toHaveBeenCalledTimes(1);
});

// ── C18: a set on the page (VA-D16, GS.3, GS.9) ─────────────────────────────────────────────────────────

const SET = 7;
const LEG_GAP = { ...dim(5, 'leg_gap'), label: 'Leg gap' };
const LEG_GAP_LINE = 14;
const at = (x: number, y: number) => ({ x, y, words: null });
/** The set draws Width across the top (the Original draws it under the piece) and adds Leg gap between the legs. */
const SET_WIDTH = { rule: 'example', side: 'bottom', row: 0, direction: 'straight', flip: false, placement: 'across', ends: { a: at(0.125, 0.15), b: at(0.875, 0.15) } };
const SET_GAP = { rule: 'example', side: 'bottom', row: 1, direction: 'straight', flip: false, placement: 'across', ends: { a: at(0.2, 0.6), b: at(0.8, 0.6) } };
const DIMENSIONS = [...guide().dimensions, LEG_GAP];
/** "2 ext" on Front: Leg gap added, Height left out, Width changed. */
const twoExt = (): GuideSetView => ({
  set_id: SET, set_name: '2 ext',
  guide: guide({ dimensions: DIMENSIONS, lines: [line(WIDTH_LINE, 3, 1, SET_WIDTH), line(LEG_GAP_LINE, 3, 5, SET_GAP)] }),
  marks: [{ entity: 'line', id: LEG_GAP_LINE, mark: 'added' }, { entity: 'line', id: HEIGHT_LINE, mark: 'left_out' }, { entity: 'line', id: WIDTH_LINE, mark: 'changed' }],
  left_out: guide({ dimensions: [], views: [], lines: [line(HEIGHT_LINE, 3, 2, HEIGHT_SPEC)] }),
});
const RULE = { id: SET, position: 1, name: '2 ext', display_name: '2 ext', sentence: 'Extensions is 2', usable: true, conditions: [], shots: [], own_final: false, own_shooting: false } as unknown as Rule;
function installSet() {
  install(world({ guide: guide({ dimensions: DIMENSIONS }), set: twoExt(), rules: [RULE] }));
  // The set shoots the Original's shots.
  vi.mocked(dimensionGuideShots).mockResolvedValue([...SHOTS, { set_id: SET, name: '2 ext', shots: SHOTS[0].shots }]);
}
/** The Views page with the set chosen by its header, as the Settings page keeps it. */
function PageWithSets({ onTemplates }: { onTemplates: () => void }) {
  const [setId, setSetId] = useState<number | null>(null);
  return <AssistantProvider><ViewsPage itemType={TYPE} viewId={3} setId={setId} onSet={setSetId} onOpenTemplates={onTemplates} /><Assistant /></AssistantProvider>;
}

it('va3b_c18a_a_set_shows_its_banner_its_marks_and_what_it_leaves_out', async () => {
  installSet();
  const onTemplates = vi.fn();
  render(<PageWithSets onTemplates={onTemplates} />);
  await canvas();
  expect(screen.queryByRole('note', { name: 'Set' })).toBeNull();
  expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed']);

  await chooseValue(screen.getByRole('combobox', { name: 'Set' }), String(SET));

  const banner = await screen.findByRole('note', { name: 'Set' });
  expect(Array.from(banner.children).map(part => part.textContent)).toEqual([
    'Editing set "2 ext" · Extensions is 2',
    'Only differences from the Original are kept: 1 added · 1 left out · 1 changed on this view',
    'Sets are made in Shooting templates',
  ]);
  await waitFor(() => expect(lineRows()).toEqual([
    'Width · Confirmed · Changed in this set', 'Leg gap · Confirmed · Added in this set', 'Height · Left out of this set',
  ]));
  const ghost = lineRow('Height');
  expect(ghost).toHaveAttribute('data-ghost', 'true');
  expect(within(ghost.closest('li') as HTMLElement).getByRole('button', { name: 'Bring back Height' })).toBeInTheDocument();
  expect(lineRow('Width')).not.toHaveAttribute('data-ghost');
  // What the set leaves out is not drawn.
  expect(drawn()).toEqual(['line:11', 'line:14']);

  fireEvent.click(within(banner).getByRole('button', { name: 'Sets are made in Shooting templates' }));
  expect(onTemplates).toHaveBeenCalledTimes(1);
});

it('va3b_c18b_edits_in_a_set_are_the_sets_commands', async () => {
  installSet();
  // In a set the title is not a rename button (only a view the set added is named here), so the page is awaited by its canvas.
  render(<AssistantProvider><ViewsPage itemType={TYPE} viewId={3} setId={SET} /><Assistant /></AssistantProvider>);
  await canvas();
  await waitFor(() => expect(lineRows()).toHaveLength(3));

  // ↺ brings the left-out line back.
  fireEvent.click(within(lineRow('Height').closest('li') as HTMLElement).getByRole('button', { name: 'Bring back Height' }));
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed · Changed in this set', 'Leg gap · Confirmed · Added in this set', 'Height · Confirmed']));
  expect(vi.mocked(dimensionGuideSetRestore).mock.calls).toEqual([[SET, 'line', HEIGHT_LINE]]);

  // "Delete line" reads "Leave out of this set" in a set.
  await selectLine('Leg gap');
  expect(within(card()).queryByRole('button', { name: 'Delete line' })).toBeNull();
  fireEvent.click(within(card()).getByRole('button', { name: 'Leave out of this set' }));
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed · Changed in this set', 'Height · Confirmed']));
  expect(vi.mocked(dimensionGuideSetLeaveOut).mock.calls).toEqual([[SET, 'line', LEG_GAP_LINE]]);

  await selectLine('Width');
  fireEvent.click(within(within(card()).getByRole('group', { name: 'Drawn' })).getByRole('button', { name: 'Outside' }));
  await waitFor(() => expect(dimensionGuideSetLineSet).toHaveBeenCalledTimes(1));
  expect(dimensionGuideSetLineSet).toHaveBeenCalledWith(SET, 3, 1, { ...SET_WIDTH, placement: 'outside' });
  await waitFor(() => expect(status()).toContain('Saved'));

  // Nothing of the Original was written.
  expect(dimensionGuideLineSet).not.toHaveBeenCalled();
  expect(dimensionGuideLineRemove).not.toHaveBeenCalled();
  expect(viewLineMove).not.toHaveBeenCalled();
});

// ── C19: undo over the page (UD.4, UD.5, MC-VA6) ────────────────────────────────────────────────────────

it('va3b_c19a_undo_writes_a_lines_spec_back', async () => {
  await showViews();
  await canvas();
  await selectLine('Width');
  fireEvent.click(within(card()).getByRole('button', { name: 'Fine placement' }));
  fireEvent.click(within(within(card()).getByRole('group', { name: 'Side' })).getByRole('button', { name: 'Top' }));
  await waitFor(() => expect(status()).toContain('Saved'));
  expect(vi.mocked(dimensionGuideLineSet).mock.calls).toEqual([[3, 1, { ...WIDTH_SPEC, side: 'top' }]]);

  commandZ();

  await waitFor(() => expect(status()).toContain('Undone'));
  expect(vi.mocked(dimensionGuideLineSet).mock.calls).toEqual([[3, 1, { ...WIDTH_SPEC, side: 'top' }], [3, 1, WIDTH_SPEC]]);
  expect(undoButton()).toBeDisabled();
});

it('va3b_c19b_undo_of_a_confirm_gives_the_drawn_line_back', async () => {
  install(world({ drafts: [draft(40)] }));
  await showViews();
  await canvas();
  await selectLine('Pick measurement');
  await chooseValue(within(card()).getByRole('combobox', { name: 'Measures' }), '3');
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Depth · Confirmed']));
  expect(viewDraftConfirm).toHaveBeenCalledWith(40);
  await waitFor(() => expect(undoButton()).toBeEnabled());
  expect(viewDraftAdd).not.toHaveBeenCalled();

  commandZ();

  await waitFor(() => expect(status()).toContain('Undone'));
  // The Mac gave the confirmed line the id 100 (the pretend Mac's next id).
  expect(vi.mocked(dimensionGuideLineRemove).mock.calls).toEqual([[100]]);
  expect(vi.mocked(viewDraftAdd).mock.calls).toEqual([[3, null, { a: { x: 0.2, y: 0.5 }, b: { x: 0.6, y: 0.5 }, kind: 'single', placement: 'outside', side: 'bottom', sum_of: [] }]]);
  expect(vi.mocked(dimensionGuideLineRemove).mock.invocationCallOrder[0]).toBeLessThan(vi.mocked(viewDraftAdd).mock.invocationCallOrder[0]);
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Pick measurement · Could not be placed']));
});

it('va3b_c19c_undo_takes_back_a_free_shot_change_then_the_rename', async () => {
  // Front has a drawing of shot 2 as well: going there costs nothing.
  install(world({ examples: new Map([['3:1', example(3, 1)], ['3:2', example(3, 2)]]) }));
  await showViews();
  fireEvent.click(title());
  const field = screen.getByRole('textbox', { name: 'Name' });
  fireEvent.change(field, { target: { value: 'Front view' } });
  fireEvent.keyDown(field, { key: 'Enter' });
  await waitFor(() => expect(dimensionGuideViewUpdate).toHaveBeenCalledTimes(1));
  await waitFor(() => expect(status()).toContain('Saved'));
  await chooseValue(screen.getByRole('combobox', { name: 'Shot' }), '2');
  await waitFor(() => expect(dimensionGuideViewUpdate).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(status()).toContain('Saved'));

  commandZ();
  await waitFor(() => expect(dimensionGuideViewUpdate).toHaveBeenCalledTimes(3));
  await waitFor(() => expect(status()).toContain('Undone'));
  commandZ();
  await waitFor(() => expect(dimensionGuideViewUpdate).toHaveBeenCalledTimes(4));

  expect(vi.mocked(dimensionGuideViewUpdate).mock.calls).toEqual([
    [3, 'Front view', 1], [3, 'Front view', 2],
    // Undone in reverse order, each with the values before it.
    [3, 'Front view', 1], [3, 'Front', 1],
  ]);
  await waitFor(() => expect(title()).toHaveTextContent(/^Front$/));
  expect(viewExampleMake).not.toHaveBeenCalled();
  await waitFor(() => expect(undoButton()).toBeDisabled());
});

const nav = () => screen.getByRole('navigation', { name: 'Settings sections' });
const slot = () => screen.getByRole('main');
/** Settings opened on Dimensions › Front. */
async function openFront() {
  render(<SettingsPage />);
  await screen.findByRole('navigation', { name: 'Settings sections' });
  fireEvent.click(within(nav()).getByRole('button', { name: 'Dimensions' }));
  fireEvent.click(await within(nav()).findByRole('button', { name: /^Front/ }));
  await waitFor(() => expect(title()).toHaveTextContent('Front'));
}

it('va3b_c19d_another_view_clears_what_can_be_undone', async () => {
  install(world({ guide: guide({ views: [view(3, 'Front', 1), view(4, 'Side', 2)] }) }));
  await openFront();
  fireEvent.click(title());
  const field = screen.getByRole('textbox', { name: 'Name' });
  fireEvent.change(field, { target: { value: 'Front view' } });
  fireEvent.keyDown(field, { key: 'Enter' });
  await waitFor(() => expect(undoButton()).toBeEnabled());

  fireEvent.click(within(nav()).getByRole('button', { name: /^Side/ }));

  await waitFor(() => expect(title()).toHaveTextContent('Side'));
  expect(undoButton()).toBeDisabled();
  commandZ();
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(vi.mocked(dimensionGuideViewUpdate).mock.calls).toEqual([[3, 'Front view', 1]]);
});

// ── C20: the old section is gone; an existing view opens with its lines (VA-D19, OE) ────────────────────

it('va3b_c20a_the_old_section_is_gone_and_a_view_opens_the_views_page', async () => {
  // Vite lists the files a pattern matches: none of the old section's modules is left.
  const old = import.meta.glob(['../DimensionsSection.tsx', '../DimensionLineEditor.tsx', '../GuideSetBar.tsx', '../ShotPicker.tsx']);
  expect(Object.keys(old)).toEqual([]);

  await openFront();

  expect(within(slot()).getByRole('button', { name: 'Front' })).toBe(title());
  expect(await within(slot()).findByRole('img', { name: 'Front example drawing' })).toBeInTheDocument();
  expect(within(slot()).getByRole('complementary', { name: 'Lines' })).toBeInTheDocument();
  expect(within(slot()).getByRole('switch', { name: 'As published' })).toBeInTheDocument();
  // Nothing of the old editor: no list of views with a dimension picker, no line editor.
  expect(within(slot()).queryByRole('group', { name: 'Views' })).toBeNull();
  expect(screen.queryByRole('combobox', { name: 'Add dimension' })).toBeNull();
  expect(document.querySelector('[data-testid^="guide-"]')).toBeNull();
});

it('va3b_c20b_an_existing_view_opens_with_its_lines_on_the_example', async () => {
  // Depth was set up before by two named spots: the example has no place for it (OE (4)).
  const SPOTS = { rule: 'spots', a: { text: 'front edge of the top' }, b: { text: 'back edge of the top' }, side: 'bottom', row: 1, direction: 'straight', flip: false };
  install(world({ guide: guide({ lines: [line(WIDTH_LINE, 3, 1, WIDTH_SPEC), line(HEIGHT_LINE, 3, 2, HEIGHT_SPEC), line(13, 3, 3, SPOTS)] }) }));
  await showViews();
  await canvas();

  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Depth · Place it on the drawing']));
  expect(drawn()).toEqual(['line:11', 'line:12']);
  const ends = (id: string) => {
    const drawnLine = document.querySelector(`.sk-lines g[data-line="${id}"] line.sk-line`) as SVGLineElement;
    return ['x1', 'y1', 'x2', 'y2'].map(name => Number(drawnLine.getAttribute(name)));
  };
  // OE (2)'s ends (normalised) on the 800 × 520 stage.
  const [wx1, wy1, wx2, wy2] = ends('line:11');
  expect([wx1, wx2]).toEqual([0.125 * 800, 0.875 * 800]);
  expect(wy1).toBeCloseTo(0.9 * 520, 6);
  expect(wy2).toBeCloseTo(0.9 * 520, 6);
  const [hx1, hy1, hx2, hy2] = ends('line:12');
  expect([hx1, hx2]).toEqual([0.875 * 800, 0.875 * 800]);
  expect(hy1).toBeCloseTo(0.18 * 520, 6);
  expect(hy2).toBeCloseTo(0.9 * 520, 6);
});
