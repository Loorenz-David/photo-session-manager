import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  keepPublished: vi.fn(async () => undefined),
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { ChangedPill, changeReasons } from '@/features/sessions/ChangedPill';

afterEach(cleanup);

const none = { new_photos: 0, editor_edits: 0, new_drawings: 0, drawings_redrawn: false, app_edits: false, unrecorded: false };

describe('CR33: a drawing made or redrawn after publishing says so in its own words', () => {
  it('C5(a) one new drawing', () => {
    expect(changeReasons({ ...none, new_drawings: 1 })).toEqual(['New dimension drawing']);
  });

  it('C5(b) several new drawings', () => {
    expect(changeReasons({ ...none, new_drawings: 3 })).toEqual(['3 new dimension drawings']);
  });

  it('C5(c) a redrawn drawing', () => {
    expect(changeReasons({ ...none, drawings_redrawn: true })).toEqual(['Dimension drawing redrawn']);
  });

  it('C5(d) every reason, in order', () => {
    expect(
      changeReasons({ ...none, new_photos: 1, editor_edits: 1, new_drawings: 2, drawings_redrawn: true, app_edits: true }),
    ).toEqual([
      '1 new photo',
      '1 photo edited in Capture One',
      '2 new dimension drawings',
      'Dimension drawing redrawn',
      'edited in the app',
    ]);
  });

  it('C6(a) the pill names the drawing', () => {
    render(<ChangedPill sessionId={4} changes={{ ...none, new_drawings: 1 }} />);
    expect(screen.getByText('Changed after publishing · New dimension drawing')).toBeInTheDocument();
    expect(screen.queryByText(/edited in the app/)).toBeNull();
  });
});
