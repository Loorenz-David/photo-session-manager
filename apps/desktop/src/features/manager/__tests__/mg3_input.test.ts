import { cleanup, renderHook } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';

/**
 * MG3·U4 (`plans/MG3_activity_tracker.md` C22; `master_plan_manager.md` §5 WR.2, book 09D MC-MG9 §1 (a)): the window's
 * input reaches the time tracker at once, then at most once per 15 s (leading edge).
 */

vi.mock('@/services/work', () => ({ workInput: vi.fn(async () => undefined) }));

import { useWorkInput } from '../useWorkInput';
import { workInput } from '@/services/work';

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  vi.useRealTimers();
});

it('mg3_c22a_input_signals_at_once_then_once_per_15_s', () => {
  vi.useFakeTimers();
  vi.setSystemTime(1_000_000);
  renderHook(() => useWorkInput());
  window.dispatchEvent(new KeyboardEvent('keydown', { key: 'a' }));
  expect(workInput).toHaveBeenCalledTimes(1);
  const kinds = ['keydown', 'pointerdown', 'wheel'];
  for (let i = 0; i < 10; i += 1) {
    vi.setSystemTime(1_000_000 + 1_000 * (i + 1));
    window.dispatchEvent(new Event(kinds[i % kinds.length]));
  }
  expect(workInput).toHaveBeenCalledTimes(1);
  vi.setSystemTime(1_000_000 + 15_100);
  window.dispatchEvent(new Event('pointerdown'));
  expect(workInput).toHaveBeenCalledTimes(2);
});
