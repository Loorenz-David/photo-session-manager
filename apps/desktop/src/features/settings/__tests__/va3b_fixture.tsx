import { fireEvent, render, screen, within } from '@testing-library/react';
import { vi } from 'vitest';
import { Assistant, AssistantProvider } from '@/components/settings-kit';
import * as guideService from '@/services/dimensionGuide';
import type { DimensionGuide, DrawnAt, DrawnAtView, GuideSetView, ShotGroup } from '@/services/dimensionGuide';
import { getSettings, type Settings } from '@/services/settings';
import { templateRulesList, type Rule } from '@/services/templateRules';
import { getTemplate, listTemplates } from '@/services/templates';
import * as setupService from '@/services/viewSetup';
import type { ExampleLine, ExampleSource, LineDraft, NewDraft, Outline, ViewExample } from '@/services/viewSetup';
import { ViewsPage } from '../dimensions/ViewsPage';

// VA3b (plan VA3b_views_by_hand): the fixture of the Views page's tests and a small pretend Mac behind the mocked
// services: Tables › Front (id 3, shot 1 "Front", example ready), measurements Width (1), Height (2), Depth (3),
// Extensions (4, a list); Front's lines Width (outer edges, bottom) and Height (outer edges, right); the eligible shop
// field Floor clearance is not in the guide. The test file mocks the service modules (`va3b_mocks.ts`).

export const TYPE = 'Tables';
export const FIELDS = [
  { key: 'width', label: 'Width', unit_names: '{}', core_type: 'dimension' },
  { key: 'height', label: 'Height', unit_names: 'null', core_type: 'decimal' },
  { key: 'depth', label: 'Depth', unit_names: 'null', core_type: 'decimal' },
  { key: 'extensions', label: 'Extensions', unit_names: 'null', core_type: 'decimal_list' },
  { key: 'floor_clearance', label: 'Floor clearance', unit_names: 'null', core_type: 'decimal' },
];
type Dimension = DimensionGuide['dimensions'][number];
type View = DimensionGuide['views'][number];
type Line = DimensionGuide['lines'][number];
export const dim = (id: number, attribute_key: string): Dimension => ({ id, attribute_key, label: null, hint: null, required: false, field_missing: false });
export const view = (id: number, name: string, container_id: number | null, detail_of: number | null = null): View => ({ id, name, container_id, detail_of });
export const line = (id: number, view_id: number, dimension_id: number, spec: Record<string, unknown>): Line => ({ id, view_id, dimension_id, spec: JSON.stringify(spec) });
export const WIDTH_SPEC = { rule: 'extent', side: 'bottom', row: 0, direction: 'straight', flip: false };
export const HEIGHT_SPEC = { rule: 'extent', side: 'right', row: 0, direction: 'straight', flip: false };
export const WIDTH_LINE = 11;
export const HEIGHT_LINE = 12;
export const guide = (partial: Partial<DimensionGuide> = {}): DimensionGuide => ({
  item_type: TYPE,
  dimensions: [dim(1, 'width'), dim(2, 'height'), dim(3, 'depth'), dim(4, 'extensions')],
  views: [view(3, 'Front', 1)],
  lines: [line(WIDTH_LINE, 3, 1, WIDTH_SPEC), line(HEIGHT_LINE, 3, 2, HEIGHT_SPEC)],
  references: [],
  ...partial,
});
const shot = (container_id: number, shoot_no: number, name: string) => ({ container_id, shoot_no, name, example_path: `/data/templates/shot-${shoot_no}.jpg` });
export const SHOTS: ShotGroup[] = [{ set_id: null, name: 'Original', shots: [shot(1, 1, 'Front'), shot(2, 2, 'Side'), shot(3, 3, 'Top')] }];
export const example = (view_id: number, container_id: number, state: 'ready' | 'generating' | 'failed' = 'ready', extra: Partial<ViewExample> = {}): ViewExample => ({
  view_id, container_id, state, drawing_sha: state === 'ready' ? 'sha' : null, source: 'style', reason: null, run_id: null, updated_at: 1,
  drawing_path: state === 'ready' ? `/data/guide/example-${view_id}-${container_id}.png` : null, ...extra,
});

