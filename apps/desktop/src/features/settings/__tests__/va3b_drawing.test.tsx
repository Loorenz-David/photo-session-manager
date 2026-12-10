import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

// VA3b·U3 (plan VA3b_views_by_hand; book 08E VA-D10, VA-D11, VA-D19, MC-VA4; master_plan_settings.md §4.9, §5 SN, DR,
// OE, UD.4): drawing lines on the example, snapping, armed lines, the ends' handles and the line list. Rows VA3b·C8–C11
// (C7 is `dimensions/__tests__/snap.test.ts`), at `<ViewsPage itemType="Tables" viewId={3} />` on a pretend 800 × 520
// stage; the commands are mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`.

vi.mock('@/services/dimensionGuide', async () => (await import('./va3b_mocks')).dimensionGuide());
vi.mock('@/services/viewSetup', async () => (await import('./va3b_mocks')).viewSetup());
vi.mock('@/services/templateRules', () => ({ templateRulesList: vi.fn() }));
vi.mock('@/services/templates', () => ({ getTemplate: vi.fn(), listTemplates: vi.fn() }));
vi.mock('@/services/illustrations', () => ({ illustrationUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => `asset://${path}` }));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn() }));
vi.mock('../dimensions/useStageSize', () => ({ useStageSize: () => ({ width: 800, height: 520 }) }));

import { dimensionGuideLineSet } from '@/services/dimensionGuide';
import { viewDraftAdd, viewDraftConfirm, viewLineMove } from '@/services/viewSetup';
import {
  HEIGHT_SPEC, PLACED, WIDTH_SPEC, addButton, canvas, commandZ, draft, drag, guide, install, line, lineRow, lineRows, mac, press, showViews, status, stubStage, world,
} from './va3b_fixture';

beforeEach(() => { install(); stubStage(); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.clearAllMocks(); });

const near = (value: number) => expect.closeTo(value, 6);
/** Opens "+ Add line" and arms a measurement. */
async function arm(name: string) {
  press(addButton());
  fireEvent.click(within(await screen.findByRole('menu')).getByRole('menuitem', { name }));
  await waitFor(() => expect(addButton()).toHaveTextContent(`Drawing ${name}… (Esc to cancel)`));
}
/** Depth as a second Outside line under the piece (row 1), below Width (row 0). */
const DEPTH_SPEC = { ...WIDTH_SPEC, row: 1 };

// ── C8: a drawn line (VA-D10, SN, DR.2) ─────────────────────────────────────────────────────────────────

it('va3b_c8a_a_drag_across_the_drawing_adds_a_line_with_snapped_ends', async () => {
  await showViews();

  // Across the legs, a little inside their outer edges (x 100 and 700 on this row).
  drag(await canvas(), [102, 400], [698, 403]);

  await waitFor(() => expect(viewDraftAdd).toHaveBeenCalledTimes(1));
  expect(viewDraftAdd).toHaveBeenCalledWith(3, null, {
    a: { x: near(100 / 800), y: near(400 / 520) }, b: { x: near(700 / 800), y: near(403 / 520) }, kind: 'single', placement: 'outside', side: 'bottom', sum_of: [],
  });
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Pick measurement · Could not be placed']));
  expect(lineRow('Pick measurement')).toHaveAttribute('aria-current', 'true');
  expect(viewDraftConfirm).not.toHaveBeenCalled();
});

it('va3b_c8a_a_line_drawn_downwards_goes_on_the_right', async () => {
  await showViews();
  drag(await canvas(), [400, 120], [404, 300]);
  await waitFor(() => expect(viewDraftAdd).toHaveBeenCalledTimes(1));
  expect(vi.mocked(viewDraftAdd).mock.calls[0][2]).toMatchObject({ side: 'right', kind: 'single', placement: 'outside' });
});

it('va3b_c8b_a_drag_too_short_is_not_a_line', async () => {
  await showViews();
  drag(await canvas(), [300, 300], [310, 300]);
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(viewDraftAdd).not.toHaveBeenCalled();
  expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed']);
});

