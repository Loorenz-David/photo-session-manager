/**
 * CR22·U2 — the remaining session actions on the session's lane (`plans/CR22_instant_everywhere.md` rows CR22·C4–C9;
 * `master_plan_corrections.md` §5 IA1, IA2, IA5, IA6, IA12; book 11 "Instant actions, one standard" decision 3).
 * `WorkspacePage` on a templated session (CR21's fixture: shots Front, Back, Side with Front and Back filled; one extra;
 * two Condition photos; every photo framed on a 2560 × 1707 preview frame, Back's photo split, Front's 4:5), its
 * services mocked at the boundary the window crosses. A small fake Mac answers the reads from its own state, which
 * changes only when a test lets a command answer, so what is checked "at once" is the window's own prediction.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { Composition, CompositionValues, Rect } from '@/services/compositions';
import type { WorkspaceEvent } from '@/services/events';
import type { Photo, SessionView } from '@/services/photos';
import type { TemplateView } from '@/services/templates';

const delivered = vi.hoisted(() => ({
  workspace: [] as ((event: WorkspaceEvent) => void)[],
  revisions: [] as ((event: { session_id: number; rev: number }) => void)[],
}));

vi.mock('@/services/photos', () => ({
  getSessionView: vi.fn(),
  classifyPhoto: vi.fn(),
  reorderPhoto: vi.fn(),
  deletePhoto: vi.fn(),
  movePhotos: vi.fn(),
  copyPhotos: vi.fn(),
  importPhotos: vi.fn(),
  assignUnassigned: vi.fn(),
  pickImportFiles: vi.fn(),
}));
vi.mock('@/services/templates', () => ({ getTemplateView: vi.fn(), templateDrop: vi.fn(), templateBack: vi.fn(), templateShiftBack: vi.fn() }));
vi.mock('@/services/compositions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/compositions')>()),
  setComposition: vi.fn(),
  applyComposition: vi.fn(),
  resetComposition: vi.fn(),
}));
vi.mock('@/services/remote', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/remote')>()),
  getRemote: vi.fn(async () => null),
  refreshRemote: vi.fn(),
  bringBack: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/events', () => ({
  onSessionRev: vi.fn(async (handler: (event: { session_id: number; rev: number }) => void) => { delivered.revisions.push(handler); return () => undefined; }),
  onWorkspaceEvents: vi.fn(async (handler: (event: WorkspaceEvent) => void) => { delivered.workspace.push(handler); return () => undefined; }),
  onPictureReady: vi.fn(async () => () => undefined),
  onBringBack: vi.fn(async () => () => undefined),
  onPhotoAdded: vi.fn(async () => () => undefined),
  onFileDrop: vi.fn(async () => () => undefined),
  onSessionsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/history', () => ({
  historyGet: vi.fn(async () => ({ undo: null, redo: null })),
  historyUndo: vi.fn(),
  historyRedo: vi.fn(),
  editMenuSet: vi.fn(async () => undefined),
  onHistoryChanged: vi.fn(async () => () => undefined),
  onEditMenu: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/previews', () => ({ setPreviewFocus: vi.fn() }));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(async () => []), searchItemsShop: vi.fn(async () => []), adoptItem: vi.fn() }));
vi.mock('@/features/form/FormDialog', () => ({ FormDialog: () => null }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { success: vi.fn(), error: vi.fn(), dismiss: vi.fn() }) }));

import { toast } from 'sonner';
import { WorkspacePage } from '@/features/workspace/WorkspacePage';
import { applyComposition, setComposition } from '@/services/compositions';
import { classifyPhoto, copyPhotos, getSessionView, movePhotos, reorderPhoto } from '@/services/photos';
import { listSessions, ServiceError } from '@/services/sessions';
import { getTemplateView, templateDrop } from '@/services/templates';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;
if (!('PointerEvent' in window)) {
  class PointerEventPolyfill extends MouseEvent {
    readonly pointerId: number;
    readonly isPrimary: boolean;
    readonly pointerType: string;
    constructor(type: string, init: PointerEventInit = {}) {
      super(type, init);
      this.pointerId = init.pointerId ?? 1;
      this.isPrimary = init.isPrimary ?? true;
      this.pointerType = init.pointerType ?? 'mouse';
    }
  }
  Object.assign(window, { PointerEvent: PointerEventPolyfill });
}

const SESSION = 5;
/** The other session (B) of the move and copy rows. */
const OTHER = 9;
const CONTAINERS = [1, 2, 3].map(n => ({
  id: 100 + n, final_no: n, shoot_no: n, example_file: null, example_path: null,
  presets: { split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: ['Front', 'Back', 'Side'][n - 1], description: null,
}));
const FRONT_PHOTO = 1;
const BACK_PHOTO = 2;
const EXTRA = 3;
const CONDITION_1 = 4;
const CONDITION_2 = 5;

/** The 2560 × 1707 preview frame, its default square, its split default (P33) and a 4:5 framing (full height). */
const FRAME = { w: 2560, h: 1707 };
const SQUARE: Rect = { x: 0.16660156250000002, y: 0, w: 0.666796875, h: 1 };
const SPLIT_W_PX = Math.sqrt(1707 * 1707 * 2);
const SPLIT: Rect = { x: 0.5 - SPLIT_W_PX / 2560 / 2, y: 0.5 - SPLIT_W_PX / 2 / 1707 / 2, w: SPLIT_W_PX / 2560, h: SPLIT_W_PX / 2 / 1707 };
const PORTRAIT: Rect = { x: (1 - (1707 * 0.8) / 2560) / 2, y: 0, w: (1707 * 0.8) / 2560, h: 1 };

function composition(photoId: number, over: Partial<Composition> = {}): Composition {
  return { photo_id: photoId, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: SQUARE, frame: FRAME, frame_source: 'preview', origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0, ...over };
}
const STORED_FRAMINGS: Record<number, Composition> = {
  [FRONT_PHOTO]: composition(FRONT_PHOTO, { shape: '4:5', rect: PORTRAIT, origin: 'user', revision: 1 }),
  [BACK_PHOTO]: composition(BACK_PHOTO, { kind: 'split', rect: SPLIT, origin: 'user', revision: 1 }),
};

type Spec = { shots: (number | null)[]; extras: number[]; condition: number[]; next: number | null };
const START: Spec = { shots: [FRONT_PHOTO, BACK_PHOTO, null], extras: [EXTRA], condition: [CONDITION_1, CONDITION_2], next: 3 };

/** The fake Mac: its arrangement, its stored framings and its revision. */
const mac = { spec: START, framings: { ...STORED_FRAMINGS } as Record<number, Composition>, rev: 10 };

function photo(id: number, classification: Photo['classification'], position: number | null): Photo {
  return {
    id, session_id: SESSION, classification, position, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: `/previews/${id}/thumb-1.jpg`,
    composition: mac.framings[id] ?? composition(id),
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}

function sessionViewOf(spec: Spec, rev: number): SessionView {
  const main = [...spec.shots.filter((id): id is number => id !== null), ...spec.extras];
  return {
    rev,
    session: { id: SESSION, item_id: 7, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, photo_count: main.length + spec.condition.length, unreviewed_count: 0, main_count: main.length, condition_count: spec.condition.length, publish: null, changes: null },
    item: { id: 7, sku: 'CR22-S', folder_key: 'CR22-S', barcode: null, item_type: 'Chair', title: 'Chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 },
    photos: [...main.map((id, index) => photo(id, 'main', index + 1)), ...spec.condition.map((id, index) => photo(id, 'condition', index + 1))],
  } as unknown as SessionView;
}

function templateViewOf(spec: Spec, rev: number): TemplateView {
  const slotted = spec.shots.flatMap((id, index) => (id === null ? [] : [{ photo_id: id, slot: index + 1, by_hand: false, differs: false }]));
  const rest = [...spec.extras, ...spec.condition].map(photo_id => ({ photo_id, slot: null, by_hand: false, differs: false }));
  return { rev, templated: true, template_id: 8, containers: CONTAINERS, photos: [...slotted, ...rest], differs: 0, can_shift_back: false, next_shot: spec.next, rule_name: null, item_type: 'Chair', incoming: [] };
}

function macStep(next: Spec) {
  mac.spec = next;
  mac.rev += 1;
}
function macReorder(id: number, position: number): Spec {
  const spec = structuredClone(mac.spec);
  const group = spec.condition.includes(id) ? spec.condition : spec.extras;
  group.splice(group.indexOf(id), 1);
  group.splice(position - 1, 0, id);
  return spec;
}
function macRemove(id: number): Spec {
  const spec = structuredClone(mac.spec);
  const shot = spec.shots.indexOf(id);
  if (shot >= 0) spec.shots[shot] = null;
  spec.extras = spec.extras.filter(other => other !== id);
  spec.condition = spec.condition.filter(other => other !== id);
  return spec;
}
/** The recorded `template_drop_swap` (CR22·U1): the extra onto filled Back is a retake; the occupant is denied. */
function macDrop(id: number, container: number): Spec {
  const spec = macRemove(id);
  const occupant = spec.shots[container - 1];
  if (occupant !== null) spec.extras = spec.extras.filter(other => other !== occupant);
  spec.shots[container - 1] = id;
  return spec;
}

const sent: { command: string; args: unknown[]; answer: () => void; refuse: (error: unknown) => void }[] = [];

function record(command: string, args: unknown[], act: () => unknown): Promise<unknown> {
  let deferred!: { resolve: (value: unknown) => void; reject: (error: unknown) => void };
  const promise = new Promise((resolve, reject) => { deferred = { resolve, reject }; });
  sent.push({ command, args, answer: () => deferred.resolve(act()), refuse: (error: unknown) => deferred.reject(error) });
  return promise;
}
const reviewed = () => ({ sessions: [], active_photo_id: null, rev: mac.rev });

function sessionRow(id: number, title: string): SessionRowResponse_Serialize {
  return {
    id, sku: `SKU-${id}`, item_type: '', title, main_count: 1, condition_count: 0, unreviewed_count: 0, status: 'in_progress',
    label: { kind: 'in_progress', value: 0 }, progress: null, last_activity_at: 0, created_at: 0, cover_preview_path: null, cover_pending: false,
    arranged: false, publish: null, changes: null,
  };
}

let layoutSpy: MockInstance | null = null;
/** Lays out elements for dnd-kit and the compose stage (1000 × 700), which measure with getBoundingClientRect. */
function layout(rects: Record<string, [number, number]>, size: [number, number] = [100, 75]) {
  layoutSpy?.mockRestore();
  layoutSpy = vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    if (this.matches('.compose-stage')) return { left: 0, top: 0, width: 1000, height: 700, right: 1000, bottom: 700, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
    for (const [selector, [left, top]] of Object.entries(rects)) {
      if (this.matches(selector)) {
        const [width, height] = size;
        return { left, top, width, height, right: left + width, bottom: top + height, x: left, y: top, toJSON: () => ({}) } as DOMRect;
      }
    }
    return { left: 0, top: 0, width: 0, height: 0, right: 0, bottom: 0, x: 0, y: 0, toJSON: () => ({}) } as DOMRect;
  });
}

beforeEach(() => {
  delivered.workspace.length = 0;
  sent.length = 0;
  Object.assign(mac, { spec: START, framings: { ...STORED_FRAMINGS }, rev: 10 });
  window.location.hash = `#/session/${SESSION}`;
  window.localStorage.setItem('compose.hintShown', '1');
  vi.mocked(getSessionView).mockImplementation(async () => sessionViewOf(mac.spec, mac.rev));
  vi.mocked(getTemplateView).mockImplementation(async () => templateViewOf(mac.spec, mac.rev));
  vi.mocked(listSessions).mockResolvedValue({ groups: [{ label: 'Today', rows: [sessionRow(OTHER, 'Walnut desk')] }], counts: { open: 1, published: 0, all: 1 }, unassigned_count: 0 });
  vi.mocked(classifyPhoto).mockImplementation((id, to, requestId) => record('classify', [id, to, requestId], () => {
    const spec = macRemove(id);
    (to === 'main' ? spec.extras : spec.condition).push(id);
    macStep(spec);
    return reviewed();
  }) as never);
  vi.mocked(reorderPhoto).mockImplementation((id, position, requestId) => record('reorder', [id, position, requestId], () => {
    macStep(macReorder(id, position));
    return reviewed();
  }) as never);
  vi.mocked(movePhotos).mockImplementation((ids, target, requestId) => record('move', [ids, target, requestId], () => {
    ids.forEach(id => macStep(macRemove(id)));
    return reviewed();
  }) as never);
  vi.mocked(copyPhotos).mockImplementation((ids, target, requestId) => record('copy', [ids, target, requestId], reviewed) as never);
  vi.mocked(templateDrop).mockImplementation((id, container, requestId) => record('template_drop', [id, container, requestId], () => {
    macStep(macDrop(id, container));
    return reviewed();
  }) as never);
  vi.mocked(setComposition).mockImplementation((id, values, requestId) => record('frame', [id, values, requestId], () => {
    const stored = composition(id, { ...values, origin: 'user', revision: (mac.framings[id]?.revision ?? 0) + 1 });
    mac.framings[id] = stored;
    return stored;
  }) as never);
  vi.mocked(applyComposition).mockImplementation((items, requestId) => record('apply', [items, requestId], () => {
    items.forEach(item => { mac.framings[item.photo_id] = composition(item.photo_id, { ...item.values, origin: 'user', revision: (mac.framings[item.photo_id]?.revision ?? 0) + 1 }); });
    return { applied: items.map(item => item.photo_id), refused: [], rev: mac.rev };
  }) as never);
});
afterEach(() => {
  cleanup();
  layoutSpy?.mockRestore();
  layoutSpy = null;
  vi.clearAllMocks();
});

function Open() {
  return <WorkspacePage sessionId={SESSION} assignOpen={false} onAssignOpenChange={() => undefined} navigate={() => undefined} />;
}

const ids = (region: string) => [...screen.getByRole('region', { name: region }).querySelectorAll('[data-photo-id]')].map(tile => Number(tile.getAttribute('data-photo-id')));
const conditionOrder = () => ids('Condition');
const panelTile = (id: number) => document.querySelector(`.photo-panel [data-photo-id="${id}"]`)!;
/** The Main grid's cells in order: a photo's id, or `empty:<final>` for an empty container (Front, Back, Side, then the extras). */
const cells = () => [...document.querySelectorAll('.container-grid [data-photo-id], .container-grid .container-placeholder')]
  .map(cell => (cell.hasAttribute('data-photo-id') ? Number(cell.getAttribute('data-photo-id')) : `empty:${cell.getAttribute('data-container')}`));
function activeTile(): number | null {
  const tile = document.querySelector('.photo-panel [aria-current="true"]');
  return tile ? Number(tile.getAttribute('data-photo-id')) : null;
}
const press = (key: string, extra: Partial<KeyboardEventInit> = {}) => act(() => { fireEvent.keyDown(window, { key, ...extra }); });
const REQUEST = /^([a-z0-9]{8})-(\d+)$/;

/** What a tile draws of its framing: the composed box's aspect ratio and the frame's placement in it. */
function framingOf(id: number, scope: string) {
  const tile = document.querySelector(`${scope} [data-photo-id="${id}"]`)!;
  const box = tile.querySelector<HTMLElement>('.tile-composed');
  const frame = tile.querySelector<HTMLElement>('.composed-frame');
  return { ratio: box?.style.aspectRatio, left: frame?.style.left, top: frame?.style.top, width: frame?.style.width, height: frame?.style.height };
}
const stripFraming = (id: number) => framingOf(id, '.folded-strip');
const panelFraming = (id: number) => framingOf(id, '.photo-panel');

async function openAt(photoId: number) {
  render(<Open />);
  await waitFor(() => expect(document.querySelectorAll('.photo-panel [data-photo-id]').length).toBe(5));
  await waitFor(() => expect(document.querySelector('[data-container]')).not.toBeNull());
  fireEvent.click(panelTile(photoId));
  await waitFor(() => expect(activeTile()).toBe(photoId));
}

/** Drags with the pointer from the centre of `from` to `to` and releases (dnd-kit's pointer sensor). */
async function drag(from: Element, to: [number, number]) {
  const start = from.getBoundingClientRect();
  const x = start.left + start.width / 2;
  const y = start.top + start.height / 2;
  fireEvent.pointerDown(from, { button: 0, isPrimary: true, clientX: x, clientY: y });
  await act(async () => { fireEvent.pointerMove(document, { clientX: x + 10, clientY: y + 10 }); });
  await act(async () => { fireEvent.pointerMove(document, { clientX: to[0], clientY: to[1] }); });
  await act(async () => { fireEvent.pointerUp(document, { clientX: to[0], clientY: to[1] }); });
  // dnd-kit swallows the click that follows a drag for a short while; let that pass.
  await act(() => new Promise(resolve => setTimeout(resolve, 80)));
}

/** Opens Compose (R) on the active photo; animation frames are flushed by hand (`flush`). */
async function compose() {
  const frames: FrameRequestCallback[] = [];
  vi.spyOn(window, 'requestAnimationFrame').mockImplementation(callback => { frames.push(callback); return frames.length; });
  vi.spyOn(window, 'cancelAnimationFrame').mockImplementation(() => undefined);
  fireEvent.keyDown(window, { key: 'r' });
  await waitFor(() => expect(document.querySelector('.compose-stage')).not.toBeNull());
  return () => act(() => { frames.splice(0).forEach(callback => callback(0)); });
}
/** A crop move on the stage: a +50 px pan, released inside an async act. */
async function pan(flush: () => void) {
  const stage = document.querySelector('.compose-stage')!;
  const at = (type: string, x: number) => fireEvent(stage, new PointerEvent(type, { pointerId: 1, isPrimary: true, button: 0, clientX: x, clientY: 350, bubbles: true, cancelable: true }));
  at('pointerdown', 500);
  at('pointermove', 550);
  flush();
  await act(async () => { at('pointerup', 550); });
}

describe('CR22·C4 reorder shows at once', () => {
  it('cr22_c4a_reorder_in_condition_shows_at_once', async () => {
    await openAt(CONDITION_2);
    layout({ '.photo-panel [data-photo-id="5"]': [0, 300], '.photo-panel [data-photo-id="4"]': [400, 300] });
    await drag(panelTile(CONDITION_2), [450, 337]);
    expect(conditionOrder()).toEqual([CONDITION_2, CONDITION_1]);
    expect(reorderPhoto).toHaveBeenCalledExactlyOnceWith(CONDITION_2, 1, expect.stringMatching(REQUEST));
  });

  it('cr22_c4b_a_refused_reorder_puts_the_stored_order_back', async () => {
    await openAt(CONDITION_2);
    layout({ '.photo-panel [data-photo-id="5"]': [0, 300], '.photo-panel [data-photo-id="4"]': [400, 300] });
    await drag(panelTile(CONDITION_2), [450, 337]);
    expect(conditionOrder()).toEqual([CONDITION_2, CONDITION_1]);
    await act(async () => { sent[0].refuse(new ServiceError({ code: 'invalid_value', message: 'photo has no ordered group', data: {} })); });
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2]);
    expect(toast.error).toHaveBeenCalledWith('photo has no ordered group');
  });
});

