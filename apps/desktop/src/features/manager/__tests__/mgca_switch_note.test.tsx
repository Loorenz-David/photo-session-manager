import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { WorkSettings } from '@/services/work';

// MGCa·U3 (plan MGCa_header_avatar_and_cards; book 09D §4, E37; master_plan_manager.md §12 SN; correction MGC3, window
// half): the time tracking switch's note names what is missing. Rows MGCa·C12, at `<ManagerPage />`; the commands are
// mocked at `services/work.ts` (never the network).

vi.mock('@/services/work', () => ({
  workSettingsGet: vi.fn(), workSettingsSave: vi.fn(), workKeySet: vi.fn(), workKeyClear: vi.fn(), workTest: vi.fn(),
  workWorkers: vi.fn(), workPauseReasons: vi.fn(async () => []), workPhotographerSet: vi.fn(),
  workTestStop: vi.fn(async () => undefined),
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { resetWindowClient, stopWindowBridge } from '@/lib/query';
import { workSettingsGet } from '@/services/work';
import { ManagerPage } from '../ManagerPage';

const A = { worker_id: 'wrk-a', username: 'photographer-a' };
const B = { worker_id: 'wrk-b', username: 'photographer-b' };
const REASON = { id: 'rsn-photos', name: 'Product photos' };
/** Nothing stored: no key, no photographer, no pause reason. */
const NOTHING: WorkSettings = {
  enabled: false, server: 'https://manager.test', wake_server: 'https://wake.test', photographers: [], current: null,
  pause_reason: null, idle_minutes: 10, key_stored: false,
  status: { connection: 'not_connected', detail: null, off: null, wake_refused: false }, held: [],
};

afterEach(() => { cleanup(); stopWindowBridge(); resetWindowClient(); vi.clearAllMocks(); });

/** Settings → Manager for these settings: its time tracking switch and the note beside it (`null`: none). */
async function page(settings: Partial<WorkSettings>) {
  vi.mocked(workSettingsGet).mockResolvedValue({ ...NOTHING, ...settings });
  render(<ManagerPage />);
  const tracking = await screen.findByRole('switch', { name: 'Time tracking' });
  const beside = tracking.closest('.mg-field-line') as HTMLElement;
  return { tracking, note: beside.querySelector('.mg-note')?.textContent ?? null };
}

it('mgca_c12a_nothing_stored', async () => {
  const { tracking, note } = await page({});
  expect(note).toBe('Needs a key, a photographer and a pause reason');
  expect(tracking).toHaveAttribute('title', 'Needs a key, a photographer and a pause reason');
  expect(tracking).toBeDisabled();
});

it('mgca_c12b_a_key_only', async () => {
  const { tracking, note } = await page({ key_stored: true });
  expect(note).toBe('Needs a photographer and a pause reason');
  expect(tracking).toHaveAttribute('title', 'Needs a photographer and a pause reason');
  expect(tracking).toBeDisabled();
});

it('mgca_c12c_nobody_chosen', async () => {
  const { tracking, note } = await page({ key_stored: true, photographers: [A, B], current: null, pause_reason: REASON });
  expect(note).toBe("Choose who's shooting in the header");
  expect(tracking).toHaveAttribute('title', "Choose who's shooting in the header");
  expect(tracking).toBeDisabled();
});

it('mgca_c12d_no_reason_and_nobody_chosen', async () => {
  const { tracking, note } = await page({ key_stored: true, photographers: [A, B], current: null, pause_reason: null });
  expect(note).toBe("Needs a pause reason · Choose who's shooting in the header");
  expect(tracking).toHaveAttribute('title', "Needs a pause reason · Choose who's shooting in the header");
  expect(tracking).toBeDisabled();
});

it('mgca_c12e_only_the_key_is_missing', async () => {
  const { tracking, note } = await page({ key_stored: false, photographers: [A], current: 'wrk-a', pause_reason: REASON });
  expect(note).toBe('Needs a key');
  expect(tracking).toHaveAttribute('title', 'Needs a key');
  expect(tracking).toBeDisabled();
});

it('mgca_c12f_complete', async () => {
  const { tracking, note } = await page({ key_stored: true, photographers: [A], current: 'wrk-a', pause_reason: REASON });
  expect(note).toBeNull();
  expect(tracking).toBeEnabled();
  expect(tracking).not.toHaveAttribute('title');
});
