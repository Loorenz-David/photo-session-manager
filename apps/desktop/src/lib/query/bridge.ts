/**
 * QC3 (`master_plan_corrections.md` §5 QC3, KS3; book 11 rule 7 "The change messages are listened to once for the whole
 * window and update the kept answers"): the window's change messages, subscribed once per window by the first hook of
 * the client layer and kept. Each entry updates the keys it affects whether their screen is mounted or not; no screen
 * subscribes to a message for its data any more. The table (guide 04 "change messages ↔ query keys"):
 *
 * | Message | Keys | What |
 * |---|---|---|
 * | any session's change (`onSessionsChanged`: `session_rev`, `publish_progress`, `research_changed`) | the last shown `sessionsPage` key; `researchOverview(null)` | read again through one `revisionedLoad` per key (one read in flight, one after, IA8); every other `sessionsPage` key marked stale (read when shown) |
 * | `conversations_changed` | `conversationBadges()` | read again |
 * | `labels_changed {product_ids, access}` | the last shown page's `labelsStatus` key (without refresh while the page is away); every other shown `labelsStatus` key | read again (refresh = `access` while shown, MC-L3.7) |
 * | `picture_ready` | kind `cover` → `covers()`; kind `search` → `searchPictures()` | the map gains the path |
 * | `illustrations_changed {s}` | `drawings(s)` | marked stale; read again now (the newest read wins, DS1) while a strip shows it |
 * | `session_rev {s, rev}`, `research_changed {s}` | the kept `form` keys with `meta.session = s`, `researchStatus(s)`, `writerStatus(s)` | read again through one `revisionedLoad` per key (one read in flight, one after; the form has no revision of its own, so each change during a read asks one more after it) |
 */
import type { QueryKey } from '@tanstack/react-query';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { onConversationsChanged, onLabelsChanged, onPictureReady, onResearchChanged, onSessionsChanged, type LabelsChanged, type PictureReady } from '@/services/events';
import { onIllustrationsChanged } from '@/services/illustrations';
import { labelsStatus, type LabelsStatus } from '@/services/labels';
import { refreshIllustrations } from '@/features/workspace/illustrationsCache';
import { onAnyRevision, revisionedLoad } from '@/lib/instant/changes';
import { windowClient } from './client';
import { qk } from './keys';

let started = false;
let subscriptions: Promise<UnlistenFn | undefined>[] = [];
const stops: (() => void)[] = [];
/** The `sessionsPage` key the Sessions page showed last (kept after it unmounts: the page a return shows). */
let shownPage: QueryKey | null = null;
/** The ids whose label markers the Sessions page showed last (none while the Labels box is shown, L2). */
let shownLabels: readonly number[] = [];
/** MC-L3.7: the ids of this window's last refreshing `labels_status` call. */
let labelsRefreshed: string | null = null;
/** IA8: one follower per kept key the bridge reads again (by the key's hash). */
const followers = new Map<string, ReturnType<typeof revisionedLoad>>();

/** One subscription; a window without the event (a test's mock without it) hears nothing of it. */
function subscribe(start: () => Promise<UnlistenFn>): void {
  try {
    subscriptions.push(Promise.resolve(start()).catch(() => undefined));
  } catch {
    // No such event in this window.
  }
}

/** Whether a mounted part of the window shows `key` now. */
function observed(key: QueryKey): boolean {
  return (windowClient().getQueryCache().find({ queryKey: key, exact: true })?.getObserversCount() ?? 0) > 0;
}

/** Reads `key` again with its own query function (a key never shown has none: nothing is read). */
function refetch(key: QueryKey): Promise<void> {
  return windowClient().refetchQueries({ queryKey: key, exact: true });
}

/** KS4: the Sessions page records the key it shows; the bridge keeps it current while the page is away. */
export function setShownSessionsPage(key: QueryKey | null): void {
  shownPage = key;
}

/** MC-L3.7, KS3: the Sessions page records the ids whose markers it shows (empty in the Labels box). */
export function setShownLabels(ids: readonly number[]): void {
  shownLabels = ids;
}

/** MC-L3.7: whether a call for `ids` refreshes (the ids differ from this window's last refreshing call). */
export function labelsRefreshWanted(ids: readonly number[]): boolean {
  return ids.join(',') !== labelsRefreshed;
}

/** MC-L3.7: the markers of `ids`, written to their key; a failed call leaves the markers as they were. */
export async function askLabelsStatus(ids: readonly number[], refresh: boolean): Promise<void> {
  if (refresh) labelsRefreshed = ids.join(',');
  try {
    const got = await labelsStatus({ session_ids: [...ids], refresh });
    windowClient().setQueryData<LabelsStatus>(qk.labelsStatus(ids), got);
  } catch {
    // The markers stay as they were.
  }
}

