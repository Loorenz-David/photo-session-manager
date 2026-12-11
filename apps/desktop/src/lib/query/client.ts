/**
 * QC1 (`master_plan_corrections.md` §5 QC1, KS1; book 11 rule 7 "The window keeps its answers with TanStack Query"):
 * the window's one query client. One per webview (the main window; each search window loads the same bundle and has its
 * own). Its answers are kept for the life of the app (`gcTime: Infinity`) and change only through the change messages
 * (`bridge.ts`) and the window's own writes, so they are never stale by age; the window's reads are local commands, so
 * they are never paused when macOS reports no network, never retried (a refusal is the Mac's answer) and never re-read
 * on focus. A typed search's answers are dropped after `SEARCH_GC_MS` unobserved.
 */
import { QueryClient, useQuery, type DefaultError, type QueryKey, type UseQueryOptions, type UseQueryResult } from '@tanstack/react-query';
import { ensureWindowBridge } from './bridge';

/** QC1: a typed search's answers are dropped after this long unobserved (10 min). */
export const SEARCH_GC_MS = 600_000;

/** QC1: the keys of a typed text (`sessionsPage` with a non-empty query, `itemSearch`). */
function isSearchKey(key: QueryKey): boolean {
  if (key[0] === 'sessions' && key[1] === 'page') return typeof key[3] === 'string' && key[3] !== '';
  // CR30: the sessions list asked with a typed text (the panel's and the pickers' search).
  if (key[0] === 'sessions' && key[1] === 'list') return typeof key[3] === 'string' && key[3] !== '';
  return key[0] === 'items' && key[1] === 'search';
}

/** QC1: a new client with the window's settings. */
export function createWindowClient(): QueryClient {
  const client = new QueryClient({
    defaultOptions: {
      queries: { staleTime: Infinity, gcTime: Infinity, retry: false, refetchOnWindowFocus: false, refetchOnReconnect: false, networkMode: 'always' },
      mutations: { retry: false, networkMode: 'always' },
    },
  });
  // QC5: an action's shown result is written as it is (the same objects the lane folded), never merged into the last one.
  client.setQueryDefaults(['shown'], { structuralSharing: false });
  // QC1: every query of a search key gets `SEARCH_GC_MS`, whichever path builds it (a hook, `fetchQuery`, `setQueryData`).
  const defaulted = client.defaultQueryOptions.bind(client);
  client.defaultQueryOptions = ((options: Parameters<typeof defaulted>[0]) => {
    const result = defaulted(options);
    if (options.gcTime === undefined && isSearchKey(result.queryKey)) result.gcTime = SEARCH_GC_MS;
    return result;
  }) as QueryClient['defaultQueryOptions'];
  return client;
}

let current: QueryClient | null = null;

/** QC1: the window's one client (made at the first call; mounted, as `QueryClientProvider` does, for the life of the window). */
export function windowClient(): QueryClient {
  if (!current) {
    current = createWindowClient();
    current.mount();
  }
  return current;
}

/** QC1 (tests, through `forgetViews()`): clears the window's client and makes a fresh one at the next call (a reload forgets). */
export function resetWindowClient(): void {
  const old = current;
  current = null;
  if (!old) return;
  old.clear();
  old.unmount();
}

/** QC1: `useQuery(options, windowClient())`; the first hook of the client layer starts the event bridge (QC3). */
export function useWindowQuery<TQueryFnData = unknown, TError = DefaultError, TData = TQueryFnData, TQueryKey extends QueryKey = QueryKey>(
  options: UseQueryOptions<TQueryFnData, TError, TData, TQueryKey>,
): UseQueryResult<TData, TError> {
  ensureWindowBridge();
  return useQuery(options, windowClient());
}
