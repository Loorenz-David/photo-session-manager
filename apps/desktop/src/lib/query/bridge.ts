/**
 * QC3 (`master_plan_corrections.md` §5 QC3, KS3; book 11 rule 7 "The change messages are listened to once for the whole
 * window and update the kept answers"): the window's change messages, subscribed once per window by the first hook of
 * the client layer and kept. Each entry updates the keys it affects whether their screen is mounted or not; no screen
 * subscribes to a message for its data any more. The table (guide 04 "change messages ↔ query keys"):
 *
 * | Message | Keys | What |
 * |---|---|---|
 * | any session's change (`onSessionsChanged`: `session_rev`, `publish_progress`, `research_changed`) | the last shown `sessionsPage` key; `researchOverview(null)` | read again through one `revisionedLoad` per key (one read in flight, one after, IA8); every other `sessionsPage` key marked stale (read when shown) |
 * | `conversations_changed` | `conversationBadges()`; (CR30) every kept conversations list, counts, thread and attachable key, and Pricing's settings (the message also carries a connection change) | read again through one `revisionedLoad` per key |
 * | `labels_changed {product_ids, access}` | the last shown page's `labelsStatus` key (without refresh while the page is away); every other shown `labelsStatus` key | read again (refresh = `access` while shown, MC-L3.7) |
 * | (CR30) `labels_changed` | `labelsSummary()` (read now while the Sessions page shows the number, else marked stale); the `labelsList` page the Labels box shows (the other kept pages marked stale) | read again at once, then at most once more per `LABELS_REFRESH_MS` (MC-L1.6, MC-L1.9) |
 * | `picture_ready` | kind `cover` → `covers()`; kind `search` → `searchPictures()` | the map gains the path |
 * | `illustrations_changed {s}` | `drawings(s)` and kept `publishPreview` keys holding s | drawings read while shown; preview read now while shown, else marked stale |
 * | `session_rev {s, rev}`, `research_changed {s}` | the kept `form` keys with `meta.session = s`, `researchStatus(s)`, `writerStatus(s)` | read again through one `revisionedLoad` per key (one read in flight, one after; the form has no revision of its own, so each change during a read asks one more after it) |
 * | (CR30) any session's change | every kept `sessionsList` key, `activeSession()`, and each kept `sessionRow` shown now (the others marked stale: read when shown) | read again through one `revisionedLoad` per key |
 * | (CR30) `session_rev {s, rev}` | the kept `publishPage(s)`, `remote(s)` | read again through one `revisionedLoad` per key |
 * | (CR30) `picture_ready` kind `remote` | `remote(s)` | the kept view's picture gains the path |
 * | (CR30) any session's change (`publish_progress` among them) | `notifications()` | read again through `revisionedLoad` |
 * | (CR30) `research_changed {s}` | `spending()` | marked stale; read now while shown |
 * | (CR30) `session_rev {s}`, `research_changed {s}` | the kept `publishPreview` keys holding s | read now while shown, else marked stale |
 * | (CR30) `publish_progress {s}` | `publishActivity(s)` | read again through `revisionedLoad` |
 * | (CR30) `camera_status_changed` | `cameraStatus()` | written (the message is the whole status) |
 * | (CR30) `history_changed {s, undo, redo}` | `history(s)` when kept | written (the message is the session's whole undo/redo state) |
 * | (CR30) `camera_fingerprint_pending {fingerprint, replace}` | `fingerprint()` | written (the message is the whole pending fingerprint) |
 * | (MT1) `measuring_changed` (the whole snapshot) | `measuring()` | written only when its `rev` is higher than the kept one (MC-MT11) |
 * | (MT1) `tape_changed` / `tape_candidates_changed` | `tape()` / `tapeCandidates()` | written (the whole state / the whole list) |
 * | (MT1) `session_changed {s}` | `measuringProperties(s)` when kept | read now while shown, else marked stale |
 * | (MG2) `work_changed` | every kept key under `['work']` (`workSettings()`, MG3 `workState()`) | marked changed; read again now where shown, else when shown |
 * | (NE5, SC4) `develop_changed {photo_id}` | `develop(photo_id)`, `cleanup(photo_id)` | marked changed; read again now where shown, else when shown |
 * | (NE8, NE9) `develop_rendered {photo_id, render12, url}` | none | an interactive image: written to the editor's picture store (`features/compose/editorPicture.ts` `pictureRendered`, kept only for the photo the editor has open), which shows `url` (`psm-img://`) until the saved preview of that render key is current; never a query (pixels never cross the bridge) |
 * | (NE8, NE10) `looks_changed` | `looks()` and every kept `look(id)` | marked changed; read again now where shown, else when shown |
 * | (DS9) `illustrator_redo_changed` | `illustratorRedo()` | marked changed; read again now where shown, else when shown |
 * | (SC1) `studio_changed` | `studio()` | marked changed; read again now where shown, else when shown |
 *
 * A key is read again only when it was read before (it has its query function); a key only ever written is left as it is.
 */