// ── C9: an armed measurement (VA-D10, VA-D18) ───────────────────────────────────────────────────────────

it('va3b_c9a_an_armed_measurements_line_is_confirmed_at_once', async () => {
  await showViews();
  expect(addButton()).toHaveTextContent('+ Add line');
  await arm('Depth');

  drag(await canvas(), [102, 400], [698, 403]);

  await waitFor(() => expect(viewDraftConfirm).toHaveBeenCalledTimes(1));
  expect(viewDraftAdd).toHaveBeenCalledTimes(1);
  expect(vi.mocked(viewDraftAdd).mock.calls[0][2]).toMatchObject({ dimension_id: 3, kind: 'single', placement: 'outside', side: 'bottom' });
  // The draft the Mac answered (id 100) is confirmed.
  expect(viewDraftConfirm).toHaveBeenCalledWith(100);
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Depth · Confirmed']));
  expect(addButton()).toHaveTextContent('+ Add line');
});

it('va3b_c9b_esc_lets_the_armed_measurement_go', async () => {
  await showViews();
  await arm('Depth');

  fireEvent.keyDown(document.body, { key: 'Escape' });

  await waitFor(() => expect(addButton()).toHaveTextContent('+ Add line'));
  drag(await canvas(), [102, 400], [698, 403]);
  await waitFor(() => expect(viewDraftAdd).toHaveBeenCalledTimes(1));
  expect(vi.mocked(viewDraftAdd).mock.calls[0][2]).not.toHaveProperty('dimension_id');
  expect(viewDraftConfirm).not.toHaveBeenCalled();
});

it('va3b_c9c_the_add_menu_offers_the_measurements_not_on_the_view', async () => {
  await showViews();
  press(addButton());
  const menu = await screen.findByRole('menu');
  expect(within(menu).getAllByRole('menuitem').map(item => item.textContent)).toEqual(['Depth', 'Extensions']);
  expect(within(menu).getByText('Or just draw on the example; the assistant works out what it measures.')).toBeInTheDocument();
});

// ── C10: moving an end (VA-D11, SN.3, DR.5) ─────────────────────────────────────────────────────────────

it('va3b_c10a_a_handle_moves_its_end_snapped_unless_option_is_held', async () => {
  await showViews();
  await canvas();
  fireEvent.click(lineRow('Width'));
  const handle = () => document.querySelector('[data-line="line:11"] [data-handle="b"]') as Element;
  await waitFor(() => expect(handle()).toBeInTheDocument());
  // Width's right end lies at (700, 468); it is dragged to just inside the right leg's foot.
  expect(handle()).toHaveAttribute('cx', '700');

  drag(handle(), [700, 468], [698, 463]);

  await waitFor(() => expect(viewLineMove).toHaveBeenCalledTimes(1));
  // The end snaps to the leg's outer edge (x 700) and to its foot (row 299 of 333).
  expect(viewLineMove).toHaveBeenCalledWith(3, null, 1, { x: PLACED[1].a.x, y: PLACED[1].a.y }, { x: near(700 / 800), y: near(299 / 333) });
  await waitFor(() => expect(status()).toContain('Saved'));

  // ⌥ held: the end stays where it is let go.
  drag(handle(), [700, 467], [690, 300], true);

  await waitFor(() => expect(viewLineMove).toHaveBeenCalledTimes(2));
  expect(vi.mocked(viewLineMove).mock.calls[1][4]).toEqual({ x: near(690 / 800), y: near(300 / 520) });
  expect(vi.mocked(viewLineMove).mock.calls[1][3]).toMatchObject(PLACED[1].a);
});

// ── C11: the line list (VA-D7, VA-D11, VA-D19, OE (4), UD.4) ────────────────────────────────────────────

