import { commands, type DimensionFieldDto, type DimensionGuideDto_Serialize } from './bindings';
import { unwrap } from './sessions';

/** ID2 (master plan illustrator §4.6): the dimension guide of an item type. The screens come in ID3. */
export type DimensionGuide = DimensionGuideDto_Serialize;
export type DimensionField = DimensionFieldDto;

export async function dimensionGuideGet(itemType: string): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideGet(itemType));
}
export async function dimensionGuideFields(): Promise<DimensionField[]> {
  return unwrap(await commands.dimensionGuideFields());
}
export async function dimensionGuideDimensionAdd(itemType: string, attributeKey: string): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideDimensionAdd(itemType, attributeKey));
}
export async function dimensionGuideDimensionUpdate(id: number, label: string | null, hint: string | null, required: boolean): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideDimensionUpdate(id, label, hint, required));
}
/** The names of the views whose lines use the dimension. */
export async function dimensionGuideDimensionUsage(id: number): Promise<string[]> {
  return unwrap(await commands.dimensionGuideDimensionUsage(id));
}
export async function dimensionGuideDimensionRemove(id: number): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideDimensionRemove(id));
}
export async function dimensionGuideDimensionsReorder(itemType: string, ids: number[]): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideDimensionsReorder(itemType, ids));
}
export async function dimensionGuideViewAdd(itemType: string, name: string, containerId: number | null, detailOf: number | null): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideViewAdd(itemType, name, containerId, detailOf));
}
export async function dimensionGuideViewUpdate(id: number, name: string, containerId: number | null): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideViewUpdate(id, name, containerId));
}
export async function dimensionGuideViewRemove(id: number): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideViewRemove(id));
}
export async function dimensionGuideViewsReorder(itemType: string, ids: number[]): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideViewsReorder(itemType, ids));
}
/** Adds the dimension's line to the view; `spec` is the line's rule (`GuideLineSpec`). */
export async function dimensionGuideLineAdd(viewId: number, dimensionId: number): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideLineAdd(viewId, dimensionId));
}
/** Adds or edits the dimension's line in the view. */
export async function dimensionGuideLineSet(viewId: number, dimensionId: number, spec: Record<string, unknown>): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideLineSet(viewId, dimensionId, JSON.stringify(spec)));
}
export async function dimensionGuideLineRemove(id: number): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideLineRemove(id));
}
export async function dimensionGuideReferenceRemove(viewId: number): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideReferenceRemove(viewId));
}