/** A table's silhouette, 512 × 333: the top (rows 60–99, columns 56–455), two legs under it (rows 100–299, columns
 *  64–95 and 416–448). On the 800 × 520 stage the legs' outer edges are at x 100 and 700. */
export const OUTLINE: Outline = {
  width: 512,
  height: 333,
  rows: Array.from({ length: 333 }, (_, row): [number, number][] => (row >= 60 && row < 100 ? [[56, 455]] : row >= 100 && row < 300 ? [[64, 95], [416, 448]] : [])),
};
/** The stage the tests pretend to have (jsdom has no layout). */
export const STAGE = { width: 800, height: 520 };
const end = (x: number, y: number) => ({ x, y, words: null });
/** Where the engine places Front's two rule lines on the example (OE (2)), normalised. */
export const PLACED: Record<number, { a: { x: number; y: number; words: null }; b: { x: number; y: number; words: null } }> = {
  1: { a: end(0.125, 0.9), b: end(0.875, 0.9) },
  2: { a: end(0.875, 0.18), b: end(0.875, 0.9) },
};
export const PIECE: ExampleSource = { kind: 'piece', illustration_id: 71, sku: 'TB-104', label: 'TB-104' };
export const KEPT: ExampleSource = { kind: 'reference', illustration_id: null, sku: null, label: 'Kept drawing' };

const SUM_SLOT_BASE = 2 ** 50;

/** The pretend Mac's state; a test changes it before the page opens. */
export type World = {
  guide: DimensionGuide;
  /** The set `2 ext` (id 7) when the test has one. */
  set: GuideSetView | null;
  rules: Rule[];
  /** `view:container` → the example row (absent: none). */
  examples: Map<string, ViewExample>;
  /** A shot's free sources. */
  sources: Record<number, ExampleSource[]>;
  drafts: LineDraft[];
  /** Where the engine places a measurement's rule line on the example (by dimension id); a line without `ends` and
   *  without an entry here has no place (`origin: none`). */
  placed: typeof PLACED;
  /** AV: whether the assistant can run. The by-hand tests (VA3b) run with it off; VA4b's with it on (`ON`). */
  assistant: { available: boolean; reason: string | null };
  next: number;
};
export const ON: World['assistant'] = { available: true, reason: null };
export const OFF: World['assistant'] = { available: false, reason: 'no_research' };
export let mac: World;

export function world(partial: Partial<World> = {}): World {
  return { guide: guide(), set: null, rules: [], examples: new Map([['3:1', example(3, 1)]]), sources: {}, drafts: [], placed: PLACED, assistant: OFF, next: 100, ...partial };
}
const copy = <T,>(value: T): T => JSON.parse(JSON.stringify(value)) as T;
export const draft = (id: number, content: Partial<LineDraft> = {}): LineDraft => ({
  id, view_id: 3, set_id: null, line_id: null, dimension_id: null, sum_of: [], kind: 'single', placement: 'outside', side: 'bottom', beside: false,
  a: end(0.2, 0.5), b: end(0.6, 0.5), state: 'unplaced', sentence: null, question: null, add_field: null, part: null, reason: null, history: '[]', created_at: 1, ...content,
});
const specOf = (entry: Line) => JSON.parse(entry.spec) as Record<string, unknown>;

