import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { GuideSetView } from '@/services/dimensionGuide';

// CR39·U3 (plan CR39_beside_the_part; changelog E23; book 08D §23 rule 3; master_plan_corrections.md §5 BE10, §6 v25):
// the line card's third Side option "Beside the part", its hint and what it sends. Rows CR39·C11–C12, at
// `<ViewsPage itemType="Tables" viewId={3} />` under `<Assistant />`; the commands are mocked at
// `services/dimensionGuide.ts` and `services/viewSetup.ts` (`va3b_fixture.tsx`'s pretend Mac).

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn() }));
vi.mock('../dimensions/useStageSize', () => ({ useStageSize: () => ({ width: 800, height: 520 }) }));

import { Assistant, AssistantProvider } from '@/components/settings-kit';
import { dimensionGuideLineSet, dimensionGuideSetLineSet } from '@/services/dimensionGuide';
import { viewDraftUpdate } from '@/services/viewSetup';
import { ViewsPage } from '../dimensions/ViewsPage';
import { HEIGHT_SPEC, ON, PLACED, TYPE, WIDTH_SPEC, canvas, draft, example, guide, install, line, lineRow, showViews, stubStage, view, world } from './va3b_fixture';

beforeEach(() => { install(); stubStage(); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

const card = () => screen.getByRole('region', { name: 'Assistant' });
const openFine = () => fireEvent.click(within(card()).getByRole('button', { name: 'Fine placement' }));
const side = () => within(card()).getByRole('group', { name: 'Side' });
const options = () => within(side()).getAllByRole('button').map(button => button.textContent);
const pressed = () => within(side()).getAllByRole('button').filter(button => button.getAttribute('aria-pressed') === 'true').map(button => button.textContent);
const choose = (name: string) => fireEvent.click(within(side()).getByRole('button', { name }));
const hint = (fallback: string) => `Stands beside the part it measures on each piece; otherwise ${fallback}.`;
const hints = () => Array.from(card().querySelectorAll('.sk-card-hint')).map(node => node.textContent);
/** The page with a line selected from the list and its Fine placement opened. */
async function selectLine(title: string) {
  await canvas();
  await waitFor(() => expect(lineRow(title)).toBeTruthy());
  fireEvent.click(lineRow(title));
  await screen.findByRole('region', { name: 'Assistant' });
  openFine();
}
const end = (x: number, y: number) => ({ x, y, words: null });
/** Depth drawn up-down by hand (an `example` line: its Drawn control is free). */
const UP_DOWN = { a: end(0.5, 0.2), b: end(0.5, 0.8) };

// ── C11: the confirmed line's Side (BE10 (a)–(c)) ──────────────────────────────────────────────────────────

it('cr39_c11a_an_up_down_outside_line_offers_beside_the_part', async () => {
  await showViews();
  await selectLine('Height');

  expect(options()).toEqual(['Left', 'Right', 'Beside the part']);
  expect(pressed()).toEqual(['Right']);
  expect(hints()).not.toContain(hint('right'));
});

it('cr39_c11b_choosing_beside_keeps_side_and_row_and_shows_the_hint', async () => {
  await showViews();
  await selectLine('Height');

  choose('Beside the part');

  await waitFor(() => expect(pressed()).toEqual(['Beside the part']));
  expect(vi.mocked(dimensionGuideLineSet).mock.calls).toEqual([[3, 2, { ...HEIGHT_SPEC, beside: true }]]);
  expect(vi.mocked(dimensionGuideLineSet).mock.calls[0][2]).toMatchObject({ side: 'right', row: 0, beside: true });
  expect(within(card()).getByText(hint('right'))).toBeInTheDocument();
});

it('cr39_c11c_a_fixed_side_drops_beside_and_takes_the_first_free_row', async () => {
  const LEFT = { rule: 'example', side: 'left', row: 0, direction: 'straight', flip: false, ends: { a: end(0.1, 0.2), b: end(0.1, 0.8) } };
  install(world({ guide: guide({ lines: [line(11, 3, 1, WIDTH_SPEC), line(12, 3, 2, { ...HEIGHT_SPEC, number_side: 'left', beside: true }), line(13, 3, 3, LEFT)] }) }));
  await showViews();
  await selectLine('Height');
  expect(pressed()).toEqual(['Beside the part']);

  choose('Left');

  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  const sent = vi.mocked(dimensionGuideLineSet).mock.calls[0];
  expect(sent).toEqual([3, 2, { ...HEIGHT_SPEC, side: 'left', row: 1 }]);
  expect(sent[2]).not.toHaveProperty('beside');
  expect(sent[2]).not.toHaveProperty('number_side');
});

it('cr39_c11d_a_width_offers_top_bottom_beside_and_across_or_aligned_lines_do_not', async () => {
  const ACROSS = { rule: 'example', side: 'bottom', row: 0, direction: 'straight', flip: false, placement: 'across', ends: { a: end(0.2, 0.5), b: end(0.8, 0.5) } };
  const ALIGNED = { rule: 'spots', side: 'right', row: 0, direction: 'aligned', flip: false, ends: { a: end(0.3, 0.2), b: end(0.35, 0.8) } };
  install(world({ guide: guide({ lines: [line(11, 3, 1, WIDTH_SPEC), line(12, 3, 2, ACROSS), line(13, 3, 3, ALIGNED)] }) }));
  await showViews();

  await selectLine('Width');
  expect(options()).toEqual(['Top', 'Bottom', 'Beside the part']);
  choose('Beside the part');
  await waitFor(() => expect(pressed()).toEqual(['Beside the part']));
  expect(within(card()).getByText(hint('bottom'))).toBeInTheDocument();

  await selectLine('Height');
  expect(within(card()).queryByRole('group', { name: 'Side' })).toBeNull();

  await selectLine('Depth');
  expect(options()).toEqual(['Left', 'Right']);
});

// ── C12: proposals, drafts, sets and Across (BE10 (a)–(b), (d)–(f)) ──────────────────────────────────────────

it('cr39_c12a_a_proposal_shows_beside_and_a_fixed_side_clears_it', async () => {
  install(world({ assistant: ON, drafts: [draft(40, { state: 'proposed', dimension_id: 3, side: 'right', beside: true, sentence: 'Depth, beside the cabinet on each piece.', ...UP_DOWN })] }));
  await showViews();
  await selectLine('Depth');

  expect(pressed()).toEqual(['Beside the part']);
  expect(within(card()).getByText(hint('right'))).toBeInTheDocument();

  choose('Left');

  await waitFor(() => expect(viewDraftUpdate).toHaveBeenCalledTimes(1));
  expect(viewDraftUpdate).toHaveBeenCalledWith(40, { side: 'left', beside: false });
});

it('cr39_c12b_choosing_beside_on_a_draft_patches_it', async () => {
  install(world({ assistant: ON, drafts: [draft(40, { state: 'proposed', dimension_id: 3, side: 'right', beside: false, sentence: 'Depth.', ...UP_DOWN })] }));
  await showViews();
  await selectLine('Depth');
  expect(pressed()).toEqual(['Right']);

  choose('Beside the part');

  await waitFor(() => expect(viewDraftUpdate).toHaveBeenCalledTimes(1));
  expect(viewDraftUpdate).toHaveBeenCalledWith(40, { beside: true });
});

it('cr39_c12c_in_a_set_beside_is_the_sets_line_change', async () => {
  const extended = view(6, 'Extended', 2);
  const set: GuideSetView = {
    set_id: 7, set_name: '2 ext',
    guide: guide({ views: [view(3, 'Front', 1), extended], lines: [line(11, 3, 1, WIDTH_SPEC), line(12, 3, 2, HEIGHT_SPEC), line(21, 6, 1, WIDTH_SPEC)] }),
    marks: [{ entity: 'view', id: 6, mark: 'added' }],
    left_out: guide({ dimensions: [], views: [], lines: [] }),
  };
  install(world({ set, examples: new Map([['3:1', example(3, 1)], ['6:2', example(6, 2)]]), placed: PLACED }));
  render(<AssistantProvider><ViewsPage itemType={TYPE} viewId={6} setId={7} /><Assistant /></AssistantProvider>);
  await selectLine('Width');

  choose('Beside the part');

  await waitFor(() => expect(dimensionGuideSetLineSet).toHaveBeenCalledTimes(1));
  expect(dimensionGuideSetLineSet).toHaveBeenCalledWith(7, 6, 1, { ...WIDTH_SPEC, beside: true });
  expect(dimensionGuideLineSet).not.toHaveBeenCalled();
});

it('cr39_c12d_across_clears_beside', async () => {
  const BESIDE = { rule: 'example', side: 'right', row: 0, direction: 'straight', flip: false, beside: true, ends: UP_DOWN };
  install(world({ guide: guide({ lines: [line(11, 3, 1, WIDTH_SPEC), line(12, 3, 2, HEIGHT_SPEC), line(13, 3, 3, BESIDE)] }) }));
  await showViews();
  await selectLine('Depth');

  fireEvent.click(within(within(card()).getByRole('group', { name: 'Drawn' })).getByRole('button', { name: 'Across' }));

  await waitFor(() => expect(dimensionGuideLineSet).toHaveBeenCalledTimes(1));
  const sent = vi.mocked(dimensionGuideLineSet).mock.calls[0];
  expect(sent).toEqual([3, 3, { rule: 'example', side: 'right', row: 0, direction: 'straight', flip: false, ends: UP_DOWN, placement: 'across' }]);
  expect(sent[2]).not.toHaveProperty('beside');
});