describe('CR22·C5 move to another session shows at once', () => {
  async function dropOnOther() {
    await openAt(BACK_PHOTO);
    fireEvent.click(screen.getAllByRole('button', { name: 'Sessions' })[0]);
    await waitFor(() => expect(document.querySelector(`[data-session-id="${OTHER}"]`)).not.toBeNull());
    layout({ '.photo-panel [data-photo-id="2"]': [0, 0], [`[data-session-id="${OTHER}"]`]: [400, 0] }, [100, 40]);
    await drag(panelTile(BACK_PHOTO), [450, 20]);
  }

  it('cr22_c5a_the_moved_photo_leaves_and_the_next_is_active', async () => {
    await dropOnOther();
    expect(cells()).toEqual([FRONT_PHOTO, 'empty:2', 'empty:3', EXTRA]);
    // The workspace's rule after a move (unchanged): the first photo shown becomes active.
    expect(activeTile()).toBe(FRONT_PHOTO);
    expect(movePhotos).toHaveBeenCalledExactlyOnceWith([BACK_PHOTO], OTHER, expect.stringMatching(REQUEST));
  });

  it('cr22_c5b_a_refused_move_puts_the_photo_back', async () => {
    await dropOnOther();
    expect(cells()).toEqual([FRONT_PHOTO, 'empty:2', 'empty:3', EXTRA]);
    await act(async () => { sent[0].refuse(new ServiceError({ code: 'target_published', message: 'target session is published', data: {} })); });
    await waitFor(() => expect(cells()).toEqual([FRONT_PHOTO, BACK_PHOTO, 'empty:3', EXTRA]));
    expect(toast.error).toHaveBeenCalledWith('Published sessions cannot receive photos.');
  });
});

