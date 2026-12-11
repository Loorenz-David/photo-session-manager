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

import { dimensionGuideSetViewAdd, dimensionGuideShots } from '@/services/dimensionGuide';
import { viewExampleMake } from '@/services/viewSetup';
import { chooseValue } from '@/test/select';
import { SettingsPage } from '../SettingsPage';
import { ON, SHOTS, guide, install, view, world } from './va3b_fixture';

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
const shotButton = (dialog: HTMLElement, name: string) => within(dialog).getByRole('button', { name });


const NO_PHOTO = { code: 'invalid_value', message: 'invalid_value: the shot has no example photo' };
const WORDS = 'The example drawing could not be made: this shot has no photo yet; add it in Shooting templates';
async function openSet() {
  const extended = view(6, 'Extended', 2);
  const set: GuideSetView = {
    set_id: 7, set_name: '2 ext', guide: guide({ views: [VIEWS[0], VIEWS[1], extended] }),
    marks: [{ entity: 'view', id: 6, mark: 'added' }, { entity: 'view', id: 5, mark: 'left_out' }],
    left_out: guide({ dimensions: [], views: [VIEWS[2]], lines: [] }),
  };
  install(world({ guide: guide({ views: VIEWS }), set, assistant: ON, rules: [{ id: 7, display_name: '2 ext', sentence: 'Extensions is 2' } as unknown as Rule] }));
  vi.mocked(dimensionGuideShots).mockResolvedValue([...SHOTS, { set_id: 7, name: '2 ext', shots: SHOTS[0].shots }]);
  await openDimensions();
  fireEvent.click(within(nav()).getByRole('button', { name: /^Front/ }));
  await chooseValue(await within(slot()).findByRole('combobox', { name: 'Set' }), '7');
  await waitFor(() => expect(viewRows()).toContain('Extended / Shot 2 · Side'));
}
it('cr38_c6a_make_button_reports_the_missing_shot_photo_in_words', async () => {
  await openSet();
  vi.mocked(viewExampleMake).mockRejectedValue(NO_PHOTO);
  fireEvent.click(within(nav()).getByRole('button', { name: /^Extended/ }));
  fireEvent.click(await within(slot()).findByRole('button', { name: 'Make the example drawing (about 3¢)' }));
  await waitFor(() => expect(slot().querySelector('[role=alert]')?.textContent).toBe(WORDS));
});
it('cr38_c6b_create_keeps_the_refusal_after_moving_to_the_new_view', async () => {
  await openSet();
  vi.mocked(viewExampleMake).mockRejectedValue(NO_PHOTO);
  fireEvent.click(within(nav()).getByRole('button', { name: '+ New view' }));
  const dialog = await screen.findByRole('dialog', { name: 'New view' });
  fireEvent.change(within(dialog).getByRole('textbox', { name: 'Name' }), { target: { value: 'Side' } });
  fireEvent.click(shotButton(dialog, 'Shot 2 · Side'));
  fireEvent.click(within(dialog).getByRole('button', { name: 'Create view' }));
  await waitFor(() => expect(viewExampleMake).toHaveBeenCalledTimes(1));
  expect(dimensionGuideSetViewAdd).toHaveBeenCalledTimes(1);
  expect(vi.mocked(dimensionGuideSetViewAdd).mock.invocationCallOrder[0]).toBeLessThan(vi.mocked(viewExampleMake).mock.invocationCallOrder[0]);
  await waitFor(() => expect(title()).toBe('Side'));
  await waitFor(() => expect(slot().querySelector('[role=alert]')?.textContent).toBe(WORDS));
});