import type { QueryKey } from '@tanstack/react-query';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { onCameraStatus, onFingerprintPending, onConversationsChanged, onLabelsChanged, onPictureReady, onResearchChanged, onSessionsChanged, onWorkChanged, type LabelsChanged, type PictureReady } from '@/services/events';
import { onWorkspaceEvents } from '@/services/events';
import { onDevelopChanged, onDevelopRendered, onLooksChanged, onReadinessChanged } from '@/services/develop';
import { onStudioChanged } from '@/services/studio';
import { pictureRendered } from '@/features/compose/editorPicture';
import { onMeasuringChanged, onTapeChanged, onTapeCandidatesChanged, type MeasuringSnapshot, type TapeCandidate, type TapeState } from '@/services/measuring';
import type { CameraStatus } from '@/services/camera';
import { onHistoryChanged } from '@/services/history';
import { onPublishProgress } from '@/services/publish';
import type { RemoteView } from '@/services/remote';
import { onIllustrationsChanged, onIllustratorRedoChanged } from '@/services/illustrations';
import { onGuideExampleChanged, onGuideDraftsChanged } from '@/services/viewSetup';
import { labelsStatus, type LabelsStatus } from '@/services/labels';
import { refreshIllustrations } from '@/features/workspace/illustrationsCache';
import { LABELS_REFRESH_MS } from '@/features/labels/labelPages';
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

/** CR30: whether a part shown now reads `key` (an observer that is enabled). */
function shownNow(key: QueryKey): boolean {
  return windowClient().getQueryCache().find({ queryKey: key, exact: true })?.isActive() ?? false;
}

/** Whether `key` is kept with a read of its own (a key only ever written, e.g. a row from a list, has no query function). */
function readable(key: QueryKey): boolean {
  const query = windowClient().getQueryCache().find({ queryKey: key, exact: true });
  return query !== undefined && typeof query.options.queryFn === 'function';
}

/** CR30: a kept key read again (one read in flight, one after, IA8); nothing when it is not kept with a read. */
function followKept(key: QueryKey): void {
  if (readable(key)) follow(key, readAgain);
}

/** CR30: a kept key read again now while shown, else marked stale (read when shown). */
function refreshWhenShown(key: QueryKey): void {
  if (shownNow(key) && readable(key)) follow(key, readAgain);
  else void windowClient().invalidateQueries({ queryKey: key, exact: true, refetchType: 'none' });
}

/** CR30 (QC3): any session's change: every kept sessions list, the active session, the rows shown now. */
function listsChanged(): void {
  const cache = windowClient().getQueryCache();
  cache.findAll({ queryKey: ['sessions', 'list'] }).forEach(query => followKept(query.queryKey));
  followKept(qk.activeSession());
  // `publish_progress` is one of these changes; the history is read at each, as the publish state always was.
  followKept(qk.notifications());
}

/** CR30 (QC3): `session_rev {s}`: the session's row, page view and remote view, when kept. */
function sessionChanged(sessionId: number): void {
  if (windowClient().getQueryCache().find({ queryKey: qk.sessionRow(sessionId), exact: true })) refreshWhenShown(qk.sessionRow(sessionId));
  followKept(qk.publishPage(sessionId));
  followKept(qk.remote(sessionId));
  previewsChanged(sessionId);
}

/** CR30 (QC3): the kept publish confirmations holding session `s`: read now while shown, else when shown again. */
function previewsChanged(sessionId: number): void {
  windowClient().getQueryCache().findAll({ queryKey: ['publish', 'preview'] })
    .filter(query => String(query.queryKey[2] ?? '').split(',').map(Number).includes(sessionId))
    .forEach(query => refreshWhenShown(query.queryKey));
}

/** A saved example changes the drawing and every source picker for its shot. */
export async function guideExampleChanged(viewId: number, containerId: number): Promise<void> {
  const client = windowClient();
  await Promise.all([
    client.invalidateQueries({ queryKey: qk.viewExample(viewId, containerId), exact: true }),
    client.invalidateQueries({ queryKey: qk.viewOutline(viewId, containerId), exact: true }),
    client.invalidateQueries({ predicate: query => query.queryKey[0] === 'view' && query.queryKey[1] === 'sources' && query.queryKey[4] === containerId }),
    client.invalidateQueries({ predicate: query => query.queryKey[0] === 'view' && query.queryKey[1] === 'lines' && query.queryKey[2] === viewId }),
  ]);
}