/** The effective guide a command edits: the Original's, or the open set's. */
function setLine(target: DimensionGuide, viewId: number, dimensionId: number, spec: Record<string, unknown>): Line {
  const found = target.lines.find(entry => entry.view_id === viewId && entry.dimension_id === dimensionId);
  if (found) { found.spec = JSON.stringify(spec); return found; }
  const added = line(mac.next++, viewId, dimensionId, spec);
  target.lines.push(added);
  return added;
}
function addSum(target: DimensionGuide, viewId: number, ids: number[]): void {
  const slot = SUM_SLOT_BASE + target.lines.filter(entry => entry.dimension_id >= SUM_SLOT_BASE).length;
  target.lines.push(line(mac.next++, viewId, slot, { rule: 'extent', side: 'bottom', row: 3, direction: 'straight', flip: false, sum_of: ids }));
}
function mark(set: GuideSetView, entity: string, id: number, value: string | null): void {
  set.marks = set.marks.filter(entry => !(entry.entity === entity && entry.id === id));
  if (value) set.marks.push({ entity, id, mark: value });
}
function linesOnExample(viewId: number, setId: number | null): ExampleLine[] {
  const shown = setId === null ? mac.guide : mac.set!.guide;
  const container = shown.views.find(entry => entry.id === viewId)?.container_id ?? 0;
  const ready = mac.examples.get(`${viewId}:${container}`)?.state === 'ready';
  return shown.lines.filter(entry => entry.view_id === viewId).map(entry => {
    const spec = specOf(entry);
    const stored = spec.ends as ExampleLine['ends'] | undefined;
    const placed = ready ? stored ?? mac.placed[entry.dimension_id] ?? null : null;
    return {
      line_id: entry.id, dimension_id: entry.dimension_id, name: FIELDS.find(field => field.key === shown.dimensions.find(d => d.id === entry.dimension_id)?.attribute_key)?.label ?? 'Sum',
      rule: String(spec.rule), kind: spec.rule === 'parts' ? 'repeat' : 'single', ends: placed, origin: !placed ? 'none' : stored ? 'stored' : 'rule',
    };
  });
}

