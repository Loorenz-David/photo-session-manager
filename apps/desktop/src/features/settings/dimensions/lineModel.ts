import type { DimensionField, DimensionGuide, GuideSetView } from '@/services/dimensionGuide';
import type { ExampleLine, LineDraft } from '@/services/viewSetup';
import { specOf, sumOf } from './guideUndo';
import type { Point } from './snap';
import { PICK_MEASUREMENT, dimensionName, type LineState } from './words';

export type Ends = { a: Point; b: Point };
export type Placement = 'outside' | 'across';
export type Side = 'top' | 'bottom' | 'left' | 'right';
export type SideChoice = Side | 'beside';
export type Kind = 'single' | 'repeat' | 'sum';

/**
 * One line of a view as the Views page lists, draws and edits it (book 08E VA-D11; master_plan_settings.md §5 DR.1):
 * a confirmed line of the guide, or a draft (a drawn line with no measurement yet).
 */
export type PageLine = {
  /** `line:<id>` for a guide line, `draft:<id>` for a draft: the list's row and the Assistant's selection. */
  id: string;
  lineId: number | null;
  draft: LineDraft | null;
  /** The line's measurement (a sum line's own slot); `null`: none picked yet. */
  dimensionId: number | null;
  /** A sum line's measurements, in order. */
  members: number[];
  name: string;
  state: LineState;
  kind: Kind;
  placement: Placement;
  side: Side;
  beside: boolean;
  /** A confirmed line's rule as the guide stores it. */
  spec: Record<string, unknown> | null;
  /** Where the line lies on the example drawing (normalised); `null`: nowhere (OE (4): it is to be placed). */
  ends: Ends | null;
  /** In a set: `added` or `changed` (GS.9). */
  mark: string | null;
};

export const lineKey = (id: number) => `line:${id}`;
export const draftKey = (id: number) => `draft:${id}`;

/** LA2 (a): a line's placement; without one in the spec, a gap is Across and every other rule Outside. Outer edges and
 *  repeated parts are always Outside. */
export function placementOf(spec: Record<string, unknown>): Placement {
  if (spec.rule === 'extent' || spec.rule === 'parts') return 'outside';
  if (spec.placement === 'across' || spec.placement === 'outside') return spec.placement;
  return spec.rule === 'gap' ? 'across' : 'outside';
}

const SIDES: readonly string[] = ['top', 'bottom', 'left', 'right'];
const sideOf = (value: unknown): Side => (typeof value === 'string' && SIDES.includes(value) ? value as Side : 'bottom');
const point = (end: { x: number | null; y: number | null } | undefined): Point | null => (end && typeof end.x === 'number' && typeof end.y === 'number' ? { x: end.x, y: end.y } : null);
function endsOf(value: unknown): Ends | null {
  const ends = value as { a?: { x: number | null; y: number | null }; b?: { x: number | null; y: number | null } } | null | undefined;
  const [a, b] = [point(ends?.a), point(ends?.b)];
  return a && b ? { a, b } : null;
}

/** Whether a measurement shows a list field (its line is one per part, LC8). */
export function isList(guide: DimensionGuide, dimensionId: number | null, fields: readonly DimensionField[]): boolean {
  const key = guide.dimensions.find(dimension => dimension.id === dimensionId)?.attribute_key;
  return fields.find(field => field.key === key)?.core_type === 'decimal_list';
}

/** The names of a sum's measurements, in order. */
export function memberNames(guide: DimensionGuide, members: readonly number[], fields: readonly DimensionField[]): string[] {
  return members.map(id => {
    const dimension = guide.dimensions.find(candidate => candidate.id === id);
    return dimension ? dimensionName(dimension, fields) : 'Removed measurement';
  });
}

/** The name a line goes by: its measurement's, its sum's ("Width + Extensions"), or "Pick measurement". */
export function lineName(guide: DimensionGuide, dimensionId: number | null, members: readonly number[], fields: readonly DimensionField[]): string {
  if (members.length > 0) return memberNames(guide, members, fields).join(' + ');
  const dimension = guide.dimensions.find(candidate => candidate.id === dimensionId);
  return dimension ? dimensionName(dimension, fields) : PICK_MEASUREMENT;
}

const STATES: readonly string[] = ['proposed', 'question', 'unplaced', 'thinking'];

/**
 * The view's lines for the page: the guide's lines of the view in the guide's order, then its drafts. A confirmed
 * line lies at the ends its spec stores, else where the Mac places it on the example (`onExample`, OE), else nowhere.
 */
export function pageLines(guide: DimensionGuide, viewId: number, fields: readonly DimensionField[], onExample: readonly ExampleLine[], drafts: readonly LineDraft[],
  marks: GuideSetView['marks'] = []): PageLine[] {
  const confirmed = guide.lines.filter(line => line.view_id === viewId).map((line): PageLine => {
    const spec = specOf(line);
    const members = sumOf(line);
    return {
      id: lineKey(line.id), lineId: line.id, draft: null, dimensionId: line.dimension_id, members,
      name: lineName(guide, line.dimension_id, members, fields), state: 'confirmed',
      kind: members.length > 0 ? 'sum' : spec.rule === 'parts' || isList(guide, line.dimension_id, fields) ? 'repeat' : 'single',
      placement: placementOf(spec), side: sideOf(spec.side), beside: spec.beside === true, spec,
      ends: endsOf(spec.ends) ?? endsOf(onExample.find(placed => placed.line_id === line.id)?.ends),
      mark: marks.find(mark => mark.entity === 'line' && mark.id === line.id)?.mark ?? null,
    };
  });
  const drawn = drafts.filter(draft => draft.view_id === viewId).map((draft): PageLine => ({
    id: draftKey(draft.id), lineId: draft.line_id, draft, dimensionId: draft.dimension_id, members: draft.sum_of,
    name: lineName(guide, draft.dimension_id, draft.sum_of, fields), state: STATES.includes(draft.state) ? draft.state as LineState : 'unplaced',
    kind: draft.sum_of.length > 0 ? 'sum' : draft.kind === 'repeat' ? 'repeat' : 'single',
    placement: draft.placement === 'across' ? 'across' : 'outside', side: sideOf(draft.side), beside: draft.beside, spec: null,
    ends: endsOf({ a: draft.a, b: draft.b }), mark: null,
  }));
  return [...confirmed, ...drawn];
}
