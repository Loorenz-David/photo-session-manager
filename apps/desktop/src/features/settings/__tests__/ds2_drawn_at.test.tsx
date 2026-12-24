import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

// DS2 (plan DS2_drawn_at_settings; book 08D §32, §32B points 1, 2, 5; book 08E the view page; master_plan_settings.md §5
// UD): a view's Drawn at on Settings › Dimensions › Views. Rows DS2·C1–C3, C5, C7 at `<ViewsPage itemType="Tables"
// viewId={3} />` (Front, shot 1, lines Width and Height), DS2·C6 at `<SettingsPage />` opened on Dimensions (the
// drawer's Views rows); the commands are mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`.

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

import {
  dimensionGuideLineRemove, dimensionGuideLineSet, dimensionGuideLineSumAdd, dimensionGuideViewDrawnAtSet,
} from '@/services/dimensionGuide';
import { viewDraftAdd, viewDraftConfirm, viewLineMove } from '@/services/viewSetup';
import { SettingsPage } from '../SettingsPage';
import {
  canvas, chooseSide, commandZ, drawnAtRow, guide, install, installDrawnAt, lineRows, mac, showViews, sideButton, stubStage, undoButton, view, world,
} from './va3b_fixture';

const sized = (horizontal: string[], vertical: string[]) => ({ horizontal, vertical });
const WIDTH_BY_HEIGHT = sized(['width'], ['height']);
const CONFIRM = "Confirm this view's size";
/** Front with its Drawn at confirmed as Width × Height. */
const confirmedFront = () => guide({ views: [{ ...view(3, 'Front', 1), drawn_at: WIDTH_BY_HEIGHT }] });
/** The row's two sides as they read: "Width + Extensions × Height". */
const sides = () => `${sideButton('Horizontal').textContent} × ${sideButton('Vertical').textContent}`;
const confirmButton = () => within(drawnAtRow()).getByRole('button', { name: 'Confirm' });

let stage: ReturnType<typeof stubStage>;
beforeEach(() => { install(); stage = stubStage(); });
afterEach(() => { cleanup(); stage.mockRestore(); vi.clearAllMocks(); });

// ── C1: not confirmed, suggested, confirmed with one press (§32B point 2) ─────────────────────────────────

it('ds2_c1a_unconfirmed_front_view_shows_the_suggestion_and_asks_to_confirm', async () => {
  installDrawnAt({ 3: WIDTH_BY_HEIGHT });
  await showViews();
  await waitFor(() => expect(drawnAtRow()).toHaveTextContent(CONFIRM));
  expect(sides()).toBe('Width × Height');
  expect(confirmButton()).toBeEnabled();
  expect(dimensionGuideViewDrawnAtSet).not.toHaveBeenCalled();
});

it('ds2_c1b_confirm_saves_width_and_height_and_the_sentence_goes_with_the_answer', async () => {
  installDrawnAt({ 3: WIDTH_BY_HEIGHT });
  await showViews();
  await waitFor(() => expect(drawnAtRow()).toHaveTextContent(CONFIRM));
  fireEvent.click(confirmButton());
  await waitFor(() => expect(drawnAtRow()).not.toHaveTextContent(CONFIRM));
  expect(vi.mocked(dimensionGuideViewDrawnAtSet).mock.calls).toEqual([[3, WIDTH_BY_HEIGHT]]);
  expect(within(drawnAtRow()).queryByRole('button', { name: 'Confirm' })).toBeNull();
  expect(sides()).toBe('Width × Height');
});

// ── C2: a sum on a confirmed view saves by itself (§32B point 1) ──────────────────────────────────────────

it('ds2_c2_horizontal_side_made_width_plus_extensions_is_one_save_and_reads_as_the_sum', async () => {
  install(world({ guide: confirmedFront() }));
  installDrawnAt({ 3: WIDTH_BY_HEIGHT });
  await showViews();
  await waitFor(() => expect(sides()).toBe('Width × Height'));
  expect(drawnAtRow()).not.toHaveTextContent(CONFIRM);
  await chooseSide('Horizontal', '+ Extensions');
  await waitFor(() => expect(sides()).toBe('Width + Extensions × Height'));
  expect(vi.mocked(dimensionGuideViewDrawnAtSet).mock.calls).toEqual([[3, sized(['width', 'extensions'], ['height'])]]);
});

// ── C3: a side without a suggestion (§32B point 2) ─────────────────────────────────────────────────────────

