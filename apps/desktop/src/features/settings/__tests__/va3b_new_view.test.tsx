import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { GuideSetView } from '@/services/dimensionGuide';
import type { Rule } from '@/services/templateRules';

// VA3b·U1 (plan VA3b_views_by_hand; book 08E VA-D5, VA-D8 (a), VA-D9; master_plan_settings.md §4.9, §5 EX, UD.5): the
// Views group of Dimensions' drawer and the New view dialog. Rows VA3b·C1–C2, at `<SettingsPage />` opened on
// Dimensions; the commands are mocked at `services/dimensionGuide.ts` and `services/viewSetup.ts`.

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

import { dimensionGuideViewAdd } from '@/services/dimensionGuide';
import { viewExampleGet, viewExampleMake, viewExampleUse } from '@/services/viewSetup';
import { chooseValue } from '@/test/select';
import { SettingsPage } from '../SettingsPage';
import { PIECE, TYPE, guide, install, view, world } from './va3b_fixture';

/** Front (shot 1), Top (a detail of Front, on its shot) and Back (no shot). */
const VIEWS = [view(3, 'Front', 1), view(4, 'Top', 1, 3), view(5, 'Back', null)];

beforeEach(() => { install(world({ guide: guide({ views: VIEWS }) })); });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

const nav = () => screen.getByRole('navigation', { name: 'Settings sections' });
const slot = () => screen.getByRole('main');
/** The Views group's rows, in order: each row's name and its sub line, then "+ New view". */
const viewRows = () => Array.from(nav().querySelectorAll('.sk-nav-rich, .sk-nav-add')).map(row => Array.from(row.children).map(part => part.textContent).join(' / ') || row.textContent);
const title = () => slot().querySelector('.sk-page-title')?.textContent;
/** Settings opened on Dimensions, the drawer's Views rows read. */
async function openDimensions() {
  render(<SettingsPage />);
  await screen.findByRole('navigation', { name: 'Settings sections' });
  fireEvent.click(within(nav()).getByRole('button', { name: 'Dimensions' }));
  await within(nav()).findByRole('button', { name: /^Front/ });
}
async function openDialog() {
  await openDimensions();
  fireEvent.click(within(nav()).getByRole('button', { name: '+ New view' }));
  return screen.findByRole('dialog', { name: 'New view' });
}
const shotButton = (dialog: HTMLElement, name: string) => within(dialog).getByRole('button', { name });

// ── C1: the Views group (VA-D5, VA-D7, GS.2) ────────────────────────────────────────────────────────────

it('va3b_c1a_the_nav_lists_the_views_with_their_shots', async () => {
  await openDimensions();
  expect(viewRows()).toEqual(['Front / Shot 1 · Front', 'Top / Detail of Front', 'Back / No shot', '+ New view']);

  fireEvent.click(within(nav()).getByRole('button', { name: /^Front/ }));
  await waitFor(() => expect(title()).toBe('Front'));
  expect(within(nav()).getByRole('button', { name: /^Front/ })).toHaveAttribute('aria-current', 'page');
});

it('va3b_c1b_a_set_lists_its_own_views', async () => {
  // The set "2 ext" adds the view Extended and leaves out Back.
  const extended = view(6, 'Extended', 2);
  const set: GuideSetView = {
    set_id: 7, set_name: '2 ext',
    guide: guide({ views: [VIEWS[0], VIEWS[1], extended] }),
    marks: [{ entity: 'view', id: 6, mark: 'added' }, { entity: 'view', id: 5, mark: 'left_out' }],
    left_out: guide({ dimensions: [], views: [VIEWS[2]], lines: [] }),
  };
  install(world({ guide: guide({ views: VIEWS }), set, rules: [{ id: 7, display_name: '2 ext', sentence: 'Extensions is 2' } as unknown as Rule] }));
  await openDimensions();
  fireEvent.click(within(nav()).getByRole('button', { name: /^Front/ }));

  await chooseValue(await within(slot()).findByRole('combobox', { name: 'Set' }), '7');

  await waitFor(() => expect(viewRows()).toEqual(['Front / Shot 1 · Front', 'Top / Detail of Front', 'Extended / Shot 2 · Side', '+ New view']));
});

// ── C2: New view (VA-D8 (a), VA-D9, KT.5, EX.3, EX.4, UD.5) ─────────────────────────────────────────────

