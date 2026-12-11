import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

// VA5b·U1 (plan VA5b_try_on_pieces; book 08E VA-D15, VA-D17, VA-D18; master_plan_settings.md §4.9, §5 TO, AV, UD.5,
// KT.5): "Try on recent pieces" on the Views page. Rows VA5b·C1–C5 and the card's words carried from the VA5a review,
// at `<ViewsPage itemType="Tables" viewId={3} />` under `<Assistant />` on a pretend 800 × 520 stage; the commands
// are mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`.

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn() }));
vi.mock('../dimensions/useStageSize', () => ({ useStageSize: () => ({ width: 800, height: 520 }) }));

import { viewSetupFix, viewTryCandidates, viewTryOn, type TryCandidate } from '@/services/viewSetup';
import { ON, WIDTH_LINE, canvas, dim, draft, guide, install, line, lineRow, lineRows, mac, showViews, stubStage, undoButton, world } from './va3b_fixture';

const LEG_GAP = { ...dim(5, 'leg_gap'), label: 'Leg gap' };
const LEG_LINE = 13;
const LEG_SPEC = { rule: 'example', side: 'bottom', row: 1, direction: 'straight', flip: false, placement: 'across',
  ends: { a: { x: 0.27, y: 0.78, words: 'inner edge of the left leg' }, b: { x: 0.73, y: 0.78, words: 'inner edge of the right leg' } } };
const withLegGap = (assistant = ON) => world({ assistant, guide: guide({ dimensions: [...guide().dimensions, LEG_GAP], lines: [...guide().lines, line(LEG_LINE, 3, 5, LEG_SPEC)] }) });

const piece = (illustration_id: number, sku: string, name: string): TryCandidate => ({ illustration_id, session_id: illustration_id + 100, sku, name, drawing: `/data/illustrations/${sku}.png` });
const PIECES = [piece(71, 'TB-101', 'Oak table'), piece(72, 'TB-102', 'Pine farmhouse table'), piece(73, 'TB-103', '')];
const end = (x: number, y: number) => ({ x, y, words: null });
/** One piece's result as the Mac answers it. */
type Tried = Awaited<ReturnType<typeof viewTryOn>>[number];
const result = (illustration_id: number): Tried => ({
  illustration_id, path: `/data/illustrations/render/try-${illustration_id}.webp`,
  lines: [
    { line_id: LEG_LINE, name: 'Leg gap', a: end(0.3, 0.6), b: end(0.7, 0.6), found: true },
    { line_id: WIDTH_LINE, name: 'Width', a: end(0.1, 0.9), b: end(0.9, 0.9), found: true },
  ],
  crossings: [],
});

