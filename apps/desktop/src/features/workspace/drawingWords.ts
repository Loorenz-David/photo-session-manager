import { useCallback, useEffect, useRef, useState } from 'react';
import { publishShown, useShown } from '@/lib/query/shown';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';

/**
 * UCb (book 08D §27.4–§27.5; master plan uc illustrator §4.4, §6 RT.3–RT.4, QS.2): the words a drawing's card says
 * about its run. One registry, read by the small card and the large view, so they never disagree.
 */
export const DRAWING_WORDS = {
  drawing: 'Drawing…',
  /** RT.4: an accepted action, before the kept list shows its run. */
  accepted: 'Waiting…',
  next: 'Waiting · next',
  before: (n: number) => `Waiting · ${n} before it`,
  busy: { drawing: 'Already drawing', waiting: 'Already waiting' },
} as const;

/**
 * UCl (08D §30.3; master plan uc_1217 §4.3, D7): what a card without a drawing says about its shot — waiting for an empty
 * container, preparing while the photo's preview is made, ready when the photo is in place but not drawn by itself.
 */
export const SHOT_WORDS = {
  waiting: (shot: number | null) => (shot === null ? 'Waiting for its shot' : `Waiting for shot ${shot}`),
  preparing: (shot: number | null) => (shot === null ? 'Preparing its shot…' : `Preparing shot ${shot}…`),
  ready: (shot: number | null) => (shot === null ? 'Its shot is ready' : `Shot ${shot} is ready`),
  // UCm (08D §30.4; master plan uc_1217 §4.4, SC.5–SC.6): the owner's own shot for a view.
  useAnother: 'Use another shot',
  backTo: (shot: number | null) => (shot === null ? 'Back to its shot' : `Back to shot ${shot}`),
  chosen: 'Shot chosen by you',
  pickerTitle: (view: string) => `Use another shot for ${view}`,
  pickerNote: 'The photo you pick is drawn for this view at once and kept for it.',
  inUse: 'In use',
  photo: (n: number) => `Photo ${n}`,
  noPhotos: 'This session has no photos yet.',
  close: 'Cancel',
} as const;

/**
 * UCo (08D §31.1; master plan uc_1217 §4.6, CP.5): the lines of a drawing that still have no place, named on a card
 * whatever its check says ("Floor clearance, Seat depth to place").
 */
export const PLACE_WORDS = {
  toPlace: (names: string[]) => `${names.join(', ')} to place`,
  /** Joins a check's reason and the lines to place. */
  join: ' · ',
} as const;

/** UCe (08D §28.5, L9): the words of framing a drawing: the large view's button, the tool's Cancel and its Reset. */
export const FRAME_WORDS = {
  frame: 'Frame',
  cancel: 'Cancel',
  reset: 'Reset framing',
} as const;

/** DS6 (08D MC-DI12): why a view is not drawn before it can be sized. `names`: the missing measurements, already joined. */
export const SIZE_WORDS = {
  notSetUp: 'Set up this view in Settings › Views',
  /** DS10 (MC-DI10): no scale fits the view's lines inside the sheet's margin. */
  tooManyLines: 'Too many lines to fit the sheet',
  values: (names: string | null | undefined) => (names ? `Waiting for measurements: ${names}` : 'Waiting for measurements'),
} as const;

/** QS.2 (D6): a queued card's place in line (the running run counts as one). */
export function queuedWords(before: number | null | undefined): string {
  if (before === null || before === undefined) return DRAWING_WORDS.accepted;
  return before === 0 ? DRAWING_WORDS.next : DRAWING_WORDS.before(before);
}

export type BusyState = 'drawing' | 'waiting';

/** RT.3: the state of an `illustration_busy` refusal (`data.state`), or `null` for any other failure. */
export function busyState(cause: unknown): BusyState | null {
  const failure = cause as { code?: string; data?: { state?: string } | null } | null;
  if (!failure || failure.code !== 'illustration_busy') return null;
  return failure.data?.state === 'waiting' ? 'waiting' : 'drawing';
}

/** DS6: the words of a `view_not_ready` refusal (`data.state`, `data.names`), or `null` for any other failure. */
function notReadyWords(cause: unknown): string | null {
  const failure = cause as { code?: string; data?: { state?: string; names?: string } | null } | null;
  if (failure?.code !== 'view_not_ready') return null;
  return failure.data?.state === 'waiting_values' ? SIZE_WORDS.values(failure.data.names) : SIZE_WORDS.notSetUp;
}

