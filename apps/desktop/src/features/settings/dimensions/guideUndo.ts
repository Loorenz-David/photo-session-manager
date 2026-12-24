import {
  dimensionGuideDimensionAdd, dimensionGuideDimensionField, dimensionGuideDimensionRemove, dimensionGuideDimensionUpdate,
  dimensionGuideDimensionsReorder, dimensionGuideSetDimensionAdd, dimensionGuideSetDimensionField, dimensionGuideSetLeaveOut,
  dimensionGuideSetRestore, type DimensionGuide, type DrawnAt, type GuideSetView,
} from '@/services/dimensionGuide';
import type { DraftPatch, LineDraft, NewDraft } from '@/services/viewSetup';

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

// ── The Views page (VA3b): views, lines and line drafts ─────────────────────────────────────────────────

type GuideLine = DimensionGuide['lines'][number];

/**
 * The Views page's commands, the same for the Original and for an open set (GS.3: in a set each is the set's command).
 * Each shows its answer on the page and answers the guide then shown (the effective one). The page's changes and their
 * inverses both go through these, so an undo in a set never calls an Original command.
 */
export type GuideCommands = {
  /** The guide the page shows now: ids are resolved from it when an undo runs (UD.3). */
  guide: () => DimensionGuide | null;
  viewAdd: (name: string, containerId: number | null, detailOf: number | null) => Promise<DimensionGuide>;
  viewUpdate: (viewId: number, name: string, containerId: number | null) => Promise<DimensionGuide>;
  /** Removes a view (in a set: leaves it out; a view the set added is deleted). */
  viewDrop: (viewId: number) => Promise<DimensionGuide>;
  viewsReorder: (ids: number[]) => Promise<DimensionGuide>;
  lineSet: (viewId: number, dimensionId: number, spec: Record<string, unknown>) => Promise<DimensionGuide>;
  lineSumAdd: (viewId: number, dimensionIds: number[]) => Promise<DimensionGuide>;
  /** Removes a line (in a set: leaves it out; a line the set added is deleted). */
  lineDrop: (lineId: number) => Promise<DimensionGuide>;
  /** In a set: brings a left-out Original line back. */
  lineRestore: (lineId: number) => Promise<DimensionGuide>;
  /** Adds a shop field as a measurement (in a set: to the set). */
  dimensionAdd: (key: string) => Promise<DimensionGuide>;
  draftAdd: (viewId: number, draft: NewDraft) => Promise<LineDraft>;
  draftUpdate: (id: number, patch: DraftPatch) => Promise<LineDraft>;
  draftRemove: (id: number) => Promise<void>;
  /** DS2 (book 08D §32B): a view's Drawn at (`null`: not confirmed; in a set: follows the Original again). */
  drawnAtSet: (viewId: number, drawnAt: DrawnAt | null) => Promise<DimensionGuide>;
};

/** A line as an undo names it (UD.3): its view and its measurement's key, or its sum's member keys. */
export type LineRef = { viewId: number; key: string } | { viewId: number; sum: string[] };

/** A line's rule as the guide stores it (JSON text), as an object. */
export function specOf(line: Pick<GuideLine, 'spec'>): Record<string, unknown> {
  try {
    const spec = JSON.parse(line.spec) as unknown;
    return typeof spec === 'object' && spec !== null ? spec as Record<string, unknown> : {};
  } catch {
    return {};
  }
}

/** A sum line's member measurements (CR36 `sum_of`); empty for any other line. */
export function sumOf(line: Pick<GuideLine, 'spec'>): number[] {
  const members = specOf(line).sum_of;
  return Array.isArray(members) ? members.filter((member): member is number => typeof member === 'number') : [];
}

/** The undo's name of a line of `guide`. */
export function lineRef(guide: DimensionGuide, line: GuideLine): LineRef {
  const keyOf = (id: number) => guide.dimensions.find(dimension => dimension.id === id)?.attribute_key ?? `#${id}`;
  const members = sumOf(line);
  return members.length > 0 ? { viewId: line.view_id, sum: members.map(keyOf) } : { viewId: line.view_id, key: keyOf(line.dimension_id) };
}

