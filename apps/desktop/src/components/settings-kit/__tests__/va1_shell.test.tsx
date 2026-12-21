import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { SettingsNav, type Level2 } from '@/components/settings-kit';
import { SettingsPage } from '@/features/settings/SettingsPage';
import { openSettingsSection } from '@/features/settings/SettingsNav';
import { getSettings, saveSettings, type Settings } from '@/services/settings';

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

const WITH_RESEARCH = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
  preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
  output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
  effective_preview_delay_s: 15, theme: 'light', sku_prefix: null,
  integration: { kind: 'shopify', shop_domain: 'example.myshopify.com', api_version: '2026-10', client_id: 'id', client_secret: 'secret', condition_photos_key: 'custom.damage_report' },
  research: {},
} as Settings;
const { research: _research, ...withoutResearch } = WITH_RESEARCH;
const WITHOUT_RESEARCH = withoutResearch as Settings;

const ALL = ['Capture One', 'Camera', 'Phone', 'Export and previews', 'Shopify', 'Pricing', 'Manager', 'Storage', 'Research', 'Writer', 'AI spending', 'Shooting templates', 'Looks', 'Studio set', 'Dimensions', 'Tape', 'Illustrator'];

beforeEach(() => {
  vi.mocked(getSettings).mockResolvedValue(WITH_RESEARCH);
  vi.mocked(saveSettings).mockImplementation(async patch => ({ ...WITH_RESEARCH, ...patch } as Settings));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); window.location.hash = ''; });

function nav() { return screen.getByRole('navigation', { name: 'Settings sections' }); }
function navButton(name: string) { return within(nav()).getByRole('button', { name }); }
function sections() { return Array.from(document.querySelectorAll('[data-section]')); }
function activeSections() { return sections().filter(section => section.getAttribute('data-active') === 'true').map(section => section.getAttribute('data-section')); }
async function opened() { await screen.findByLabelText('Preview recipe'); }

it('va1_c13a_level_one_lists_every_category', async () => {
  const first = render(<SettingsPage />);
  await opened();
  const buttons = within(nav()).getAllByRole('button');
  expect(buttons.map(button => button.textContent)).toEqual(ALL);
  for (const name of ALL) expect(navButton(name).textContent).toBe(name);
  expect(navButton('Capture One')).toHaveAttribute('aria-current', 'page');
  expect(buttons.filter(button => button.hasAttribute('aria-current'))).toHaveLength(1);
  first.unmount();
  cleanup();

  const { forgetViews } = await import('@/lib/instant/changes');
  forgetViews();
  vi.mocked(getSettings).mockResolvedValue(WITHOUT_RESEARCH);
  render(<SettingsPage />);
  await opened();
  expect(within(nav()).getAllByRole('button').map(button => button.textContent)).toEqual(
    ['Capture One', 'Camera', 'Phone', 'Export and previews', 'Shopify', 'Pricing', 'Manager', 'Storage', 'Shooting templates', 'Looks', 'Studio set', 'Dimensions', 'Tape']);
});

it('va1_c13b_an_old_page_in_the_slot', async () => {
  render(<SettingsPage />);
  await opened();
  // VA2: Dimensions has its own pages (no old section); the twelve others stay mounted, and (MT2) Tape's.
  expect(sections()).toHaveLength(13);
  expect(activeSections()).toEqual(['capture-one']);
  fireEvent.click(navButton('Shopify'));
  expect(navButton('Shopify')).toHaveAttribute('aria-current', 'page');
  expect(activeSections()).toEqual(['shopify']);
  expect(sections().filter(section => section.getAttribute('data-active') === 'false')).toHaveLength(12);
  expect(screen.getByLabelText('Shop domain').closest('[data-section]')).toHaveAttribute('data-section', 'shopify');
  expect(screen.getByTestId('settings-footer')).toHaveAttribute('data-active', 'true');
  fireEvent.click(navButton('Pricing'));
  expect(activeSections()).toEqual(['pricing']);
  expect(screen.getByTestId('settings-footer')).toHaveAttribute('data-active', 'false');
});

it('va1_c13c_opened_on_a_section', async () => {
  openSettingsSection('pricing');
  expect(window.location.hash).toBe('#/settings');
  render(<SettingsPage />);
  await opened();
  expect(navButton('Pricing')).toHaveAttribute('aria-current', 'page');
  expect(activeSections()).toEqual(['pricing']);
  // VA2: Dimensions drills down to its Level 2 now (VA2·C12(a)); a category that is one page shows the switch.
  act(() => openSettingsSection('storage'));
  expect(navButton('Storage')).toHaveAttribute('aria-current', 'page');
  expect(navButton('Pricing')).not.toHaveAttribute('aria-current');
  expect(activeSections()).toEqual(['storage']);
});

