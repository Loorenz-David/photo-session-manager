import { illustrationsList, illustrationUrl, type IllustrationsView } from '@/services/illustrations';

/**
 * IC4 (master plan illustrator §5 DS1–DS3; book 08D §17 item 2): the session's drawings travel with the session.
 * Opening a session asks its list in the same step as its photos (`requestIllustrations`); the strip reads the
 * answer from here. The last answer of up to eight sessions is remembered for this run only (the session views'
 * pattern, `lib/instant/changes.ts`), so a session seen before shows its cards at once while its new answer is on
 * its way. Each answer's drawings are loaded ahead, once per path, before a card shows them.
 */
const CACHE_SIZE = 8;
const remembered = new Map<number, IllustrationsView>();
const preloaded = new Set<string>();
/** The read in flight per session, and the number of the latest read (an older answer never replaces a newer one). */
const inFlight = new Map<number, Promise<IllustrationsView | null>>();
const latest = new Map<number, number>();
let reads = 0;
type Listener = (view: IllustrationsView | null) => void;
const listeners = new Map<number, Set<Listener>>();

/** The last answered list of `sessionId` this run, if still remembered. */
export function illustrationsFor(sessionId: number): IllustrationsView | undefined {
  return remembered.get(sessionId);
}

/** Keeps `view` as the last answer of `sessionId`; the least recent session beyond eight is forgotten. */
export function rememberIllustrations(sessionId: number, view: IllustrationsView): void {
  remembered.delete(sessionId);
  remembered.set(sessionId, view);
  while (remembered.size > CACHE_SIZE) remembered.delete(remembered.keys().next().value as number);
}

/** Loads each card's drawing not loaded yet this run, so the card shows it without waiting. */
export function preloadIllustrations(view: IllustrationsView): void {
  for (const card of view.cards) {
    const path = card.webp_path;
    if (!path || preloaded.has(path)) continue;
    preloaded.add(path);
    const image = new Image();
    image.src = illustrationUrl(path);
  }
}

/** Hears every answer (or failure, `null`) for `sessionId`. */
export function onIllustrations(sessionId: number, listener: Listener): () => void {
  const set = listeners.get(sessionId) ?? new Set<Listener>();
  set.add(listener);
  listeners.set(sessionId, set);
  return () => { set.delete(listener); };
}

function read(sessionId: number): Promise<IllustrationsView | null> {
  const number = ++reads;
  latest.set(sessionId, number);
  const answered = (view: IllustrationsView | null) => {
    if (latest.get(sessionId) !== number) return view;
    inFlight.delete(sessionId);
    if (view) {
      preloadIllustrations(view);
      rememberIllustrations(sessionId, view);
    } else {
      remembered.delete(sessionId);
    }
    listeners.get(sessionId)?.forEach(listener => listener(view));
    return view;
  };
  let asked: Promise<IllustrationsView | null>;
  try {
    asked = Promise.resolve(illustrationsList(sessionId));
  } catch (cause) {
    asked = Promise.reject(cause);
  }
  const promise = asked.then(view => answered(view ?? null), () => answered(null));
  inFlight.set(sessionId, promise);
  return promise;
}

/** DS1: the session's list, asked once — a read already on its way is shared (the open and the strip ask together). */
export function requestIllustrations(sessionId: number): Promise<IllustrationsView | null> {
  return inFlight.get(sessionId) ?? read(sessionId);
}

/** The list read again now (`illustrations_changed`, after an action); its answer replaces any older one. */
export function refreshIllustrations(sessionId: number): Promise<IllustrationsView | null> {
  return read(sessionId);
}

/** Forgets everything (as a restart of the app does; the tests call it between tests). */
export function forgetIllustrations(): void {
  remembered.clear();
  preloaded.clear();
  inFlight.clear();
  latest.clear();
  listeners.clear();
}