it('va3b_c11a_the_list_names_each_line_and_its_state', async () => {
  install(world({ drafts: [draft(40)] }));
  await showViews();

  expect(await screen.findByText('Lines · 3')).toBeInTheDocument();
  expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Pick measurement · Could not be placed']);
  const dots = Array.from(document.querySelectorAll('.sk-views-side .sk-item-dot')).map(dot => dot.getAttribute('data-dot'));
  expect(dots).toEqual(['confirmed', 'confirmed', 'unplaced']);
});

it('va3b_c11b_the_arrows_change_the_rows_of_two_lines_on_one_side', async () => {
  install(world({ guide: guide({ lines: [line(11, 3, 1, WIDTH_SPEC), line(12, 3, 2, HEIGHT_SPEC), line(13, 3, 3, DEPTH_SPEC)] }), placed: { ...PLACED, 3: PLACED[1] } }));
  await showViews();
  await screen.findByText('Lines · 3');
  // Height is alone on its side: it has no arrows. Width is nearest the piece: it cannot go up.
  expect(screen.queryByRole('button', { name: 'Move Height up' })).toBeNull();
  expect(screen.getByRole('button', { name: 'Move Width up' })).toBeDisabled();

  fireEvent.click(screen.getByRole('button', { name: 'Move Depth up' }));

  await waitFor(() => expect(status()).toContain('Saved'));
  // The Mac refuses a row that is taken, so Depth is parked on a free row while Width moves out.
  expect(vi.mocked(dimensionGuideLineSet).mock.calls).toEqual([
    [3, 3, { ...DEPTH_SPEC, row: 2 }],
    [3, 1, { ...WIDTH_SPEC, row: 1 }],
    [3, 3, { ...DEPTH_SPEC, row: 0 }],
  ]);
  expect(screen.getByRole('button', { name: 'Move Depth up' })).toBeDisabled();

  // One ⌘Z puts both back.
  commandZ();

  await waitFor(() => expect(status()).toContain('Undone'));
  expect(dimensionGuideLineSet).toHaveBeenCalledTimes(6);
  expect(vi.mocked(dimensionGuideLineSet).mock.calls.slice(3)).toEqual([
    [3, 3, { ...DEPTH_SPEC, row: 2 }],
    [3, 1, { ...WIDTH_SPEC, row: 0 }],
    [3, 3, { ...DEPTH_SPEC, row: 1 }],
  ]);
  expect(mac.guide.lines.map(entry => (JSON.parse(entry.spec) as { row: number }).row)).toEqual([0, 0, 1]);
});

it('va3b_c11c_a_line_with_no_place_on_the_example_is_placed_by_drawing_it', async () => {
  // Depth is an old named-spot line: the example cannot place it.
  const spots = { rule: 'spots', a: { spot: 'foot' }, b: 'floor', side: 'right', row: 1, direction: 'straight', flip: false };
  install(world({ guide: guide({ lines: [line(11, 3, 1, WIDTH_SPEC), line(12, 3, 2, HEIGHT_SPEC), line(13, 3, 3, spots)] }) }));
  await showViews();
  await canvas();
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Depth · Place it on the drawing']));
  expect(document.querySelector('[data-line="line:13"]')).toBeNull();

  fireEvent.click(lineRow('Depth'));

  await waitFor(() => expect(addButton()).toHaveTextContent('Drawing Depth… (Esc to cancel)'));
  drag(await canvas(), [102, 400], [698, 403]);

  await waitFor(() => expect(viewLineMove).toHaveBeenCalledTimes(1));
  expect(viewLineMove).toHaveBeenCalledWith(3, null, 3, { x: near(100 / 800), y: near(400 / 520) }, { x: near(700 / 800), y: near(403 / 520) });
  expect(viewDraftAdd).not.toHaveBeenCalled();
  await waitFor(() => expect(lineRows()).toEqual(['Width · Confirmed', 'Height · Confirmed', 'Depth · Confirmed']));
  expect(addButton()).toHaveTextContent('+ Add line');
});