describe('CR22·C6 copy, then a classify, on one lane', () => {
  it('cr22_c6a_the_classify_shows_at_once_and_goes_after_the_copy', async () => {
    await openAt(BACK_PHOTO);
    fireEvent.pointerDown(screen.getByRole('button', { name: 'Photo actions' }), { button: 0, ctrlKey: false });
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Copy to session…' }));
    const dialog = await screen.findByRole('dialog', { name: 'Copy to session' });
    fireEvent.click(await within(dialog).findByText('Walnut desk'));
    await waitFor(() => expect(copyPhotos).toHaveBeenCalledExactlyOnceWith([BACK_PHOTO], OTHER, expect.stringMatching(REQUEST)));
    await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Copy to session' })).toBeNull());
    press('c');
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2, BACK_PHOTO]);
    expect(classifyPhoto).not.toHaveBeenCalled();
    await act(async () => { sent[0].answer(); });
    await waitFor(() => expect(classifyPhoto).toHaveBeenCalledExactlyOnceWith(BACK_PHOTO, 'condition', expect.stringMatching(REQUEST)));
    expect(sent.map(entry => entry.command)).toEqual(['copy', 'classify']);
  });
});

describe('CR22·C7 a template drop shows at once', () => {
  it('cr22_c7a_the_extra_dropped_on_back_takes_its_place', async () => {
    await openAt(EXTRA);
    expect(cells()).toEqual([FRONT_PHOTO, BACK_PHOTO, 'empty:3', EXTRA]);
    layout({ '.photo-panel [data-photo-id="3"]': [0, 300], '.photo-panel [data-photo-id="2"]': [400, 0] });
    await drag(panelTile(EXTRA), [450, 37]);
    // The recorded `template_drop_swap` after: the extra is Back's photo, Back's old photo has left (a retake).
    expect(cells()).toEqual([FRONT_PHOTO, EXTRA, 'empty:3']);
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2]);
    expect(templateDrop).toHaveBeenCalledExactlyOnceWith(EXTRA, 2, expect.stringMatching(REQUEST));
  });
});