/** Gives every mocked service the pretend Mac `state` to answer from. */
export function install(state: World = world()): World {
  // Its own copies: a command of one test never changes another test's fixture.
  mac = { ...state, guide: copy(state.guide), set: copy(state.set), drafts: copy(state.drafts), sources: copy(state.sources) };
  const answer = () => copy(mac.guide);
  const answerSet = () => copy(mac.set!);
  vi.mocked(getSettings).mockResolvedValue({
    camera: { receiver_port: 2121, passive_port_start: 50000, passive_port_end: 50009 }, document_id: null, effective_document_id: '/tmp/doc',
    default_document_id: '/tmp/doc', preview_recipe: 'PSM Preview', master_recipe: 'PSM Master', style_name: '', default_shape: '1:1',
    output_format: { long_edge: 2048, quality: 90 }, export_folder: '/tmp/export', preview_delay_s: 15, effective_preview_delay_s: 15, theme: 'light',
    sku_prefix: null, integration: null, research: {},
  } as unknown as Settings);
  vi.mocked(listTemplates).mockResolvedValue([{ id: 8, item_type: TYPE, container_count: 3 }]);
  vi.mocked(getTemplate).mockResolvedValue({ id: 8, item_type: TYPE, containers: [] });
  vi.mocked(templateRulesList).mockImplementation(async () => copy(mac.rules));
  const g = vi.mocked(guideService);
  g.dimensionGuideFields.mockResolvedValue(FIELDS);
  g.dimensionGuideGet.mockImplementation(async () => answer());
  g.dimensionGuideShots.mockResolvedValue(SHOTS);
  // DS2: no view's Drawn at is known unless the test installs it (`installDrawnAt`): older pages show no Drawn at row.
  g.dimensionGuideDrawnAt.mockResolvedValue([]);
  g.dimensionGuideSetGet.mockImplementation(async () => answerSet());
  g.dimensionGuideDimensionAdd.mockImplementation(async (_type, key) => { mac.guide.dimensions.push(dim(mac.next++, key)); return answer(); });
  g.dimensionGuideSetDimensionAdd.mockImplementation(async (_set, key) => {
    const added = dim(mac.next++, key);
    mac.set!.guide.dimensions.push(added);
    mark(mac.set!, 'dimension', added.id, 'added');
    return answerSet();
  });
  g.dimensionGuideViewAdd.mockImplementation(async (_type, name, container, detailOf) => { mac.guide.views.push(view(mac.next++, name, container, detailOf)); return answer(); });
  g.dimensionGuideViewUpdate.mockImplementation(async (id, name, container) => {
    Object.assign(mac.guide.views.find(entry => entry.id === id)!, { name, container_id: container });
    return answer();
  });
  g.dimensionGuideViewRemove.mockImplementation(async id => {
    mac.guide.views = mac.guide.views.filter(entry => entry.id !== id);
    mac.guide.lines = mac.guide.lines.filter(entry => entry.view_id !== id);
    return answer();
  });
  g.dimensionGuideViewsReorder.mockImplementation(async (_type, ids) => { mac.guide.views = ids.map(id => mac.guide.views.find(entry => entry.id === id)!); return answer(); });
  g.dimensionGuideReferenceRemove.mockImplementation(async id => { mac.guide.references = mac.guide.references.filter(entry => entry.view_id !== id); return answer(); });
  g.dimensionGuideLineSet.mockImplementation(async (viewId, dimensionId, spec) => { setLine(mac.guide, viewId, dimensionId, spec); return answer(); });
  g.dimensionGuideLineSumAdd.mockImplementation(async (viewId, ids) => { addSum(mac.guide, viewId, ids); return answer(); });
  g.dimensionGuideLineRemove.mockImplementation(async id => { mac.guide.lines = mac.guide.lines.filter(entry => entry.id !== id); return answer(); });
  g.dimensionGuideSetViewAdd.mockImplementation(async (_set, name, container, detailOf) => {
    const added = view(mac.next++, name, container, detailOf);
    mac.set!.guide.views.push(added);
    mark(mac.set!, 'view', added.id, 'added');
    return answerSet();
  });
  g.dimensionGuideSetViewUpdate.mockImplementation(async (_set, id, name, container) => {
    Object.assign(mac.set!.guide.views.find(entry => entry.id === id)!, { name, container_id: container });
    mark(mac.set!, 'view', id, 'changed');
    return answerSet();
  });
  g.dimensionGuideSetLineSet.mockImplementation(async (_set, viewId, dimensionId, spec) => {
    const written = setLine(mac.set!.guide, viewId, dimensionId, spec);
    if (!mac.set!.marks.some(entry => entry.entity === 'line' && entry.id === written.id)) mark(mac.set!, 'line', written.id, 'changed');
    return answerSet();
  });
  g.dimensionGuideSetLineSumAdd.mockImplementation(async (_set, viewId, ids) => { addSum(mac.set!.guide, viewId, ids); return answerSet(); });
  g.dimensionGuideSetLeaveOut.mockImplementation(async (_set, entity, id) => {
    const set = mac.set!;
    const own = set.marks.some(entry => entry.entity === entity && entry.id === id && entry.mark === 'added');
    const list = entity === 'line' ? 'lines' : entity === 'view' ? 'views' : 'dimensions';
    const gone = (set.guide[list] as { id: number }[]).find(entry => entry.id === id);
    (set.guide[list] as { id: number }[]) = (set.guide[list] as { id: number }[]).filter(entry => entry.id !== id);
    if (entity === 'dimension') set.guide.lines = set.guide.lines.filter(entry => entry.dimension_id !== id);
    if (gone && !own) (set.left_out[list] as { id: number }[]).push(gone);
    mark(set, entity, id, own ? null : 'left_out');
    return answerSet();
  });
  g.dimensionGuideSetRestore.mockImplementation(async (_set, entity, id) => {
    const set = mac.set!;
    const list = entity === 'line' ? 'lines' : entity === 'view' ? 'views' : 'dimensions';
    const back = (set.left_out[list] as { id: number }[]).find(entry => entry.id === id);
    (set.left_out[list] as { id: number }[]) = (set.left_out[list] as { id: number }[]).filter(entry => entry.id !== id);
    if (back) (set.guide[list] as { id: number }[]).push(back);
    if (entity === 'view' && !back) Object.assign(set.guide.views.find(entry => entry.id === id)!, copy(mac.guide.views.find(entry => entry.id === id)!));
    mark(set, entity, id, null);
    return answerSet();
  });

  const v = vi.mocked(setupService);
  v.viewExampleGet.mockImplementation(async (viewId, containerId) => copy(mac.examples.get(`${viewId}:${containerId}`) ?? null));
  v.viewExampleSources.mockImplementation(async (_type, viewId, containerId) => (mac.sources[containerId] ?? []).filter(source => viewId !== null || source.kind !== 'reference'));
  v.viewExampleMake.mockImplementation(async (viewId, containerId) => {
    mac.examples.set(`${viewId}:${containerId}`, example(viewId, containerId, 'generating'));
    return example(viewId, containerId, 'generating');
  });
  v.viewExampleUse.mockImplementation(async (viewId, containerId, source) => {
    mac.examples.set(`${viewId}:${containerId}`, example(viewId, containerId, 'ready', { source: source.kind }));
    return example(viewId, containerId, 'ready', { source: source.kind });
  });
  v.viewExampleOutline.mockResolvedValue(OUTLINE);
  v.viewLinesOnExample.mockImplementation(async (viewId, setId) => linesOnExample(viewId, setId));
  v.viewExampleRender.mockImplementation(async viewId => `/data/render/published-${viewId}.png`);
  v.viewDrafts.mockImplementation(async viewId => copy(mac.drafts.filter(entry => entry.view_id === viewId)));
  v.viewDraftAdd.mockImplementation(async (viewId, setId, content: NewDraft) => {
    const added = draft(mac.next++, { view_id: viewId, set_id: setId, line_id: content.line_id ?? null, dimension_id: content.dimension_id ?? null, sum_of: content.sum_of,
      kind: content.kind, placement: content.placement, side: content.side, a: end(content.a.x ?? 0, content.a.y ?? 0), b: end(content.b.x ?? 0, content.b.y ?? 0), part: content.part ?? null });
    mac.drafts.push(added);
    return copy(added);
  });
  v.viewDraftUpdate.mockImplementation(async (id, patch) => {
    const found = mac.drafts.find(entry => entry.id === id)!;
    for (const [key, value] of Object.entries(patch)) if (value !== undefined && value !== null) (found as Record<string, unknown>)[key] = value;
    return copy(found);
  });
  v.viewDraftRemove.mockImplementation(async id => { mac.drafts = mac.drafts.filter(entry => entry.id !== id); });
  v.viewDraftConfirm.mockImplementation(async id => {
    const found = mac.drafts.find(entry => entry.id === id)!;
    mac.drafts = mac.drafts.filter(entry => entry.id !== id);
    const target = found.set_id === null ? mac.guide : mac.set!.guide;
    const before = found.line_id === null ? undefined : target.lines.find(entry => entry.id === found.line_id);
    const spec: Record<string, unknown> = { ...(before ? specOf(before) : { rule: 'example', row: 0, direction: 'straight', flip: false }), side: found.side, placement: found.placement, ends: { a: found.a, b: found.b } };
    let written: Line;
    if (found.sum_of.length > 0) {
      written = line(mac.next++, found.view_id, SUM_SLOT_BASE + target.lines.length, { ...spec, sum_of: found.sum_of });
      target.lines.push(written);
    } else if (before && before.dimension_id !== found.dimension_id) {
      written = line(mac.next++, found.view_id, found.dimension_id!, spec);
      target.lines.splice(target.lines.indexOf(before), 1, written);
    } else written = setLine(target, found.view_id, found.dimension_id!, spec);
    if (found.set_id !== null) mark(mac.set!, 'line', written.id, 'added');
    return { guide: answer(), set_view: found.set_id === null ? null : answerSet(), line_id: written.id };
  });
  // VA4a's commands: a line asked or answered is read by the assistant (its answer comes later, by an event: a test
  // changes `mac.drafts` and invalidates the drafts); by hand is at once.
  const turn = (id: number, kind: string, text: string, state: string) => {
    const found = mac.drafts.find(entry => entry.id === id)!;
    Object.assign(found, { state, history: JSON.stringify([...(JSON.parse(found.history) as unknown[]), { kind, text, at: Date.now() }]) });
    return found;
  };
  v.viewAssistantStatus.mockImplementation(async () => copy(mac.assistant));
  v.viewSetupAsk.mockImplementation(async id => copy(Object.assign(mac.drafts.find(entry => entry.id === id)!, { state: 'thinking' })));
  v.viewSetupAnswer.mockImplementation(async (id, answer) => copy(turn(id, 'answer', answer.choice ?? answer.text ?? '', 'thinking')));
  v.viewSetupByHand.mockImplementation(async id => copy(Object.assign(turn(id, 'by_hand', '', 'unplaced'), { question: null })));
  v.viewLineMove.mockImplementation(async (viewId, setId, dimensionId, a, b) => {
    const target = setId === null ? mac.guide : mac.set!.guide;
    const found = target.lines.find(entry => entry.view_id === viewId && entry.dimension_id === dimensionId)!;
    found.spec = JSON.stringify({ ...specOf(found), ends: { a: end(a.x ?? 0, a.y ?? 0), b: end(b.x ?? 0, b.y ?? 0) } });
    return { guide: answer(), set_view: setId === null ? null : answerSet(), line_id: found.id };
  });
  return mac;
}

