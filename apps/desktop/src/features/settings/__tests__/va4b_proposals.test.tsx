import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

// VA4b·U1 (plan VA4b_assistant_on_views; book 08E VA-D10, VA-D11, MC-VA2; master_plan_settings.md §4.9, §5 SC, DR,
// UD.5): a drawn line is given to the setup agent, and the card of each of its answers. Rows VA4b·C1–C4, at
// `<ViewsPage itemType="Tables" viewId={3} />` under `<Assistant />` on a pretend 800 × 520 stage, the assistant
// available; the commands are mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`. The assistant's
// answer arrives as it does in the app: the drafts change on the Mac and the window reads them again.

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn() }));
vi.mock('../dimensions/useStageSize', () => ({ useStageSize: () => ({ width: 800, height: 520 }) }));

import { qk, windowClient } from '@/lib/query';
import { viewDraftAdd, viewDraftConfirm, viewDraftUpdate, viewSetupAnswer, viewSetupAsk, viewSetupByHand } from '@/services/viewSetup';
import { chooseValue } from '@/test/select';
import { ON, addButton, canvas, dim, draft, drag, guide, install, lineRow, lineRows, mac, press, showViews, stubStage, undoButton, world } from './va3b_fixture';

const LEG_GAP = { ...dim(5, 'leg_gap'), label: 'Leg gap' };
const SENTENCE = 'Leg gap, between the front left leg and the front right leg, drawn across the opening at mid-height.';
const turns = (...entries: [kind: string, text: string, at: number][]) => JSON.stringify(entries.map(([kind, text, at]) => ({ kind, text, at })));
/** VA4a·C4(a)'s proposal, as the Mac keeps it on the draft. */
const PROPOSED = draft(40, {
  state: 'proposed', dimension_id: 5, kind: 'single', placement: 'across', sentence: SENTENCE, history: turns(['proposal', SENTENCE, 100]),
  a: { x: 0.151, y: 0.7, words: 'front left leg, inner edge' } as never, b: { x: 0.853, y: 0.7, words: 'front right leg, inner edge' } as never,
});
const ASKED = 'Between the front legs or the back legs?';
const question = (text: string, choices: string[]) => JSON.stringify({ text, choices });
const QUESTION = draft(41, { state: 'question', dimension_id: 5, placement: 'across', sentence: ASKED, question: question(ASKED, ['Front legs', 'Back legs']), history: turns(['question', ASKED, 200]) });
const OFFER = "No Floor clearance in this type's measurements. Add the shop field Floor clearance?";
/** Tables with Leg gap among its measurements, the assistant available, and the drafts the assistant answered. */
const setup = (...drafts: ReturnType<typeof draft>[]) => world({ assistant: ON, guide: guide({ dimensions: [...guide().dimensions, LEG_GAP] }), drafts });

