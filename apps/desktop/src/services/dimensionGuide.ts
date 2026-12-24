import { commands, type DimensionFieldDto, type DimensionGuideDto_Serialize, type GuideSetViewDto_Serialize, type ShotGroupDto_Serialize, type DrawnAtDto, type DrawnAtViewDto_Serialize } from './bindings';
import { unwrap } from './sessions';

/** ID2 (master plan illustrator §4.6): the dimension guide of an item type. The screens come in ID3. */
export type DimensionGuide = DimensionGuideDto_Serialize;
export type DimensionField = DimensionFieldDto;
/** IC2 (GS.2, GS.3): a template set's guide: the effective guide, its marks and the left-out Original entries. */
export type GuideSetView = GuideSetViewDto_Serialize;
export type GuideEntity = 'dimension' | 'view' | 'line';
export type GuideMark = 'original' | 'changed' | 'added' | 'left_out';
/** IC2 (GS.9): the shots a view can be drawn from, grouped by set (Original first). */
export type ShotGroup = ShotGroupDto_Serialize;
export type GuideShot = ShotGroup['shots'][number];
export type DrawnAt = DrawnAtDto;
export type DrawnAtView = DrawnAtViewDto_Serialize;

export async function dimensionGuideDrawnAt(itemType: string, setId: number | null): Promise<DrawnAtView[]> {
  return unwrap(await commands.dimensionGuideDrawnAt(itemType, setId));
}
export async function dimensionGuideViewDrawnAtSet(viewId: number, drawnAt: DrawnAt | null): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideViewDrawnAtSet(viewId, drawnAt));
}
export async function dimensionGuideSetViewDrawnAtSet(setId: number, viewId: number, drawnAt: DrawnAt | null): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetViewDrawnAtSet(setId, viewId, drawnAt));
}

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
/** LC4 (CR34): the dimension shows another field; its lines, hint, required and order stay. */
export async function dimensionGuideDimensionField(id: number, attributeKey: string): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideDimensionField(id, attributeKey));
}
export async function dimensionGuideCountFieldSet(id: number, countKey: string | null): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideCountFieldSet(id, countKey));
}
export async function dimensionGuideSetCountFieldSet(setId: number, id: number, countKey: string | null): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetCountFieldSet(setId, id, countKey));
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
/** LA3 (CR36): adds a sum line of two or more of the guide's dimensions to the view (its own slot). */
export async function dimensionGuideLineSumAdd(viewId: number, dimensionIds: number[]): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideLineSumAdd(viewId, dimensionIds));
}
export async function dimensionGuideLineRemove(id: number): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideLineRemove(id));
}
export async function dimensionGuideReferenceRemove(viewId: number): Promise<DimensionGuide> {
  return unwrap(await commands.dimensionGuideReferenceRemove(viewId));
}

// ---- IC2: the guide's set differences (master plan illustrator §4.6 amended, §5 GS) ----------
export async function dimensionGuideSetGet(itemType: string, setId: number): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetGet(itemType, setId));
}
/** Leave out (an Original entry) or delete (an entry the set added); no confirmation. */
export async function dimensionGuideSetLeaveOut(setId: number, entity: GuideEntity, id: number): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetLeaveOut(setId, entity, id));
}
/** Bring back / "Use the Original's": the set's change of the entry is cleared. */
export async function dimensionGuideSetRestore(setId: number, entity: GuideEntity, id: number): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetRestore(setId, entity, id));
}
export async function dimensionGuideSetDimensionAdd(setId: number, attributeKey: string): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetDimensionAdd(setId, attributeKey));
}
/** LC4 (CR34): a set's own dimension shows another field. */
export async function dimensionGuideSetDimensionField(setId: number, id: number, attributeKey: string): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetDimensionField(setId, id, attributeKey));
}
export async function dimensionGuideSetViewAdd(setId: number, name: string, containerId: number | null, detailOf: number | null): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetViewAdd(setId, name, containerId, detailOf));
}
export async function dimensionGuideSetViewUpdate(setId: number, viewId: number, name: string, containerId: number | null): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetViewUpdate(setId, viewId, name, containerId));
}
export async function dimensionGuideSetLineAdd(setId: number, viewId: number, dimensionId: number): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetLineAdd(setId, viewId, dimensionId));
}
export async function dimensionGuideSetLineSet(setId: number, viewId: number, dimensionId: number, spec: Record<string, unknown>): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetLineSet(setId, viewId, dimensionId, JSON.stringify(spec)));
}
/** LA3 (CR36): a sum line the set adds to the view. */
export async function dimensionGuideSetLineSumAdd(setId: number, viewId: number, dimensionIds: number[]): Promise<GuideSetView> {
  return unwrap(await commands.dimensionGuideSetLineSumAdd(setId, viewId, dimensionIds));
}
export async function dimensionGuideShots(itemType: string): Promise<ShotGroup[]> {
  return unwrap(await commands.dimensionGuideShots(itemType));
}
