/**
 * SC1 (master plan §4.8; book `10L` SR17, `10M` MC-SR7 §1, §5): the studio. One read (through `lib/query` only:
 * `qk.studio()`; `studio_changed` invalidates it) and the writes: Retake wide plate (`plateArm`), Cancel, a set's name and
 * the active set. Each write answers the studio as `studioGet` shows it and is announced by `studio_changed`.
 */
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { commands, type StudioViewDto_Serialize } from './bindings';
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

/** `studio_changed`: a set, the wide plate or the arm changed. */
export async function onStudioChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('studio_changed', () => handler());
}
