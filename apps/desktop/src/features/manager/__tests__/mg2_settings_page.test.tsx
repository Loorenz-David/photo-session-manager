import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Settings } from '@/services/settings';
import type { WorkSettings, WorkSettingsPatch } from '@/services/work';

// MG2·U2 (plan MG2_settings_page; book 09D §4, card 7; master_plan_manager.md §4.6, §4.9): Settings → Manager. Rows
// MG2·C3–C7, at `<SettingsPage />` (the category) and `<ManagerPage />`; the commands are mocked at `services/work.ts`
// (never the network).

vi.mock('@/services/work', () => ({
  workSettingsGet: vi.fn(), workSettingsSave: vi.fn(), workKeySet: vi.fn(), workKeyClear: vi.fn(), workTest: vi.fn(),
  workWorkers: vi.fn(), workPauseReasons: vi.fn(), workPhotographerSet: vi.fn(),
  workTestStop: vi.fn(async () => undefined), // MG4: the page's unmount cleanup
}));
vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn().mockResolvedValue({ user: [], built_in: [] }) }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('@/features/settings/CameraSection', () => ({ CameraSection: () => <h2>Camera</h2> }));
vi.mock('@/features/settings/StockSection', () => ({ StockSection: () => <p>Stock for new products</p> }));
vi.mock('@/features/settings/DrawingsFieldPill', () => ({ DrawingsFieldPill: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ StorageSection: () => <h2>Storage</h2> }));
vi.mock('@/features/settings/PhoneSection', () => ({ PhoneSection: () => <h2>Phone</h2> }));
vi.mock('@/features/settings/PricingSection', () => ({ PricingSection: () => <h2>Pricing</h2> }));
vi.mock('@/features/settings/ResearchSection', () => ({ ResearchSection: () => <h2>Research</h2> }));
vi.mock('@/features/settings/WriterSection', () => ({ WriterSection: () => <h2>Writer</h2> }));
vi.mock('@/features/settings/SpendingSection', () => ({ SpendingSection: () => <h2>AI spending</h2> }));
vi.mock('@/features/settings/TemplatesSection', () => ({ TemplatesSection: () => <h2>Shooting templates</h2> }));
vi.mock('@/features/settings/dimensions/MeasurementsPage', () => ({ MeasurementsPage: () => <h2>Measurements</h2> }));
vi.mock('@/features/settings/IllustratorSection', () => ({ IllustratorSection: () => <h2>Illustrator</h2> }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { SettingsPage } from '@/features/settings/SettingsPage';
import { getSettings } from '@/services/settings';
import { workKeySet, workPauseReasons, workSettingsGet, workSettingsSave, workTest, workWorkers } from '@/services/work';
import { choose, optionsOf } from '@/test/select';
import { ManagerPage } from '../ManagerPage';

const APP_SETTINGS = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
  preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
  output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
  effective_preview_delay_s: 15, theme: 'light', sku_prefix: null,
  integration: { kind: 'shopify', shop_domain: 'example.myshopify.com', api_version: '2026-10', client_id: 'id', client_secret: 'secret', condition_photos_key: 'custom.damage_report' },
  research: {},
} as Settings;

const A = { worker_id: 'wrk-a', username: 'photographer-a' };
const B = { worker_id: 'wrk-b', username: 'photographer-b' };
const REASON = { id: 'rsn-photos', name: 'Product photos' };
const ASLEEP = 'Manager is asleep · Test connection wakes it';
const NEEDS = 'Needs a key, a photographer and a pause reason';

/** No key, nothing chosen (what a Mac that never opened the page has). */
const NOT_CONNECTED: WorkSettings = {
  enabled: false, server: 'https://manager.test', wake_server: 'https://wake.test', photographers: [], current: null,
  pause_reason: null, idle_minutes: 10, key_stored: false,
  status: { connection: 'not_connected', detail: null, off: null, wake_refused: false }, held: [],
};
/** A key and photographer-a, who is shooting; no pause reason yet. */
const KEYED: WorkSettings = { ...NOT_CONNECTED, key_stored: true, photographers: [A], current: 'wrk-a', status: { ...NOT_CONNECTED.status, connection: 'configured' } };

/** The settings the Mac holds in this test: a save answers them merged with its patch, as the Mac does. */
let held: WorkSettings;
function given(settings: WorkSettings) {
  held = settings;
  vi.mocked(workSettingsGet).mockImplementation(async () => held);
}

beforeEach(() => {
  given(NOT_CONNECTED);
  vi.mocked(getSettings).mockResolvedValue(APP_SETTINGS);
  vi.mocked(workSettingsSave).mockImplementation(async (patch: WorkSettingsPatch) => (held = { ...held, ...patch } as WorkSettings));
  vi.mocked(workKeySet).mockImplementation(async () => (held = { ...held, key_stored: true, status: { ...held.status, connection: 'configured' } }));
  vi.mocked(workWorkers).mockResolvedValue([A, B]);
  vi.mocked(workPauseReasons).mockResolvedValue([REASON]);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); window.location.hash = ''; });