describe('CR22·C8 framings on the lane', () => {
  it('cr22_c8a_normal_on_backs_split_photo_shows_at_once', async () => {
    await openAt(BACK_PHOTO);
    layout({});
    await compose();
    const split = stripFraming(BACK_PHOTO);
    expect(document.querySelector('.compose-frame')!.getAttribute('data-kind')).toBe('split');
    await act(async () => { fireEvent.click(screen.getByRole('button', { name: 'Normal' })); });
    expect(document.querySelector('.compose-frame')!.getAttribute('data-kind')).toBe('normal');
    const normal = stripFraming(BACK_PHOTO);
    expect(normal).not.toEqual(split);
    expect(normal.ratio).toBe('1707 / 1707');
    expect(setComposition).toHaveBeenCalledOnce();
    expect(vi.mocked(setComposition).mock.calls[0][1]).toMatchObject({ kind: 'normal' });
  });

  it('cr22_c8b_a_newer_save_replaces_the_unsent_one', async () => {
    await openAt(EXTRA);
    layout({});
    const flush = await compose();
    await pan(flush);
    await pan(flush);
    const second = stripFraming(EXTRA);
    await pan(flush);
    const third = stripFraming(EXTRA);
    expect(third).not.toEqual(second);
    expect(sent.map(entry => entry.command)).toEqual(['frame']);
    const thirdValues = () => vi.mocked(setComposition).mock.calls[1][1] as CompositionValues;
    await act(async () => { sent[0].answer(); });
    expect(stripFraming(EXTRA)).toEqual(third);
    await waitFor(() => expect(setComposition).toHaveBeenCalledTimes(2));
    expect(stripFraming(EXTRA)).toEqual(third);
    // Only the third went after the first: its x is three pans of +50 px from the square's.
    expect(thirdValues().rect.x).toBeLessThan((vi.mocked(setComposition).mock.calls[0][1] as CompositionValues).rect.x);
    await act(async () => { sent[1].answer(); });
    expect(stripFraming(EXTRA)).toEqual(third);
    expect(setComposition).toHaveBeenCalledTimes(2);
  });

  it('cr22_c8c_a_refused_save_shows_the_stored_framing_again', async () => {
    await openAt(EXTRA);
    layout({});
    const flush = await compose();
    const stored = stripFraming(EXTRA);
    await pan(flush);
    expect(stripFraming(EXTRA)).not.toEqual(stored);
    await act(async () => { sent[0].refuse(new ServiceError({ code: 'composition_invalid', message: 'composition_invalid: off_shape', data: {} })); });
    await waitFor(() => expect(stripFraming(EXTRA)).toEqual(stored));
    expect(toast.error).toHaveBeenCalledWith(expect.stringContaining('composition_invalid: off_shape'));
  });
});

