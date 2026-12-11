import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

// VA3b·U2 (plan VA3b_views_by_hand; book 08E VA-D7–VA-D9, VA-D19; master_plan_settings.md §4.9, §5 EX, UD): the Views
// page's header and the canvas's example states. Rows VA3b·C3–C6, at `<ViewsPage itemType="Tables" viewId={3} />`; the
// commands are mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`.

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn() }));

import { dimensionGuideReferenceRemove, dimensionGuideViewRemove, dimensionGuideViewUpdate, dimensionGuideViewsReorder } from '@/services/dimensionGuide';
import { viewExampleMake, viewExampleUse } from '@/services/viewSetup';
import { chooseValue } from '@/test/select';
import { KEPT, ON, TYPE, example, guide, install, mac, press, showViews, status, undoButton, view, world } from './va3b_fixture';

beforeEach(() => { install(); });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** The header's title: a button named by the view. */
const title = () => document.querySelector('.sk-page-title') as HTMLElement;
/** Renames the view through the header's title, as the owner does. */
function renameTo(name: string) {
  fireEvent.click(title());
  const field = screen.getByRole('textbox', { name: 'Name' });
  fireEvent.change(field, { target: { value: name } });
  fireEvent.keyDown(field, { key: 'Enter' });
}
/** Opens the header's "⋯" and chooses an action. */
async function viewAction(label: string) {
  press(screen.getByRole('button', { name: 'View actions' }));
  fireEvent.click(within(await screen.findByRole('menu')).getByRole('menuitem', { name: label }));
}
const drawing = () => screen.queryByRole('img', { name: 'Front example drawing' });

// ── C3: the header (VA-D7, VA-D8 (a), VA-D19, UD.5, UD.6) ───────────────────────────────────────────────

it('va3b_c3a_the_title_renames_the_view', async () => {
  await showViews();
  expect(screen.getByRole('button', { name: 'Front' })).toBe(title());

  renameTo('Front view');

  await waitFor(() => expect(status()).toContain('Saved'));
  expect(dimensionGuideViewUpdate).toHaveBeenCalledTimes(1);
  expect(dimensionGuideViewUpdate).toHaveBeenCalledWith(3, 'Front view', 1);
  expect(title()).toHaveTextContent('Front view');
});

it('va3b_c3b_the_shot_is_chosen_by_its_photo', async () => {
  await showViews();
  const select = screen.getByRole('combobox', { name: 'Shot' });
  expect(within(select).getByRole('img', { name: 'Shot 1 · Front' })).toHaveAttribute('src', 'asset:///data/templates/shot-1.jpg');
  expect(select).toHaveTextContent('Shot 1 · Front');

  fireEvent.click(select);
  const options = await screen.findAllByRole('option');
  expect(options.map(option => option.textContent)).toEqual(['Shot 1 · Front', 'Shot 2 · Side', 'Shot 3 · Top', 'No shot']);
  for (const [index, name] of ['Shot 1 · Front', 'Shot 2 · Side', 'Shot 3 · Top'].entries()) {
    expect(within(options[index]).getByRole('img', { name })).toHaveAttribute('src', `asset:///data/templates/shot-${index + 1}.jpg`);
  }
});

it('va3b_c3c_the_actions_move_forget_the_kept_drawing_and_remove', async () => {
  install(world({ guide: guide({ views: [view(3, 'Front', 1), view(8, 'Side', 2)], references: [{ view_id: 3, drawing_sha: 'kept', kept_at: 1 }] }) }));
  await showViews();

  await viewAction('Move later');
  await waitFor(() => expect(dimensionGuideViewsReorder).toHaveBeenCalledWith(TYPE, [8, 3]));

  await viewAction('Remove the kept drawing');
  await waitFor(() => expect(dimensionGuideReferenceRemove).toHaveBeenCalledWith(3));
  // The kept drawing is gone: the action is no longer offered.
  press(screen.getByRole('button', { name: 'View actions' }));
  expect(within(await screen.findByRole('menu')).queryByRole('menuitem', { name: 'Remove the kept drawing' })).toBeNull();
  fireEvent.click(within(screen.getByRole('menu')).getByRole('menuitem', { name: 'Remove view' }));

  const dialog = await screen.findByRole('dialog', { name: 'Remove Front?' });
  expect(within(dialog).getByText('Its drawings on pieces go too.')).toBeInTheDocument();
  expect(dimensionGuideViewRemove).not.toHaveBeenCalled();
  fireEvent.click(within(dialog).getByRole('button', { name: 'Remove' }));

  await waitFor(() => expect(dimensionGuideViewRemove).toHaveBeenCalledWith(3));
  expect(dimensionGuideViewRemove).toHaveBeenCalledTimes(1);
  // UD.5: a removal confirmed in a dialog leaves nothing to undo; the page shows the view that is left.
  await waitFor(() => expect(title()).toHaveTextContent('Side'));
  expect(undoButton()).toBeDisabled();
});