beforeEach(() => { install(world({ assistant: ON })); stubStage(); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

const card = () => screen.getByRole('region', { name: 'Assistant' });
const order = (mock: unknown, call = 0) => vi.mocked(mock as ReturnType<typeof vi.fn>).mock.invocationCallOrder[call];
const dotOf = (title: string) => lineRow(title).querySelector('.sk-item-dot');
/** Selects a line from the list: its card opens. */
async function selectLine(title: string) {
  await canvas();
  await waitFor(() => expect(lineRow(title)).toBeTruthy());
  fireEvent.click(lineRow(title));
  return screen.findByRole('region', { name: 'Assistant' });
}
/** The assistant answered on the Mac: the draft changes there and the window is told (as `guide_drafts_changed` does). */
async function answered(id: number, content: Partial<ReturnType<typeof draft>>) {
  Object.assign(mac.drafts.find(entry => entry.id === id)!, content);
  await windowClient().invalidateQueries({ queryKey: qk.viewDrafts(3, null) });
}

// ── C1: a drawn line is asked (VA-D10, SC.1, UD.5) ──────────────────────────────────────────────────────

it('va4b_c1a_a_drawn_line_is_given_to_the_assistant', async () => {
  await showViews();
  // Something to undo, so the paid turn is seen to clear it.
  fireEvent.click(document.querySelector('.sk-page-title') as HTMLElement);
  const name = screen.getByRole('textbox', { name: 'Name' });
  fireEvent.change(name, { target: { value: 'Front view' } });
  fireEvent.keyDown(name, { key: 'Enter' });
  await waitFor(() => expect(undoButton()).toBeEnabled());

  drag(await canvas(), [102, 400], [698, 403]);

  await waitFor(() => expect(viewSetupAsk).toHaveBeenCalledTimes(1));
  expect(viewDraftAdd).toHaveBeenCalledTimes(1);
  // The draft the Mac answered (id 100) is the one asked about.
  expect(viewSetupAsk).toHaveBeenCalledWith(100);
  expect(order(viewDraftAdd)).toBeLessThan(order(viewSetupAsk));
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Line · Assistant is reading the line…']));
  expect(dotOf('Line')).toHaveAttribute('data-dot', 'thinking');
  expect(document.querySelector('[data-line="draft:100"]')).toHaveAttribute('data-state', 'thinking');
  await waitFor(() => expect(undoButton()).toBeDisabled());
  expect(viewDraftConfirm).not.toHaveBeenCalled();
});

it('va4b_c1b_an_armed_line_is_asked_with_its_measurement', async () => {
  await showViews();
  press(addButton());
  fireEvent.click(within(await screen.findByRole('menu')).getByRole('menuitem', { name: 'Depth' }));
  await waitFor(() => expect(addButton()).toHaveTextContent('Drawing Depth… (Esc to cancel)'));

  drag(await canvas(), [102, 400], [698, 403]);

  await waitFor(() => expect(viewSetupAsk).toHaveBeenCalledTimes(1));
  expect(viewDraftAdd).toHaveBeenCalledTimes(1);
  expect(vi.mocked(viewDraftAdd).mock.calls[0][2]).toMatchObject({ dimension_id: 3 });
  expect(viewSetupAsk).toHaveBeenCalledWith(100);
  expect(order(viewDraftAdd)).toBeLessThan(order(viewSetupAsk));
  await waitFor(() => expect(lineRows()).toContain('Depth · Assistant is reading the line…'));
  expect(viewDraftConfirm).not.toHaveBeenCalled();
});

// ── C2: the proposal (VA-D11, KT.5, MC-VA2, DR.4) ───────────────────────────────────────────────────────

it('va4b_c2a_a_proposal_shows_its_sentence_accept_and_every_part', async () => {
  install(setup(PROPOSED));
  await showViews();
  const open = await selectLine('Leg gap');

  expect(within(open).getByText(SENTENCE)).toBeInTheDocument();
  const primary = Array.from(open.querySelectorAll('.sk-primary-button'));
  expect(primary.map(button => button.textContent)).toEqual(['Accept']);
  expect(within(open).getByRole('combobox', { name: 'Measures' })).toHaveTextContent('Leg gap');
  expect(within(open).getByText('front left leg, inner edge and front right leg, inner edge')).toBeInTheDocument();
  expect(within(open).getByText('Drag the dots on the drawing to move an end')).toBeInTheDocument();
  expect(within(within(open).getByRole('group', { name: 'Drawn' })).getByRole('button', { name: 'Across' })).toHaveAttribute('aria-pressed', 'true');
  expect(within(open).getByText('One line')).toBeInTheDocument();
  expect(within(open).getByRole('button', { name: 'Fine placement' })).toBeInTheDocument();
  expect(within(open).getByRole('button', { name: 'Delete line' })).toBeInTheDocument();
  expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Leg gap · Proposal to check']);
});

it('va4b_c2b_accept_confirms_the_proposal', async () => {
  install(setup(PROPOSED));
  await showViews();
  const open = await selectLine('Leg gap');

  fireEvent.click(within(open).getByRole('button', { name: 'Accept' }));

  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Leg gap · Confirmed']));
  expect(viewDraftConfirm).toHaveBeenCalledTimes(1);
  expect(viewDraftConfirm).toHaveBeenCalledWith(40);
});

it('va4b_c2c_a_proposal_changed_by_hand_stays_a_proposal_until_accept', async () => {
  install(setup(PROPOSED));
  await showViews();
  await selectLine('Leg gap');

  fireEvent.click(within(within(card()).getByRole('group', { name: 'Drawn' })).getByRole('button', { name: 'Outside' }));

  await waitFor(() => expect(viewDraftUpdate).toHaveBeenCalledTimes(1));
  expect(viewDraftUpdate).toHaveBeenCalledWith(40, { placement: 'outside' });
  await waitFor(() => expect(within(within(card()).getByRole('group', { name: 'Drawn' })).getByRole('button', { name: 'Outside' })).toHaveAttribute('aria-pressed', 'true'));
  expect(lineRows()).toContain('Leg gap · Proposal to check');
  expect(viewDraftConfirm).not.toHaveBeenCalled();

  fireEvent.click(within(card()).getByRole('button', { name: 'Accept' }));

  await waitFor(() => expect(viewDraftConfirm).toHaveBeenCalledTimes(1));
  expect(viewDraftConfirm).toHaveBeenCalledWith(40);
  expect(order(viewDraftUpdate)).toBeLessThan(order(viewDraftConfirm));
});

// ── C3: the question (VA-D11, SC.4) ─────────────────────────────────────────────────────────────────────

it('va4b_c3a_a_question_shows_its_choices_a_free_answer_and_by_hand', async () => {
  install(setup(QUESTION));
  await showViews();
  const open = await selectLine('Leg gap');

  expect(within(open).getByText(ASKED)).toBeInTheDocument();
  expect(within(open).getByRole('button', { name: 'Front legs' })).toBeInTheDocument();
  expect(within(open).getByRole('button', { name: 'Back legs' })).toBeInTheDocument();
  expect(within(open).getByRole('textbox', { name: 'Or answer in your words, then ↵' })).toBeInTheDocument();
  expect(within(open).getByRole('button', { name: 'Set it by hand instead' })).toBeInTheDocument();
  expect(open.querySelector('.sk-primary-button')).toBeNull();
  expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Leg gap · Waiting for your answer']);
  expect(screen.getAllByTestId('line-question-badge')).toHaveLength(1);
  expect(document.querySelector('[data-line="draft:41"] [data-testid="line-question-badge"]')).toBeInTheDocument();
});

it('va4b_c3b_a_question_is_answered_with_a_choice_in_words_or_by_hand', async () => {
  install(setup(QUESTION));
  await showViews();
  await selectLine('Leg gap');

  fireEvent.click(within(card()).getByRole('button', { name: 'Front legs' }));

  await waitFor(() => expect(viewSetupAnswer).toHaveBeenCalledTimes(1));
  expect(viewSetupAnswer).toHaveBeenCalledWith(41, { choice: 'Front legs' });
  // The assistant reads the answer: nothing to answer meanwhile.
  await waitFor(() => expect(card().querySelector('.sk-card-sentence')).toHaveTextContent('Assistant is reading the line…'));
  expect(within(card()).queryByRole('button', { name: 'Set it by hand instead' })).toBeNull();

  // It asks again.
  const AGAIN = 'At the feet or under the apron?';
  await answered(41, { state: 'question', question: question(AGAIN, ['At the feet', 'Under the apron']) });
  const field = await within(card()).findByRole('textbox', { name: 'Or answer in your words, then ↵' });
  expect(within(card()).getByText(AGAIN)).toBeInTheDocument();
  fireEvent.change(field, { target: { value: 'under the apron' } });
  fireEvent.keyDown(field, { key: 'Enter' });

  await waitFor(() => expect(viewSetupAnswer).toHaveBeenCalledTimes(2));
  expect(vi.mocked(viewSetupAnswer).mock.calls[1]).toEqual([41, { text: 'under the apron' }]);

  // And once more: the owner sets it by hand.
  await answered(41, { state: 'question', question: question(ASKED, ['Front legs', 'Back legs']) });
  fireEvent.click(await within(card()).findByRole('button', { name: 'Set it by hand instead' }));

  await waitFor(() => expect(viewSetupByHand).toHaveBeenCalledTimes(1));
  expect(viewSetupByHand).toHaveBeenCalledWith(41);
  expect(viewSetupAnswer).toHaveBeenCalledTimes(2);
  await waitFor(() => expect(lineRows()).toContain('Leg gap · Could not be placed'));
});

it('va4b_c3c_the_offer_to_add_a_shop_field_is_a_question_without_free_text', async () => {
  install(world({ assistant: ON, drafts: [draft(42, { state: 'question', sentence: OFFER, add_field: 'floor_clearance', question: question(OFFER, ['Add Floor clearance', 'Pick another measurement']), history: turns(['question', OFFER, 300]) })] }));
  await showViews();
  const open = await selectLine('Line');

  expect(within(open).getByText(OFFER)).toBeInTheDocument();
  expect(within(open).getByRole('button', { name: 'Add Floor clearance' })).toBeInTheDocument();
  expect(within(open).getByRole('button', { name: 'Pick another measurement' })).toBeInTheDocument();
  expect(within(open).queryByRole('textbox')).toBeNull();

  fireEvent.click(within(open).getByRole('button', { name: 'Add Floor clearance' }));

  await waitFor(() => expect(viewSetupAnswer).toHaveBeenCalledTimes(1));
  expect(viewSetupAnswer).toHaveBeenCalledWith(42, { choice: 'Add Floor clearance' });
});

// ── C4: can't tell; other lines meanwhile (VA-D11, design interaction 5) ────────────────────────────────

it('va4b_c4a_a_line_the_assistant_cannot_tell_is_picked_by_hand', async () => {
  install(world({ assistant: ON, drafts: [draft(43, { state: 'unplaced', sentence: 'I cannot tell what this line measures.', history: turns(['proposal', 'I cannot tell what this line measures.', 400]) })] }));
  await showViews();
  const open = await selectLine('Pick measurement');

  expect(within(open).getByText("I can't tell what this line measures. Pick the measurement below, then drag the dots onto its two ends.")).toBeInTheDocument();
  expect(document.querySelector('[data-line="draft:43"]')).toHaveAttribute('data-state', 'unplaced');
  expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Pick measurement · Could not be placed']);

  await chooseValue(within(open).getByRole('combobox', { name: 'Measures' }), '3');

  await waitFor(() => expect(viewDraftConfirm).toHaveBeenCalledTimes(1));
  expect(viewDraftUpdate).toHaveBeenCalledTimes(1);
  expect(viewDraftUpdate).toHaveBeenCalledWith(43, { dimension_id: 3 });
  expect(viewDraftConfirm).toHaveBeenCalledWith(43);
  expect(order(viewDraftUpdate)).toBeLessThan(order(viewDraftConfirm));
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Depth · Confirmed']));
});

it('va5a_carried_failed_turn_shows_its_reason', async () => {
  install(world({ assistant: ON, drafts: [draft(44, { state: 'unplaced', reason: 'setup failed: timeout', history: turns(['proposal', 'previous turn', 400]) })] }));
  await showViews();
  const open = await selectLine('Pick measurement');
  expect(within(open).getByText('setup failed: timeout')).toBeInTheDocument();
  expect(within(open).queryByText("I can't tell what this line measures. Pick the measurement below, then drag the dots onto its two ends.")).toBeNull();
});

it('va4b_c4b_another_line_can_be_drawn_while_one_waits', async () => {
  install(setup(QUESTION));
  await showViews();
  await waitFor(() => expect(lineRows()).toContain('Leg gap · Waiting for your answer'));

  drag(await canvas(), [102, 300], [698, 303]);

  await waitFor(() => expect(viewSetupAsk).toHaveBeenCalledTimes(1));
  expect(viewDraftAdd).toHaveBeenCalledTimes(1);
  expect(viewSetupAsk).toHaveBeenCalledWith(100);
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Leg gap · Waiting for your answer', 'Line · Assistant is reading the line…']));
  expect(mac.drafts.find(entry => entry.id === 41)?.state).toBe('question');
  expect(viewSetupAnswer).not.toHaveBeenCalled();
});