/** Draft edits can change the view's line list and its rendered preview. */
export async function guideDraftsChanged(viewId: number): Promise<void> {
  const client = windowClient();
  await Promise.all([
    client.invalidateQueries({ queryKey: qk.viewAssistant(), exact: true }),
    client.invalidateQueries({ predicate: query => query.queryKey[0] === 'view' && query.queryKey[1] === 'drafts' && query.queryKey[2] === viewId }),
    client.invalidateQueries({ predicate: query => query.queryKey[0] === 'view' && query.queryKey[1] === 'lines' && query.queryKey[2] === viewId }),
  ]);
}

/**
 * CR30: a message that carries the key's whole answer is written over it; a read of the key in flight (begun before the
 * message) is cancelled first, so its older answer never replaces the message's.
 */
function writeOver<T>(key: QueryKey, value: T): void {
  const client = windowClient();
  void client.cancelQueries({ queryKey: key, exact: true });
  client.setQueryData<T>(key, value);
}

/** A run message may arrive after a later one when a window reloads or listeners overlap. */
export function measuringChanged(snapshot: MeasuringSnapshot): void {
  const key = qk.measuring();
  const kept = windowClient().getQueryData<MeasuringSnapshot>(key);
  if (!kept || snapshot.rev > kept.rev) writeOver(key, snapshot);
}

/** MC-MT5: the tape's whole state. */
export function tapeChanged(state: TapeState): void {
  writeOver(qk.tape(), state);
}