// ── C4: the example's states (MC-VA1, VA-D9, VA-D19, EX.4, EX.6, UD.5) ──────────────────────────────────

it('va3b_c4a_a_drawing_being_made_says_so_with_its_cost', async () => {
  install(world({ examples: new Map([['3:1', example(3, 1, 'generating')]]) }));
  await showViews();

  expect(await screen.findByText('Making the example drawing…')).toBeInTheDocument();
  expect(screen.getByText('About 3¢')).toBeInTheDocument();
  expect(screen.queryByTestId('view-canvas')).toBeNull();
  expect(document.querySelector('svg line')).toBeNull();
});

it('va3b_c4b_a_failed_drawing_says_why_and_tries_again', async () => {
  install(world({ examples: new Map([['3:1', example(3, 1, 'failed', { reason: 'rate limited' })]]) }));
  await showViews();
  expect(await screen.findByText('The example drawing could not be made: rate limited')).toBeInTheDocument();
  expect(viewExampleMake).not.toHaveBeenCalled();

  fireEvent.click(screen.getByRole('button', { name: 'Try again' }));

  await waitFor(() => expect(viewExampleMake).toHaveBeenCalledTimes(1));
  expect(viewExampleMake).toHaveBeenCalledWith(3, 1);
  expect(await screen.findByText('Making the example drawing…')).toBeInTheDocument();
});

it('va3b_c4c_a_ready_drawing_shows_the_checks_note_and_redraws', async () => {
  // The assistant is on: a paid button is offered (VA4b: it is disabled while the assistant is off).
  install(world({ assistant: ON, examples: new Map([['3:1', example(3, 1, 'ready', { reason: 'the legs are thinner' })]]) }));
  await showViews();
  await waitFor(() => expect(drawing()).toHaveAttribute('src', 'asset:///data/guide/example-3-1.png'));
  expect(screen.getByText('The check noted: the legs are thinner')).toBeInTheDocument();
  // Something to undo, so the paid action is seen to clear it.
  renameTo('Front view');
  await waitFor(() => expect(undoButton()).toBeEnabled());

  fireEvent.click(screen.getByRole('button', { name: 'Redraw example · about 3¢' }));

  await waitFor(() => expect(viewExampleMake).toHaveBeenCalledTimes(1));
  expect(viewExampleMake).toHaveBeenCalledWith(3, 1);
  await waitFor(() => expect(undoButton()).toBeDisabled());
});

it('va3b_c4c_a_refused_redraw_keeps_the_drawing', async () => {
  // The assistant looked available when the page opened; the Mac refuses at the click.
  install(world({ assistant: ON }));
  await showViews();
  await waitFor(() => expect(drawing()).toBeInTheDocument());
  // EX.4: refused before any call (no key): the Mac keeps the ready drawing and answers the refusal.
  vi.mocked(viewExampleMake).mockResolvedValueOnce(example(3, 1, 'failed', { reason: 'no_key' }));

  fireEvent.click(screen.getByRole('button', { name: 'Redraw example · about 3¢' }));

  expect(await screen.findByRole('alert')).toHaveTextContent('The example drawing could not be made: no OpenAI key in Settings → Research');
  expect(drawing()).toBeInTheDocument();
});

