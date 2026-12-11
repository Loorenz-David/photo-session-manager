import { describe, expect, it, vi } from 'vitest';
import { qk } from '../keys';
import { windowClient } from '../client';
import { guideExampleChanged, guideDraftsChanged } from '../bridge';
import { reads } from '../reads';

vi.mock('@/services/viewSetup', () => ({
  viewExampleGet: vi.fn(async () => null),
  viewExampleSources: vi.fn(async () => []),
  viewExampleOutline: vi.fn(async () => ({ width: 1, height: 1, rows: [[]] })),
  viewLinesOnExample: vi.fn(async () => []),
  viewDrafts: vi.fn(async () => []),
  onGuideExampleChanged: vi.fn(async () => () => {}),
  onGuideDraftsChanged: vi.fn(async () => () => {}),
}));

describe('VA3a view setup query bridge', () => {
  it('va3a_c21c_reads_use_their_argument_keys', async () => {
    expect(reads.viewExample(3, 1).queryKey).toEqual(qk.viewExample(3, 1));
    expect(reads.viewDrafts(3, null).queryKey).toEqual(qk.viewDrafts(3, null));
    await reads.viewExample(3, 1).queryFn!({} as never);
    await reads.viewDrafts(3, null).queryFn!({} as never);
    const service = await import('@/services/viewSetup');
    expect(service.viewExampleGet).toHaveBeenCalledWith(3, 1);
    expect(service.viewDrafts).toHaveBeenCalledWith(3, null);
  });

  it('va3a_c21d_events_invalidate_the_example_sources_drafts_and_lines', async () => {
    const keys = [
      qk.viewExample(3, 1), qk.viewExample(4, 1),
      qk.viewExampleSources('Tables', 3, 1), qk.viewExampleSources('Tables', null, 1),
      qk.viewExampleSources('Tables', 3, 2),
      qk.viewDrafts(3, null), qk.viewDrafts(3, 7), qk.viewDrafts(4, null),
      qk.viewLines(3, null), qk.viewLines(3, 7), qk.viewLines(4, null),
    ];
    keys.forEach(key => windowClient().setQueryData(key, 'old'));
    const invalid = (key: readonly unknown[]) => windowClient().getQueryCache().find({ queryKey: key, exact: true })?.state.isInvalidated;
    await guideExampleChanged(3, 1);
    expect(invalid(qk.viewExample(3, 1))).toBe(true);
    expect(invalid(qk.viewExample(4, 1))).toBe(false);
    expect(invalid(qk.viewExampleSources('Tables', 3, 1))).toBe(true);
    expect(invalid(qk.viewExampleSources('Tables', null, 1))).toBe(true);
    expect(invalid(qk.viewExampleSources('Tables', 3, 2))).toBe(false);
    await guideDraftsChanged(3);
    expect(invalid(qk.viewDrafts(3, null))).toBe(true);
    expect(invalid(qk.viewDrafts(3, 7))).toBe(true);
    expect(invalid(qk.viewLines(3, null))).toBe(true);
    expect(invalid(qk.viewLines(3, 7))).toBe(true);
    expect(invalid(qk.viewDrafts(4, null))).toBe(false);
    expect(invalid(qk.viewLines(4, null))).toBe(false);
  });
});