it('va3b_c2a_new_view_asks_a_name_a_shot_by_its_photo_and_what_it_details', async () => {
  const dialog = await openDialog();

  expect(within(dialog).getByRole('textbox', { name: 'Name' })).toBeInTheDocument();
  for (const name of ['Shot 1 · Front', 'Shot 2 · Side', 'Shot 3 · Top']) {
    expect(within(shotButton(dialog, name)).getByRole('img', { name })).toHaveAttribute('src', expect.stringContaining('/data/templates/shot-'));
  }
  expect(within(within(dialog).getByRole('group', { name: 'Shot' })).getAllByRole('button')).toHaveLength(3);
  expect(within(dialog).getByRole('combobox', { name: 'Detail of' })).toBeInTheDocument();
  expect(within(dialog).getByText('Creating makes an example drawing in the house style: a few seconds, about 3¢.')).toBeInTheDocument();
  // KT.5: one filled button, off until a name and a shot are chosen.
  const primary = dialog.querySelectorAll('.sk-primary-button');
  expect(primary).toHaveLength(1);
  expect(primary[0]).toHaveTextContent('Create view');
  expect(primary[0]).toBeDisabled();
  fireEvent.change(within(dialog).getByRole('textbox', { name: 'Name' }), { target: { value: 'Side' } });
  expect(primary[0]).toBeDisabled();
  fireEvent.click(shotButton(dialog, 'Shot 2 · Side'));
  expect(shotButton(dialog, 'Shot 2 · Side')).toHaveAttribute('aria-pressed', 'true');
  expect(primary[0]).toBeEnabled();
});

it('va3b_c2b_a_shot_another_view_uses_says_it_can_feed_several', async () => {
  const dialog = await openDialog();
  const note = 'A shot can feed several views.';
  expect(within(dialog).queryByText(note)).toBeNull();

  fireEvent.click(shotButton(dialog, 'Shot 1 · Front'));
  expect(within(dialog).getByText(note)).toBeInTheDocument();

  fireEvent.click(shotButton(dialog, 'Shot 3 · Top'));
  expect(within(dialog).queryByText(note)).toBeNull();
});

it('va3b_c2c_create_adds_the_view_and_makes_its_example_drawing', async () => {
  const dialog = await openDialog();
  fireEvent.change(within(dialog).getByRole('textbox', { name: 'Name' }), { target: { value: 'Side' } });
  fireEvent.click(shotButton(dialog, 'Shot 2 · Side'));
  // No recent piece has a drawing from shot 2: nothing free is offered.
  expect(within(dialog).queryByRole('radio')).toBeNull();

  fireEvent.click(within(dialog).getByRole('button', { name: 'Create view' }));

  await waitFor(() => expect(viewExampleMake).toHaveBeenCalledTimes(1));
  expect(dimensionGuideViewAdd).toHaveBeenCalledTimes(1);
  expect(dimensionGuideViewAdd).toHaveBeenCalledWith(TYPE, 'Side', 2, null);
  // The new view's id is the one the Mac answered (100).
  expect(viewExampleMake).toHaveBeenCalledWith(100, 2);
  expect(vi.mocked(dimensionGuideViewAdd).mock.invocationCallOrder[0]).toBeLessThan(vi.mocked(viewExampleMake).mock.invocationCallOrder[0]);
  await waitFor(() => expect(title()).toBe('Side'));
  expect(await within(slot()).findByText('Making the example drawing…')).toBeInTheDocument();
  expect(within(slot()).getByText('About 3¢')).toBeInTheDocument();
  expect(screen.queryByRole('dialog')).toBeNull();
  // UD.5: a paid action leaves nothing to undo.
  await waitFor(() => expect(slot().querySelector('.sk-save-text')).toHaveTextContent('Saved'));
  expect(within(slot()).getByRole('button', { name: 'Undo' })).toBeDisabled();
});

it('va3b_c2d_a_recent_pieces_drawing_is_used_for_free', async () => {
  install(world({ guide: guide({ views: VIEWS }), sources: { 2: [PIECE] } }));
  const dialog = await openDialog();
  fireEvent.change(within(dialog).getByRole('textbox', { name: 'Name' }), { target: { value: 'Side' } });
  fireEvent.click(shotButton(dialog, 'Shot 2 · Side'));
  // Making a new one is the default; the piece's drawing is the free choice.
  expect(await within(dialog).findByRole('radio', { name: 'Make a new one (about 3¢)' })).toBeChecked();
  fireEvent.click(within(dialog).getByRole('radio', { name: 'Use the drawing of TB-104 (free)' }));

  fireEvent.click(within(dialog).getByRole('button', { name: 'Create view' }));

  await waitFor(() => expect(viewExampleUse).toHaveBeenCalledTimes(1));
  expect(viewExampleUse).toHaveBeenCalledWith(100, 2, PIECE);
  expect(viewExampleMake).not.toHaveBeenCalled();
  await waitFor(() => expect(title()).toBe('Side'));
  await waitFor(() => expect(viewExampleGet).toHaveBeenCalledWith(100, 2));
  // Nothing was paid: the new view can be undone.
  await waitFor(() => expect(within(slot()).getByRole('button', { name: 'Undo' })).toBeEnabled());
});
