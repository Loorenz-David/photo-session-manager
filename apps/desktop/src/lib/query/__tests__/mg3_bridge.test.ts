import { QueryObserver } from '@tanstack/react-query';
import { afterEach, expect, it, vi } from 'vitest';

/**
 * MG3·U4 (`plans/MG3_activity_tracker.md` C25(b); `master_plan_manager.md` §4.6, book 11 rule 7): `work_changed` makes
 * the window read every kept `['work', …]` query again, once.
 */

const heard = vi.hoisted(() => ({ workChanged: null as null | (() => void) }));
vi.mock('@/services/events', () => ({
  onWorkChanged: vi.fn(async (handler: () => void) => {
    heard.workChanged = handler;
    return () => undefined;
  }),
}));
vi.mock('@/services/work', () => ({
  workSettingsGet: vi.fn(async () => ({ enabled: true })),
  workState: vi.fn(async () => ({ state: 'idle' })),
}));

import { windowClient } from '../client';
import { ensureWindowBridge, stopWindowBridge } from '../bridge';
import { reads } from '../reads';
import { workSettingsGet, workState } from '@/services/work';

afterEach(() => {
  stopWindowBridge();
  windowClient().clear();
});

it('mg3_c25b_work_changed_reads_every_kept_work_query_again_once', async () => {
  const client = windowClient();
  const stops = [
    new QueryObserver(client, reads.workSettings()).subscribe(() => undefined),
    new QueryObserver(client, reads.workState()).subscribe(() => undefined),
  ];
  await vi.waitFor(() => {
    expect(workSettingsGet).toHaveBeenCalledTimes(1);
    expect(workState).toHaveBeenCalledTimes(1);
  });
  ensureWindowBridge();
  await vi.waitFor(() => expect(heard.workChanged).not.toBeNull());
  heard.workChanged!();
  await vi.waitFor(() => {
    expect(workSettingsGet).toHaveBeenCalledTimes(2);
    expect(workState).toHaveBeenCalledTimes(2);
  });
  await new Promise(resolve => setTimeout(resolve, 30));
  expect(workSettingsGet).toHaveBeenCalledTimes(2);
  expect(workState).toHaveBeenCalledTimes(2);
  stops.forEach(stop => stop());
});