/** A click as the pointer makes it: Radix menus open on the press (jsdom has no PointerEvent). */
export function press(element: HTMLElement) {
  fireEvent(element, new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0 }));
  fireEvent.click(element);
}
/** The Views page of Tables alone, under the window's Assistant as `App` mounts it; waits for the view's name. */
export async function showViews(props: { viewId?: number | null; setId?: number | null; title?: string } = {}) {
  const shown = render(<AssistantProvider><ViewsPage itemType={TYPE} viewId={props.viewId === undefined ? 3 : props.viewId} setId={props.setId ?? null} /><Assistant /></AssistantProvider>);
  await screen.findByRole('button', { name: props.title ?? 'Front' });
  return shown;
}
export const status = () => screen.getAllByRole('status').map(node => node.textContent).join('');
export const undoButton = () => screen.getByRole('button', { name: 'Undo' });
export const commandZ = () => fireEvent.keyDown(document.body, { key: 'z', metaKey: true });

/** jsdom has no layout: every box answers the pretend stage (800 × 520 at the window's corner). A test calls this in
 *  `beforeEach` and mocks `dimensions/useStageSize` to `STAGE`. */
export function stubStage() {
  return vi.spyOn(Element.prototype, 'getBoundingClientRect').mockReturnValue(
    { left: 0, top: 0, x: 0, y: 0, width: STAGE.width, height: STAGE.height, right: STAGE.width, bottom: STAGE.height, toJSON: () => ({}) } as DOMRect);
}
/** The drawing's box, once the example is shown. */
export const canvas = () => screen.findByTestId('view-canvas');
/** A drag with the pointer, in the stage's display px: pressed on `target`, moved and released in the window. */
export function drag(target: Element, from: [number, number], to: [number, number], alt = false) {
  fireEvent(target, new MouseEvent('pointerdown', { bubbles: true, cancelable: true, button: 0, clientX: from[0], clientY: from[1] }));
  fireEvent(window, new MouseEvent('pointermove', { clientX: to[0], clientY: to[1], altKey: alt }));
  fireEvent(window, new MouseEvent('pointerup', { clientX: to[0], clientY: to[1], altKey: alt }));
}
/** The line list's rows, in order: "title · sub". */
export const lineRows = () => Array.from(document.querySelectorAll('.sk-views-side .sk-item-row')).map(row => `${row.querySelector('.sk-item-title')?.textContent} · ${row.querySelector('.sk-item-sub')?.textContent}`);
export const lineRow = (title: string) => Array.from(document.querySelectorAll<HTMLElement>('.sk-views-side .sk-item-row')).find(row => row.querySelector('.sk-item-title')?.textContent === title)!;
/** The list's add button, whatever it reads. */
export const addButton = () => document.querySelector('.sk-views-side .sk-item-list-header button') as HTMLElement;