/** RT.3: the words of a refused action ("Already drawing" / "Already waiting"; DS6: what the view waits for), or `null` for any other failure. */
export function busyWords(cause: unknown): string | null {
  const notReady = notReadyWords(cause);
  if (notReady) return notReady;
  const state = busyState(cause);
  return state === null ? null : DRAWING_WORDS.busy[state];
}

/** What a card says on top of its stored state: an accepted action waiting for the list, or a refusal. */
export type DrawingNote = { kind: 'accepted' } | { kind: 'refused'; state: BusyState };
/** The notes of one session's cards, by view id: the shown result of the session's drawings lane. */
export type DrawingNotes = Readonly<Record<number, DrawingNote>>;

/** The drawings' lane of a session (`qk.shown` subject). */
export const drawingsLane = (sessionId: number) => `drawings:${sessionId}`;

/** RT.3 (D4): how long a refusal stays on the card when no change message comes first. */
export const REFUSAL_MS = 4000;

/**
 * The card's state words with its note laid over them: a refusal says "Already …"; an accepted action says
 * "Waiting…" until the kept list shows the run (`queued` or `drawing`).
 */
export function noteWords(state: string, note: DrawingNote | undefined): string | null {
  if (!note) return null;
  if (note.kind === 'refused') return DRAWING_WORDS.busy[note.state];
  return state === 'queued' || state === 'drawing' ? null : DRAWING_WORDS.accepted;
}

/** The note of one card as the strip last published it. */
export function useDrawingNote(sessionId: number, viewId: number): DrawingNote | undefined {
  return useShown<DrawingNotes>(drawingsLane(sessionId))?.[viewId];
}

/**
 * The drawings' lane of a session (RT.3–RT.4): `queue(viewId, action)` shows "Waiting…" on that card at once and runs
 * the action off the render path. Accepted: the list is read again and the note goes. Refused busy: the card says
 * "Already drawing" / "Already waiting" until the next answer of the session's list or 4 s, whichever is first, and the
 * promise rejects (so a popover can say it too). Any other refusal: the note goes, the list is read again, the promise
 * rejects as before. The notes are published with `publishShown`, read by the card and the large view.
 */
export function useDrawingNotes(sessionId: number, reload: () => Promise<unknown>): {
  queue: (viewId: number, action: () => Promise<unknown>) => Promise<void>;
} {
  const [notes, setNotes] = useState<DrawingNotes>({});
  const timers = useRef(new Map<number, ReturnType<typeof setTimeout>>());

  const drop = useCallback((viewId: number, only?: DrawingNote['kind']) => {
    setNotes(current => {
      if (!(viewId in current) || (only && current[viewId].kind !== only)) return current;
      const next = { ...current };
      delete next[viewId];
      return next;
    });
  }, []);

  useEffect(() => { publishShown<DrawingNotes>(drawingsLane(sessionId), notes); }, [sessionId, notes]);

  // RT.3: a new answer of the session's list (an `illustrations_changed`, a reload) ends every refusal.
  useEffect(() => {
    const key = JSON.stringify(qk.drawings(sessionId));
    return windowClient().getQueryCache().subscribe(event => {
      if (event.type !== 'updated' || event.action.type !== 'success' || JSON.stringify(event.query.queryKey) !== key) return;
      setNotes(current => {
        const kept = Object.entries(current).filter(([, note]) => note.kind !== 'refused');
        return kept.length === Object.keys(current).length ? current : Object.fromEntries(kept);
      });
    });
  }, [sessionId]);

  useEffect(() => {
    const pending = timers.current;
    return () => { pending.forEach(clearTimeout); pending.clear(); };
  }, []);

  const queue = useCallback(async (viewId: number, action: () => Promise<unknown>) => {
    const timer = timers.current.get(viewId);
    if (timer) clearTimeout(timer);
    setNotes(current => ({ ...current, [viewId]: { kind: 'accepted' } }));
    try {
      await action();
    } catch (cause) {
      const state = busyState(cause);
      if (state) {
        setNotes(current => ({ ...current, [viewId]: { kind: 'refused', state } }));
        timers.current.set(viewId, setTimeout(() => { timers.current.delete(viewId); drop(viewId, 'refused'); }, REFUSAL_MS));
      } else {
        drop(viewId);
        void reload();
      }
      throw cause;
    }
    await reload();
    drop(viewId, 'accepted');
  }, [drop, reload]);

  return { queue };
}