/** The tapes nearby, the whole list. */
export function tapeCandidatesChanged(candidates: TapeCandidate[]): void {
  writeOver(qk.tapeCandidates(), candidates);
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

/** MC-L1.6, MC-L1.9 (CR30): the labels' reads at `labels_changed`: at once, then at most once more per window. */
let labelsTimer: ReturnType<typeof setTimeout> | null = null;
let labelsPending = false;

/** CR30 (QC3): the labels number (read now while the Sessions page shows it, else when it does) and every kept Labels box page. */
function labelsDataChanged(): void {
  if (labelsTimer !== null) {
    labelsPending = true;
    return;
  }
  readLabels();
  const open = () => {
    labelsTimer = setTimeout(() => {
      labelsTimer = null;
      if (!labelsPending) return;
      labelsPending = false;
      readLabels();
      open();
    }, LABELS_REFRESH_MS);
  };
  open();
}

function readLabels(): void {
  if (windowClient().getQueryCache().find({ queryKey: qk.labelsSummary(), exact: true })) refreshWhenShown(qk.labelsSummary());
  // The Labels box's page shown now is read again; every other kept page is marked stale (asked when shown again).
  windowClient().getQueryCache().findAll({ queryKey: ['labels', 'list'] }).forEach(query => {
    if (query.getObserversCount() > 0) followKept(query.queryKey);
    else void windowClient().invalidateQueries({ queryKey: query.queryKey, exact: true, refetchType: 'none' });
  });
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
function follow(key: QueryKey, read: (key: QueryKey) => Promise<void> = refetch): void {
  const hash = JSON.stringify(key);
  let follower = followers.get(hash);
  if (!follower) {
    follower = revisionedLoad(() => read(key));
    followers.set(hash, follower);
  }
  follower.offer(undefined);
}

/**
 * CR30: reads a kept key again with its own query function, whether a part shows it, keeps it without reading itself
 * (the Labels box asks its pages itself) or nothing shows it.
 */
function readAgain(key: QueryKey): Promise<void> {
  const query = windowClient().getQueryCache().find({ queryKey: key, exact: true });
  if (!query || typeof query.options.queryFn !== 'function') return Promise.resolve();
  return query.fetch().then(() => undefined, () => undefined);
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
  else if (event.kind === 'remote') {
    // H4: the kept remote view's picture gains its path in place (no read).
    client.setQueryData<RemoteView | null>(qk.remote(event.session_id), view => !view ? view : {
      ...view,
      pictures: view.pictures.map(picture => picture.role === event.role && picture.position === event.position ? { ...picture, path: event.path } : picture),
    });
  }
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
    listsChanged();
  }));
  subscribe(() => onCameraStatus(status => writeOver<CameraStatus>(qk.cameraStatus(), status)));
  // The message carries the session's whole undo/redo state (what `history_get` would answer): written when kept.
  // CR30 (QC3, IA8): a publish's progress: its activity read again (one in flight, one after).
  subscribe(() => onPublishProgress(event => followKept(qk.publishActivity(event.session_id))));
  subscribe(() => onHistoryChanged(event => {
    const key = qk.history(event.session_id);
    if (windowClient().getQueryCache().find({ queryKey: key, exact: true })) writeOver(key, { undo: event.undo, redo: event.redo });
  }));
  // The message is the whole waiting fingerprint (what `camera_fingerprint_pending` read would answer): written.
  subscribe(() => onFingerprintPending(pending => writeOver(qk.fingerprint(), pending)));
  // CR30: every kept key of the conversations (badges, lists, counts, threads, attachable photos, Pricing's settings:
  // the message also says the Pricing connection changed), read again, one read in flight and one after per key.
  subscribe(() => onConversationsChanged(() => {
    windowClient().getQueryCache().findAll({ queryKey: ['conversations'] }).forEach(query => followKept(query.queryKey));
  }));
  subscribe(() => onLabelsChanged(event => {
    labelsChanged(event);
    labelsDataChanged();
  }));
  subscribe(() => onPictureReady(pictureReady));
  subscribe(() => onIllustrationsChanged(sessionId => {
    drawingsChanged(sessionId);
    previewsChanged(sessionId);
    // UCb (QS.5): the illustrator pills read the overview; a run queued, started or finished changes it.
    overview.offer();
  }));
  subscribe(() => onGuideExampleChanged((viewId, containerId) => { void guideExampleChanged(viewId, containerId); }));
  subscribe(() => onGuideDraftsChanged(viewId => { void guideDraftsChanged(viewId); }));
  subscribe(() => onResearchChanged(sessionId => {
    detailsChanged(sessionId);
    previewsChanged(sessionId);
    // CR30 (QC3): AI spending: read now while shown, else when it is shown again.
    void windowClient().invalidateQueries({ queryKey: qk.spending(), exact: true, refetchType: 'active' });
  }));
  // MG2 (09D §4, card 1): Manager's settings, connection or photographer changed: every kept `['work']` key.
  subscribe(() => onWorkChanged(() => { void windowClient().invalidateQueries({ queryKey: ['work'] }); }));
  stops.push(onAnyRevision(sessionId => {
    detailsChanged(sessionId);
    sessionChanged(sessionId);
  }));
  // MT1 (MC-MT11): the run and the tape are written whole; a run message keeps the highest `rev`.
  subscribe(() => onMeasuringChanged(measuringChanged));
  subscribe(() => onTapeChanged(tapeChanged));
  subscribe(() => onTapeCandidatesChanged(tapeCandidatesChanged));
  // MC-MT12: a change to the session's item reads its Properties page again when it is kept.
  subscribe(() => onWorkspaceEvents(event => {
    if (event.kind === 'session_changed') {
      void windowClient().invalidateQueries({ queryKey: qk.measuringProperties(event.session_id), exact: true, refetchType: 'active' });
    }
  }));
  // NE5 (E14 rule 7): a photo's native rendering changed: its develop view, and nothing else.
  subscribe(() => onDevelopChanged(photoId => {
    void windowClient().invalidateQueries({ queryKey: qk.develop(photoId), exact: true });
    // SC4 (projection L18): a re-resolve after the clean-up was decided or dropped announces the photo here.
    void windowClient().invalidateQueries({ queryKey: qk.cleanup(photoId), exact: true });
  }));
  subscribe(() => onReadinessChanged(() => { void windowClient().invalidateQueries({ queryKey: qk.readiness(), exact: true }); }));
  // NE9 (10K NS7): an interactive image of the photo open in the editor: its picture, never a query.
  subscribe(() => onDevelopRendered(pictureRendered));
  // NE10: a look was created or changed: the looks list and every kept look.
  subscribe(() => onLooksChanged(() => {
    void windowClient().invalidateQueries({ queryKey: qk.looks(), exact: true });
    void windowClient().invalidateQueries({ queryKey: ['looks', 'look'] });
  }));
  // DS9: Redo published drawings began, finished a session or ended.
  subscribe(() => onIllustratorRedoChanged(() => { void windowClient().invalidateQueries({ queryKey: qk.illustratorRedo(), exact: true }); }));
  // SC1: a set, the wide plate or the arm changed: the studio read.
  subscribe(() => onStudioChanged(() => { void windowClient().invalidateQueries({ queryKey: qk.studio(), exact: true }); }));
}

/** Tests only (through `forgetViews()`): ends the subscriptions, so the next test's first hook starts them again. */
export function stopWindowBridge(): void {
  shownPage = null;
  shownLabels = [];
  labelsRefreshed = null;
  if (labelsTimer !== null) clearTimeout(labelsTimer);
  labelsTimer = null;
  labelsPending = false;
  if (!started) return;
  started = false;
  const ending = subscriptions;
  subscriptions = [];
  ending.forEach(subscription => void subscription.then(unlisten => unlisten?.()));
  stops.splice(0).forEach(stop => stop());
  followers.forEach(follower => follower.stop());
  followers.clear();
}
