// SC9·C1, C2(a)–(c) (`plans/SC9_cleanup_in_editor_and_shooting.md`; book `10L` §Design, §What the photographer gets 3–4,
// 6, SR7, SR14; `10M` MC-SR11 §1, §5): the clean-up summary's one sentence (`summaryText`, a core mechanism), and the
// clean-up block of the Look section — the Clean-up switch, the Even background override and the disabled block of a
// Condition photo and a Capture One photo. The studio service is mocked.
import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { CleanupView } from '@/services/studio';

vi.mock('@/services/studio', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/studio')>()),
  cleanupSetEnabled: vi.fn(),
  cleanupSetEvening: vi.fn(),
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { cleanupSetEnabled, cleanupSetEvening } from '@/services/studio';
import { CleanupBlock } from '../CleanupBlock';
import { summaryText, type CleanupSummaryView } from '../useCleanup';

afterEach(() => { cleanup(); vi.clearAllMocks(); });

const region = (method: string | null, finders = ['colour']) => ({ kind_id: 4, x: 0.3, y: 0.7, w: 0.05, h: 0.1, finders, confidence: 0.9, method });

const base: CleanupSummaryView = { enabled: true, status: 'applied', reasons: [], found: [], evening: false, condition: false, native: true };

describe('SC9·C1 summaryText', () => {
  it('sc9_c1_two_rollers_by_the_surrounding_floor_and_one_thing_outside_the_set', () => {
    expect(summaryText({ ...base, found: [region('surround@1'), region('surround@1')], outside: 1 }))
      .toBe('2 rollers removed (surrounding floor) · 1 thing outside the set replaced');
  });
  it('sc9_c1_evened_only', () => {
    expect(summaryText({ ...base, evening: true })).toBe('Background evened');
  });
  it('sc9_c1_none_found', () => {
    expect(summaryText({ ...base, status: 'none_found' })).toBe('Nothing to clean');
  });
  it('sc9_c1_check_with_similar_colour', () => {
    expect(summaryText({ ...base, status: 'check', reasons: ['similar_colour'], found: [region('surround@1')] }))
      .toBe('Check clean-up: roller near a part of similar colour');
  });
  it('sc9_c1_a_condition_photo', () => {
    expect(summaryText({ ...base, condition: true, found: [region('surround@1')] })).toBe('Condition photos are never cleaned');
  });
  it('sc9_c1_clean_up_switched_off', () => {
    expect(summaryText({ ...base, enabled: false, status: null })).toBe('Clean-up is off for this photo');
  });
});

function view(over: Partial<CleanupView> = {}): CleanupView {
  return { photo_id: 1, enabled: true, even_override: null, evening: false, status: 'applied', reasons: [], found: [region('surround@1')], summary: { rollers: 1, rebuilt: 1, unresolved: 0 }, ...over };
}

function renderBlock(cleanupView: CleanupView | undefined, over: { native?: boolean; condition?: boolean } = {}) {
  return render(<CleanupBlock photoId={1} cleanup={cleanupView} native={over.native ?? true} condition={over.condition ?? false} showing={false}
    onShowChanges={() => undefined} marking={false} onMarkRoller={() => undefined} canMark />);
}

const block = () => screen.getByRole('group', { name: 'Clean-up' });

describe('SC9·C2 the clean-up block', () => {
  it('sc9_c2a_turning_the_switch_off_sends_one_cleanup_set_enabled_false', async () => {
    vi.mocked(cleanupSetEnabled).mockResolvedValue(view({ enabled: false, status: null, found: [] }));
    renderBlock(view());
    const toggle = within(block()).getByRole('switch', { name: 'Clean-up' });
    expect(toggle).toHaveAttribute('aria-checked', 'true');
    fireEvent.click(toggle);
    await waitFor(() => expect(cleanupSetEnabled).toHaveBeenCalledTimes(1));
    expect(cleanupSetEnabled).toHaveBeenCalledWith(1, false);
  });

  it('sc9_c2b_even_background_follows_the_studio_setting_then_the_photo_then_the_studio_again', async () => {
    vi.mocked(cleanupSetEvening).mockResolvedValue(view());
    const { rerender } = renderBlock(view({ evening: false, even_override: null }));
    const even = () => within(block()).getByRole('switch', { name: 'Even background' });
    expect(even()).toHaveAttribute('aria-checked', 'false');
    expect(block()).toHaveTextContent('Even background · studio setting');
    expect(within(block()).queryByRole('button', { name: 'Use the studio setting' })).toBeNull();
    fireEvent.click(even());
    await waitFor(() => expect(cleanupSetEvening).toHaveBeenCalledTimes(1));
    expect(cleanupSetEvening).toHaveBeenLastCalledWith(1, true);
    // The answer: the photo overrides the set.
    rerender(<CleanupBlock photoId={1} cleanup={view({ evening: true, even_override: true })} native condition={false} showing={false}
      onShowChanges={() => undefined} marking={false} onMarkRoller={() => undefined} canMark />);
    expect(even()).toHaveAttribute('aria-checked', 'true');
    fireEvent.click(within(block()).getByRole('button', { name: 'Use the studio setting' }));
    await waitFor(() => expect(cleanupSetEvening).toHaveBeenCalledTimes(2));
    expect(cleanupSetEvening).toHaveBeenLastCalledWith(1, null);
  });

  it('sc9_c2c_a_condition_photo_has_every_control_disabled', () => {
    renderBlock(view(), { condition: true });
    expect(within(block()).getByRole('switch', { name: 'Clean-up' })).toBeDisabled();
    expect(within(block()).getByRole('button', { name: 'Show changes' })).toBeDisabled();
    expect(within(block()).getByRole('button', { name: 'Mark roller' })).toBeDisabled();
    expect(block()).toHaveTextContent('Condition photos are never cleaned');
  });

  it('sc9_c2c_a_capture_one_photo_has_every_control_disabled_and_reads_needs_native_development', () => {
    renderBlock(view({ enabled: false, status: null, found: [] }), { native: false });
    expect(within(block()).getByRole('switch', { name: 'Clean-up' })).toBeDisabled();
    expect(within(block()).getByRole('button', { name: 'Show changes' })).toBeDisabled();
    expect(within(block()).getByRole('button', { name: 'Mark roller' })).toBeDisabled();
    expect(block()).toHaveTextContent('Clean-up needs native development');
  });
});