const pill = () => document.querySelector('.sk-status-pill') as HTMLElement;
const saveStatus = () => document.querySelector('.sk-save-status') as HTMLElement;
async function page(settings: WorkSettings = NOT_CONNECTED) {
  given(settings);
  render(<ManagerPage />);
  await screen.findByLabelText('Server address');
}

it('mg2_c3a_the_category', async () => {
  render(<SettingsPage />);
  await screen.findByLabelText('Preview recipe');
  const nav = screen.getByRole('navigation', { name: 'Settings sections' });
  const names = within(nav).getAllByRole('button').map(button => button.textContent);
  expect(names.indexOf('Manager')).toBe(names.indexOf('Pricing') + 1);
  expect(names.filter(name => name === 'Manager')).toHaveLength(1);
  expect(screen.queryByRole('heading', { name: 'Manager' })).toBeNull();
  fireEvent.click(within(nav).getByRole('button', { name: 'Manager' }));
  expect(within(nav).getByRole('button', { name: 'Manager' })).toHaveAttribute('aria-current', 'page');
  expect(await screen.findByRole('heading', { name: 'Manager', level: 2 })).toBeInTheDocument();
  await screen.findByLabelText('Server address');
});

it('mg2_c3b_not_connected', async () => {
  await page(NOT_CONNECTED);
  expect(pill().textContent).toBe('Not connected');
  expect(pill()).toHaveAttribute('data-tone', 'neutral');
  expect(pill()).toHaveAttribute('role', 'status');
  const tracking = screen.getByRole('switch', { name: 'Time tracking' });
  expect(tracking).toBeDisabled();
  expect(tracking).toHaveAttribute('aria-checked', 'false');
  expect(screen.getByText(NEEDS)).toBeInTheDocument();
});

it('mg2_c4a_addresses_save', async () => {
  await page();
  const server = screen.getByLabelText('Server address');
  fireEvent.change(server, { target: { value: 'http://127.0.0.1:8765' } });
  fireEvent.keyDown(server, { key: 'Enter' });
  await waitFor(() => expect(saveStatus().textContent).toBe('Saved'));
  expect(vi.mocked(workSettingsSave).mock.calls).toEqual([[{ server: 'http://127.0.0.1:8765' }]]);
});

it('mg2_c4b_a_refused_address', async () => {
  const refusal = 'Use an https address (http only for this Mac)';
  vi.mocked(workSettingsSave).mockRejectedValue(new Error(refusal));
  await page();
  const server = screen.getByLabelText('Server address') as HTMLInputElement;
  fireEvent.change(server, { target: { value: 'http://manager.example' } });
  fireEvent.keyDown(server, { key: 'Enter' });
  const shown = await screen.findByText(refusal);
  expect(shown.closest('.sk-form-control')).toBe(server.closest('.sk-form-control'));
  expect(server.value).toBe('http://manager.example');
  await waitFor(() => expect(saveStatus()).toHaveTextContent('Not saved'));
  expect(saveStatus()).toHaveAttribute('data-state', 'failed');
});

it('mg2_c4c_the_key', async () => {
  await page();
  const key = screen.getByLabelText('API key');
  fireEvent.change(key, { target: { value: 'mk-1' } });
  fireEvent.keyDown(key, { key: 'Enter' });
  expect(await screen.findByText('••••••••')).toBeInTheDocument();
  expect(vi.mocked(workKeySet).mock.calls).toEqual([['mk-1']]);
  expect(document.body.innerHTML).not.toContain('mk-1');
  expect(Array.from(document.querySelectorAll('input')).map(input => input.value)).not.toContain('mk-1');
});

it('mg2_c5a_test_connection_answers', async () => {
  await page(KEYED);
  const answers = [
    { test: { result: 'connected', detail: null }, text: 'Connected', tone: 'ok' },
    { test: { result: 'key_refused', detail: null }, text: 'Key refused', tone: 'error' },
    { test: { result: 'not_ready', detail: null }, text: 'Manager is not ready yet', tone: 'warn' },
    { test: { result: 'waking', detail: null }, text: 'Starting Manager…', tone: 'busy' },
    { test: { result: 'network', detail: 'Manager did not answer' }, text: 'Network error: Manager did not answer', tone: 'error' },
  ] as const;
  for (const answer of answers) {
    vi.mocked(workTest).mockResolvedValueOnce(answer.test);
    fireEvent.click(screen.getByRole('button', { name: 'Test connection' }));
    await waitFor(() => expect(pill().textContent).toBe(answer.text));
    expect(pill()).toHaveAttribute('data-tone', answer.tone);
  }
  expect(workTest).toHaveBeenCalledTimes(5);
});

it('mg2_c5b_adding_a_photographer', async () => {
  await page(KEYED);
  expect(workWorkers).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Add photographer' }));
  const select = await screen.findByRole('combobox', { name: 'Photographer to add' });
  expect(await optionsOf(select)).toEqual(['photographer-b']);
  await choose(select, 'photographer-b');
  await waitFor(() => expect(vi.mocked(workSettingsSave).mock.calls).toEqual([[{ photographers: [A, B] }]]));
  expect(workWorkers).toHaveBeenCalledTimes(1);
});

