import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { onAnyRevision } from '@/lib/instant/changes';
import type { CameraStatus } from './camera';

/**
 * IA8 (CR21): calls `refresh` when any session changed (`session_rev`, with its revision, through the window's one
 * listener in `lib/instant/changes.ts`), and at a publish's progress or a research run's change (`publish_progress`,
 * `research_changed`, without one: the lists' own progress, IA10). A list reads through `RevisionedRead`, so a burst
 * costs at most one more read.
 */
export async function onSessionsChanged(refresh: (rev?: number) => void): Promise<UnlistenFn> {
  const unlisteners = await Promise.all(['publish_progress', 'research_changed'].map(name => listen(name, () => refresh())));
  const stopRevisions = onAnyRevision((_sessionId, rev) => refresh(rev));
  return () => {
    unlisteners.forEach(unlisten => unlisten());
    stopRevisions();
  };
}

/** IA8 (CR21): `session_rev {session_id, rev}`: a change of that session took that revision (one listener: `changes.ts`). */
export type SessionRev = { session_id: number; rev: number };
export async function onSessionRev(handler: (event: SessionRev) => void): Promise<UnlistenFn> {
  return listen<SessionRev>('session_rev', event => handler(event.payload));
}

/** `research_changed {session_id}`: a research run of that session changed (a step, its state, its writes). */
export async function onResearchChanged(handler: (sessionId: number) => void): Promise<UnlistenFn> {
  return listen<{ session_id: number }>('research_changed', event => handler(event.payload.session_id));
}

/** ID2 (IS8): `illustrations_changed {session_id}`, DS9: `illustrator_redo_changed`, defined beside the illustration commands. */
export { onIllustrationsChanged, onIllustratorRedoChanged } from './illustrations';

/** Delivers every `camera_status_changed` payload (the new status). */
export async function onCameraStatus(handler: (status: CameraStatus) => void): Promise<UnlistenFn> {
  return listen<CameraStatus>('camera_status_changed', event => handler(event.payload));
}

/** CR19 AX1: `capture_not_taken {capture_id}`: the camera did not take the picture of that capture. */
export async function onCaptureNotTaken(handler: (event: { capture_id: string }) => void): Promise<UnlistenFn> {
  return listen<{ capture_id: string }>('capture_not_taken', event => handler(event.payload));
}

/** CR23 MF1: `phone_opened_session {session_id}`: a phone opened (`number`) or left (`null`) the active session. */
export async function onPhoneOpenedSession(handler: (event: { session_id: number | null }) => void): Promise<UnlistenFn> {
  return listen<{ session_id: number | null }>('phone_opened_session', event => handler(event.payload));
}

export async function onFingerprintPending(handler: (event: {fingerprint: string; replace: boolean}) => void): Promise<UnlistenFn> {
  return listen<{fingerprint: string; replace: boolean}>('camera_fingerprint_pending', event => handler(event.payload));
}

export type PhotoEvent = { photo_id: number; session_id: number };
export type WorkspaceEvent =
  | { kind: 'photo_added'; photo_id: number; session_id: number }
  | { kind: 'photo_changed'; photo_id: number; session_id: number }
  | { kind: 'session_changed'; session_id: number }
  | { kind: 'publish_progress'; session_id: number };

/** Workspace changes and publish progress refresh the current session view (master plan §6.7). */
export async function onWorkspaceEvents(handler: (event: WorkspaceEvent) => void): Promise<UnlistenFn> {
  const unlisteners = await Promise.all([
    listen<PhotoEvent>('photo_added', event => handler({ kind: 'photo_added', ...event.payload })),
    listen<PhotoEvent>('photo_changed', event => handler({ kind: 'photo_changed', ...event.payload })),
    listen<{ session_id: number }>('session_changed', event => handler({ kind: 'session_changed', ...event.payload })),
    listen<{ session_id: number }>('publish_progress', event => handler({ kind: 'publish_progress', ...event.payload })),
  ]);
  return () => unlisteners.forEach(unlisten => unlisten());
}

/** Every `photo_added` payload (used for the arrival toast while the user is elsewhere). */
export async function onPhotoAdded(handler: (event: PhotoEvent) => void): Promise<UnlistenFn> {
  return listen<PhotoEvent>('photo_added', event => handler(event.payload));
}

export type FileDropEvent = { type: 'enter' | 'over' | 'leave' } | { type: 'drop'; paths: string[] };

/** Files dragged from Finder onto the window (Tauri webview drag-drop). */
export async function onFileDrop(handler: (event: FileDropEvent) => void): Promise<UnlistenFn> {
  return getCurrentWebview().onDragDropEvent(event => {
    const payload = event.payload;
    if (payload.type === 'drop') handler({ type: 'drop', paths: payload.paths });
    else handler({ type: payload.type });
  });
}

/** MG1 (09D): `work_changed`: the Manager settings, the connection or who is shooting changed (no payload). */
export async function onWorkChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('work_changed', () => handler());
}

/** MG6 (D11): `work_search_ready {query}`: a Manager search that waited for Manager to start has its answer; ask again. */
export async function onWorkSearchReady(handler: (event: { query: string }) => void): Promise<UnlistenFn> {
  return listen<{ query: string }>('work_search_ready', event => handler(event.payload));
}

/** C1: `conversations_changed {toasts, more}`: the conversations copy, a read mark or the Pricing connection changed. */
export type ConversationsChanged = { toasts: { conversation_id: string; text: string }[]; more: number };
export async function onConversationsChanged(handler: (event: ConversationsChanged) => void): Promise<UnlistenFn> {
  return listen<ConversationsChanged>('conversations_changed', event => handler(event.payload));
}

/**
 * L1: `labels_changed {product_ids, access}`: the label state of those products changed (the markers are read again
 * without asking Pricing), or the labels access changed (`access: true`: read again, asking Pricing).
 */
export type LabelsChanged = { product_ids: string[]; access: boolean };
export async function onLabelsChanged(handler: (event: LabelsChanged) => void): Promise<UnlistenFn> {
  return listen<LabelsChanged>('labels_changed', event => handler(event.payload));
}

/** H2, H4: `picture_ready`: a row's cover, a shop search result's picture or a remote item's picture was kept on this Mac at `path`. */
export type PictureReady =
  | { kind: 'cover'; session_id: number; path: string }
  | { kind: 'search'; external_id: string; path: string }
  | { kind: 'remote'; session_id: number; role: string; position: number; path: string };
export async function onPictureReady(handler: (event: PictureReady) => void): Promise<UnlistenFn> {
  return listen<PictureReady>('picture_ready', event => handler(event.payload));
}

/** H3: `bring_back_progress`: a bring back's progress (`done` of `total` while running), then done or failed with the reason. */
export type BringBack = {
  session_id: number;
  done: number;
  total: number;
  state: 'running' | 'done' | 'failed';
  error: string | null;
};
export async function onBringBack(handler: (event: BringBack) => void): Promise<UnlistenFn> {
  return listen<BringBack>('bring_back_progress', event => handler(event.payload));
}