/** `illustrations_changed {s}` → `drawings(s)`: marked stale, and read again now while it is shown (DS1: the newest read wins). */
function drawingsChanged(sessionId: number): void {
  const key = qk.drawings(sessionId);
  void windowClient().invalidateQueries({ queryKey: key, exact: true, refetchType: 'none' });
  if (observed(key)) void refreshIllustrations(sessionId);
}

/** `labels_changed`: the last shown page's markers (no Pricing call while it is away), and every other shown marker key. */
function labelsChanged(event: LabelsChanged): void {
  const pageKey = shownLabels.length > 0 ? qk.labelsStatus(shownLabels) : null;
  if (pageKey) void askLabelsStatus(shownLabels, event.access && observed(pageKey));
  for (const query of windowClient().getQueryCache().findAll({ queryKey: ['labels', 'status'] })) {
    const ids = String(query.queryKey[2] ?? '');
    if (!ids || query.getObserversCount() === 0 || (pageKey && ids === pageKey[2])) continue;
    void askLabelsStatus(ids.split(',').map(Number), event.access);
  }
}

/** IA8: the key's follower (made at its first change): one read in flight, one more after it. */
function follow(key: QueryKey): void {
  const hash = JSON.stringify(key);
  let follower = followers.get(hash);
  if (!follower) {
    follower = revisionedLoad(() => refetch(key));
    followers.set(hash, follower);
  }
  follower.offer(undefined);
}

/** KS3, KS5: a change of session `s` (its revision, or its research): its kept Details answers are read again. */
function detailsChanged(sessionId: number): void {
  const cache = windowClient().getQueryCache();
  const kept = [
    ...cache.findAll({ queryKey: ['form'] }).filter(query => (query.meta as { session?: number } | undefined)?.session === sessionId),
    ...[qk.researchStatus(sessionId), qk.writerStatus(sessionId)].flatMap(key => cache.find({ queryKey: key, exact: true }) ?? []),
  ];
  kept.forEach(query => follow(query.queryKey));
}

/** `picture_ready`: the cover or the shop search result's picture joins its map. */
function pictureReady(event: PictureReady): void {
  const client = windowClient();
  if (event.kind === 'cover') client.setQueryData<ReadonlyMap<number, string>>(qk.covers(), previous => new Map(previous ?? []).set(event.session_id, event.path));
  else if (event.kind === 'search') client.setQueryData<ReadonlyMap<string, string>>(qk.searchPictures(), previous => new Map(previous ?? []).set(event.external_id, event.path));
}

/** QC3: the window's one subscription to its change messages (idempotent; kept for the life of the window). */
export function ensureWindowBridge(): void {
  if (started) return;
  started = true;
  // IA8: one read in flight per key and one more after it, however many sessions changed meanwhile.
  const page = revisionedLoad(() => (shownPage ? refetch(shownPage) : Promise.resolve()));
  const overview = revisionedLoad(() => refetch(qk.researchOverview(null)));
  stops.push(page.stop, overview.stop);
  subscribe(() => onSessionsChanged(rev => {
    const shown = shownPage ? JSON.stringify(shownPage) : null;
    void windowClient().invalidateQueries({
      predicate: query => query.queryKey[0] === 'sessions' && query.queryKey[1] === 'page' && JSON.stringify(query.queryKey) !== shown,
      refetchType: 'none',
    });
    page.offer(rev);
    overview.offer(rev);
  }));
  subscribe(() => onConversationsChanged(() => void refetch(qk.conversationBadges())));
  subscribe(() => onLabelsChanged(labelsChanged));
  subscribe(() => onPictureReady(pictureReady));
  subscribe(() => onIllustrationsChanged(drawingsChanged));
  subscribe(() => onResearchChanged(detailsChanged));
  stops.push(onAnyRevision(sessionId => detailsChanged(sessionId)));
}

/** Tests only (through `forgetViews()`): ends the subscriptions, so the next test's first hook starts them again. */
export function stopWindowBridge(): void {
  shownPage = null;
  shownLabels = [];
  labelsRefreshed = null;
  if (!started) return;
  started = false;
  const ending = subscriptions;
  subscriptions = [];
  ending.forEach(subscription => void subscription.then(unlisten => unlisten?.()));
  stops.splice(0).forEach(stop => stop());
  followers.forEach(follower => follower.stop());
  followers.clear();
}