describe('CR22·C9 Apply framing to selected photos', () => {
  const TARGETS = [EXTRA, CONDITION_1, CONDITION_2];

  /** Copies Front's 4:5 framing in Compose, leaves, selects the three and applies it from the menu. */
  async function applyToThree() {
    await openAt(FRONT_PHOTO);
    layout({});
    await compose();
    fireEvent.keyDown(window, { key: 'c', metaKey: true, altKey: true });
    fireEvent.keyDown(window, { key: 'Enter' });
    await waitFor(() => expect(document.querySelector('.compose-stage')).toBeNull());
    const before = TARGETS.map(panelFraming);
    TARGETS.forEach(id => fireEvent.click(panelTile(id), { metaKey: true }));
    fireEvent.contextMenu(panelTile(EXTRA));
    const item = await waitFor(() => {
      const found = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find(el => el.textContent?.includes('Apply composition to selected'));
      expect(found).toBeTruthy();
      return found!;
    });
    await act(async () => { fireEvent.click(item); });
    return before;
  }

  it('cr22_c9a_the_three_show_the_framing_at_once', async () => {
    const before = await applyToThree();
    const portrait = panelFraming(FRONT_PHOTO).ratio;
    TARGETS.forEach((id, index) => {
      expect(panelFraming(id)).not.toEqual(before[index]);
      expect(panelFraming(id).ratio).toBe(portrait);
    });
    expect(applyComposition).toHaveBeenCalledOnce();
    expect(vi.mocked(applyComposition).mock.calls[0][0].map(entry => entry.photo_id).sort()).toEqual([...TARGETS].sort());
  });

  it('cr22_c9b_a_refused_apply_shows_the_stored_framings', async () => {
    const before = await applyToThree();
    expect(panelFraming(EXTRA)).not.toEqual(before[0]);
    await act(async () => { sent[0].refuse(new ServiceError({ code: 'composition_invalid', message: 'composition_invalid: off_shape', data: {} })); });
    await waitFor(() => TARGETS.forEach((id, index) => expect(panelFraming(id)).toEqual(before[index])));
    expect(toast.error).toHaveBeenCalledWith(expect.stringContaining('composition_invalid: off_shape'));
  });
});
