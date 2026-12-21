import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import {
  commands,
  type ControlDto,
  type DevelopChangesDto,
  type DevelopLayerDto,
  type DevelopSourceDto,
  type DevelopViewDto_Deserialize,
  type InteractiveAddressDto,
  type ReadinessDto_Deserialize,
  type SessionChangesDto_Deserialize,
} from './bindings';
import { unwrap } from './sessions';

/** NE5 (master plan §4.8): where a photo's pixels come from (MC-ND14). */
export type DevelopSource = DevelopSourceDto;
/**
 * NE5: the photo's own source and its two Adjusted renderings (the native one only while current, MC-ND10 §2). NE8: its
 * look and where it came from, `by_hand`, pin state, and per layer each control's value and whether the photo holds it.
 */
export type DevelopView = DevelopViewDto_Deserialize;
/** NE8: one registered control (unit, range, default) for the sliders (MC-ND8 §2). */
export type DevelopControl = ControlDto;
/** NE8: the adjustment layer a change goes to. */
export type DevelopLayer = DevelopLayerDto;
/** NE8: control id → new value in the control's unit, or `null` to stop the photo holding it. */
export type DevelopChanges = DevelopChangesDto;
/** NE8: the session layer's changes per layer (a missing layer is no change). */
export type SessionChanges = SessionChangesDto_Deserialize;
/** NE8: where an interactive image will be served (`psm-img://photo/<id>/<render12>`). */
export type InteractiveAddress = InteractiveAddressDto;
/** NE8: an interactive image is ready at `url` (written to the editor's picture, never a query). */
export type DevelopRendered = { photo_id: number; render12: string; url: string };
export type Readiness = ReadinessDto_Deserialize;

/** The native development report. Reading it never changes the source setting. */
export async function readinessGet(): Promise<Readiness> { return unwrap(await commands.readinessGet()); }

/** The photographer's approval of the comparison with the old look. */
export async function readinessMarkLookApproved(on: boolean): Promise<Readiness> { return unwrap(await commands.readinessMarkLookApproved(on)); }

/** Re-develop all native photos in one session, or an explicit selection. */
export async function redevelop(sessionId: number | null, photoIds: number[]): Promise<DevelopView[]> { return unwrap(await commands.redevelop(sessionId, photoIds)); }

export async function onReadinessChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('readiness_changed', handler);
}

/** `develop_get` (READ, `qk.develop(photoId)`). */
export async function developGet(photoId: number): Promise<DevelopView> { return unwrap(await commands.developGet(photoId)); }

/** `develop_controls` (READ, `qk.developControls()`): the registry, so no screen hard-codes a range. */
export async function developControls(): Promise<DevelopControl[]> { return commands.developControls(); }

/** `develop_adjust` (ACTION): the photo layer's values; one `gestureId` per pointer-down or key-repeat run is one undo step. */
export async function developAdjust(photoId: number, layer: DevelopLayer, changes: DevelopChanges, gestureId: string | null): Promise<DevelopView> {
  return unwrap(await commands.developAdjust(photoId, layer, changes, gestureId));
}

/** `develop_back_to_look` (ACTION): drops the photos' own changes, one undo step. */
export async function developBackToLook(photoIds: number[]): Promise<DevelopView[]> {
  return unwrap(await commands.developBackToLook(photoIds));
}

/** `develop_set_look` (ACTION): the look picker. */
export async function developSetLook(photoIds: number[], lookId: number | null): Promise<DevelopView[]> {
  return unwrap(await commands.developSetLook(photoIds, lookId));
}

/** `develop_copy_to` (ACTION): Copy to selected; answers the targets' views. */
export async function developCopyTo(photoId: number, photoIds: number[]): Promise<DevelopView[]> {
  return unwrap(await commands.developCopyTo(photoId, photoIds));
}

/** `develop_save_as_look` (ACTION): a new look from the photo's values; the photo follows it. */
export async function developSaveAsLook(photoId: number, name: string): Promise<DevelopView> {
  return unwrap(await commands.developSaveAsLook(photoId, name));
}

/** `develop_session_layer_set` (ACTION): the session's trims; answers the session's photos. */
export async function developSessionLayerSet(sessionId: number, changes: SessionChanges): Promise<DevelopView[]> {
  return unwrap(await commands.developSessionLayerSet(sessionId, changes));
}

/** NE12 `session_source_set` (ACTION, MC-ND14 §2): the session's source for its unpinned photos; answers how many switched. */
export async function sessionSourceSet(sessionId: number, source: DevelopSource): Promise<number> {
  return unwrap(await commands.sessionSourceSet(sessionId, source));
}

/** NE12 `develop_natively` (ACTION, MC-ND14 §2): Develop natively on the chosen photos (pinned ones included). */
export async function developNatively(photoIds: number[]): Promise<DevelopView[]> {
  return unwrap(await commands.developNatively(photoIds));
}

/** `develop_interactive` (ACTION): an unsaved change rendered for this window; answers at once, `develop_rendered` follows. */
export async function developInteractive(photoId: number, layer: DevelopLayer, changes: DevelopChanges): Promise<InteractiveAddress> {
  return unwrap(await commands.developInteractive(photoId, layer, changes));
}

/** `develop_changed {photo_id}`: the photo's native rendering changed (the bridge invalidates `qk.develop(id)`). */
export async function onDevelopChanged(handler: (photoId: number) => void): Promise<UnlistenFn> {
  return listen<{ photo_id: number }>('develop_changed', event => handler(event.payload.photo_id));
}

/** `develop_rendered {photo_id, render12, url}`: an interactive image is ready (pixels never cross the bridge). */
export async function onDevelopRendered(handler: (rendered: DevelopRendered) => void): Promise<UnlistenFn> {
  return listen<DevelopRendered>('develop_rendered', event => handler(event.payload));
}

/** `looks_changed`: a look was created or changed (NE10's looks reads take it). */
export async function onLooksChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('looks_changed', () => handler());
}
