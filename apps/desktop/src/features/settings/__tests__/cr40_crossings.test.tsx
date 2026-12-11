import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

// CR40·U2 (plan CR40_cut_at_crossings; changelog E24; book 08D §24 rule 3; master_plan_corrections.md §5 XG9, §6 v26):
// Settings says which lines cross, on the example drawing and over the pieces Try on tried. Rows CR40·C8–C9, at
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

import { viewExampleCrossings, viewTryCandidates, viewTryOn, type TryCandidate } from '@/services/viewSetup';
import { ON, WIDTH_LINE, canvas, install, lineRow, showViews, stubStage, world } from './va3b_fixture';

const SHELF_LINE = 12;
const LEG_LINE = 13;
const IDS: Record<string, number> = { Width: WIDTH_LINE, 'Shelf height': SHELF_LINE, 'Leg gap': LEG_LINE };
/** A pair as the Mac sends it (ids follow the names). */
type Crossing = Awaited<ReturnType<typeof viewExampleCrossings>>[number];
const pair = (side: string | null, first = 'Width', second = 'Shelf height'): Crossing => ({
  first: IDS[first], second: IDS[second], first_name: first, second_name: second, side,
});
const NOTE = 'Lines that cross';
const note = () => screen.queryByRole('note', { name: NOTE });
const paragraphs = () => Array.from(note()?.querySelectorAll('p') ?? []).map(p => p.textContent);