beforeEach(() => {
  install(withLegGap());
  stubStage();
  vi.mocked(viewTryCandidates).mockResolvedValue(PIECES);
  vi.mocked(viewTryOn).mockImplementation(async (_view, _set, ids) => ids.map(result));
  // The Mac's answer to a fix: a revision of the line, which the assistant reads.
  vi.mocked(viewSetupFix).mockImplementation(async (viewId, setId, dimensionId) => {
    const asked = draft(mac.next++, { view_id: viewId, set_id: setId, line_id: LEG_LINE, dimension_id: dimensionId, placement: 'across', state: 'thinking',
      history: JSON.stringify([{ kind: 'landed_wrong', text: 'landed wrong at (0.42, 0.61) on TB-102', at: 900 }]) });
    mac.drafts.push(asked);
    return asked;
  });
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

const tryButton = () => screen.getByRole('button', { name: 'Try on recent pieces' });
const backButton = () => screen.getByRole('button', { name: '← Back to the drawing' });
const panel = () => screen.getByRole('region', { name: 'Try on recent pieces' });
const tick = (sku: string) => fireEvent.click(within(panel()).getByRole('checkbox', { name: new RegExp(sku) }));
const cards = () => within(panel()).queryAllByRole('listitem');
const card = (sku: string) => within(panel()).getByRole('listitem', { name: sku });
/** A line on a piece's result, by its name (the click target). */
const onPiece = (sku: string, name: string) => Array.from(card(sku).querySelectorAll('.sk-line-hit')).find(hit => hit.querySelector('title')?.textContent === name) as Element;
const marked = (sku: string) => card(sku).querySelector(`[data-line="${LEG_LINE}"]`)?.getAttribute('data-marked') ?? null;
const WRONG = 'Leg gap landed wrong on Pine farmhouse table';

/** The page with Try on open on its three pieces. */
async function openTryOn() {
  const shown = await showViews();
  await canvas();
  fireEvent.click(tryButton());
  await within(panel()).findByRole('checkbox', { name: /TB-101/ });
  return shown;
}
/** TB-101 and TB-102 tried. */
async function tried() {
  const shown = await openTryOn();
  tick('TB-101');
  tick('TB-102');
  fireEvent.click(within(panel()).getByRole('button', { name: 'Try on 2 drawings' }));
  await waitFor(() => expect(cards()).toHaveLength(2));
  return shown;
}
/** Leg gap on TB-102's result clicked at (0.42, 0.61) of the drawing. */
const clickLegGap = () => fireEvent.click(onPiece('TB-102', 'Leg gap'), { clientX: 336, clientY: 317.2 });

// ── C1: opening Try on (VA-D15, TO.1) ───────────────────────────────────────────────────────────────────

it('va5b_c1a_try_on_opens_on_the_pick_of_recent_pieces', async () => {
  await showViews();
  await canvas();

  fireEvent.click(tryButton());

  expect(backButton()).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Try on recent pieces' })).toBeNull();
  expect(screen.queryByTestId('view-canvas')).toBeNull();
  await within(panel()).findByRole('checkbox', { name: /TB-101/ });
  const picks = within(panel()).getAllByRole('checkbox');
  expect(picks.map(pick => pick.closest('label')?.querySelector('.sk-try-piece-sku')?.textContent)).toEqual(['TB-101', 'TB-102', 'TB-103']);
  expect(picks.map(pick => pick.closest('label')?.querySelector('.sk-try-piece-name')?.textContent ?? null)).toEqual(['Oak table', 'Pine farmhouse table', null]);
  expect(picks.every(pick => !(pick as HTMLInputElement).checked)).toBe(true);
  expect(within(panel()).getByRole('button', { name: 'Try on 0 drawings' })).toBeDisabled();
  expect(within(panel()).getByText('Uses the assistant · about ½¢ per drawing')).toBeInTheDocument();
  expect(viewTryCandidates).toHaveBeenCalledWith(3, null);
});

it('va5b_c1b_no_recent_piece_says_so_and_offers_no_run', async () => {
  vi.mocked(viewTryCandidates).mockResolvedValue([]);
  await showViews();
  await canvas();

  fireEvent.click(tryButton());

  expect(await within(panel()).findByText('No recent piece of this type has a drawing from this shot yet.')).toBeInTheDocument();
  expect(panel().querySelector('.sk-primary-button')).toBeNull();
  expect(within(panel()).queryByRole('checkbox')).toBeNull();
});

// ── C2: the paid run (TO.2, KT.5) ───────────────────────────────────────────────────────────────────────

it('va5b_c2a_the_run_tries_the_ticked_drawings_once_and_shows_a_result_each', async () => {
  await openTryOn();
  tick('TB-101');
  tick('TB-102');

  fireEvent.click(within(panel()).getByRole('button', { name: 'Try on 2 drawings' }));

  await waitFor(() => expect(cards()).toHaveLength(2));
  expect(viewTryOn).toHaveBeenCalledTimes(1);
  expect(viewTryOn).toHaveBeenCalledWith(3, null, [71, 72]);
  expect(panel().querySelectorAll('.sk-primary-button')).toHaveLength(1);
  expect(cards().map(entry => entry.getAttribute('aria-label'))).toEqual(['TB-101', 'TB-102']);
  // Each result is the piece's drawing with the lines where they landed…
  expect(cards().map(entry => entry.querySelector('img')?.getAttribute('src'))).toEqual(['asset:///data/illustrations/TB-101.png', 'asset:///data/illustrations/TB-102.png']);
  expect(onPiece('TB-101', 'Leg gap')).toBeInTheDocument();
  expect(onPiece('TB-101', 'Width')).toBeInTheDocument();
  // …and, "As published", the render the Mac made of it.
  fireEvent.click(within(panel()).getByRole('switch', { name: 'As published' }));
  expect(cards().map(entry => entry.querySelector('img')?.getAttribute('src'))).toEqual(['asset:///data/illustrations/render/try-71.webp', 'asset:///data/illustrations/render/try-72.webp']);
});

// ── C3: marks (VA-D15, TO.3) ────────────────────────────────────────────────────────────────────────────

it('va5b_c3a_a_click_marks_a_line_as_landed_wrong_and_a_second_click_takes_it_back', async () => {
  await tried();

  clickLegGap();

  expect(marked('TB-102')).toBe('true');
  expect(marked('TB-101')).toBeNull();
  const row = within(panel()).getByText(WRONG).parentElement as HTMLElement;
  expect(within(row).getByRole('button', { name: 'Fix on the example' })).toBeInTheDocument();

  clickLegGap();

  expect(marked('TB-102')).toBeNull();
  expect(within(panel()).queryByText(WRONG)).toBeNull();
  expect(within(panel()).queryByRole('button', { name: 'Fix on the example' })).toBeNull();
});

it('va5b_c3b_results_and_marks_stay_while_the_page_is_open_and_go_when_it_is_left', async () => {
  const shown = await tried();
  clickLegGap();

  fireEvent.click(backButton());
  await canvas();
  expect(screen.queryByRole('region', { name: 'Try on recent pieces' })).toBeNull();
  fireEvent.click(tryButton());

  expect(cards()).toHaveLength(2);
  expect(marked('TB-102')).toBe('true');
  expect(within(panel()).getByText(WRONG)).toBeInTheDocument();
  expect(within(panel()).getByRole('button', { name: 'Try on 2 drawings' })).toBeEnabled();

  // The page is left and opened again.
  shown.unmount();
  await openTryOn();
  expect(cards()).toHaveLength(0);
  expect(within(panel()).queryByText(WRONG)).toBeNull();
  expect(within(panel()).getByRole('button', { name: 'Try on 0 drawings' })).toBeDisabled();
  expect(viewTryOn).toHaveBeenCalledTimes(1);
});

// ── C4: fix on the example (VA-D15, SC.5, UD.5) ─────────────────────────────────────────────────────────

it('va5b_c4a_fix_on_the_example_goes_back_to_the_line_and_tells_the_assistant_where_it_landed', async () => {
  await tried();
  clickLegGap();
  // A change that can be undone, made after the run (the run itself cleared the history).
  fireEvent.click(backButton());
  await canvas();
  fireEvent.click(lineRow('Height'));
  fireEvent.keyDown(document.body, { key: 'Backspace' });
  await waitFor(() => expect(undoButton()).toBeEnabled());
  fireEvent.keyDown(document.body, { key: 'Escape' });
  fireEvent.click(tryButton());

  fireEvent.click(within(panel()).getByRole('button', { name: 'Fix on the example' }));

  await canvas();
  await waitFor(() => expect(viewSetupFix).toHaveBeenCalledTimes(1));
  expect(viewSetupFix).toHaveBeenCalledWith(3, null, 5, 72, { x: 0.42, y: 0.61 });
  await waitFor(() => expect(lineRows()).toContain('Leg gap · Assistant is reading the line…'));
  const selected = Array.from(document.querySelectorAll('.sk-views-side .sk-item-row[aria-current="true"]')).map(row => row.querySelector('.sk-item-title')?.textContent);
  expect(selected).toEqual(['Leg gap']);
  await waitFor(() => expect(undoButton()).toBeDisabled());
});

// ── C5: the assistant is off, a refused run, Esc (VA-D17, AV, VA-D18) ───────────────────────────────────

it('va5b_c5a_off_try_on_is_disabled_and_its_title_says_why', async () => {
  install(withLegGap({ available: false, reason: 'no_key' }));
  await showViews();
  await canvas();

  await waitFor(() => expect(tryButton()).toBeDisabled());
  expect(tryButton()).toHaveAttribute('title', 'Assistant is off · no OpenAI key in Settings → Research');
});

it('va5b_c5b_a_refused_run_says_why_keeps_the_ticks_and_shows_no_result', async () => {
  // The command's refusal as the window gets it (`invalid_value: <AV's reason>`).
  vi.mocked(viewTryOn).mockRejectedValue(new Error('invalid_value: day_limit'));
  await openTryOn();
  tick('TB-101');
  tick('TB-102');

  fireEvent.click(within(panel()).getByRole('button', { name: 'Try on 2 drawings' }));

  expect(await within(panel()).findByText("Assistant is off · today's spending limit is reached")).toBeInTheDocument();
  expect(within(panel()).getAllByRole('checkbox').map(pick => (pick as HTMLInputElement).checked)).toEqual([true, true, false]);
  expect(cards()).toHaveLength(0);
  expect(within(panel()).queryByText(/day_limit/)).toBeNull();
});

it('va5b_c5c_escape_returns_to_the_drawing', async () => {
  await openTryOn();

  fireEvent.keyDown(document.body, { key: 'Escape' });

  expect(await canvas()).toBeInTheDocument();
  expect(screen.queryByRole('region', { name: 'Try on recent pieces' })).toBeNull();
  expect(tryButton()).toBeInTheDocument();
});

// ── Carried from the VA5a review, item 1: the card's words for a line the assistant could not read (AV) ──

it.each([
  ['no_key', 'no OpenAI key in Settings → Research'],
  ['day_limit', "today's spending limit is reached"],
  ['offline', "you're offline"],
  ['no_research', 'research is not set up'],
])('va5b_carried_1_the_card_says_%s_in_words_never_the_code', async (code, words) => {
  install(world({ assistant: ON, drafts: [draft(40, { state: 'unplaced', reason: code })] }));
  await showViews();
  await canvas();
  await waitFor(() => expect(lineRows()).toContain('Pick measurement · Could not be placed'));

  fireEvent.click(lineRow('Pick measurement'));

  const open = await screen.findByRole('region', { name: 'Assistant' });
  expect(within(open).getByText(`Assistant is off · ${words}. Pick what this line measures, then drag the dots onto its two ends on the piece.`)).toBeInTheDocument();
  expect(within(open).queryByText(code)).toBeNull();
});
