import { useEffect, useMemo } from 'react';
import { skipToken } from '@tanstack/react-query';
import { useWindowQuery } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { askLabelsStatus, labelsRefreshWanted } from '@/lib/query/bridge';
import type { LabelsAccess, LabelsStatus, SessionLabel } from '@/services/labels';

export type SessionLabels = {
  /** The last answer's labels by session id. */
  labels: Map<number, SessionLabel>;
  /** The last answer's labels access (`null` before any answer). */
  access: LabelsAccess | null;
};

const NO_IDS: readonly number[] = [];

/**
 * MC-L3.7: the markers of the sessions on screen. Asks `labels_status(ids, refresh)` each time `answer` changes (a page
 * answer, or the session opened), never delaying the rows; `refresh` is true when the id list differs from this window's
 * last refreshing call (a reload of the same page asks no provider). A failed call leaves the markers as they were;
 * nothing here throws into the page. `refreshOnOpen` (the session page) asks with refresh on every `answer`, so a reopen
 * of the same session still asks its provider (MC-L3.7). CR29 (KS3, KS4, QC3): the markers are kept per id list in the
 * window's client (`qk.labelsStatus`); `labels_changed` is the window's bridge's (once more without refresh, or with
 * refresh when the access changed while they are shown; the Sessions page's markers without refresh while it is away).
 */
export function useSessionLabels(ids: number[] | null, answer: unknown, refreshOnOpen = false): SessionLabels {
  const shown = ids && ids.length > 0 ? ids : NO_IDS;
  const { data } = useWindowQuery<LabelsStatus>({ queryKey: qk.labelsStatus(shown), queryFn: skipToken });

  useEffect(() => {
    // L2: nothing on screen (the Labels box shows its own rows): nothing is asked.
    if (!ids || ids.length === 0) return;
    void askLabelsStatus(ids, refreshOnOpen || labelsRefreshWanted(ids));
    // Only a new answer asks again.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [answer]);

  return useMemo(() => (shown.length > 0 && data
    ? { labels: new Map(data.labels.map(label => [label.session_id, label])), access: data.access }
    : { labels: new Map(), access: null }), [data, shown.length]);
}
