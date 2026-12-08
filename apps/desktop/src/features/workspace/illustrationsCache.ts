import { illustrationsList, illustrationUrl, type IllustrationsView } from '@/services/illustrations';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';

/**
 * IC4 (master plan illustrator §5 DS1–DS3; book 08D §17 item 2): the session's drawings travel with the session.
 * Opening a session asks its list in the same step as its photos (`requestIllustrations`); the strip reads the
 * answer from the window's client (`qk.drawings`). CR29 (KS1, DS2 v17): the last answer of every session is kept there
 * for the life of the app (no bound), so a session seen before shows its cards at once while its new answer is on its
 * way. Each answer's drawings are loaded ahead, once per path, before a card shows them.
 */
const preloaded = new Set<string>();
/** The read in flight per session, and the number of the latest read (an older answer never replaces a newer one). */
const inFlight = new Map<number, Promise<IllustrationsView | null>>();
const latest = new Map<number, number>();
let reads = 0;

/** The last answered list of `sessionId` this run, if any. */
export function illustrationsFor(sessionId: number): IllustrationsView | undefined {
  return windowClient().getQueryData<IllustrationsView | null>(qk.drawings(sessionId)) ?? undefined;
}

/** Keeps `view` as the last answer of `sessionId` (its key in the window's client). */
export function rememberIllustrations(sessionId: number, view: IllustrationsView | null): void {
  windowClient().setQueryData<IllustrationsView | null>(qk.drawings(sessionId), view);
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

function read(sessionId: number): Promise<IllustrationsView | null> {
  const number = ++reads;
  latest.set(sessionId, number);
  const answered = (view: IllustrationsView | null) => {
    if (latest.get(sessionId) !== number) return view;
    inFlight.delete(sessionId);
    if (view) preloadIllustrations(view);
    // A failed read shows no cards (as before the client: the strip hides).
    rememberIllustrations(sessionId, view);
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

/** Forgets the reads in flight and the preloads (as a restart of the app does; the tests call it between tests). */
export function forgetIllustrations(): void {
  preloaded.clear();
  inFlight.clear();
  latest.clear();
}
