import { QueryObserver, skipToken } from '@tanstack/react-query';
import { afterEach, expect, it, vi } from 'vitest';

/**
 * UCb·C7 (book 08D §27.5 "updated by change messages"; master plan uc illustrator §6 QS.5): `illustrations_changed`
 * makes the window read the research overview (the illustrator pills) again — one read in flight and one after it —
 * and the session's drawings as before.
 */

const heard = vi.hoisted(() => ({ illustrations: null as null | ((sessionId: number) => void) }));
vi.mock('@/services/events', () => ({}));
vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(async () => ({ needs_approval: true, item_type: 'Chairs', cards: [] })),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async (handler: (sessionId: number) => void) => {
    heard.illustrations = handler;
    return () => undefined;
  }),
}));
vi.mock('@/services/research', () => ({ researchOverview: vi.fn(async () => []) }));

import { windowClient } from '../client';
import { ensureWindowBridge, stopWindowBridge } from '../bridge';
import { qk } from '../keys';
import { reads } from '../reads';
import { illustrationsList } from '@/services/illustrations';
import { researchOverview } from '@/services/research';

afterEach(() => {
  stopWindowBridge();
  windowClient().clear();
});

it('ucb_c7_illustrations_changed_reads_the_overview_again_once_and_the_drawings', async () => {
  const client = windowClient();
  const stops = [
    new QueryObserver(client, reads.researchOverview(null)).subscribe(() => undefined),
    new QueryObserver(client, { queryKey: qk.drawings(5), queryFn: skipToken }).subscribe(() => undefined),
  ];
  await vi.waitFor(() => expect(researchOverview).toHaveBeenCalledTimes(1));
  ensureWindowBridge();
  await vi.waitFor(() => expect(heard.illustrations).not.toBeNull());

  heard.illustrations!(5);
  await vi.waitFor(() => expect(researchOverview).toHaveBeenCalledTimes(2));
  expect(researchOverview).toHaveBeenLastCalledWith(null);
  await vi.waitFor(() => expect(illustrationsList).toHaveBeenCalledWith(5));
  expect(illustrationsList).toHaveBeenCalledTimes(1);

  // Three messages while a read is on its way: that read, then exactly one more.
  let answer: (rows: never[]) => void = () => undefined;
  vi.mocked(researchOverview).mockImplementationOnce(() => new Promise(resolve => { answer = resolve; }));
  heard.illustrations!(5);
  await vi.waitFor(() => expect(researchOverview).toHaveBeenCalledTimes(3));
  heard.illustrations!(5);
  heard.illustrations!(5);
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(researchOverview).toHaveBeenCalledTimes(3);
  answer([]);
  await vi.waitFor(() => expect(researchOverview).toHaveBeenCalledTimes(4));
  await new Promise(resolve => setTimeout(resolve, 30));
  expect(researchOverview).toHaveBeenCalledTimes(4);
  stops.forEach(stop => stop());
});
