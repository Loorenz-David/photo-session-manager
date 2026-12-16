/**
 * UCg·C8(a) — the Mac's ⋯ tape menu shows the new `searching` status (`plans/UCg_tape_attends.md` U3; book 10I
 * §Corrections 14 "the status while searching says what to do", D-R5). A regression guard for the new wire value; the
 * muted dot is the `[data-status='searching']` selector in `measuring.css`. Services mocked; the run's snapshot arrives
 * through the mocked `onMeasuringChanged`, the tape's state is the window's kept answer.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/measuring', async () => (await import('./serviceMock')).measuringMock());
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationsList: vi.fn(() => new Promise(() => undefined)), illustrationPointsGet: vi.fn(() => new Promise(() => undefined)),
  onIllustrationsChanged: vi.fn(async () => () => undefined),
  illustrationUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn() }) }));

import { qk, windowClient } from '@/lib/query';
import { MeasuringHost } from '../MeasuringHost';
import { snapshotOf, tapeOf } from './fixtures';
import { emitMeasuring, resetMeasuringEvents } from './serviceMock';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

describe('UCg·C8(a) the Mac menu while the tape is searched for', () => {
  it('ucg_c8a_the_menu_shows_searching_with_its_dot', async () => {
    windowClient().setQueryData(qk.tape(), tapeOf({ status: 'searching', name: 'T1M', battery: null, text: "Searching — press the tape's button" }));
    render(<MeasuringHost />);
    await act(async () => { emitMeasuring(snapshotOf({ rev: 9100, run: { run_id: 3, page: 'dimensions', phase: 'ready', views: { mac: true, phones: [] } } })); });
    fireEvent.click(screen.getByRole('button', { name: 'More options' }));
    const menu = await screen.findByRole('dialog', { name: 'More options' });
    expect(within(menu).getByText("Searching — press the tape's button")).toBeInTheDocument();
    expect(menu.querySelector('.mt-menu-dot')).toHaveAttribute('data-status', 'searching');
    // Searching is not a needs-action status: no mark on the ⋯ button.
    expect(screen.getByRole('button', { name: 'More options' })).not.toHaveAttribute('data-needs-action');
  });
});
