import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

// VA4b·U2 (plan VA4b_assistant_on_views; book 08E VA-D4, VA-D17, MC-VA5; master_plan_settings.md §4.6, §4.9, §5 AS,
// AV): what waits for the owner in the Assistant's badge and pill, the page with the assistant off, and answers that
// arrive by themselves. Rows VA4b·C5–C7, at `<ViewsPage itemType="Tables" viewId={3} />` under `<Assistant />` on a
// pretend 800 × 520 stage; the commands are mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`.

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn() }));
vi.mock('../dimensions/useStageSize', () => ({ useStageSize: () => ({ width: 800, height: 520 }) }));

import { qk, windowClient } from '@/lib/query';
import { viewDraftAdd, viewDraftConfirm, viewSetupAsk } from '@/services/viewSetup';
import { HEIGHT_LINE, HEIGHT_SPEC, ON, canvas, dim, draft, drag, guide, install, line, lineRow, lineRows, mac, showViews, stubStage, world } from './va3b_fixture';

const LEG_GAP = { ...dim(5, 'leg_gap'), label: 'Leg gap' };
const turns = (...entries: [kind: string, text: string, at: number][]) => JSON.stringify(entries.map(([kind, text, at]) => ({ kind, text, at })));
const WIDTH_SENTENCE = 'Width, between the outer edges of the top.';
const ASKED = 'Between the front legs or the back legs?';
/** The assistant answered two lines: Width with a proposal (at 100), then Leg gap with a question (at 200). */
const WIDTH = draft(40, { state: 'proposed', dimension_id: 1, sentence: WIDTH_SENTENCE, history: turns(['proposal', WIDTH_SENTENCE, 100]), a: { x: 0.125, y: 0.2, words: null }, b: { x: 0.875, y: 0.2, words: null } });
const GAP = draft(41, { state: 'question', dimension_id: 5, placement: 'across', sentence: ASKED, question: JSON.stringify({ text: ASKED, choices: ['Front legs', 'Back legs'] }), history: turns(['question', ASKED, 200]) });
const waiting = () => world({ assistant: ON, guide: guide({ dimensions: [...guide().dimensions, LEG_GAP], lines: [line(HEIGHT_LINE, 3, 2, HEIGHT_SPEC)] }), drafts: [WIDTH, GAP] });
const offline = (reason: string) => world({ assistant: { available: false, reason } });

