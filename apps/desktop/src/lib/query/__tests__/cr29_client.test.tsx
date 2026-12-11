/**
 * CR29·U1 — the window's one query client (`plans/CR29_screens_kept_in_the_window.md` rows CR29·C1–C2;
 * `master_plan_corrections.md` §5 QC1, QC4, KS1). C1 at a probe component that reads with `useWindowQuery`; C2 at
 * `keepNewer` / `revisioned` directly.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, screen } from '@testing-library/react';
import { onlineManager, type QueryKey } from '@tanstack/react-query';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { qk, SEARCH_GC_MS, useWindowQuery, windowClient } from '@/lib/query';
import { keepNewer, revisioned } from '@/lib/query/revisions';

function Probe({ queryKey, load }: { queryKey: QueryKey; load: () => Promise<string> }) {
  const query = useWindowQuery<string>({ queryKey, queryFn: load });
  return <p data-testid={`probe-${JSON.stringify(queryKey)}`}>{query.error ? `error: ${query.error.message}` : query.data ?? 'nothing yet'}</p>;
}
const K = ['probe', 'k'] as const;
const shown = (key: QueryKey) => screen.getByTestId(`probe-${JSON.stringify(key)}`).textContent;
const settle = () => act(async () => { await vi.advanceTimersByTimeAsync(0); });

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  window.dispatchEvent(new Event('online'));
});

describe('CR29·C1 the client\'s settings', () => {
  it('cr29_c1a_offline_never_pauses_a_read', async () => {
    windowClient();
    window.dispatchEvent(new Event('offline'));
    // The fixture is real: TanStack Query now believes the Mac has no network.
    expect(onlineManager.isOnline()).toBe(false);
    const load = vi.fn(async () => 'x');
    render(<Probe queryKey={K} load={load} />);
    expect(await screen.findByText('x')).toBeInTheDocument();
    expect(load).toHaveBeenCalledTimes(1);
  });

  it('cr29_c1b_no_read_again_on_focus', async () => {
    windowClient();
    const load = vi.fn(async () => 'x');
    render(<Probe queryKey={K} load={load} />);
    expect(await screen.findByText('x')).toBeInTheDocument();
    expect(load).toHaveBeenCalledTimes(1);
    await act(async () => {
      Object.defineProperty(document, 'visibilityState', { value: 'visible', configurable: true });
      document.dispatchEvent(new Event('visibilitychange'));
      window.dispatchEvent(new Event('visibilitychange'));
      window.dispatchEvent(new Event('focus'));
      await new Promise(done => setTimeout(done, 20));
    });
    expect(load).toHaveBeenCalledTimes(1);
  });

  it('cr29_c1c_a_refused_read_is_not_retried', async () => {
    vi.useFakeTimers();
    const load = vi.fn(async (): Promise<string> => { throw new Error('locked'); });
    render(<Probe queryKey={K} load={load} />);
    await act(async () => { await vi.advanceTimersByTimeAsync(5000); });
    expect(load).toHaveBeenCalledTimes(1);
    expect(shown(K)).toBe('error: locked');
    expect(windowClient().getQueryData(K)).toBeUndefined();
  });

  it('cr29_c1d_kept_for_the_life_of_the_app_but_a_search_after_its_idle_time', async () => {
    vi.useFakeTimers();
    const plain = qk.sessionsPage('open', '', 'any', null, 1);
    const search = qk.sessionsPage('open', 'ab', 'any', null, 1);
    const view = render(<><Probe queryKey={plain} load={async () => 'all'} /><Probe queryKey={search} load={async () => 'ab'} /></>);
    await settle();
    expect(shown(plain)).toBe('all');
    expect(shown(search)).toBe('ab');
    view.unmount();
    const cache = windowClient().getQueryCache();
    await act(async () => { await vi.advanceTimersByTimeAsync(SEARCH_GC_MS + 1); });
    expect(cache.find({ queryKey: search, exact: true })).toBeUndefined();
    expect(cache.find({ queryKey: plain, exact: true })).toBeDefined();
    await act(async () => { await vi.advanceTimersByTimeAsync(24 * 60 * 60 * 1000); });
    expect(windowClient().getQueryData(plain)).toBe('all');
  });
});

describe('CR29·C2 older never replaces newer (keepNewer, revisioned)', () => {
  const S = 4;
  type View = { rev?: number; title: string };
  const kept10: View = { rev: 10, title: 'Chair' };
  const keepTen = () => {
    windowClient().setQueryData(qk.sessionView(S), kept10);
    return windowClient().getQueryData<View>(qk.sessionView(S));
  };

  it('cr29_c2a_an_older_answer_never_replaces_a_newer_one', async () => {
    const before = keepTen();
    expect(keepNewer<View>(qk.sessionView(S), { rev: 9, title: 'Old' })).toBe(before);
    expect(windowClient().getQueryData(qk.sessionView(S))).toBe(before);
    // Through a query function too: TanStack's own write of the function's result never lowers the revision.
    const answered = await windowClient().fetchQuery({ queryKey: qk.sessionView(S), queryFn: revisioned<View>(qk.sessionView(S), async () => ({ rev: 9, title: 'Old' })), staleTime: 0 });
    expect(answered).toBe(before);
    expect(windowClient().getQueryData(qk.sessionView(S))).toBe(before);
  });

  it('cr29_c2b_an_equal_revision_is_kept', () => {
    keepTen();
    keepNewer<View>(qk.sessionView(S), { rev: 10, title: 'Table' });
    expect(windowClient().getQueryData(qk.sessionView(S))).toEqual({ rev: 10, title: 'Table' });
  });

  it('cr29_c2c_a_newer_revision_is_kept', () => {
    keepTen();
    keepNewer<View>(qk.sessionView(S), { rev: 11, title: 'Table' });
    expect(windowClient().getQueryData(qk.sessionView(S))).toEqual({ rev: 11, title: 'Table' });
  });

  it('cr29_c2d_an_answer_without_revision_is_kept', () => {
    keepTen();
    keepNewer<View>(qk.sessionView(S), { title: 'Table' });
    expect(windowClient().getQueryData(qk.sessionView(S))).toEqual({ title: 'Table' });
  });
});