it('mg2_c5c_lists_asleep', async () => {
  vi.mocked(workWorkers).mockRejectedValue(new Error(ASLEEP));
  await page({ ...KEYED, pause_reason: REASON });
  fireEvent.click(screen.getByRole('button', { name: 'Add photographer' }));
  expect(await screen.findByText(ASLEEP)).toBeInTheDocument();
  expect(screen.queryByRole('combobox', { name: 'Photographer to add' })).toBeNull();
  // Not asked again by itself.
  await new Promise(resolve => setTimeout(resolve, 50));
  expect(workWorkers).toHaveBeenCalledTimes(1);
  fireEvent.click(screen.getByRole('button', { name: 'Add photographer' }));
  await waitFor(() => expect(workWorkers).toHaveBeenCalledTimes(2));
});

it('mg2_c6a_the_pause_reason', async () => {
  await page(KEYED);
  const field = await screen.findByRole('combobox', { name: 'Published-item work is booked as' });
  expect(vi.mocked(workPauseReasons).mock.calls).toEqual([['wrk-a']]);
  await choose(field, 'Product photos');
  await waitFor(() => expect(vi.mocked(workSettingsSave).mock.calls).toEqual([[{ pause_reason: { id: 'rsn-photos', name: 'Product photos' } }]]));
  await waitFor(() => expect(screen.getByRole('combobox', { name: 'Published-item work is booked as' })).toHaveTextContent('Product photos'));
});

it('mg2_c6b_the_switch', async () => {
  await page({ ...KEYED, pause_reason: REASON });
  const tracking = screen.getByRole('switch', { name: 'Time tracking' });
  expect(tracking).toBeEnabled();
  expect(screen.queryByText(NEEDS)).toBeNull();
  fireEvent.click(tracking);
  await waitFor(() => expect(screen.getByRole('switch', { name: 'Time tracking' })).toHaveAttribute('aria-checked', 'true'));
  expect(vi.mocked(workSettingsSave).mock.calls).toEqual([[{ enabled: true }]]);
});

it('mg2_c7a_idle_minutes', async () => {
  await page();
  const idle = screen.getByLabelText('Idle pause after');
  fireEvent.change(idle, { target: { value: '0' } });
  fireEvent.keyDown(idle, { key: 'Enter' });
  const refusal = screen.getByText('Idle pause after must be 1 to 120 minutes');
  expect(refusal.closest('.sk-form-control')).toBe(idle.closest('.sk-form-control'));
  expect(workSettingsSave).not.toHaveBeenCalled();
  fireEvent.change(idle, { target: { value: '25' } });
  fireEvent.keyDown(idle, { key: 'Enter' });
  await waitFor(() => expect(vi.mocked(workSettingsSave).mock.calls).toEqual([[{ idle_minutes: 25 }]]));
  expect(screen.queryByText('Idle pause after must be 1 to 120 minutes')).toBeNull();
});

it('mg2_c7b_an_off_reason_is_shown', async () => {
  await page({ ...KEYED, status: { ...KEYED.status, off: 'key_refused' } });
  const reason = screen.getByText('Manager refused the key');
  expect(reason.closest('.sk-status')).toBe(pill().closest('.sk-status'));
  expect(pill().compareDocumentPosition(reason) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(pill().textContent).not.toContain('Manager refused the key');
});

it('mg2_c7c_the_kit_only', async () => {
  await page({ ...KEYED, pause_reason: REASON, enabled: true });
  fireEvent.click(screen.getByRole('button', { name: 'Add photographer' }));
  await screen.findByRole('combobox', { name: 'Photographer to add' });
  const shown = document.querySelector('.mg-page') as HTMLElement;
  const KIT_BUTTONS = ['sk-quiet-button', 'sk-primary-button', 'sk-danger-button', 'sk-item-row', 'sk-switch-track', 'sk-select'];
  const buttons = Array.from(shown.querySelectorAll('button'));
  // The page's controls: Test connection, Replace key, Remove key, Add photographer, the row and its Remove, the
  // add select and its Cancel, the reason select, the switch.
  expect(buttons).toHaveLength(10);
  for (const button of buttons) expect(KIT_BUTTONS.some(name => button.classList.contains(name)), button.outerHTML).toBe(true);
  for (const control of shown.querySelectorAll('[role="switch"]')) expect(control).toHaveClass('sk-switch-track');
  const selects = Array.from(shown.querySelectorAll('[role="combobox"]'));
  expect(selects).toHaveLength(2);
  for (const select of selects) expect(select).toHaveClass('sk-select');
  expect(shown.querySelectorAll('.sk-status-pill')).toHaveLength(1);
  for (const styled of shown.querySelectorAll('[style]')) expect(styled.getAttribute('style')).not.toMatch(/color|background|border|shadow/i);
});