/** The line an undo's name means in `guide` now. */
export function lineOf(guide: DimensionGuide | null, ref: LineRef): GuideLine | undefined {
  if (!guide) return undefined;
  const idOfKey = (key: string) => guide.dimensions.find(dimension => dimension.attribute_key === key)?.id;
  if ('key' in ref) {
    const id = idOfKey(ref.key);
    return guide.lines.find(line => line.view_id === ref.viewId && line.dimension_id === id && sumOf(line).length === 0);
  }
  const ids = ref.sum.map(idOfKey);
  return guide.lines.find(line => {
    const members = sumOf(line);
    return line.view_id === ref.viewId && members.length === ids.length && members.every((member, index) => member === ids[index]);
  });
}

function still<T>(found: T | undefined | null, what: string): T {
  if (found === undefined || found === null) throw new Error(`This change can no longer be undone: ${what}.`);
  return found;
}

/** Writes a line again from its spec: a measurement's line by `…LineSet`, a sum by `…LineSumAdd` then `…LineSet`. */
async function writeLine(page: GuideCommands, ref: LineRef, spec: Record<string, unknown>): Promise<void> {
  const guide = still(page.guide(), 'the guide is not shown');
  if ('key' in ref) {
    await page.lineSet(ref.viewId, idOf(guide, ref.key), spec);
    return;
  }
  const ids = ref.sum.map(key => idOf(guide, key));
  const added = still(lineOf(await page.lineSumAdd(ref.viewId, ids), ref), 'the sum line is not on the view');
  await page.lineSet(ref.viewId, added.dimension_id, { ...spec, sum_of: ids });
}

/**
 * ↑/↓ in the line list: two Outside lines on one side change rows. The Mac refuses a line set onto a side and row
 * another line holds (`line_place_taken`), so the first line is parked on a free row, the second takes the first's
 * row, then the first takes the second's. The same call undoes it (the rows change back).
 */
export async function swapRows(page: GuideCommands, first: LineRef, second: LineRef): Promise<void> {
  const guide = still(page.guide(), 'the guide is not shown');
  const a = still(lineOf(guide, first), 'the line is not on the view');
  const b = still(lineOf(guide, second), 'the line is not on the view');
  const [specA, specB] = [specOf(a), specOf(b)];
  const rowOf = (spec: Record<string, unknown>) => (typeof spec.row === 'number' ? spec.row : 0);
  const free = 1 + Math.max(...guide.lines.filter(line => line.view_id === a.view_id).map(line => rowOf(specOf(line))));
  await page.lineSet(a.view_id, a.dimension_id, { ...specA, row: free });
  await page.lineSet(b.view_id, b.dimension_id, { ...specB, row: rowOf(specA) });
  await page.lineSet(a.view_id, a.dimension_id, { ...specA, row: rowOf(specB) });
}

