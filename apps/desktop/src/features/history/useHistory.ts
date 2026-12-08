import { useEffect, useSyncExternalStore } from 'react';
import { toast } from 'sonner';
import { ServiceError } from '@/services/sessions';
import { useWindowQuery } from '@/lib/query/client';
import { reads } from '@/lib/query/reads';
import { editMenuSet, historyRedo, historyUndo, onEditMenu, type HistoryOutcome, type HistoryState } from '@/services/history';

type OpenHistory = HistoryState & { sessionId: number | null };
let state: OpenHistory = { sessionId: null, undo: null, redo: null };
const listeners = new Set<() => void>();
let activePhoto: ((id: number) => void) | null = null;

function publish(next: OpenHistory) {
  if (state.sessionId === next.sessionId && state.undo === next.undo && state.redo === next.redo) return;
  state = next;
  listeners.forEach(listener => listener());
  void editMenuSet(next.undo, next.redo).catch(() => undefined);
}

export function useHistoryState(): OpenHistory {
  return useSyncExternalStore(listener => { listeners.add(listener); return () => { listeners.delete(listener); }; }, () => state);
}

export function registerActivePhoto(handler: (id: number) => void): () => void {
  activePhoto = handler;
  return () => { if (activePhoto === handler) activePhoto = null; };
}

/** The history's toast for an answered undo or redo (the delete toast leaves). */
export function announce(outcome: HistoryOutcome): void {
  toast(`${outcome.direction === 'undone' ? 'Undone' : 'Redone'}: ${outcome.label} · ${outcome.direction === 'undone' ? 'Redo ⌘⇧Z' : 'Undo ⌘Z'}`, { id: 'history' });
  toast.dismiss('photo-deleted');
}

/** What a refused undo or redo tells the person. */
export function historyRefusalText(error: unknown): string {
  return error instanceof ServiceError && error.code === 'nothing_to_undo' ? 'Nothing to undo.'
    : error instanceof ServiceError && error.code === 'nothing_to_redo' ? 'Nothing to redo.'
    : (error as Error).message;
}

/**
 * IA11: the open workspace's session lane. While one is registered for a session, its undo and redo (keys, menu,
 * buttons, toasts) go through that lane (predicted at once, sent in order) instead of straight to the history.
 */
type LaneUndo = { sessionId: number; undo: () => void; redo: () => void };
let lane: LaneUndo | null = null;

export function registerUndo(sessionId: number, handlers: { undo: () => void; redo: () => void }): () => void {
  const entry: LaneUndo = { sessionId, ...handlers };
  lane = entry;
  return () => { if (lane === entry) lane = null; };
}

async function act(sessionId: number, direction: 'undo' | 'redo') {
  if (lane && lane.sessionId === sessionId) {
    lane[direction]();
    return;
  }
  try {
    const outcome = direction === 'undo' ? await historyUndo(sessionId) : await historyRedo(sessionId);
    announce(outcome);
    if (state.sessionId === sessionId && outcome.active_photo_id !== null) activePhoto?.(outcome.active_photo_id);
  } catch (error) {
    toast(historyRefusalText(error), { id: 'history' });
  }
}

export const undo = (sessionId: number) => act(sessionId, 'undo');
export const redo = (sessionId: number) => act(sessionId, 'redo');

/**
 * The open route's undo and redo labels. CR30 (QC2, QC3): the session's `history(s)` key, read when not kept and read
 * again by the bridge at its `history_changed`; another session's labels never show for this one (the key is the
 * session's). The Edit menu's undo and redo stay subscribed here: a menu's command, not data.
 */
export function useHistory(sessionId?: number) {
  const labels = useWindowQuery({ ...reads.history(sessionId ?? -1), enabled: sessionId !== undefined }).data;
  useEffect(() => {
    publish({ sessionId: sessionId ?? null, undo: labels?.undo ?? null, redo: labels?.redo ?? null });
  }, [sessionId, labels]);
  useEffect(() => {
    if (sessionId === undefined) return;
    let alive = true;
    let stopMenu: (() => void) | undefined;
    void onEditMenu(event => {
      if (!alive) return;
      void (event.action === 'undo' ? undo(sessionId) : redo(sessionId));
    }).then(stop => { if (alive) stopMenu = stop; else stop(); }).catch(() => undefined);
    return () => { alive = false; stopMenu?.(); };
  }, [sessionId]);
}
