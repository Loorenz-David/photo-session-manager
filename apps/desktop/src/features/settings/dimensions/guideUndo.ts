import {
  dimensionGuideDimensionAdd, dimensionGuideDimensionField, dimensionGuideDimensionRemove, dimensionGuideDimensionUpdate,
  dimensionGuideDimensionsReorder, dimensionGuideSetDimensionAdd, dimensionGuideSetDimensionField, dimensionGuideSetLeaveOut,
  dimensionGuideSetRestore, type DimensionGuide, type GuideSetView,
} from '@/services/dimensionGuide';

/**
 * One change a Settings page made to a guide's measurements, named as master_plan_settings.md §5 UD.4 lists them. A
 * change carries only what the guide shown before it cannot tell: which measurement (by its shop field's key).
 */
export type GuideChange =
  /** A measurement's label, hint or required changed. */
  | { kind: 'dimension_update'; key: string }
  /** A measurement shows another shop field (LC4): `from` before, `to` now. */
  | { kind: 'dimension_field'; from: string; to: string }
  /** The measuring order changed (↑/↓). */
  | { kind: 'dimensions_order' }
  /** A measurement was added (it has no line yet). */
  | { kind: 'dimension_added'; key: string }
  /** A measurement no line uses was removed (no dialog). */
  | { kind: 'dimension_removed'; key: string };

/** What an undo needs of its page when it runs. */
export type UndoPage = {
  /** The guide the page shows now: ids are resolved from it when the undo runs (UD.3). */
  guide: () => DimensionGuide | null;
  /** An inverse command answered: the page shows this guide. */
  show: (next: DimensionGuide) => void;
};

/** The id a measurement has now. An undo re-adds a removed measurement under a new id, so entries name it by key. */
function idOf(guide: DimensionGuide | null, key: string): number {
  const found = guide?.dimensions.find(dimension => dimension.attribute_key === key);
  if (!found) throw new Error('This change can no longer be undone: the measurement is not in the guide.');
  return found.id;
}

/**
 * UD.3–UD.4 (MC-VA6): the inverse of one change, as the existing commands, computed from `before` (the guide the page
 * showed before the change; never a snapshot written back whole: the guide has no replace that keeps ids). The answer
 * runs the commands when the undo is asked for and shows each answered guide on the page. A measurement is addressed
 * by its key and resolved to its id at that moment.
 */
export function inverseOf(change: GuideChange, before: DimensionGuide, page: UndoPage): () => Promise<void> {
  const was = (key: string) => {
    const dimension = before.dimensions.find(candidate => candidate.attribute_key === key);
    if (!dimension) throw new Error(`no measurement ${key} before the change`);
    return dimension;
  };
  const order = before.dimensions.map(dimension => dimension.attribute_key);
  switch (change.kind) {
    case 'dimension_update': {
      const { label, hint, required } = was(change.key);
      return async () => page.show(await dimensionGuideDimensionUpdate(idOf(page.guide(), change.key), label, hint, required));
    }
    case 'dimension_field':
      return async () => page.show(await dimensionGuideDimensionField(idOf(page.guide(), change.to), change.from));
    case 'dimensions_order':
      return async () => {
        const now = page.guide();
        page.show(await dimensionGuideDimensionsReorder(before.item_type, order.map(key => idOf(now, key))));
      };
    case 'dimension_added':
      return async () => page.show(await dimensionGuideDimensionRemove(idOf(page.guide(), change.key)));
    case 'dimension_removed': {
      const { label, hint, required } = was(change.key);
      return async () => {
        // Each step answers the guide: the new id and the ids of the order come from the latest answer.
        let next = await dimensionGuideDimensionAdd(before.item_type, change.key);
        page.show(next);
        next = await dimensionGuideDimensionUpdate(idOf(next, change.key), label, hint, required);
        page.show(next);
        next = await dimensionGuideDimensionsReorder(before.item_type, order.map(key => idOf(next, key)));
        page.show(next);
      };
    }
  }
}

/**
 * One change a Settings page made to a set's measurements (IC2 GS.3; UD.4). A set changes only which measurements it
 * has and the field of one it added; their names, hints and order are the Original's.
 */
export type GuideSetChange =
  /** An Original measurement was left out of the set. */
  | { kind: 'set_left_out'; key: string }
  /** A left-out measurement was restored. */
  | { kind: 'set_restored'; key: string }
  /** The set got a measurement (one of its own, or an Original one it had left out). */
  | { kind: 'set_dimension_added'; key: string }
  /** A measurement the set added, that no line of the set uses, was taken out (the Mac deletes it). */
  | { kind: 'set_own_removed'; key: string }
  /** A measurement the set added shows another shop field (LC4): `from` before, `to` now. */
  | { kind: 'set_dimension_field'; from: string; to: string };

/** What a set's undo needs of its page when it runs. */
export type UndoSetPage = {
  /** The set's guide the page shows now. */
  set: () => GuideSetView | null;
  /** An inverse command answered: the page shows this set's guide. */
  show: (next: GuideSetView) => void;
};

/** True when a line of this guide draws the measurement, alone or in a sum (CR36 `sum_of`). */
export function drawnIn(guide: DimensionGuide, dimensionId: number): boolean {
  return guide.lines.some(line => {
    if (line.dimension_id === dimensionId) return true;
    try {
      const summed = (JSON.parse(line.spec) as { sum_of?: unknown }).sum_of;
      return Array.isArray(summed) && summed.includes(dimensionId);
    } catch {
      return false;
    }
  });
}

/**
 * UD.4 in a set: the inverse of one change, as the set's existing commands. Leaving out ↔ restoring; adding ↔ taking
 * out; a field change ↔ the field before. A measurement the set added is deleted when it is taken out (restoring it
 * does nothing), so its inverse adds it again. Ids are resolved by key when the undo runs (UD.3).
 */
export function inverseOfSet(change: GuideSetChange, before: GuideSetView, page: UndoSetPage): () => Promise<void> {
  const set = before.set_id;
  const here = (key: string) => idOf(page.set()?.guide ?? null, key);
  switch (change.kind) {
    case 'set_left_out':
      return async () => page.show(await dimensionGuideSetRestore(set, 'dimension', idOf(page.set()?.left_out ?? null, change.key)));
    case 'set_restored':
    case 'set_dimension_added':
      return async () => page.show(await dimensionGuideSetLeaveOut(set, 'dimension', here(change.key)));
    case 'set_own_removed':
      return async () => page.show(await dimensionGuideSetDimensionAdd(set, change.key));
    case 'set_dimension_field':
      return async () => page.show(await dimensionGuideSetDimensionField(set, here(change.to), change.from));
  }
}