it('ds2_c3_side_without_suggestion_is_empty_and_confirm_waits_until_height_is_chosen', async () => {
  installDrawnAt({ 3: sized(['width'], []) });
  await showViews();
  await waitFor(() => expect(drawnAtRow()).toHaveTextContent(CONFIRM));
  expect(sides()).toBe('Width × Choose…');
  expect(confirmButton()).toBeDisabled();
  await chooseSide('Vertical', 'Height');
  await waitFor(() => expect(confirmButton()).toBeEnabled());
  expect(sides()).toBe('Width × Height');
  // Choosing is not saving: only Confirm saves a view that is not confirmed.
  expect(dimensionGuideViewDrawnAtSet).not.toHaveBeenCalled();
});

// ── C5: undo (08E, UD) ─────────────────────────────────────────────────────────────────────────────────────

it('ds2_c5a_confirm_then_command_z_is_back_to_not_confirmed', async () => {
  installDrawnAt({ 3: WIDTH_BY_HEIGHT });
  await showViews();
  await waitFor(() => expect(drawnAtRow()).toHaveTextContent(CONFIRM));
  fireEvent.click(confirmButton());
  await waitFor(() => expect(drawnAtRow()).not.toHaveTextContent(CONFIRM));
  await waitFor(() => expect(undoButton()).toBeEnabled());
  commandZ();
  await waitFor(() => expect(drawnAtRow()).toHaveTextContent(CONFIRM));
  expect(vi.mocked(dimensionGuideViewDrawnAtSet).mock.calls).toEqual([[3, WIDTH_BY_HEIGHT], [3, null]]);
  expect(mac.guide.views[0].drawn_at).toBeUndefined();
});

it('ds2_c5b_change_then_command_z_is_back_to_the_earlier_sides', async () => {
  install(world({ guide: confirmedFront() }));
  installDrawnAt({ 3: WIDTH_BY_HEIGHT });
  await showViews();
  await waitFor(() => expect(sides()).toBe('Width × Height'));
  await chooseSide('Horizontal', '+ Extensions');
  await waitFor(() => expect(sides()).toBe('Width + Extensions × Height'));
  await waitFor(() => expect(undoButton()).toBeEnabled());
  commandZ();
  await waitFor(() => expect(sides()).toBe('Width × Height'));
  expect(vi.mocked(dimensionGuideViewDrawnAtSet).mock.calls).toEqual([[3, sized(['width', 'extensions'], ['height'])], [3, WIDTH_BY_HEIGHT]]);
  expect(drawnAtRow()).not.toHaveTextContent(CONFIRM);
});

// ── C7: the fields are never drawn (§32B point 1) ──────────────────────────────────────────────────────────

it('ds2_c7_confirming_a_size_leaves_the_views_lines_as_they_were', async () => {
  installDrawnAt({ 3: WIDTH_BY_HEIGHT });
  await showViews();
  await canvas();
  await waitFor(() => expect(lineRows()).toHaveLength(2));
  const rowsBefore = lineRows();
  const linesBefore = JSON.stringify(mac.guide.lines);
  fireEvent.click(confirmButton());
  await waitFor(() => expect(drawnAtRow()).not.toHaveTextContent(CONFIRM));
  expect(lineRows()).toEqual(rowsBefore);
  expect(JSON.stringify(mac.guide.lines)).toBe(linesBefore);
  for (const command of [dimensionGuideLineSet, dimensionGuideLineSumAdd, dimensionGuideLineRemove, viewDraftAdd, viewDraftConfirm, viewLineMove]) {
    expect(command).not.toHaveBeenCalled();
  }
});

// ── C6: the view list marks the exported views that cannot be sized (§32 point 3, §32B point 5) ───────────

it('ds2_c6_only_the_unconfirmed_exported_view_is_marked_in_the_list', async () => {
  install(world({ guide: guide({ views: [
    { ...view(3, 'Front', 1), drawn_at: WIDTH_BY_HEIGHT },
    view(5, 'Side', 2),
    view(4, 'Backrest', 1, 3),
    view(6, 'Back', null),
  ] }) }));
  installDrawnAt();
  render(<SettingsPage />);
  const nav = await screen.findByRole('navigation', { name: 'Settings sections' });
  fireEvent.click(within(nav).getByRole('button', { name: 'Dimensions' }));
  await within(nav).findByRole('button', { name: /^Front/ });
  const rows = () => Array.from(nav.querySelectorAll('.sk-nav-rich')).map(row => Array.from(row.children).map(part => part.textContent).join(' / '));
  await waitFor(() => expect(rows()).toEqual([
    'Front / Shot 1 · Front',
    "Side / Shot 2 · Side · Size to confirm",
    'Backrest / Detail of Front',
    'Back / No shot',
  ]));
});