/** One change the Views page made (UD.4's view, line and draft rows). */
export type ViewsChange =
  /** A view's name or shot changed. */
  | { kind: 'view_update'; viewId: number }
  /** A view moved earlier or later. */
  | { kind: 'views_order' }
  /** A view was added with a free example drawing (a paid one clears the stack instead, UD.5). */
  | { kind: 'view_added'; viewId: number }
  /** Lines' specs changed (Drawn, Fine placement, ends moved). */
  | { kind: 'line_spec'; lines: LineRef[] }
  /** ↑/↓: two lines changed rows. */
  | { kind: 'rows_swapped'; first: LineRef; second: LineRef }
  /** A line was drawn for an armed measurement (no draft is left). */
  | { kind: 'line_added'; line: LineRef }
  /** A draft was confirmed into `line`; `draft` is the draft's content before it. */
  | { kind: 'line_confirmed'; line: LineRef; draft: NewDraft }
  /** A confirmed line was given another measurement: `from` (in the guide before) became `to`. */
  | { kind: 'line_replaced'; from: LineRef; to: LineRef }
  /** A line was removed. `leftOut`: in a set, the Original line's id that was left out (it is restored, not rewritten). */
  | { kind: 'line_removed'; line: LineRef; leftOut?: number }
  /** In a set: a left-out line was brought back. */
  | { kind: 'line_restored'; lineId: number }
  | { kind: 'draft_added'; id: number }
  /** A draft was edited: `before` holds the changed fields' previous values. */
  | { kind: 'draft_updated'; id: number; before: DraftPatch }
  | { kind: 'draft_removed'; viewId: number; draft: NewDraft }
  /** DS2: a view's Drawn at was confirmed or changed (in a set: the set's own, or back to the Original's). `followed`:
   *  in a set, the view followed the Original before the change (its inverse follows it again). */
  | { kind: 'drawn_at'; viewId: number; followed?: boolean };

/**
 * UD.3–UD.4 for the Views page: the inverse of one change as the page's commands, from `before` (the guide the page
 * showed before it). Lines are named by key and resolved to ids when the undo runs.
 */
export function inverseOfViews(change: ViewsChange, before: DimensionGuide, page: GuideCommands): () => Promise<void> {
  const specBefore = (ref: LineRef) => specOf(still(lineOf(before, ref), 'the line was not on the view'));
  const lineNow = (ref: LineRef) => still(lineOf(page.guide(), ref), 'the line is not on the view');
  switch (change.kind) {
    case 'view_update': {
      const was = still(before.views.find(view => view.id === change.viewId), 'the view was not in the guide');
      return async () => { await page.viewUpdate(was.id, was.name, was.container_id); };
    }
    case 'views_order': {
      const ids = before.views.map(view => view.id);
      return async () => { await page.viewsReorder(ids); };
    }
    case 'view_added':
      return async () => { await page.viewDrop(change.viewId); };
    case 'line_spec': {
      const was = change.lines.map(ref => ({ ref, spec: specBefore(ref) }));
      return async () => { for (const { ref, spec } of was) await page.lineSet(ref.viewId, lineNow(ref).dimension_id, spec); };
    }
    case 'rows_swapped':
      return () => swapRows(page, change.first, change.second);
    case 'line_added':
      return async () => { await page.lineDrop(lineNow(change.line).id); };
    case 'line_confirmed':
      return async () => {
        await page.lineDrop(lineNow(change.line).id);
        await page.draftAdd(change.line.viewId, change.draft);
      };
    case 'line_replaced': {
      const spec = specBefore(change.from);
      return async () => {
        await page.lineDrop(lineNow(change.to).id);
        await writeLine(page, change.from, spec);
      };
    }
    case 'line_removed': {
      const spec = specBefore(change.line);
      const leftOut = change.leftOut;
      return async () => {
        if (leftOut !== undefined) await page.lineRestore(leftOut);
        else await writeLine(page, change.line, spec);
      };
    }
    case 'line_restored':
      return async () => { await page.lineDrop(change.lineId); };
    case 'draft_added':
      return async () => { await page.draftRemove(change.id); };
    case 'draft_updated':
      return async () => { await page.draftUpdate(change.id, change.before); };
    case 'draft_removed':
      return async () => { await page.draftAdd(change.viewId, change.draft); };
    case 'drawn_at': {
      // The Drawn at before: none (not confirmed), or the sides the view had; in a set a view that followed the Original
      // follows it again (its own sides are cleared), never the Original's sides written as the set's own.
      const was = still(before.views.find(view => view.id === change.viewId), 'the view was not in the guide');
      const sides = change.followed ? null : was.drawn_at ?? null;
      return async () => { await page.drawnAtSet(change.viewId, sides === null ? null : { horizontal: [...sides.horizontal], vertical: [...sides.vertical] }); };
    }
  }
}
