import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { commands, type IllustrationCardDto_Serialize, type IllustrationsViewDto_Serialize, type KeepResultDto, type PointDto } from './bindings';
import { previewUrl, unwrap } from './sessions';

/** ID2 (master plan illustrator §4.6): the illustrator's commands. Each rejects with `research_unavailable` when
 * the app could not build the research engine. */
export type IllustrationCard = IllustrationCardDto_Serialize;
export type IllustrationsView = IllustrationsViewDto_Serialize;
export type KeepResult = KeepResultDto;
export type Point = PointDto;

/** The session's strip: one card per guide view of its item type (none: no strip). */
export async function illustrationsList(sessionId: number): Promise<IllustrationsView> {
  return unwrap(await commands.illustrationsList(sessionId));
}
export async function illustrationApprove(id: number): Promise<void> {
  unwrap(await commands.illustrationApprove(id));
}
export async function illustrationUnapprove(id: number): Promise<void> {
  unwrap(await commands.illustrationUnapprove(id));
}
export async function illustrationRemove(id: number): Promise<void> {
  unwrap(await commands.illustrationRemove(id));
}
/** Draw a view that has no drawing (a removed or never drawn view). */
export async function illustrationDraw(sessionId: number, viewId: number): Promise<void> {
  unwrap(await commands.illustrationDraw(sessionId, viewId));
}
export async function illustrationRedraw(id: number): Promise<void> {
  unwrap(await commands.illustrationRedraw(id));
}
export async function illustrationCancel(id: number): Promise<void> {
  unwrap(await commands.illustrationCancel(id));
}
export async function illustrationUseOther(id: number): Promise<void> {
  unwrap(await commands.illustrationUseOther(id));
}
export async function illustrationPointsSet(id: number, lineId: number, a: Point, b: Point): Promise<void> {
  unwrap(await commands.illustrationPointsSet(id, lineId, a, b));
}
export async function illustrationPointsReset(id: number, lineId: number): Promise<void> {
  unwrap(await commands.illustrationPointsReset(id, lineId));
}
export async function illustrationSendBack(id: number, note: string): Promise<void> {
  unwrap(await commands.illustrationSendBack(id, note));
}
export async function illustrationKeepAsGuide(id: number, replace: boolean): Promise<KeepResult> {
  return unwrap(await commands.illustrationKeepAsGuide(id, replace));
}
/** The drawing with its lines as a file (the `highlight` line in the highlight colour); resolves to its path. */
export async function illustrationRender(id: number, highlight: number | null, numbers: boolean): Promise<string> {
  return unwrap(await commands.illustrationRender(id, highlight, numbers));
}
/** The `illustrator` settings slot as the engine reads it. */
export async function illustratorSettingsGet(): Promise<Record<string, unknown>> {
  return JSON.parse(unwrap(await commands.illustratorSettingsGet())) as Record<string, unknown>;
}
export async function illustratorSettingsSave(patch: Record<string, unknown>): Promise<Record<string, unknown>> {
  return JSON.parse(unwrap(await commands.illustratorSettingsSave(JSON.stringify(patch)))) as Record<string, unknown>;
}
/** URL the webview can load for an illustration's WebP file (asset protocol; `illustrations/` is in scope). */
export function illustrationUrl(path: string): string {
  return previewUrl(path);
}
/** ID2 (IS8) `illustrations_changed {session_id}`: that session's dimension illustrations changed. */
export async function onIllustrationsChanged(handler: (sessionId: number) => void): Promise<UnlistenFn> {
  return listen<{ session_id: number }>('illustrations_changed', event => handler(event.payload.session_id));
}
