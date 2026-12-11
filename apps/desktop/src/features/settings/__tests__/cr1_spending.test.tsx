import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Settings } from '@/services/settings';
import type { SpendingReport } from '@/services/research';

vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn(), pickSessionFile: vi.fn() }));
vi.mock('@/services/styles', () => ({ listStyles: vi.fn(async () => ({ user: [], built_in: [] })) }));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchSpending: vi.fn() }));
vi.mock('../CameraSection', () => ({ CameraSection: () => null }));
vi.mock('../ResearchSection', () => ({ ResearchSection: () => null }));
vi.mock('../WriterSection', () => ({ WriterSection: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));
import { SettingsPage } from '../SettingsPage';
import { getSettings } from '@/services/settings';
import { qk, windowClient } from '@/lib/query';
import { forgetViews } from '@/lib/instant/changes';
import { researchSpending } from '@/services/research';

const shown = { camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 }, document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc', preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1', output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15, effective_preview_delay_s: 15, theme: 'light', sku_prefix: null, integration: null, research: {} } as Settings;
const source = (research: number, writer: number, search: number) => [
  { source: 'research', micro_usd: research }, { source: 'writer', micro_usd: writer }, { source: 'search_window', micro_usd: search },
];
const period = (total_micro_usd: number) => ({ total_micro_usd, by_source: source(total_micro_usd, 0, 0), by_stage: [], earlier_micro_usd: 0 });
const report: SpendingReport = { today: period(120_000), month: period(250_000), total: period(2_500_000), sessions: [] };
beforeEach(() => { window.location.hash = '#/settings'; vi.mocked(getSettings).mockResolvedValue(shown); vi.mocked(researchSpending).mockResolvedValue(report); });
afterEach(() => { cleanup(); vi.clearAllMocks(); });
function nav() { return screen.getByRole('navigation', { name: 'Settings sections' }); }
async function open() { render(<SettingsPage />); const navigation = await screen.findByRole('navigation', { name: 'Settings sections' }); fireEvent.click(within(navigation).getByRole('button', { name: 'AI spending' })); return screen.findByRole('region', { name: 'Today' }); }

it('cr1_c8a_spending_nav_opens_and_shows_three_period_totals', async () => {
  await open();
  const labels = within(nav()).getAllByRole('button').map(button => button.textContent);
  // AI spending sits between Writer and Shooting templates (Dimensions and Illustrator follow since 08D).
  expect(labels.slice(labels.indexOf('AI spending') - 1, labels.indexOf('AI spending') + 2)).toEqual(['Writer', 'AI spending', 'Shooting templates']);
  expect(researchSpending).toHaveBeenCalledTimes(1);
  expect(screen.getByRole('heading', { name: 'Today $0.12' })).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'This month $0.25' })).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'Total $2.50' })).toBeInTheDocument();
  // CR30 (re-derived): the settings are the window's kept answer; another app's settings need a fresh window (a reload).
  cleanup(); forgetViews(); vi.mocked(getSettings).mockResolvedValue({ ...shown, research: undefined });
  render(<SettingsPage />);
  await screen.findByLabelText('Preview recipe');
  expect(within(nav()).queryByRole('button', { name: 'AI spending' })).not.toBeInTheDocument();
});

it('cr1_c8b_source_rows_format_small_and_zero_costs', async () => {
  vi.mocked(researchSpending).mockResolvedValue({ ...report, today: { ...period(1_205_000), by_source: source(1_200_000, 5_000, 0) } });
  const today = await open();
  expect(within(today).getByText('Research $1.20')).toBeInTheDocument();
  expect(within(today).getByText('Writer < $0.01')).toBeInTheDocument();
  expect(within(today).getByText('Search window $0.00')).toBeInTheDocument();
});

it('cr1_c8c_stage_and_earlier_rows_follow_the_report', async () => {
  vi.mocked(researchSpending).mockResolvedValue({ ...report, today: { ...period(1_000_000), by_stage: [{ stage: 'observe', micro_usd: 600_000 }, { stage: 'decide', micro_usd: 400_000 }] } });
  let today = await open();
  expect(within(today).getByText('Look at photos $0.60')).toBeInTheDocument();
  expect(within(today).getByText('Decide $0.40')).toBeInTheDocument();
  expect(within(today).queryByText(/Earlier runs/)).not.toBeInTheDocument();
  vi.mocked(researchSpending).mockResolvedValue({ ...report, today: { ...period(1_007_000), by_stage: [{ stage: 'observe', micro_usd: 600_000 }, { stage: 'decide', micro_usd: 400_000 }], earlier_micro_usd: 7_000 } });
  // CR30 (QC3): the report changes with `research_changed` (a run's cost), which marks the kept report stale (the
  // bridge's entry, here as it does it); AI spending shown again reads it.
  void windowClient().invalidateQueries({ queryKey: qk.spending(), exact: true, refetchType: 'none' });
  fireEvent.click(within(nav()).getByRole('button', { name: 'Writer' }));
  fireEvent.click(within(nav()).getByRole('button', { name: 'AI spending' }));
  today = await screen.findByRole('region', { name: 'Today' });
  await waitFor(() => expect(within(today).getByText('Earlier runs (not split by stage) < $0.01')).toBeInTheDocument());
});

it('cr1_c8d_costliest_session_opens_its_workspace', async () => {
  vi.mocked(researchSpending).mockResolvedValue({ ...report, sessions: [{ session_id: 12, name: 'Chair', sku: 'C1-281126', micro_usd: 2_500_000 }] });
  await open(); fireEvent.click(screen.getByRole('button', { name: 'Chair · C1-281126 $2.50' }));
  expect(window.location.hash).toBe('#/session/12');
});

it('cr1_c8e_zero_report_says_no_costs_yet', async () => {
  vi.mocked(researchSpending).mockResolvedValue({ today: period(0), month: period(0), total: period(0), sessions: [] });
  await open(); expect(screen.getByText('No AI costs yet')).toBeInTheDocument();
});