beforeEach(() => { install(world({ assistant: ON })); stubStage(); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

const circle = () => screen.getByRole('button', { name: /^Assistant/ });
const badge = () => document.querySelector('.sk-assistant-badge')?.textContent ?? null;
const pill = () => document.querySelector('.sk-assistant-pill') as HTMLElement | null;
const card = () => screen.queryByRole('region', { name: 'Assistant' });
const hint = () => document.querySelector('.sk-canvas-hint')?.textContent ?? null;

// ── C5: what waits (AS.3, AS.5, VA-D4, MC-VA5) ──────────────────────────────────────────────────────────

it('va4b_c5a_answers_that_wait_raise_the_badge_and_the_pill_and_open_nothing', async () => {
  install(waiting());
  await showViews();

  await waitFor(() => expect(badge()).toBe('2'));
  expect(pill()).toHaveTextContent('Leg gap · needs your answer');
  expect(card()).toBeNull();
});

it('va4b_c5b_the_pill_opens_the_card_on_its_line_and_selects_it', async () => {
  install(waiting());
  await showViews();
  await canvas();
  await waitFor(() => expect(pill()).toHaveTextContent('Leg gap · needs your answer'));

  fireEvent.click(pill()!);

  const open = await screen.findByRole('region', { name: 'Assistant' });
  expect(within(open).getByText(ASKED)).toBeInTheDocument();
  expect(within(open).getByRole('button', { name: 'Front legs' })).toBeInTheDocument();
  expect(lineRow('Leg gap')).toHaveAttribute('aria-current', 'true');
  expect(lineRow('Width')).not.toHaveAttribute('aria-current');
  const drawn = document.querySelector('[data-line="draft:41"]') as Element;
  expect(drawn).toHaveAttribute('data-selected', 'true');
  expect(drawn.querySelectorAll('[data-handle]')).toHaveLength(2);
});

it('va4b_c5c_an_accepted_proposal_leaves_the_badge', async () => {
  install(waiting());
  await showViews();
  await canvas();
  await waitFor(() => expect(badge()).toBe('2'));

  fireEvent.click(lineRow('Width'));
  fireEvent.click(within(await screen.findByRole('region', { name: 'Assistant' })).getByRole('button', { name: 'Accept' }));
  await waitFor(() => expect(lineRows()).toContain('Width · Confirmed'));
  expect(viewDraftConfirm).toHaveBeenCalledWith(40);
  fireEvent.click(within(card()!).getByRole('button', { name: 'Minimise' }));

  await waitFor(() => expect(badge()).toBe('1'));
  expect(pill()).toHaveTextContent('Leg gap · needs your answer');
});

// ── C6: the assistant is off (VA-D17, AV) ───────────────────────────────────────────────────────────────

it('va4b_c6a_off_a_drawn_line_is_set_up_by_hand_and_the_page_says_why', async () => {
  install(offline('offline'));
  await showViews();
  await waitFor(() => expect(hint()).toBe("Assistant is off · you're offline. Draw a line, then pick what it measures."));
  expect(circle()).toHaveAttribute('data-unavailable', 'true');

  drag(await canvas(), [102, 400], [698, 403]);

  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Pick measurement · Could not be placed']));
  expect(viewDraftAdd).toHaveBeenCalledTimes(1);
  expect(viewSetupAsk).not.toHaveBeenCalled();
});

it('va4b_c6b_off_the_card_says_why_and_the_paid_button_is_disabled', async () => {
  install(offline('offline'));
  await showViews();
  await canvas();
  await waitFor(() => expect(circle()).toHaveAttribute('data-unavailable', 'true'));

  fireEvent.click(circle());

  expect(within(card()!).getByText("Assistant is off · you're offline. Everything still works by hand.")).toBeInTheDocument();
  const redraw = screen.getByRole('button', { name: 'Redraw example · about 3¢' });
  expect(redraw).toBeDisabled();
  expect(redraw).toHaveAttribute('title', "Assistant is off · you're offline");
});

it.each([
  ['no_key', 'no OpenAI key in Settings → Research'],
  ['day_limit', "today's spending limit is reached"],
  ['no_research', 'research is not set up'],
])('va4b_c6c_the_hint_words_the_reason_%s', async (reason, words) => {
  install(offline(reason));
  await showViews();
  await waitFor(() => expect(hint()).toBe(`Assistant is off · ${words}. Draw a line, then pick what it measures.`));
});

// ── C7: answers arrive by themselves (§4.6 bridge, VA-D4) ───────────────────────────────────────────────

it('va4b_c7a_an_answer_shows_in_the_open_card_with_no_click', async () => {
  install(world({ assistant: ON, guide: guide({ dimensions: [...guide().dimensions, LEG_GAP] }), drafts: [draft(41, { state: 'thinking', dimension_id: 5 })] }));
  await showViews();
  await canvas();
  await waitFor(() => expect(lineRows()).toContain('Leg gap · Assistant is reading the line…'));
  fireEvent.click(lineRow('Leg gap'));
  const open = await screen.findByRole('region', { name: 'Assistant' });
  expect(within(open).queryByRole('button', { name: 'Accept' })).toBeNull();

  // The Mac's answer: the draft is a proposal, and the window is told its drafts changed (the bridge does this).
  const SENTENCE = 'Leg gap, between the front left leg and the front right leg, drawn across the opening at mid-height.';
  Object.assign(mac.drafts[0], { state: 'proposed', placement: 'across', sentence: SENTENCE, history: turns(['proposal', SENTENCE, 500]) });
  await windowClient().invalidateQueries({ queryKey: qk.viewDrafts(3, null) });

  expect(await within(open).findByRole('button', { name: 'Accept' })).toBeInTheDocument();
  expect(within(open).getByText(SENTENCE)).toBeInTheDocument();
  expect(lineRows()).toContain('Leg gap · Proposal to check');
});
