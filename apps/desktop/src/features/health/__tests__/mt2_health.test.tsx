/**
 * MT2·C13(a) — Health names the tape's entry (`plans/MT2_mac_measuring.md` U3; book 10I MC-MT5).
 */
import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';

vi.mock('@/services/health', () => ({ getHealth: vi.fn(), getAppPaths: vi.fn(async () => ({ data_dir: '/tmp/psm', database: '/tmp/psm/db', settings: '/tmp/psm/settings' })) }));
vi.mock('@/services/camera', () => ({ cameraFilesNotReceivedDismiss: vi.fn(), cameraTakeBack: vi.fn(), cameraTakeBackAvailability: vi.fn(async () => null), cameraHelperLog: vi.fn(async () => []) }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { getHealth } from '@/services/health';
import { HealthPage } from '../HealthPage';

afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('mt2_c13a_the_tape_entry_reads_measuring_tape_with_the_backends_sentence', async () => {
  const sentence = 'Measuring tape: Switch the tape to APP in its Bluetooth menu';
  vi.mocked(getHealth).mockResolvedValue({ items: [{ code: 'tape', ok: false, detail: sentence }] });
  render(<HealthPage />);
  const row = (await screen.findByText(sentence)).closest('.health-row')!;
  expect(row.querySelector('.health-label')).toHaveTextContent(/^Measuring tape$/);
  expect(row.querySelector('.health-detail')).toHaveTextContent(sentence);
});
