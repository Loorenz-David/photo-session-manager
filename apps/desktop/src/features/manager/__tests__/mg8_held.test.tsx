import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WorkSettings } from '@/services/work';

// MG8·U2 (plan MG8_search_and_correction_screens; book 09D §7, MC-MG12 §7; master_plan_manager.md §4.9, D9): the
// completions that wait, on Settings → Manager, and their name in Health. Rows MG8·C8, C9(a), at `<ManagerPage />` and
// `<HealthPage />`; the commands are mocked at the services (never the network).

vi.mock('@/services/work', () => ({
  workSettingsGet: vi.fn(), workSettingsSave: vi.fn(), workKeySet: vi.fn(), workKeyClear: vi.fn(), workTest: vi.fn(),
  workWorkers: vi.fn(), workPauseReasons: vi.fn(async () => []), workPhotographerSet: vi.fn(), workTestStop: vi.fn(async () => undefined),
}));
vi.mock('@/services/health', () => ({ getHealth: vi.fn(), getAppPaths: vi.fn() }));
vi.mock('@/services/camera', () => ({ cameraFilesNotReceivedDismiss: vi.fn(), cameraTakeBack: vi.fn(), cameraTakeBackAvailability: vi.fn(async () => null), cameraHelperLog: vi.fn(async () => []) }));
vi.mock('@/features/conversations/ConversationsButton', () => ({ ConversationsButton: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { HealthPage } from '@/features/health/HealthPage';
import { windowClient } from '@/lib/query';
import { getAppPaths, getHealth } from '@/services/health';
import { workSettingsGet } from '@/services/work';
import { ManagerPage } from '../ManagerPage';

const SETTINGS: WorkSettings = {
  enabled: true, server: 'https://manager.test', wake_server: 'https://wake.test', photographers: [{ worker_id: 'wrk-a', username: 'photographer-a' }],
  current: 'wrk-a', pause_reason: { id: 'rsn-photos', name: 'Product photos' }, idle_minutes: 10, key_stored: true,
  status: { connection: 'connected', detail: null, off: null, wake_refused: false }, held: [],
};

beforeEach(() => { windowClient().clear(); });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('mg8_c8a_held_completions_are_listed_with_their_reason', async () => {
  vi.mocked(workSettingsGet).mockResolvedValue({ ...SETTINGS, held: [{ sku: 'PSMT-02', reason: 'key_refused' }, { sku: 'PSMT-03', reason: 'item_unclear' }] });
  render(<ManagerPage />);
  const list = await screen.findByRole('list', { name: 'Completions waiting' });
  expect(within(list).getAllByRole('listitem').map(row => row.textContent)).toEqual(['PSMT-02 · Manager refused the key', "PSMT-03 · Manager can't tell which item"]);
  expect(screen.getByText('Completions waiting')).toBeInTheDocument();
  expect(screen.getByText('Saving this page sends them again.')).toBeInTheDocument();
});

it('mg8_c8b_no_held_completion_no_section', async () => {
  vi.mocked(workSettingsGet).mockResolvedValue(SETTINGS);
  render(<ManagerPage />);
  await screen.findByRole('list', { name: 'Photographers' });
  expect(screen.queryByText('Completions waiting')).not.toBeInTheDocument();
  expect(screen.queryByText('Saving this page sends them again.')).not.toBeInTheDocument();
});

it('mg8_c9a_health_names_the_held_completions', async () => {
  const detail = '2 completion(s) to Manager waiting · Settings → Manager';
  vi.mocked(getAppPaths).mockResolvedValue({ data_dir: '/tmp/psm', database: '/tmp/psm/db', settings: '/tmp/psm/settings' });
  vi.mocked(getHealth).mockResolvedValue({ items: [{ code: 'work_completions_held', ok: false, detail }] });
  render(<HealthPage />);
  const row = (await screen.findByText(detail)).closest('.health-row')!;
  expect(row.querySelector('.health-label')).toHaveTextContent(/^Manager completions$/);
  expect(row).not.toHaveTextContent('work_completions_held');
});
