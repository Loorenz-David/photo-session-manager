import { open } from '@tauri-apps/plugin-dialog';
import { commands, type CleanupPresetDto_Deserialize, type RuleDto_Serialize, type TemplateDto_Serialize, type TemplateSummaryDto, type TemplateViewDto_Serialize } from './bindings';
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
/** NE10 (MC-ND9 §1): the look a type shot names (`null` = Settings' main look); later arrivals only. */
export async function setShotLook(containerId: number, lookId: number | null, requestId?: string): Promise<Template> {
  return unwrap(await commands.templateContainerLookSet(containerId, lookId, requestId ?? null));
}
/** NE10: a set's look of a type shot: `inherit` = the type shot's; else `lookId` (`null` = no look). */
export async function setRuleShotLook(ruleId: number, containerId: number, inherit: boolean, lookId: number | null, requestId?: string): Promise<RuleDto_Serialize[]> {
  return unwrap(await commands.templateRuleShotLookSet(ruleId, containerId, inherit, lookId, requestId ?? null));
}
/** NE10: the look of a set's added shot (`null` = none). */
export async function setAddedShotLook(shotId: number, lookId: number | null, requestId?: string): Promise<RuleDto_Serialize[]> {
  return unwrap(await commands.templateRuleAddedShotLookSet(shotId, lookId, requestId ?? null));
}
/** SC3 (10L §Domain model): a shot's clean-up — rollers, set extension, margins (fractions, at most 0.5). */
export type CleanupPreset = CleanupPresetDto_Deserialize;
/** SC3: the clean-up of a type shot (`null` = all on, no margins); later arrivals only. */
export async function setShotCleanup(containerId: number, cleanup: CleanupPreset | null, requestId?: string): Promise<Template> {
  return unwrap(await commands.templateContainerCleanupSet(containerId, cleanup, requestId ?? null));
}
/** SC3: a set's clean-up of a type shot: `inherit` = the type shot's; else `cleanup` (`null` = all on, no margins). */
export async function setRuleShotCleanup(ruleId: number, containerId: number, inherit: boolean, cleanup: CleanupPreset | null, requestId?: string): Promise<RuleDto_Serialize[]> {
  return unwrap(await commands.templateRuleShotCleanupSet(ruleId, containerId, inherit, cleanup, requestId ?? null));
}
/** SC3: the clean-up of a set's added shot (`null` = all on, no margins). */
export async function setAddedShotCleanup(shotId: number, cleanup: CleanupPreset | null, requestId?: string): Promise<RuleDto_Serialize[]> {
  return unwrap(await commands.templateRuleAddedShotCleanupSet(shotId, cleanup, requestId ?? null));
}
export async function pickExampleFiles(): Promise<string[]> {
  const chosen = await open({ multiple: true, directory: false, title: 'Add example photos', filters: [{ name: 'Images', extensions: ['jpg', 'jpeg', 'png', 'tif', 'tiff', 'webp'] }] });
  if (!chosen) return [];
  return Array.isArray(chosen) ? chosen : [chosen];
}
export async function setLabel(id: number, name: string, description: string, requestId?: string): Promise<Template> { return unwrap(await commands.templateContainerLabelSet(id, name, description, requestId ?? null)); }
