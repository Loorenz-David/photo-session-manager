import { act, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { Toaster } from '@/components/ui/sonner';

// CR19·C7 (AX1): the Mac's toast when the camera did not take the picture.
const listeners = vi.hoisted(() => ({ notTaken: [] as Array<(event: { capture_id: string }) => void> }));
vi.mock('@/services/events', () => ({
  onCaptureNotTaken: vi.fn(async (handler: (event: { capture_id: string }) => void) => {
    listeners.notTaken.push(handler);
    return () => undefined;
  }),
}));

import { CaptureToasts } from '../CaptureToasts';

afterEach(() => {
  listeners.notTaken.length = 0;
});

describe('CR19 the camera did not take the picture (Mac)', () => {
  it('cr19_c7a_the_mac_shows_one_toast', async () => {
    render(<><Toaster /><CaptureToasts /></>);
    await vi.waitFor(() => expect(listeners.notTaken).toHaveLength(1));
    act(() => listeners.notTaken[0]({ capture_id: 'c1' }));
    const toasts = await screen.findAllByText('The camera did not take the picture');
    expect(toasts).toHaveLength(1);
    expect(toasts[0].textContent).toBe('The camera did not take the picture');
  });
});
