import { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react';
import { useWindowQuery, windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { reads } from '@/lib/query/reads';
import { onBringBack, type BringBack } from '@/services/events';
import { bringBack as bringBackCommand, isRemote, refreshRemote, type RemoteState, type RemoteView } from '@/services/remote';

/** The Unassigned workspace has no item, so no remote state. */
const UNASSIGNED = 1;

export type RemoteItem = {
  /** The session this instance follows (`undefined` = none). */
  sessionId: number | undefined;
  /** `undefined` while not loaded for `sessionId` (a state loaded for another session counts as not loaded). */
  view: RemoteView | null | undefined;
  loaded: boolean;
  /** Archived or shop-only: the photos are on Shopify. */
  remote: boolean;
  reload: () => Promise<void>;
  refresh: () => Promise<void>;
  bringBack: () => Promise<void>;
};

/** MC-H3.4: the capture folder may follow the session: `local`, or `unknown` whose first read failed. */
export function activatable(item: Pick<RemoteItem, 'view' | 'loaded'> | undefined): boolean {
  if (!item?.loaded) return false;
  const state: RemoteState = item.view?.state ?? 'local';
  return state === 'local' || (state === 'unknown' && item.view?.check_failed === true);
}

/**
 * H4 (10H §6, MC-H3.5): the remote view of one session. CR30 (QC2, QC3): the session's `remote(s)` key, read when not
 * kept; the bridge reads it again at the session's revisions and writes a `picture_ready {kind: 'remote'}` path into it.
 * A bring back's progress (`bring_back_progress`) stays here: an action's progress, not data (IA10); it is merged over
 * the kept view until the next answer. A view that cannot be read behaves as before this change (`null`: the backend
 * still refuses to point the camera at a remote product, MC-H3.4).
 */
export function useRemoteItem(sessionId: number | undefined): RemoteItem {
  const target = sessionId === undefined || sessionId === UNASSIGNED ? undefined : sessionId;
  const query = useWindowQuery({ ...reads.remote(target ?? -1), enabled: target !== undefined });
  const stored: RemoteView | null | undefined = target === undefined ? undefined : query.data !== undefined ? query.data : query.isError ? null : undefined;
  const [progress, setProgress] = useState<{ sessionId: number; event: BringBack } | null>(null);

  const reload = useCallback(async () => {
    if (target === undefined) return;
    setProgress(null);
    await windowClient().refetchQueries({ queryKey: qk.remote(target), exact: true });
  }, [target]);

  useEffect(() => {
    if (target === undefined) return;
    let alive = true;
    let off: (() => void) | undefined;
    // IA10: the bring back's progress, an action's progress stream (not a kept answer).
    Promise.resolve()
      .then(() => onBringBack(event => {
        if (alive && event.session_id === target) setProgress({ sessionId: target, event });
      }))
      .then(stop => (alive ? (off = stop) : stop()))
      .catch(() => undefined);
    return () => {
      alive = false;
      off?.();
    };
  }, [target]);

  // The last progress heard is merged over the kept view until the next read (a reload after the action).
  const view = useMemo(() => {
    if (!stored || !progress || progress.sessionId !== target) return stored;
    const event = progress.event;
    return { ...stored, bring_back: event.state === 'running' ? { done: event.done, total: event.total } : null };
  }, [stored, progress, target]);

  const refresh = useCallback(async () => {
    if (target === undefined) return;
    await refreshRemote(target);
    await reload();
  }, [target, reload]);

  const bringBack = useCallback(async () => {
    if (target === undefined) return;
    await bringBackCommand(target);
    await reload();
  }, [target, reload]);

  return { sessionId: target, view, loaded: view !== undefined, remote: isRemote(view?.state), reload, refresh, bringBack };
}

/** The remote view of the session on screen, shared by the app shell (capture target, header menu, visit bar) and the workspace. */
export const RemoteItemContext = createContext<RemoteItem | null>(null);

/** The shared instance when it follows `sessionId`, else `null`. */
export function useSharedRemoteItem(sessionId: number | undefined): RemoteItem | null {
  const shared = useContext(RemoteItemContext);
  return shared && shared.sessionId !== undefined && shared.sessionId === sessionId ? shared : null;
}