beforeEach(() => { install(world({ assistant: ON })); stubStage(); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

/** The Views page on Front with its ready example, the Mac answering `crossings` for its example drawing. */
async function shown(crossings: Crossing[]) {
  vi.mocked(viewExampleCrossings).mockResolvedValue(crossings);
  const page = await showViews();
  await canvas();
  return page;
}

// ── C8: the note on the example drawing (XG9 (a)) ─────────────────────────────────────────────────────────

it('cr40_c8a_the_note_on_the_example', async () => {
  await shown([pair('top')]);
  await waitFor(() => expect(note()).toBeInTheDocument());
  expect(paragraphs()).toEqual(['Width and Shelf height cross on the example drawing. Put Width on top?']);
  expect(viewExampleCrossings).toHaveBeenCalledWith(3, null);
});

it('cr40_c8b_the_words_for_each_side_and_none', async () => {
  const cases: [string | null, string][] = [
    ['bottom', 'Width and Shelf height cross on the example drawing. Put Width at the bottom?'],
    ['left', 'Width and Shelf height cross on the example drawing. Put Width on the left?'],
    ['right', 'Width and Shelf height cross on the example drawing. Put Width on the right?'],
    [null, 'Width and Shelf height cross on the example drawing. Try Width on another side or row?'],
  ];
  for (const [side, words] of cases) {
    install(world({ assistant: ON }));
    const page = await shown([pair(side)]);
    await waitFor(() => expect(note()).toBeInTheDocument());
    expect(paragraphs()).toEqual([words]);
    page.unmount();
    cleanup();
  }
});

it('cr40_c8c_no_note_without_a_crossing_or_an_example', async () => {
  await shown([]);
  await waitFor(() => expect(viewExampleCrossings).toHaveBeenCalled());
  expect(note()).toBeNull();
  cleanup();

  install(world({ assistant: ON, examples: new Map() }));
  vi.mocked(viewExampleCrossings).mockResolvedValue([pair('top')]);
  await showViews();
  await screen.findByRole('button', { name: 'Front' });
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(note()).toBeNull();
});

it('cr40_c8d_several_pairs_in_order', async () => {
  await shown([pair('top'), pair(null, 'Leg gap', 'Width')]);
  await waitFor(() => expect(note()).toBeInTheDocument());
  expect(paragraphs()).toEqual([
    'Width and Shelf height cross on the example drawing. Put Width on top?',
    'Leg gap and Width cross on the example drawing. Try Leg gap on another side or row?',
  ]);
});

it('cr40_c8e_the_note_follows_the_lines', async () => {
  await shown([pair('top')]);
  await waitFor(() => expect(note()).toBeInTheDocument());
  vi.mocked(viewExampleCrossings).mockResolvedValue([]);
  // The owner puts Width on top in its card (book rule 2: the owner moves the line).
  fireEvent.click(lineRow('Width'));
  const card = await screen.findByRole('region', { name: 'Assistant' });
  fireEvent.click(within(card).getByRole('button', { name: 'Fine placement' }));
  fireEvent.click(within(within(card).getByRole('group', { name: 'Side' })).getByRole('button', { name: 'Top' }));
  await waitFor(() => expect(note()).toBeNull());
});

// ── C9: Try on counts the pieces (XG9 (b)–(c)) ────────────────────────────────────────────────────────────

const piece = (illustration_id: number): TryCandidate => ({ illustration_id, session_id: illustration_id + 100, sku: `TB-${illustration_id}`, name: `Table ${illustration_id}`, drawing: `/data/illustrations/TB-${illustration_id}.png` });
const end = (x: number, y: number) => ({ x, y, words: null });

/** Try on on `answers.length` pieces, the Mac answering each piece's crossings in turn. */
async function triedWith(answers: Crossing[][]) {
  const pieces = answers.map((_, index) => piece(80 + index));
  vi.mocked(viewTryCandidates).mockResolvedValue(pieces);
  vi.mocked(viewTryOn).mockImplementation(async (_view, _set, ids) => ids.map(id => ({
    illustration_id: id, path: `/data/illustrations/render/try-${id}.webp`,
    lines: [{ line_id: WIDTH_LINE, name: 'Width', a: end(0.1, 0.9), b: end(0.9, 0.9), found: true }],
    crossings: answers[id - 80],
  })));
  await shown([]);
  fireEvent.click(screen.getByRole('button', { name: 'Try on recent pieces' }));
  const panel = screen.getByRole('region', { name: 'Try on recent pieces' });
  await within(panel).findByRole('checkbox', { name: /TB-80/ });
  for (const p of pieces) fireEvent.click(within(panel).getByRole('checkbox', { name: new RegExp(p.sku) }));
  fireEvent.click(within(panel).getByRole('button', { name: `Try on ${pieces.length} drawing${pieces.length === 1 ? '' : 's'}` }));
  await waitFor(() => expect(within(panel).queryAllByRole('listitem')).toHaveLength(pieces.length));
}

it('cr40_c9a_try_on_counts_the_pieces', async () => {
  await triedWith([[pair('top')], [pair('top')], [pair('top')], [pair('top')], []]);
  expect(paragraphs()).toEqual(['Width and Shelf height cross on 4 of 5 pieces. Put Width on top?']);
});

it('cr40_c9b_a_side_only_when_every_piece_agrees', async () => {
  await triedWith([[pair('top')], [pair('top')], [pair(null)]]);
  expect(paragraphs()).toEqual(['Width and Shelf height cross on 3 of 3 pieces. Try Width on another side or row?']);
});

it('cr40_c9c_the_same_pair_either_way_round', async () => {
  await triedWith([[pair('top')], [pair('top')], [pair('left', 'Shelf height', 'Width')]]);
  expect(paragraphs()).toEqual(['Width and Shelf height cross on 3 of 3 pieces. Try Width on another side or row?']);
});

it('cr40_c9d_one_piece', async () => {
  await triedWith([[pair('top')]]);
  expect(paragraphs()).toEqual(['Width and Shelf height cross on 1 of 1 piece. Put Width on top?']);
});

it('cr40_c9e_none_and_the_order_of_several', async () => {
  await triedWith([[], [], []]);
  expect(note()).toBeNull();
  cleanup();

  install(world({ assistant: ON }));
  stubStage();
  await triedWith([[pair('top')], [pair('top'), pair(null, 'Leg gap', 'Width')], [pair(null, 'Leg gap', 'Width')]]);
  expect(paragraphs()).toEqual([
    'Width and Shelf height cross on 2 of 3 pieces. Put Width on top?',
    'Leg gap and Width cross on 2 of 3 pieces. Try Leg gap on another side or row?',
  ]);
});
