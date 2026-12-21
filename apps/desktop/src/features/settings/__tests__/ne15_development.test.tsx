/**
 * NE15·C1, C2 (`plans/NE15_source_screens.md`; book `10K` ND11, ND12; `10M` MC-ND14 §1; master plan §4.7, PC-9):
 * Settings › Capture One › Development (the source for new sessions, the shadow previews switch) and the readiness card.
 * The settings and develop services are mocked; the cards read through `lib/query`.
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn() }));
vi.mock('@/services/develop', async importOriginal => ({
  ...await importOriginal<typeof import('@/services/develop')>(), readinessGet: vi.fn(), readinessMarkLookApproved: vi.fn(),
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { readinessGet, readinessMarkLookApproved, type Readiness } from '@/services/develop';
import { getSettings, saveSettings, type Settings } from '@/services/settings';
import { DevelopmentCard } from '../development/DevelopmentCard';
import { ReadinessCard } from '../development/ReadinessCard';

/** Settings as read from a `settings.json` with no `development` key (the read leaves it out). */
const NO_DEVELOPMENT = {
  camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 },
  document_id: null, effective_document_id: '/tmp/doc', default_document_id: '/tmp/doc',
  preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
  output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15,
  effective_preview_delay_s: 15, theme: 'light', sku_prefix: null, integration: null,
} as unknown as Settings;

const withDevelopment = (source: string) => ({ ...NO_DEVELOPMENT, development: { source, shadow_previews: true, main_look: null, condition_look: null } }) as Settings;

/** C2(a)'s report: M-ND1 120 developed over 3 days, 0 failed (not passed); no baseline; speed passed; not approved. */
const NOT_READY: Readiness = {
  ready: false,
  nd1: { developed: 120, failed: 0, days_covered: 3, passed: false },
  nd2: { camera_key: null, delta_e_mean: null, delta_e_max: null, passed: false, message: null },
  nd3: { approved: false, approved_at: null },
  nd4: { arrival_p95_ms: 900, interactive_p95_ms: 80, output_p95_ms: 2100, samples: [200, 200, 200], passed: true },
};

const ALL_PASSED: Readiness = {
  ready: true,
  nd1: { developed: 640, failed: 0, days_covered: 15, passed: true },
  nd2: { camera_key: 'SONY|ILCE-7RM5', delta_e_mean: 1.4, delta_e_max: 3.2, passed: true, message: null },
  nd3: { approved: true, approved_at: 1_700_000_000 },
  nd4: { arrival_p95_ms: 900, interactive_p95_ms: 80, output_p95_ms: 2100, samples: [200, 200, 200], passed: true },
};

const sourceButton = (name: string) => within(screen.getByRole('group', { name: 'New sessions are developed by' })).getByRole('button', { name });

beforeEach(() => {
  vi.mocked(saveSettings).mockImplementation(async patch => withDevelopment((patch.development?.source as string) ?? 'capture_one'));
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

describe('NE15·C1 the Development card', () => {
  it('ne15_c1a_no_development_key_reads_capture_one_and_shadow_on', async () => {
    vi.mocked(getSettings).mockResolvedValue(NO_DEVELOPMENT);
    render(<DevelopmentCard />);
    await waitFor(() => expect(sourceButton('Capture One')).toBeEnabled());
    expect(sourceButton('Capture One')).toHaveAttribute('aria-pressed', 'true');
    expect(sourceButton('Session Manager')).toHaveAttribute('aria-pressed', 'false');
    expect(screen.getByRole('switch', { name: 'Also make a native preview of Capture One photos, to compare' })).toHaveAttribute('aria-checked', 'true');
    expect(saveSettings).not.toHaveBeenCalled();
  });

  it('ne15_c1b_choosing_session_manager_saves_the_source_once_and_shows_the_note', async () => {
    vi.mocked(getSettings).mockResolvedValue(withDevelopment('capture_one'));
    render(<DevelopmentCard />);
    await waitFor(() => expect(sourceButton('Session Manager')).toBeEnabled());
    fireEvent.click(sourceButton('Session Manager'));
    expect(saveSettings).toHaveBeenCalledTimes(1);
    expect(saveSettings).toHaveBeenCalledWith({ development: { source: 'native' } });
    await waitFor(() => expect(sourceButton('Session Manager')).toHaveAttribute('aria-pressed', 'true'));
    expect(screen.getByText('Open sessions keep their source until you switch them. Published photos never change by themselves.')).toBeInTheDocument();
  });
});

describe('NE15·C2 the readiness card', () => {
  const rows = () => within(screen.getByRole('list', { name: 'Readiness' })).getAllByRole('listitem');

  it('ne15_c2a_a_report_not_ready_lists_the_four_rows_and_what_has_not_passed', async () => {
    vi.mocked(readinessGet).mockResolvedValue(NOT_READY);
    render(<ReadinessCard />);
    await screen.findByText('Not ready yet: every photo develops, colour from the chart, your look approved');
    const shown = rows();
    expect(shown).toHaveLength(4);
    expect(shown.map(row => row.querySelector('.sk-item-title')?.textContent)).toEqual([
      'Every photo develops', 'Colour from the chart', 'Speed on this Mac', 'Your look approved',
    ]);
    expect(shown[0]).toHaveTextContent('Not yet');
    expect(shown[0]).toHaveTextContent('120 developed · 3 days · 0 failed');
    expect(shown[1]).toHaveTextContent('Not yet');
    expect(shown[1]).toHaveTextContent('Not calibrated yet');
    expect(shown[2]).toHaveTextContent('Passed');
    expect(shown[2]).toHaveTextContent('p95 · arrival 900 ms · adjusting 80 ms · output 2100 ms');
    expect(shown[3]).toHaveTextContent('Not yet');
    expect(within(shown[3]).getByRole('switch', { name: 'I compared about 30 items and approve the look' })).toHaveAttribute('aria-checked', 'false');
  });

  it('ne15_c2b_all_passed_reads_ready_and_switches_nothing', async () => {
    vi.mocked(readinessGet).mockResolvedValue(ALL_PASSED);
    vi.mocked(getSettings).mockResolvedValue(withDevelopment('capture_one'));
    render(<><DevelopmentCard /><ReadinessCard /></>);
    await screen.findByText('Ready to switch');
    expect(screen.queryByText(/Not ready yet/)).toBeNull();
    await waitFor(() => expect(sourceButton('Capture One')).toBeEnabled());
    expect(sourceButton('Capture One')).toHaveAttribute('aria-pressed', 'true');
    expect(sourceButton('Session Manager')).toHaveAttribute('aria-pressed', 'false');
    expect(saveSettings).not.toHaveBeenCalled();
  });

  it('ne15_c2c_ticking_the_approval_marks_the_look_approved_once', async () => {
    vi.mocked(readinessGet).mockResolvedValue(NOT_READY);
    vi.mocked(readinessMarkLookApproved).mockResolvedValue({ ...NOT_READY, nd3: { approved: true, approved_at: 1_700_000_000 } });
    render(<ReadinessCard />);
    const mark = await screen.findByRole('switch', { name: 'I compared about 30 items and approve the look' });
    fireEvent.click(mark);
    expect(readinessMarkLookApproved).toHaveBeenCalledTimes(1);
    expect(readinessMarkLookApproved).toHaveBeenCalledWith(true);
    await waitFor(() => expect(mark).toHaveAttribute('aria-checked', 'true'));
  });
});
