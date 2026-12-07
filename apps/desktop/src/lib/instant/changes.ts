/**
 * IA8 (`master_plan_corrections.md` §5 IA8; book 11 "Instant actions, one standard" decision 4): told once, read once.
 * The Mac's bridge emits `session_rev {session_id, rev}` at each change of a session (IA4); this module listens once
 * for the window, keeps each session's highest `rev`, and hands the signal to the views that follow a session (the
 * workspace, its template view, the remote item, the header's session row) or any session (the lists). Each view reads
 * through `RevisionedRead` (`revisioned.ts`): a signal it already shows starts nothing, a burst during a read costs at
 * most one more read.
 */
import { useSyncExternalStore } from 'react';
import { onSessionRev } from '@/services/events';
import type { SessionRow } from '@/services/sessions';
import { RevisionedRead } from './revisioned';

type SessionListener = (rev: number) => void;
type AnyListener = (sessionId: number, rev: number) => void;

const highest = new Map<number, number>();
const bySession = new Map<number, Set<SessionListener>>();
const any = new Set<AnyListener>();
let listening = false;

/** A signal: the session's highest revision kept, and every view that follows it told. */
function deliver(sessionId: number, rev: number): void {
  if (rev > (highest.get(sessionId) ?? -Infinity)) highest.set(sessionId, rev);
  bySession.get(sessionId)?.forEach(listener => listener(rev));
  any.forEach(listener => listener(sessionId, rev));
}

/** The window's one `session_rev` listener, started by the first view that follows changes (and kept). */
function listenOnce(): void {
  if (listening) return;
  listening = true;
  try {
    void Promise.resolve(onSessionRev(event => deliver(event.session_id, event.rev))).catch(() => undefined);
  } catch {
    // No event bridge (a test without one): no signals arrive.
  }
}

/** IA8: `handler` gets every revision of `sessionId` signalled from now on. */
export function onSessionRevision(sessionId: number, handler: SessionListener): () => void {
  listenOnce();
  const set = bySession.get(sessionId) ?? new Set<SessionListener>();
  set.add(handler);
  bySession.set(sessionId, set);
  return () => {
    set.delete(handler);
    if (set.size === 0 && bySession.get(sessionId) === set) bySession.delete(sessionId);
  };
}

/** IA8: `handler` gets every session's revisions signalled from now on (the lists). */
export function onAnyRevision(handler: AnyListener): () => void {
  listenOnce();
  any.add(handler);
  return () => {
    any.delete(handler);
  };
}

/** The highest revision signalled for `sessionId` (`undefined`: none since the window opened). */
export function revisionOf(sessionId: number): number | undefined {
  return highest.get(sessionId);
}

/** React: the highest revision signalled for `sessionId`, re-rendering at each new one. */
export function useSessionRevision(sessionId: number): number | undefined {
  return useSyncExternalStore(listener => onSessionRevision(sessionId, () => listener()), () => highest.get(sessionId));
}

/**
 * IA8 for a view whose read carries no revision of its own (a list, a session's row): `load` is its read; `offer(rev)`
 * a signal (`undefined`: a change without one, as a publish's progress, which always reads). The view's revision is
 * the highest this follower was offered when its read started, so a signal it already holds starts nothing; one in
 * flight at most, and one more after it.
 */
export function revisionedLoad(load: () => Promise<unknown>): { offer: (rev?: number) => void; stop: () => void } {
  let seen = 0;
  let alive = true;
  const read = new RevisionedRead<null>({
    read: async () => {
      const rev = seen;
      await load();
      return { session: null, rev };
    },
    apply: () => undefined,
    failed: () => undefined,
  });
  return {
    offer: rev => {
      if (!alive) return;
      if (rev !== undefined) seen = Math.max(seen, rev);
      read.message(rev);
    },
    stop: () => {
      alive = false;
    },
  };
}

/**
 * CR22 (IA8; book 11 decision 3, "opening and switching sessions"): the window's memory of the last stored views it
 * read, for this run only (cleared when the app reloads). Up to eight sessions, the most recently stored kept; each with
 * its session view and its template view and the `rev` each was read at. Opening a remembered session shows them at
 * once and reads only when `revisionOf` holds a higher revision for it.
 */
export type ViewPart = 'session' | 'template';
export type RememberedView<V> = { view: V; rev?: number };
const VIEW_CACHE_SIZE = 8;
const views = new Map<number, Partial<Record<ViewPart, RememberedView<unknown>>>>();

/** Keeps `view` (read at `rev`) as the last stored `part` of `sessionId`; the oldest session beyond eight is forgotten. */
export function rememberView<V>(sessionId: number, part: ViewPart, view: V, rev: number | undefined): void {
  const parts = views.get(sessionId) ?? {};
  views.delete(sessionId);
  views.set(sessionId, { ...parts, [part]: { view, rev } });
  while (views.size > VIEW_CACHE_SIZE) views.delete(views.keys().next().value as number);
}

/** The last stored `part` of `sessionId` this window read, if it still remembers it. */
export function rememberedView<V>(sessionId: number, part: ViewPart): RememberedView<V> | undefined {
  return views.get(sessionId)?.[part] as RememberedView<V> | undefined;
}

/** CR22 (IA8): the sessions' rows as a list last showed them (a session never opened shows its header from its row). */
const rows = new Map<number, SessionRow>();
export function rememberRows(list: readonly SessionRow[]): void {
  list.forEach(row => rows.set(row.id, row));
}
export function rememberedRow(sessionId: number): SessionRow | undefined {
  return rows.get(sessionId);
}

/**
 * Forgets the remembered views, rows and signalled revisions (as a reload of the app does; the tests call it between
 * tests, whose fake Macs each count from their own start).
 */
export function forgetViews(): void {
  views.clear();
  rows.clear();
  highest.clear();
}
