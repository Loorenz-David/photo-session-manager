import { open } from '@tauri-apps/plugin-dialog';
import {
  commands,
  type PhotoClassification,
  type PhotoResponse_Serialize,
  type ReviewResponse_Serialize,
  type SessionViewResponse_Serialize,
} from './bindings';
import { unwrap } from './sessions';

export type Photo = PhotoResponse_Serialize;
export type SessionView = SessionViewResponse_Serialize;
export type ReviewResult = ReviewResponse_Serialize;
export type Classification = PhotoClassification;

/** The session with its item and its visible photos (deleted ones are hidden). */
export async function getSessionView(sessionId: number): Promise<SessionView> {
  return unwrap(await commands.sessionGet(sessionId));
}

/**
 * Classify into a group (MC-5 "classify into g": appended at the end of the group; IA7's one rule). `requestId`
 * (IA3, `<page>-<n>`): a repeat of the same id is done once.
 */
export async function classifyPhoto(
  photoId: number,
  classification: Classification,
  requestId?: string,
): Promise<ReviewResult> {
  return unwrap(await commands.photosClassify(photoId, classification, requestId ?? null));
}

/** Reorder within the photo's group to the 1-based `position` (clamped by the backend). */
export async function reorderPhoto(photoId: number, position: number, requestId?: string): Promise<ReviewResult> {
  return unwrap(await commands.photosReorder(photoId, position, requestId ?? null));
}

/**
 * Denies the photo (changelog 46 (2)): it is hidden and never published; the deny is one undo step (MC-30). Its RAW is
 * deleted by the app once the undo window closes (the session's next publish, or 24 h).
 */
export async function deletePhoto(photoId: number, requestId?: string): Promise<ReviewResult> {
  return unwrap(await commands.photosDelete(photoId, requestId ?? null));
}

/** Moves photos to another session; `requestId` (IA3): a repeat is done once; the answer's `rev` is the source session's. */
export async function movePhotos(photoIds: number[], targetSessionId: number, requestId?: string): Promise<ReviewResult> {
  return unwrap(await commands.photosMove(photoIds, targetSessionId, requestId ?? null));
}

export async function copyPhotos(photoIds: number[], targetSessionId: number, requestId?: string): Promise<ReviewResult> {
  return unwrap(await commands.photosCopy(photoIds, targetSessionId, requestId ?? null));
}

/** Imports files the same way captures arrive (`source = import`). */
export async function importPhotos(paths: string[]): Promise<void> {
  unwrap(await commands.photosImport(paths));
}

/** Assigns every Unassigned photo to the item's session (created when the item has none). */
export async function assignUnassigned(itemId: number): Promise<ReviewResult> {
  return unwrap(await commands.photosAssignUnassigned(itemId));
}

/** Opens the macOS file picker for photos to import; resolves to the chosen paths (empty when cancelled). */
export async function pickImportFiles(): Promise<string[]> {
  const chosen = await open({ multiple: true, directory: false, title: 'Import photos' });
  if (!chosen) return [];
  return Array.isArray(chosen) ? chosen : [chosen];
}
