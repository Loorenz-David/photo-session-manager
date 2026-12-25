import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import { commands, type DrawingFrameDto_Serialize, type IllustrationCardDto_Serialize, type IllustrationsViewDto_Serialize, type KeepResultDto, type PlaceLineDto_Serialize, type PlaceViewDto_Serialize, type RedoAttentionDto, type RedoStatusDto, type StyleExampleDto } from './bindings';
import { previewUrl, unwrap } from './sessions';

/** ID2 (master plan illustrator §4.6): the illustrator's commands. Each rejects with `research_unavailable` when
 * the app could not build the research engine. */
export type IllustrationCard = IllustrationCardDto_Serialize;
export type IllustrationsView = IllustrationsViewDto_Serialize;
export type KeepResult = KeepResultDto;
/** A point in the drawing's frame, 0..1 each way. */
export type Point = { x: number; y: number };
/** ID3 (08D §7.2): a view's line as Place points shows it; `a`/`b` are null while it is unplaced. */
export type PlaceLine = Omit<PlaceLineDto_Serialize, 'a' | 'b'> & { a: Point | null; b: Point | null };
export type PlaceView = Omit<PlaceViewDto_Serialize, 'lines'> & { lines: PlaceLine[] };
export type StyleExample = StyleExampleDto;
/** UCe (08D §28.5): a drawing's stored framing (`framing`: CompositionValues JSON, null when none) and its unframed layer. */
export type DrawingFrame = DrawingFrameDto_Serialize;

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
/** UCm (08D §30.4, SC.1): the owner's shot for one view, drawn at once by Draw's rule; kept over the container. */
export async function illustrationShotChoose(sessionId: number, viewId: number, photoId: number): Promise<void> {
  unwrap(await commands.illustrationShotChoose(sessionId, viewId, photoId));
}
/** UCm (SC.3): Back to shot N — drops the view's chosen shot; the view follows its container again. */
export async function illustrationShotFollow(sessionId: number, viewId: number): Promise<void> {
  unwrap(await commands.illustrationShotFollow(sessionId, viewId));
}
export async function illustrationRedraw(id: number): Promise<void> {
  unwrap(await commands.illustrationRedraw(id));
}
export async function illustrationCancel(id: number): Promise<void> {
  unwrap(await commands.illustrationCancel(id));
}
/** ID3: cancel a view's first drawing (no illustration yet) by its session and source photo. */
export async function illustrationCancelSource(sessionId: number, photoId: number): Promise<void> {
  unwrap(await commands.illustrationCancelSource(sessionId, photoId));
}
export async function illustrationUseOther(id: number): Promise<void> {
  unwrap(await commands.illustrationUseOther(id));
}
/** The photographer's points of a line; LC7 (a), LC8 (c): of part `part` (1-based) of a repeated-parts line. */
export async function illustrationPointsSet(id: number, lineId: number, part: number, a: Point, b: Point): Promise<void>;
export async function illustrationPointsSet(id: number, lineId: number, a: Point, b: Point): Promise<void>;
export async function illustrationPointsSet(id: number, lineId: number, first: number | Point, second: Point, third?: Point): Promise<void> {
  if (typeof first === 'number') unwrap(await commands.illustrationPointsSet(id, lineId, first, second, third!));
  else unwrap(await commands.illustrationPointsSet(id, lineId, null, first, second));
}
export async function illustrationPointsReset(id: number, lineId: number, part?: number): Promise<void> {
  unwrap(await commands.illustrationPointsReset(id, lineId, part ?? null));
}
export async function illustrationNotOnPiece(id: number, lineId: number): Promise<void> {
  unwrap(await commands.illustrationNotOnPiece(id, lineId));
}
export async function illustrationShowAgain(id: number, lineId: number): Promise<void> {
  unwrap(await commands.illustrationShowAgain(id, lineId));
}
/** ID3 (08D §7.2): the drawing layer alone and the view's lines, in the frame `illustrationPointsSet` takes. */
export async function illustrationPointsGet(id: number): Promise<PlaceView> {
  const view = unwrap(await commands.illustrationPointsGet(id));
  const point = (p: { x: number | null; y: number | null } | null): Point | null => (p && p.x !== null && p.y !== null ? { x: p.x, y: p.y } : null);
  return { ...view, lines: view.lines.map(line => ({ ...line, a: point(line.a), b: point(line.b) })) };
}
/** UCe (FR.1): the drawing's stored framing and the unframed drawing layer (`drawing_path`, `width` × `height`) the tool frames. */
export async function illustrationFrameGet(id: number): Promise<DrawingFrame> {
  return unwrap(await commands.illustrationFrameGet(id));
}
/** UCe (FR.1): stores a framing (CompositionValues JSON, kind `normal`) and recomposes the drawing once, without a call. */
export async function illustrationFrameSet(id: number, framing: string): Promise<void> {
  unwrap(await commands.illustrationFrameSet(id, framing));
}
/** UCe (FR.3): clears the drawing's framing; the drawing is recomposed unframed. */
export async function illustrationFrameClear(id: number): Promise<void> {
  unwrap(await commands.illustrationFrameClear(id));
}
export async function illustrationSendBack(id: number, note: string): Promise<void> {
  unwrap(await commands.illustrationSendBack(id, note));
}
/** IC4 (TP2): redraw from the object at (x, y) of the whole photo (0..1), as a correction; the note is optional. */
export async function illustrationTapPiece(id: number, x: number, y: number, note: string | null): Promise<void> {
  unwrap(await commands.illustrationTapPiece(id, x, y, note));
}
export async function illustrationKeepAsGuide(id: number, replace: boolean): Promise<KeepResult> {
  return unwrap(await commands.illustrationKeepAsGuide(id, replace));
}
/** The drawing with its lines as a file (the `highlight` line in the highlight colour); resolves to its path. */
export async function illustrationRender(id: number, highlight: number | null, numbers: boolean): Promise<string> {
  return unwrap(await commands.illustrationRender(id, highlight, numbers));
}
/** ID3 (KG.2): a view's kept reference drawing with its kept lines and no numbers; resolves to the file's path. */
export async function illustrationReferenceRender(viewId: number, highlight: number | null): Promise<string> {
  return unwrap(await commands.illustrationReferenceRender(viewId, highlight));
}
/** ID3 (§4.5): stores an image file as a house-style example; resolves to its name. Saving it into `style.examples` is the caller's. */
export async function illustratorExampleAdd(path: string): Promise<string> {
  return unwrap(await commands.illustratorExampleAdd(path));
}
/** ID3 (§4.5): the saved house-style examples, each with a file the screen can show. */
export async function illustratorExamples(): Promise<StyleExample[]> {
  return unwrap(await commands.illustratorExamples());
}
/** Opens the file picker for one example drawing (PNG or JPEG); null when cancelled. */
export async function pickStyleExample(): Promise<string | null> {
  const chosen = await open({ multiple: false, directory: false, title: 'Add an example drawing', filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg'] }] });
  return typeof chosen === 'string' ? chosen : null;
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
/** DS9 (08D MC-DI11): a published session Redo left as it was: its title and what each view needs. */
export type RedoAttention = RedoAttentionDto;
/** DS9: the pass, running or the last one of this start of the app; `redone + attention.length` of `total` are done. */
export type RedoStatus = RedoStatusDto;
/** Starts Redo published drawings (nothing while it runs); no call, nothing is sent to the shop. */
export async function illustratorRedoPublished(): Promise<void> {
  unwrap(await commands.illustratorRedoPublished());
}
export async function illustratorRedoStatus(): Promise<RedoStatus> {
  return unwrap(await commands.illustratorRedoStatus());
}
/** DS9: `illustrator_redo_changed` (no payload): the pass began, finished a session or ended. */
export async function onIllustratorRedoChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('illustrator_redo_changed', () => handler());
}
/** ID2 (IS8) `illustrations_changed {session_id}`: that session's dimension illustrations changed. */
export async function onIllustrationsChanged(handler: (sessionId: number) => void): Promise<UnlistenFn> {
  return listen<{ session_id: number }>('illustrations_changed', event => handler(event.payload.session_id));
}
