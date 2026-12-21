import { commands, type CompositionDto_Serialize, type CompositionValuesDto, type FrameDto, type PerspectiveDto } from './bindings';
import type { Photo } from './photos';
import { unwrap } from './sessions';

/** A photo's composition as the backend returns it (10D MC-27; `rect`/`frame` are null until the first render). */
export type Composition = CompositionDto_Serialize;
export type Frame = FrameDto;
export type Perspective = PerspectiveDto;
/** Fractions of the turned, flipped, unstraightened frame (MC-27 §Values). */
export type Rect = { x: number; y: number; w: number; h: number };
/** What a save sends: the DTO with a materialised rect. */
export type CompositionValues = Omit<CompositionValuesDto, 'rect'> & { rect: Rect };

/** A save's answer: the stored row and (IA4, CR22) the session's revision read after it. */
export type StoredComposition = { composition: Composition; rev: number };

/**
 * Saves the composition; the backend validates (MC-27 §Validation) and answers with the stored row (`revision + 1`).
 * `requestId` (IA3, CR22): a repeat of the same id is saved once. `madeOn` (FM1, CR25): the frame `values` were made
 * on; the backend fits them to the photo's stored frame when it differs.
 */
export async function setComposition(
  photoId: number,
  values: CompositionValues,
  requestId?: string,
  madeOn?: Frame | null,
): Promise<Composition> {
  return unwrap(await commands.compositionSet(photoId, values, requestId ?? null, madeOn ?? null)).composition;
}

/** Back to the default composition of the current `default_shape`. */
export async function resetComposition(photoId: number, requestId?: string): Promise<Composition> {
  return unwrap(await commands.compositionReset(photoId, requestId ?? null)).composition;
}

/**
 * CR16 QF4, QF8: a framing saved on the quick picture of a shot on its way (exposure `exposureId`) at the revision the
 * editor holds; answers the new revision (the held one, or the photo's once it has arrived).
 */
export async function setExposureComposition(exposureId: number, revision: number, values: CompositionValues, requestId?: string): Promise<number> {
  return unwrap(await commands.exposureCompositionSet(exposureId, revision, values, requestId ?? null)).revision;
}

/** CR16 QF4: Reset on the quick picture of a shot on its way; answers the new revision. */
export async function resetExposureComposition(exposureId: number, revision: number, requestId?: string): Promise<number> {
  return unwrap(await commands.exposureCompositionReset(exposureId, revision, requestId ?? null)).revision;
}

/** One photo of Apply framing; `made_on` (FM1, CR25): the frame `values` were made on (the photo's view frame). */
export type CompositionApplyItem = { photo_id: number; values: CompositionValues; made_on?: Frame | null };
export async function applyComposition(items: CompositionApplyItem[], requestId?: string) {
  return unwrap(
    await commands.compositionApply(
      items.map((item) => ({ photo_id: item.photo_id, values: item.values, made_on: item.made_on ?? null })),
      requestId ?? null,
    ),
  );
}

/** The composition's values when the backend has materialised its rect, else null. */
export function valuesOf(composition: Composition): CompositionValues | null {
  const r = composition.rect;
  if (!r || r.x === null || r.y === null || r.w === null || r.h === null) return null;
  return {
    kind: composition.kind,
    shape: composition.shape,
    orientation: composition.orientation,
    quarter_turns: composition.quarter_turns,
    flip: composition.flip,
    straighten: composition.straighten,
    rect: { x: r.x, y: r.y, w: r.w, h: r.h },
  };
}

/**
 * The editor opens on a photo with a materialised frame and a picture to show (plan P31 Goal). Capture One's adjusted
 * preview always qualifies. The camera's own pictures — the quick picture (CR16 QF8, QP4 v9) and the embedded preview —
 * qualify only while the composition's frame came from the camera (`frame_source === 'camera'`, P58, book changelog
 * 39): a frame from an export's master with no adjusted preview yet says nothing about them matching, so Compose waits.
 */
export function canCompose(photo: Photo): boolean {
  if (photo.composition.rect === null || photo.composition.frame === null) return false;
  return photo.adjusted_preview_path !== null
    || ((photo.quick_preview_path !== null || photo.original_preview_path !== null) && photo.composition.frame_source === 'camera');
}

/**
 * The preview the editor composes on (QP4 v9's order): Capture One's adjusted one, else the quick picture (the live frame
 * at the shutter, CR16), else the camera's embedded preview (P58). `camera`: not Capture One's (the editor says so);
 * `quick`: the quick picture, shown as the sensor gave it (no EXIF orientation).
 */
export function composePreview(photo: Photo): { path: string; camera: boolean; quick: boolean } | null {
  if (photo.adjusted_preview_path) return { path: photo.adjusted_preview_path, camera: false, quick: false };
  if (!canCompose(photo)) return null;
  if (photo.quick_preview_path) return { path: photo.quick_preview_path, camera: true, quick: true };
  if (photo.original_preview_path) return { path: photo.original_preview_path, camera: true, quick: false };
  return null;
}

/** The editor's line while it shows the camera preview (P58). */
export const CAMERA_PREVIEW_NOTE = "Camera preview — Capture One's version is on its way";

export const COMPOSE_WAITING = "Waiting for Capture One's full-frame preview";

/**
 * NE16 (book `10M` MC-ND13 §2, §7–§8): sets a native photo's four points (fractions of the source frame, top-left,
 * top-right, bottom-right, bottom-left) and fine tune at the composition's `revision`. Refused with
 * `perspective_invalid` for a point set the book refuses; resolves to the saved composition.
 */
export async function perspectiveSet(
  photoId: number,
  points: Perspective['points'],
  aspect: number,
  revision: number,
  requestId?: string,
): Promise<Composition> {
  return unwrap(await commands.perspectiveSet(photoId, points, aspect, revision, requestId ?? null)).composition;
}
/** NE16: removes a photo's perspective at the composition's `revision`. */
export async function perspectiveClear(photoId: number, revision: number, requestId?: string): Promise<Composition> {
  return unwrap(await commands.perspectiveClear(photoId, revision, requestId ?? null)).composition;
}