/** DS2: the views whose Drawn at the open set has of its own (the others follow the Original). */
const ownDrawnAt = new Set<number>();

/**
 * DS2 (plan DS2_drawn_at_settings; book 08D §32B): the pretend Mac answers each view's Drawn at as
 * `dimension_guide_drawn_at` does: a view can be sized when its Drawn at names only measurements of the guide shown
 * (PC-3); `suggestions` is the Mac's suggestion per view id (none: both sides empty). The Original's command writes the
 * view's Drawn at; the set's writes the set's own (`null`: the Original's again). A set view's effective Drawn at is the
 * set's own, else the Original's.
 */
export function installDrawnAt(suggestions: Record<number, DrawnAt> = {}): void {
  ownDrawnAt.clear();
  const g = vi.mocked(guideService);
  const effective = (setId: number | null) => {
    if (setId === null) return mac.guide;
    for (const entry of mac.set!.guide.views) {
      if (ownDrawnAt.has(entry.id)) continue;
      const original = mac.guide.views.find(candidate => candidate.id === entry.id);
      if (original) entry.drawn_at = original.drawn_at ? copy(original.drawn_at) : undefined;
    }
    return mac.set!.guide;
  };
  g.dimensionGuideDrawnAt.mockImplementation(async (_type, setId) => {
    const shown = effective(setId);
    return shown.views.map((entry): DrawnAtView => {
      const stored = entry.drawn_at ?? null;
      const sizable = stored !== null && [...stored.horizontal, ...stored.vertical].every(key => shown.dimensions.some(d => d.attribute_key === key));
      return {
        view_id: entry.id, drawn_at: stored ? copy(stored) : null, sizable, reason: sizable ? null : stored ? 'field_not_in_guide' : 'not_confirmed',
        follows_original: setId !== null && mac.guide.views.some(candidate => candidate.id === entry.id) && !ownDrawnAt.has(entry.id),
        suggestion: copy(suggestions[entry.id] ?? { horizontal: [], vertical: [] }),
      };
    });
  });
  g.dimensionGuideViewDrawnAtSet.mockImplementation(async (viewId, drawnAt) => {
    const target = mac.guide.views.find(entry => entry.id === viewId)!;
    if (drawnAt) target.drawn_at = copy(drawnAt);
    else delete target.drawn_at;
    return copy(mac.guide);
  });
  g.dimensionGuideSetViewDrawnAtSet.mockImplementation(async (_set, viewId, drawnAt) => {
    const set = mac.set!;
    const target = set.guide.views.find(entry => entry.id === viewId)!;
    if (drawnAt) {
      ownDrawnAt.add(viewId);
      target.drawn_at = copy(drawnAt);
      if (!set.marks.some(entry => entry.entity === 'view' && entry.id === viewId)) mark(set, 'view', viewId, 'changed');
    } else {
      ownDrawnAt.delete(viewId);
      if (set.marks.some(entry => entry.entity === 'view' && entry.id === viewId && entry.mark === 'changed')) mark(set, 'view', viewId, null);
    }
    effective(set.set_id);
    return copy(set);
  });
}

/** DS2: the Drawn at row of the page, and its two sides' menus (each reads its measurements, "A + B" for a sum). */
export const drawnAtRow = () => screen.getByRole('group', { name: 'Drawn at' });
export const sideButton = (side: 'Horizontal' | 'Vertical') => within(screen.getByRole('group', { name: side })).getByRole('button');
/** Chooses in a side's menu: a measurement alone ("Height"), or one added to or taken out of the sum ("+ Extensions"). */
export async function chooseSide(side: 'Horizontal' | 'Vertical', name: string) {
  press(sideButton(side));
  fireEvent.click(await screen.findByRole('menuitemcheckbox', { name }));
}
