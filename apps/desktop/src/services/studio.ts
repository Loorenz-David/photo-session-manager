/**
 * SC1 (master plan §4.8; book `10L` SR17, `10M` MC-SR7 §1, §5): the studio. One read (through `lib/query` only:
 * `qk.studio()`; `studio_changed` invalidates it) and the writes: Retake wide plate (`plateArm`), Cancel, a set's name and
 * the active set. Each write answers the studio as `studioGet` shows it and is announced by `studio_changed`.
 */
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { commands, type CleanupMarkDto, type CleanupViewDto_Serialize, type MarkBoxDto, type RollerKindInput_Deserialize, type StudioViewDto_Serialize } from './bindings';
import { unwrap } from './sessions';

/**
 * The active set, every set, the set's wide plate (`state` `missing` | `present`, `taken_at` its capture time) and
 * whether Retake wide plate is armed (`armed_session_id`: the session it was pressed in).
 */
export type StudioView = StudioViewDto_Serialize;

/** `studio_get` (READ, `qk.studio()`). */
export async function studioGet(): Promise<StudioView> { return unwrap(await commands.studioGet()); }

/** `plate_arm` (ACTION): Retake wide plate in the active session `sessionId`; the next exposure becomes the set's wide plate. */
export async function plateArm(sessionId: number): Promise<StudioView> { return unwrap(await commands.plateArm(sessionId)); }

/** `plate_arm_cancel` (ACTION): Cancel. */
export async function plateArmCancel(): Promise<StudioView> { return unwrap(await commands.plateArmCancel()); }

/** `studio_set_name` (ACTION): renames a set. */
export async function studioSetName(setId: number, name: string): Promise<StudioView> { return unwrap(await commands.studioSetName(setId, name)); }

/** `studio_set_active` (ACTION): the one active set. */
export async function studioSetActive(setId: number): Promise<StudioView> { return unwrap(await commands.studioSetActive(setId)); }

/** SC3 `studio_set_methods` (ACTION): the active set's method order (`plate` is reserved and refused). */
export async function studioSetMethods(order: string[]): Promise<StudioView> { return unwrap(await commands.studioSetMethods(order)); }

/** SC3: what `roller_kind_create` / `roller_kind_save` write (`threshold` absent: 0.8 for a new kind, unchanged on a save). */
export type RollerKindInput = RollerKindInput_Deserialize;

/** SC3 `roller_kind_create` (ACTION): a new roller kind of the active set. */
export async function rollerKindCreate(kind: RollerKindInput): Promise<StudioView> { return unwrap(await commands.rollerKindCreate(kind)); }

/** SC3 `roller_kind_save` (ACTION): replaces a kind's fields (its `rev` moves on). */
export async function rollerKindSave(kindId: number, kind: RollerKindInput): Promise<StudioView> { return unwrap(await commands.rollerKindSave(kindId, kind)); }

/** SC3 `roller_kind_remove` (ACTION). */
export async function rollerKindRemove(kindId: number): Promise<StudioView> { return unwrap(await commands.rollerKindRemove(kindId)); }

/** SC3: one Mark roller box on a photo (fractions 0…1 of the photo's frame) and its kind. */
export type CleanupMark = CleanupMarkDto;

/** SC3 `cleanup_mark_roller` (ACTION): Mark roller — the box becomes a mark of that kind on that photo only; the photo's marks. */
export async function cleanupMarkRoller(photoId: number, kindId: number, box: MarkBoxDto): Promise<CleanupMark[]> {
  return unwrap(await commands.cleanupMarkRoller(photoId, kindId, box));
}

/** SC3 `cleanup_unmark` (ACTION): removes the photo's mark at `index`; the photo's marks. */
export async function cleanupUnmark(photoId: number, index: number): Promise<CleanupMark[]> { return unwrap(await commands.cleanupUnmark(photoId, index)); }

/**
 * SC4: a photo's clean-up as decided: `status` `none_found` | `applied` | `check` (`null` while nothing is decided), the
 * Check clean-up `reasons`, the `found` regions (box in fractions of the frame, finders, confidence, method) and the summary.
 */
export type CleanupView = CleanupViewDto_Serialize;

/** SC4 `cleanup_get` (READ, `qk.cleanup(photoId)`; `develop_changed` invalidates it). */
export async function cleanupGet(photoId: number): Promise<CleanupView> { return unwrap(await commands.cleanupGet(photoId)); }

/** Remember whether this set evens its background. */
export async function studioSetEvenBackground(on: boolean): Promise<StudioView> { return unwrap(await commands.studioSetEvenBackground(on)); }

/** Set the linear RGB reference white used by evening. */
export async function studioSetReferenceWhite(value: [number, number, number]): Promise<StudioView> { return unwrap(await commands.studioSetReferenceWhite(value)); }

/** Replace the wide plate's automatic outline with the photographer's points. */
export async function studioSetOutline(points: [number, number][]): Promise<StudioView> { return unwrap(await commands.studioSetOutline(points)); }

/** Override the set's evening switch for one photo; null follows the set again. */
export async function cleanupSetEvening(photoId: number, on: boolean | null): Promise<CleanupView> { return unwrap(await commands.cleanupSetEvening(photoId, on)); }

/** Turn one photo's studio clean-up on or off (a person's action: one undo step). */
export async function cleanupSetEnabled(photoId: number, on: boolean): Promise<CleanupView> { return unwrap(await commands.cleanupSetEnabled(photoId, on)); }

/** `studio_changed`: a set, the wide plate or the arm changed. */
export async function onStudioChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('studio_changed', () => handler());
}

/**
 * SC7 `roller_kind_calibrate` (ACTION): on a native photo of the roller alone, the kind's hue band and outline are measured
 * and saved (its `rev` moves on; `height_mm` unchanged). Refused "Shoot the roller alone, fully in the frame".
 */
export async function rollerKindCalibrate(kindId: number, photoId: number): Promise<StudioView> {
  return unwrap(await commands.rollerKindCalibrate(kindId, photoId));
}

/**
 * SC7 `contact_shadow_calibrate` (ACTION): three or more native photos of pieces without rollers → a new contact-shadow
 * calibration of the active set. Refused "Choose at least three photos of pieces without rollers".
 */
export async function contactShadowCalibrate(photoIds: number[]): Promise<StudioView> {
  return unwrap(await commands.contactShadowCalibrate(photoIds));
}

/**
 * SC7 `reference_white_measure` (ACTION): the set region's median colour on the wide plate becomes the reference white.
 * Refused "Take the wide plate first, or set the white by hand" (the white can always be typed: `studioSetReferenceWhite`).
 */
export async function referenceWhiteMeasure(): Promise<StudioView> { return unwrap(await commands.referenceWhiteMeasure()); }