it('va3b_c4d_a_view_without_an_example_offers_to_make_or_reuse_one', async () => {
  install(world({ examples: new Map(), sources: { 1: [KEPT] } }));
  await showViews();

  expect(await screen.findByRole('img', { name: 'Shot 1 · Front example photo' })).toHaveAttribute('src', 'asset:///data/templates/shot-1.jpg');
  expect(screen.getByRole('button', { name: 'Make the example drawing (about 3¢)' })).toBeInTheDocument();
  press(screen.getByRole('button', { name: 'Use a drawing from a recent piece' }));
  const offers = within(await screen.findByRole('menu')).getAllByRole('menuitem');
  expect(offers.map(offer => offer.textContent)).toEqual(['Use the kept drawing (free)']);

  fireEvent.click(offers[0]);

  await waitFor(() => expect(viewExampleUse).toHaveBeenCalledTimes(1));
  expect(viewExampleUse).toHaveBeenCalledWith(3, 1, KEPT);
  await waitFor(() => expect(drawing()).toBeInTheDocument());
  // EX.6: nothing was made by itself, on open or after.
  expect(viewExampleMake).not.toHaveBeenCalled();
});

// ── C5: a shot change (VA-D9, EX.1, EX.6) ───────────────────────────────────────────────────────────────

it('va3b_c5a_a_new_shot_gets_its_drawing_and_a_known_one_costs_nothing', async () => {
  await showViews();
  await waitFor(() => expect(drawing()).toBeInTheDocument());

  await chooseValue(screen.getByRole('combobox', { name: 'Shot' }), '2');

  await waitFor(() => expect(viewExampleMake).toHaveBeenCalledTimes(1));
  expect(dimensionGuideViewUpdate).toHaveBeenLastCalledWith(3, 'Front', 2);
  expect(viewExampleMake).toHaveBeenCalledWith(3, 2);
  expect(vi.mocked(dimensionGuideViewUpdate).mock.invocationCallOrder[0]).toBeLessThan(vi.mocked(viewExampleMake).mock.invocationCallOrder[0]);
  expect(await screen.findByText('Making the example drawing…')).toBeInTheDocument();

  // Back to the shot the view already has a drawing of: the shot changes, nothing is made.
  await chooseValue(screen.getByRole('combobox', { name: 'Shot' }), '1');

  await waitFor(() => expect(dimensionGuideViewUpdate).toHaveBeenLastCalledWith(3, 'Front', 1));
  await waitFor(() => expect(drawing()).toBeInTheDocument());
  await waitFor(() => expect(status()).toContain('Saved'));
  expect(dimensionGuideViewUpdate).toHaveBeenCalledTimes(2);
  expect(viewExampleMake).toHaveBeenCalledTimes(1);
  expect(mac.guide.views[0].container_id).toBe(1);
});

// ── C6: Drawing / Shot (VA-D8 (b)) ──────────────────────────────────────────────────────────────────────

it('va3b_c6a_show_switches_between_the_drawing_and_the_shots_photo', async () => {
  await showViews();
  await waitFor(() => expect(drawing()).toBeInTheDocument());
  const show = screen.getByRole('group', { name: 'Show' });
  expect(within(show).getByRole('button', { name: 'Drawing' })).toHaveAttribute('aria-pressed', 'true');

  fireEvent.click(within(show).getByRole('button', { name: 'Shot' }));

  expect(screen.getByRole('img', { name: 'Shot 1 · Front example photo' })).toHaveAttribute('src', 'asset:///data/templates/shot-1.jpg');
  expect(drawing()).toBeNull();
  expect(document.querySelector('svg line')).toBeNull();

  fireEvent.click(within(screen.getByRole('group', { name: 'Show' })).getByRole('button', { name: 'Drawing' }));

  expect(drawing()).toBeInTheDocument();
  // The view's two lines are back on the drawing.
  await waitFor(() => expect(Array.from(document.querySelectorAll('[data-line]')).map(drawn => drawn.getAttribute('data-line'))).toEqual(['line:11', 'line:12']));
  expect(screen.queryByRole('img', { name: 'Shot 1 · Front example photo' })).toBeNull();
});
