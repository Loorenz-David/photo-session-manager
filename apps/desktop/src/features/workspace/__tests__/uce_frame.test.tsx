import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { AttributeValue, Definition, Form, FormField } from '@/services/attributes';
import type { DrawingFrame, IllustrationCard, IllustrationsView, PlaceView } from '@/services/illustrations';
import type { Item } from '@/services/items';
import type { ResearchStatus } from '@/services/research';

vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/attributes')>()),
  getForm: vi.fn(), listDefinitions: vi.fn(), setAttributeValue: vi.fn(), clearAttribute: vi.fn(),
  acceptAllSuggestions: vi.fn(), acceptSuggestion: vi.fn(), resolveConflict: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/research')>()),
  researchStatus: vi.fn(),
  runResearch: vi.fn(),
}));
vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined), illustrationNotOnPiece: vi.fn(async () => undefined),
  illustrationShowAgain: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(), illustrationPointsSet: vi.fn(async () => undefined), illustrationPointsReset: vi.fn(async () => undefined),
  illustrationSendBack: vi.fn(async () => undefined), illustrationKeepAsGuide: vi.fn(() => new Promise(() => undefined)), illustrationTapPiece: vi.fn(async () => undefined),
  illustrationReferenceRender: vi.fn(async (viewId: number) => `/data/illustrations/render/ref-${viewId}.webp`),
  illustrationFrameGet: vi.fn(), illustrationFrameSet: vi.fn(async () => undefined), illustrationFrameClear: vi.fn(async () => undefined),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/features/sessions/reviewQueue', async importOriginal => ({
  ...(await importOriginal<typeof import('@/features/sessions/reviewQueue')>()),
  requestTexts: vi.fn(),
}));
vi.mock('@/services/events', () => ({ onResearchChanged: vi.fn(async () => () => undefined), onSessionsChanged: vi.fn(async () => () => undefined) }));
vi.mock('@/features/form/ItemTypePicker', () => ({ ItemTypePicker: () => null, useItemTypes: () => ({ types: [], failed: false }) }));
vi.mock('@/features/form/StockFields', () => ({ StockFields: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import * as illustrations from '@/services/illustrations';
import { illustrationFrameClear, illustrationFrameGet, illustrationFrameSet, illustrationPointsGet, illustrationPointsSet, illustrationsList } from '@/services/illustrations';
import { getForm } from '@/services/attributes';
import { researchStatus } from '@/services/research';
import { FormDialog } from '@/features/form/FormDialog';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { DimensionStage } from '../DimensionStage';
import type { DimensionHandlers } from '../DimensionCard';

/**
 * UCe·U2 (plan `UCe_drawing_framing.md` C8–C11; 08D §28.5): Frame in the drawing's large view (the strip's and the AI
 * review's), the framing tool on the unframed drawing layer with the photo tool's controls, Done / Cancel / Reset
 * framing, and Place points on the framed drawing.
 */

const SESSION = 7;
/** The compose stage measures 1000 × 700; the Place points surface 1000 × 1000; everything else has no box. */
beforeEach(() => {
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    const box = this.matches('.compose-stage') ? { width: 1000, height: 700 } : this.matches('.place-surface') ? { width: 1000, height: 1000 } : { width: 0, height: 0 };
    return { left: 0, top: 0, ...box, right: box.width, bottom: box.height, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
  });
  vi.mocked(illustrationFrameGet).mockResolvedValue(layer(null));
  vi.mocked(researchStatus).mockResolvedValue(status());
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  vi.restoreAllMocks();
  windowClient().clear();
});
globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;
if (!('PointerEvent' in window)) {
  class PointerEventPolyfill extends MouseEvent {
    readonly pointerId: number;
    readonly isPrimary: boolean;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.isPrimary = init.isPrimary ?? true;
    }
  }
  Object.assign(window, { PointerEvent: PointerEventPolyfill });
}

function card(state: string, extra: Partial<IllustrationCard> = {}): IllustrationCard {
  const drawn = !['drawing', 'queued', 'removed', 'failed'].includes(state);
  return {
    illustration_id: 21, view_id: 1, name: 'Front', shot: 1, detail_of: null, state, approved: false, approved_by_publish: false,
    reason: state === 'needs_check' ? 'A reason' : null, webp_path: drawn ? '/data/illustrations/ab/ab12.webp' : null, other_attempt: false,
    unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: null, style_note: null, captions: [], ...extra,
  } as IllustrationCard;
}
/** The unframed drawing layer, 400 × 200 (landscape), with `framing` stored or not. */
const layer = (framing: string | null): DrawingFrame => ({ framing, width: 400, height: 200, drawing_path: '/data/illustrations/render/layer-21.webp' });
const reload = vi.fn();
const handlers = (): DimensionHandlers => ({ sessionId: SESSION, needsApproval: true, busy: false, run: () => undefined, onRemove: () => undefined, reload, onPlace: () => undefined });
function large(c: IllustrationCard, placing = false) {
  return render(<DimensionStage card={c} index={1} total={1} photoUrl={null} handlers={handlers()} placing={placing} onPlacing={() => undefined} onClose={() => undefined} />);
}
const frameButton = () => screen.queryByRole('button', { name: 'Frame' });
/** The other illustration commands (writes) the tool must not send. */
const WRITES = ['illustrationApprove', 'illustrationUnapprove', 'illustrationRemove', 'illustrationRedraw', 'illustrationDraw', 'illustrationUseOther', 'illustrationPointsSet', 'illustrationPointsReset', 'illustrationSendBack', 'illustrationTapPiece', 'illustrationNotOnPiece', 'illustrationShowAgain'] as const;
const noOtherWrite = () => { for (const name of WRITES) expect(vi.mocked(illustrations[name]), name).not.toHaveBeenCalled(); };

async function openTool() {
  fireEvent.click(frameButton()!);
  await screen.findByRole('button', { name: 'Rotate and flip' });
  return screen.getByRole('group', { name: 'Frame' });
}
const pointer = (type: string, x: number, y: number, target: Element) =>
  fireEvent(target, new PointerEvent(type, { pointerId: 1, isPrimary: true, button: 0, clientX: x, clientY: y, bubbles: true, cancelable: true }));
const handle = (name: string) => document.querySelector<SVGElement>(`.compose-handle[data-handle="${name}"]`)!;
const centreOf = (element: SVGElement) => ({ x: Number(element.getAttribute('x')) + Number(element.getAttribute('width')) / 2, y: Number(element.getAttribute('y')) + Number(element.getAttribute('height')) / 2 });

it('uce_c8_frame_shows_on_a_drawing_that_can_be_framed_and_opens_the_photo_tool_on_the_drawing_layer', async () => {
  large(card('drawing'));
  expect(frameButton()).toBeNull();
  cleanup();
  large(card('failed'));
  expect(frameButton()).toBeNull();
  cleanup();

  large(card('to_check'));
  expect(frameButton()).toBeInTheDocument();
  const tool = await openTool();
  expect(illustrationFrameGet).toHaveBeenCalledWith(21);
  // The photo tool's controls: Shape, Rotate and flip, straighten; no Normal | Split (a drawing is framed whole).
  expect(within(tool).getByLabelText('Shape')).toBeInTheDocument();
  expect(within(tool).getByRole('button', { name: 'Rotate and flip' })).toBeInTheDocument();
  expect(within(tool).getByRole('slider', { name: 'Straighten' })).toBeInTheDocument();
  expect(within(tool).queryByRole('group', { name: 'Kind' })).toBeNull();
  expect(document.querySelectorAll('.compose-handle')).toHaveLength(8);
  // Over the drawing layer alone (no lines): the unframed layer, not the drawing with its lines.
  const shown = within(tool).getByRole('img', { name: 'Front drawing to frame' });
  expect(shown).toHaveAttribute('src', 'asset:///data/illustrations/render/layer-21.webp');
  expect(screen.queryByAltText('Front drawing, large')).toBeNull();
  expect(document.querySelector('.place-lines')).toBeNull();
});

it('uce_c9a_turn_crop_and_done_sends_one_framing', async () => {
  large(card('to_check'));
  const tool = await openTool();
  await act(async () => {
    fireEvent.pointerDown(within(tool).getByRole('button', { name: 'Rotate and flip' }), { button: 0, ctrlKey: false, pointerType: 'mouse' });
    fireEvent.click(within(tool).getByRole('button', { name: 'Rotate and flip' }));
  });
  await act(async () => fireEvent.click(screen.getByRole('menuitem', { name: 'Rotate 90° right' })));
  const left = centreOf(handle('w'));
  const stage = document.querySelector('.compose-stage')!;
  pointer('pointerdown', left.x, left.y, handle('w'));
  pointer('pointermove', left.x + 40, left.y, stage);
  await act(async () => { pointer('pointerup', left.x + 40, left.y, stage); });
  expect(illustrationFrameSet).not.toHaveBeenCalled();

  await act(async () => fireEvent.click(within(tool).getByRole('button', { name: 'Done' })));
  await waitFor(() => expect(screen.queryByRole('group', { name: 'Frame' })).toBeNull());
  expect(illustrationFrameSet).toHaveBeenCalledTimes(1);
  const [id, json] = vi.mocked(illustrationFrameSet).mock.calls[0];
  const sent = JSON.parse(json) as { kind: string; quarter_turns: number; straighten: number; rect: { x: number } };
  expect(id).toBe(21);
  expect(sent.kind).toBe('normal');
  expect(sent.quarter_turns).toBe(1);
  expect(sent.straighten).toBe(0);
  expect(sent.rect.x).toBeGreaterThan(0);
  expect(illustrationFrameClear).not.toHaveBeenCalled();
  noOtherWrite();
  // The large view shows the drawing again, read from the list (the card reloads).
  expect(reload).toHaveBeenCalled();
  expect(screen.getByAltText('Front drawing, large')).toBeInTheDocument();
});

it('uce_c9b_cancel_sends_nothing_and_the_drawing_shows_as_before', async () => {
  large(card('needs_check'));
  const tool = await openTool();
  await act(async () => {
    fireEvent.pointerDown(within(tool).getByRole('button', { name: 'Rotate and flip' }), { button: 0, ctrlKey: false, pointerType: 'mouse' });
    fireEvent.click(within(tool).getByRole('button', { name: 'Rotate and flip' }));
  });
  await act(async () => fireEvent.click(screen.getByRole('menuitem', { name: 'Flip horizontal' })));
  fireEvent.click(within(tool).getByRole('button', { name: 'Cancel' }));
  await waitFor(() => expect(screen.queryByRole('group', { name: 'Frame' })).toBeNull());
  expect(illustrationFrameSet).not.toHaveBeenCalled();
  expect(illustrationFrameClear).not.toHaveBeenCalled();
  noOtherWrite();
  expect(screen.getByAltText('Front drawing, large')).toHaveAttribute('src', 'asset:///data/illustrations/ab/ab12.webp');
  expect(frameButton()).toBeInTheDocument();
});

it('uce_c9c_reset_framing_clears_a_stored_framing_once_and_closes', async () => {
  const stored = { kind: 'normal', shape: 'free', orientation: 'named', quarter_turns: 1, flip: 'none', straighten: 2, rect: { x: 0.1, y: 0.1, w: 0.8, h: 0.8 } };
  vi.mocked(illustrationFrameGet).mockResolvedValue(layer(JSON.stringify(stored)));
  large(card('to_check'));
  const tool = await openTool();
  // The tool opens on the stored framing.
  expect(within(tool).getByRole('slider', { name: 'Straighten' })).toHaveValue('2');
  await act(async () => fireEvent.click(within(tool).getByRole('button', { name: 'Reset framing' })));
  await waitFor(() => expect(screen.queryByRole('group', { name: 'Frame' })).toBeNull());
  expect(illustrationFrameClear).toHaveBeenCalledTimes(1);
  expect(illustrationFrameClear).toHaveBeenCalledWith(21);
  expect(illustrationFrameSet).not.toHaveBeenCalled();
  noOtherWrite();
});

it('uce_c10_place_points_shows_the_framed_layer_and_sends_framed_fractions', async () => {
  const framed: PlaceView = {
    drawing_path: '/data/illustrations/render/framed-21.webp', width: 200, height: 400,
    lines: [{ line_id: 5, name: 'Seat height', side: 'right', direction: 'straight', a: null, b: null, origin: null, part: null }],
  } as PlaceView;
  vi.mocked(illustrationPointsGet).mockResolvedValue(framed);
  large(card('needs_points', { unplaced: ['Seat height'] }), true);
  const group = await screen.findByRole('group', { name: 'Place points' });
  const image = await within(group).findByRole('img', { name: 'Front drawing' });
  expect(image).toHaveAttribute('src', 'asset:///data/illustrations/render/framed-21.webp');
  // The 200 × 400 layer whole inside the 1000 × 1000 surface: 500 wide, 1000 high, 250 from the left.
  const frame = group.querySelector('.place-frame') as HTMLElement;
  expect([frame.style.left, frame.style.top, frame.style.width, frame.style.height].map(parseFloat)).toEqual([250, 0, 500, 1000]);
  const surface = group.querySelector('.place-surface')!;
  fireEvent.click(surface, { clientX: 500, clientY: 250 });
  fireEvent.click(surface, { clientX: 500, clientY: 750 });
  fireEvent.click(within(group).getByRole('button', { name: 'Done' }));
  await waitFor(() => expect(illustrationPointsSet).toHaveBeenCalledWith(21, 5, { x: 0.5, y: 0.25 }, { x: 0.5, y: 0.75 }));
});

// C11: the AI review's Drawings section (UCd) opens the same large view inside the form's media column.
const ITEM: Item = { id: 3, sku: 'VF-0042', folder_key: 'VF-0042', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };
function def(key: string, label: string): Definition {
  return { integration: 'shopify', key, label, core_type: 'text', choices: [], validations: '{}', group: 'details', description: null, writable: true };
}
function ai(key: string, value: string): AttributeValue {
  return { item_id: ITEM.id, key, value: JSON.stringify(value), valid: true, provenance: 'ai', ai_confidence: 'high', ai_status: 'suggested', ai_reason: null, ai_sources: null, ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true };
}
function form(): Form {
  const fields: FormField[] = [{ definition: def('designer', 'Designer'), value: ai('designer', 'Hans J. Wegner'), is_default: false, is_severity: false, selected: null, default: null, saved: [] }];
  const g = (group: Definition['group'], list: FormField[]) => ({ group, fields: list, filled: list.filter(f => f.value).length, total: list.length });
  return { item_id: ITEM.id, item_type_from_integration: false, groups: [g('details', fields), g('condition', []), g('product', [])] };
}
function status(): ResearchStatus {
  return { reason: null, run: { id: 1, cost_micro_usd: 0, state: 'finished', trigger: 'arranged', stage_reached: null, error: null }, steps: [], fields_filled: 0, to_review: 0, can_run: true, wait_ends_at: null, queue: null };
}

it('uce_c11_the_ai_reviews_large_view_offers_frame_and_opens_the_tool_in_the_form', async () => {
  const drawings: IllustrationsView = { needs_approval: false, item_type: 'Chair', cards: [card('needs_check', { name: 'A' })] };
  windowClient().setQueryData(qk.drawings(SESSION), drawings);
  vi.mocked(illustrationsList).mockResolvedValue(drawings);
  vi.mocked(getForm).mockResolvedValue(form());
  render(<FormDialog open onOpenChange={() => undefined} item={ITEM} photos={[]} sessionId={SESSION} onItemChanged={() => undefined} field={null} />);
  fireEvent.click(await screen.findByRole('tab', { name: /AI review/ }));
  const section = await screen.findByRole('region', { name: 'Drawings' });
  fireEvent.click(within(section).getByRole('button', { name: 'Open A' }));
  const stage = await screen.findByRole('dialog', { name: 'A drawing' });
  fireEvent.click(within(stage).getByRole('button', { name: 'Frame' }));
  await within(stage).findByRole('button', { name: 'Rotate and flip' });
  const tool = within(stage).getByRole('group', { name: 'Frame' });
  const container = document.querySelector('[data-drawings-stage]')!;
  expect(container).toContainElement(tool);
  expect(screen.getByRole('dialog', { name: /Chair/ })).toContainElement(tool);
});