// ── The kit's SettingsNav with a Level 2 (SH.3, SH.6) ───────────────────────────────────────────────────

const ITEMS = [{ id: 'shopify', label: 'Shopify' }, { id: 'dimensions', label: 'Dimensions' }];

function dimensions() {
  const calls = { back: vi.fn(), measurements: vi.fn(), front: vi.fn(), add: vi.fn(), scope: vi.fn() };
  const detail: Level2 = {
    title: 'Dimensions',
    onBack: calls.back,
    items: [
      { kind: 'link', id: 'measurements', label: 'Measurements', count: 6, onSelect: calls.measurements },
      { kind: 'group', label: 'Views' },
      { kind: 'rich', id: 'view-1', name: 'Front', sub: 'Shot 1 · Front', onSelect: calls.front },
      { kind: 'add', label: '+ New view', onSelect: calls.add },
    ],
  };
  return { calls, detail };
}

it('va1_c14a_level_two_drill_down', () => {
  const { detail } = dimensions();
  render(<SettingsNav items={ITEMS} active="dimensions" onSelect={vi.fn()} detail={detail} />);
  expect(nav()).toHaveAttribute('data-level', '2');
  const back = navButton('Settings');
  expect(back.textContent).toBe('‹ Settings');
  expect(within(nav()).getByRole('heading', { name: 'Dimensions' })).toBeInTheDocument();
  const measurements = navButton('Measurements 6');
  expect(within(measurements).getByText('6')).toBeInTheDocument();
  expect(within(nav()).getByText('Views').closest('button')).toBeNull();
  const front = within(nav()).getByRole('button', { name: /Front/ });
  expect(within(front).getByText('Front')).toBeInTheDocument();
  expect(within(front).getByText('Shot 1 · Front')).toBeInTheDocument();
  expect(navButton('+ New view')).toBeInTheDocument();
  // Level 1 is out of view: its rows are not offered.
  expect(within(nav()).queryByRole('button', { name: 'Shopify' })).toBeNull();
});

it('va1_c14b_level_two_actions', () => {
  const { calls, detail } = dimensions();
  const onSelect = vi.fn();
  render(<SettingsNav items={ITEMS} active="dimensions" onSelect={onSelect} detail={detail} />);
  fireEvent.click(navButton('Measurements 6'));
  fireEvent.click(within(nav()).getByRole('button', { name: /Front/ }));
  fireEvent.click(navButton('+ New view'));
  fireEvent.click(navButton('Settings'));
  expect(calls.measurements).toHaveBeenCalledTimes(1);
  expect(calls.front).toHaveBeenCalledTimes(1);
  expect(calls.add).toHaveBeenCalledTimes(1);
  expect(calls.back).toHaveBeenCalledTimes(1);
  expect(onSelect).not.toHaveBeenCalled();
});

it('va1_c14c_the_scope_picker', async () => {
  const { calls, detail } = dimensions();
  render(<SettingsNav items={ITEMS} active="dimensions" onSelect={vi.fn()}
    detail={{ ...detail, scope: { label: 'Item type', value: 'table', options: [{ value: 'table', label: 'table' }, { value: 'chest', label: 'chest' }], onChange: calls.scope } }} />);
  const picker = within(nav()).getByRole('combobox', { name: 'Item type' });
  expect(picker).toHaveTextContent('table');
  fireEvent.click(picker);
  fireEvent.click(await screen.findByRole('option', { name: 'chest' }));
  expect(calls.scope.mock.calls).toEqual([['chest']]);
});

it('va1_c14d_back_to_level_one', () => {
  const { detail } = dimensions();
  const onSelect = vi.fn();
  const shown = render(<SettingsNav items={ITEMS} active="dimensions" onSelect={onSelect} detail={detail} />);
  shown.rerender(<SettingsNav items={ITEMS} active="dimensions" onSelect={onSelect} detail={null} />);
  expect(nav()).toHaveAttribute('data-level', '1');
  expect(within(nav()).getAllByRole('button').map(button => button.textContent)).toEqual(['Shopify', 'Dimensions']);
  expect(navButton('Dimensions')).toHaveAttribute('aria-current', 'page');
  fireEvent.click(navButton('Shopify'));
  expect(onSelect.mock.calls).toEqual([['shopify']]);
});
