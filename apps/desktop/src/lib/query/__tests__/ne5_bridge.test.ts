import { afterEach, expect, it, vi } from 'vitest';

/**
 * NE5·C5(a) (`plans/NE5_source_tag.md`; master plan §4.8, book 11 E14 rule 7): `develop_changed {photo_id: 7}` marks
 * exactly `qk.develop(7)` changed in the window's client; no other kept key.
 */

const heard = vi.hoisted(() => ({ developChanged: null as null | ((photoId: number) => void) }));
vi.mock('@/services/develop', () => ({
  developGet: vi.fn(),
  onDevelopChanged: vi.fn(async (handler: (photoId: number) => void) => {
    heard.developChanged = handler;
    return () => undefined;
  }),
}));

import { windowClient } from '../client';
import { ensureWindowBridge, stopWindowBridge } from '../bridge';
import { qk } from '../keys';

afterEach(() => {
  stopWindowBridge();
  windowClient().clear();
});

it('ne5_c5a_develop_changed_invalidates_exactly_its_photos_develop_key', async () => {
  const client = windowClient();
  const kept = [qk.develop(7), qk.develop(8), qk.develop(70), qk.settings(), qk.workState(), qk.history(7), qk.sessionRow(7)];
  kept.forEach(key => client.setQueryData(key, { kept: true }));
  ensureWindowBridge();
  await vi.waitFor(() => expect(heard.developChanged).not.toBeNull());
  heard.developChanged!(7);
  await new Promise(resolve => setTimeout(resolve, 10));
  const invalidated = kept.filter(key => client.getQueryState(key)?.isInvalidated).map(key => JSON.stringify(key));
  expect(invalidated).toEqual([JSON.stringify(qk.develop(7))]);
});
