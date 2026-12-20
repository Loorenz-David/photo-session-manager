import { useEffect, useRef, useSyncExternalStore } from 'react';
import { composePreview, type CompositionValues } from '@/services/compositions';
import type { DevelopRendered, DevelopView } from '@/services/develop';
import type { Photo } from '@/services/photos';
import { previewUrl } from '@/services/sessions';
import { orientationTransform } from '@/features/workspace/StageImage';

export type EditorPicture = {
  src: string;
  /** Composition turn and flip, then (camera preview only) the RAW's orientation (MC-20). */
  transform: string;
  /** The image element is laid out with the frame's sides exchanged (odd quarter turns in total). */
  swapped: boolean;
  /** Showing the camera's preview while Capture One's version is on its way (P58). */
  camera: boolean;
};

/**
 * The picture the editor draws under the frame (P58, book changelog 39): Capture One's adjusted preview, else (CR16 QF8)
 * the quick picture as the sensor gave it, else the camera's own full-size preview turned by its stored orientation
 * (display only, H3) when its frame matched. NE5: the editor passes the photo as the window shows it
 * (`useShownRendering`), so the adjusted path here is the rendering the source tag chose when the photo has it.
 */
export function editorPicture(photo: Photo, values: Pick<CompositionValues, 'quarter_turns' | 'flip'>): EditorPicture | null {
  const preview = composePreview(photo);
  if (!preview) return null;
  const live = livePicture?.photo_id === photo.id ? livePicture : null;
  const turn = `rotate(${values.quarter_turns * 90}deg) scaleX(${values.flip === 'horizontal' ? -1 : 1})`;
  // The embedded JPEG carries the RAW's orientation; the quick picture is the live frame, never turned (QP4 notes).
  const embedded = preview.camera && !preview.quick;
  const orientation = embedded ? orientationTransform(photo.orientation) : undefined;
  const quarter = embedded && photo.orientation !== null && photo.orientation >= 5 && photo.orientation <= 8;
  return {
    src: live && !preview.camera ? live.url : previewUrl(preview.path),
    transform: orientation ? `${turn} ${orientation}` : turn,
    swapped: (values.quarter_turns % 2 === 1) !== quarter,
    camera: preview.camera,
  };
}

/**
 * NE9 Task 5 (10K NS7, MC-ND10 §2, MC-ND15 §2): the editor's live picture. `develop_rendered` (the window bridge) writes
 * the interactive image of the photo open in the editor here; `editorPicture` then draws that `psm-img://` URL in place
 * of the file until the saved preview of the same render key arrives. An image of any other photo (a late answer after
 * the editor moved on, or another window's photo) is ignored. Never a query: pixels never cross the bridge.
 */
let editorPhoto: number | null = null;
let livePicture: DevelopRendered | null = null;
const liveListeners = new Set<() => void>();

function setLive(next: DevelopRendered | null): void {
  if (next === livePicture) return;
  livePicture = next;
  liveListeners.forEach(listener => listener());
}

/** The bridge's `develop_rendered` handler: kept only for the photo the editor has open. */
export function pictureRendered(rendered: DevelopRendered): void {
  if (editorPhoto === null || rendered.photo_id !== editorPhoto) return;
  setLive(rendered);
}

/** The editor opened `photoId` (`null`: closed); a live picture of another photo is dropped. */
export function setEditorPhoto(photoId: number | null): void {
  editorPhoto = photoId;
  if (livePicture && livePicture.photo_id !== photoId) setLive(null);
}

function subscribeLive(listener: () => void): () => void {
  liveListeners.add(listener);
  return () => { liveListeners.delete(listener); };
}

/**
 * The editor's photo as its picture should show it: subscribes to the live picture (so `editorPicture` re-draws), keeps
 * the store on the open photo, returns to the file when the saved preview of the live render key is current, and while
 * the editor stays on Native through a stale moment (`nativeShown` without a current native preview) keeps drawing the
 * last native file rather than falling back to Capture One's.
 */
export function useEditorPhoto(shown: Photo, view: DevelopView | undefined, nativeShown: boolean): Photo {
  const live = useSyncExternalStore(subscribeLive, () => livePicture);
  useEffect(() => {
    setEditorPhoto(shown.id);
    return () => setEditorPhoto(null);
  }, [shown.id]);
  const current = view && view.photo_id === shown.id && view.native_preview ? view : null;
  useEffect(() => {
    if (live && current && live.photo_id === current.photo_id && live.render12 === current.render12) setLive(null);
  }, [live, current]);
  const held = useRef<{ photoId: number; path: string } | null>(null);
  if (current?.native_preview && nativeShown) held.current = { photoId: shown.id, path: current.native_preview };
  if (!nativeShown || current) return shown;
  const path = held.current?.photoId === shown.id ? held.current.path : null;
  return path && path !== shown.adjusted_preview_path ? { ...shown, adjusted_preview_path: path } : shown;
}
