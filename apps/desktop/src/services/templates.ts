import { open } from '@tauri-apps/plugin-dialog';
import { commands, type TemplateDto_Serialize, type TemplateSummaryDto, type TemplateViewDto_Serialize } from './bindings';
import { unwrap } from './sessions';
import type { ReviewResult } from './photos';

export type Template = TemplateDto_Serialize;
export type TemplateSummary = TemplateSummaryDto;
/** CR7 FP1: `frame_position` is where the zoomed crop sits, % of the room the zoom leaves (50/50 = centred). */
export type Presets = { split: boolean; shape: string | null; zoom: number; frame_position: { x: number; y: number } };
export type TemplateView = TemplateViewDto_Serialize;
export async function getTemplateView(sessionId: number): Promise<TemplateView> { return unwrap(await commands.templateSessionView(sessionId)); }
/** T3: put a photo into container `containerNo` (fill an empty one, swap two placed photos). */
export async function templateDrop(photoId: number, containerNo: number, requestId?: string): Promise<ReviewResult> { return unwrap(await commands.templateDrop(photoId, containerNo, requestId ?? null)); }
/** T3: Back to template for the session's differing photos (one undo step). */
export async function templateBack(sessionId: number): Promise<ReviewResult> { return unwrap(await commands.templateBack(sessionId)); }
/** T4: Shift the rest back — later template-placed photos move back over the denied ones (one undo step). */
export async function templateShiftBack(sessionId: number): Promise<ReviewResult> { return unwrap(await commands.templateShiftBack(sessionId)); }

export async function listTemplates(): Promise<TemplateSummary[]> { return unwrap(await commands.templatesList()); }
export async function getTemplate(itemType: string): Promise<Template | null> { return unwrap(await commands.templateGet(itemType)); }
export async function createTemplate(itemType: string): Promise<Template> { return unwrap(await commands.templateCreate(itemType)); }
export async function deleteTemplate(id: number): Promise<void> { unwrap(await commands.templateDelete(id)); }
export async function addContainer(id: number, source: string | null): Promise<Template> { return unwrap(await commands.templateContainerAdd(id, source)); }
export async function removeContainer(id: number): Promise<Template> { return unwrap(await commands.templateContainerRemove(id)); }
export async function setExample(id: number, source: string): Promise<Template> { return unwrap(await commands.templateContainerExampleSet(id, source)); }
export async function reorderContainers(id: number, ids: number[], requestId?: string): Promise<Template> { return unwrap(await commands.templateContainersReorder(id, ids, requestId ?? null)); }
export async function setShootingOrder(id: number, ids: number[], requestId?: string): Promise<Template> { return unwrap(await commands.templateShootingOrderSet(id, ids, requestId ?? null)); }
export async function setPresets(id: number, presets: Presets, requestId?: string): Promise<Template> { return unwrap(await commands.templateContainerPresetsSet(id, presets, requestId ?? null)); }
export async function pickExampleFiles(): Promise<string[]> {
  const chosen = await open({ multiple: true, directory: false, title: 'Add example photos', filters: [{ name: 'Images', extensions: ['jpg', 'jpeg', 'png', 'tif', 'tiff', 'webp'] }] });
  if (!chosen) return [];
  return Array.isArray(chosen) ? chosen : [chosen];
}
export async function setLabel(id: number, name: string, description: string, requestId?: string): Promise<Template> { return unwrap(await commands.templateContainerLabelSet(id, name, description, requestId ?? null)); }
