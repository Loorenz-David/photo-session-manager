/**
 * CR21·U2 — the Mac's session lane (`plans/CR21_instant_standard.md` rows CR21·C9–C13; `master_plan_corrections.md`
 * §5 IA1, IA2, IA5, IA11; book 06 amendment 2026-12-06). `WorkspacePage` on a templated session (shots Front, Back,
 * Side: Front and Back filled; one extra; two Condition photos; Side the next shot), its services mocked at the
 * boundary the window crosses (`@/services/photos`, `@/services/templates`, `@/services/history`). A small fake Mac
 * answers the reads (`getSessionView`, `getTemplateView`, both with their `rev`) from its own state, which changes
 * only when a test lets a command answer (it acts then), so what is checked "at once" is the window's own prediction.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { WorkspaceEvent } from '@/services/events';
import type { Photo, SessionView } from '@/services/photos';
import type { TemplateView } from '@/services/templates';

const delivered = vi.hoisted(() => ({
  workspace: [] as ((event: WorkspaceEvent) => void)[],
  /** The window's one `session_rev` listener (`lib/instant/changes.ts`, made once per file). */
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
vi.mock('@/services/remote', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/remote')>()),
  getRemote: vi.fn(async () => null),
  refreshRemote: vi.fn(),
  bringBack: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(async () => ({ groups: [], counts: { open: 0, published: 0, all: 0 }, unassigned_count: 0 })),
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
import { useHistory } from '@/features/history/useHistory';
import { useHistoryKeys } from '@/features/history/useHistoryKeys';
import { WorkspacePage } from '@/features/workspace/WorkspacePage';
import { historyRedo, historyUndo } from '@/services/history';
import { classifyPhoto, deletePhoto, getSessionView } from '@/services/photos';
import { getTemplateView } from '@/services/templates';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};
Element.prototype.scrollIntoView ??= function scrollIntoView() {};
Element.prototype.hasPointerCapture ??= () => false;
Element.prototype.releasePointerCapture ??= () => undefined;

const SESSION = 5;
/** Front, Back, Side: container ids 101–103, final and shooting numbers 1–3. */
const CONTAINERS = [1, 2, 3].map(n => ({
  id: 100 + n, final_no: n, shoot_no: n, example_file: null, example_path: null,
  presets: { split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: ['Front', 'Back', 'Side'][n - 1], description: null,
}));
const FRONT_PHOTO = 1;
const BACK_PHOTO = 2;
const EXTRA = 3;
const CONDITION_1 = 4;
const CONDITION_2 = 5;

/** The fake Mac's arrangement: each shot's photo (by final number), the extras, Condition, the next shot. */
type Spec = { shots: (number | null)[]; extras: number[]; condition: number[]; next: number | null };
const START: Spec = { shots: [FRONT_PHOTO, BACK_PHOTO, null], extras: [EXTRA], condition: [CONDITION_1, CONDITION_2], next: 3 };

function photo(id: number, classification: Photo['classification'], position: number | null): Photo {
  return {
    id, session_id: SESSION, classification, position, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}

function sessionViewOf(spec: Spec, rev: number): SessionView {
  const main = [...spec.shots.filter((id): id is number => id !== null), ...spec.extras];
  return {
    rev,
    session: { id: SESSION, item_id: 7, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, photo_count: 5, unreviewed_count: 0, main_count: main.length, condition_count: spec.condition.length, publish: null, changes: null },
    item: { id: 7, sku: 'CR21-S', folder_key: 'CR21-S', barcode: null, item_type: 'Chair', title: 'Chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 },
    photos: [...main.map((id, index) => photo(id, 'main', index + 1)), ...spec.condition.map((id, index) => photo(id, 'condition', index + 1))],
  } as unknown as SessionView;
}

function templateViewOf(spec: Spec, rev: number): TemplateView {
  const slotted = spec.shots.flatMap((id, index) => (id === null ? [] : [{ photo_id: id, slot: index + 1, by_hand: false, differs: false }]));
  const rest = [...spec.extras, ...spec.condition].map(photo_id => ({ photo_id, slot: null, by_hand: false, differs: false }));
  return { rev, templated: true, template_id: 8, containers: CONTAINERS, photos: [...slotted, ...rest], differs: 0, can_shift_back: false, next_shot: spec.next, rule_name: null, item_type: 'Chair', incoming: [] };
}

/** The fake Mac: its arrangement, its revision, and its history (the arrangement before each step). */
const mac = { spec: START, rev: 10, undo: [] as Spec[], redo: [] as Spec[] };

function macClassify(id: number, to: 'main' | 'condition') {
  const spec = structuredClone(mac.spec);
  const shot = spec.shots.indexOf(id);
  if (shot >= 0) { spec.shots[shot] = null; spec.next = shot + 1; }
  spec.extras = spec.extras.filter(other => other !== id);
  spec.condition = spec.condition.filter(other => other !== id);
  if (to === 'main') spec.extras.push(id);
  else spec.condition.push(id);
  return spec;
}
function macDelete(id: number) {
  const spec = structuredClone(mac.spec);
  const shot = spec.shots.indexOf(id);
  if (shot >= 0) spec.shots[shot] = null;
  spec.extras = spec.extras.filter(other => other !== id);
  spec.condition = spec.condition.filter(other => other !== id);
  return spec;
}
/** The Mac stores a step: the revision grows by one. */
function macStep(next: Spec) {
  mac.undo.push(mac.spec);
  mac.redo = [];
  mac.spec = next;
  mac.rev += 1;
}

type Deferred = { resolve: (value: unknown) => void; reject: (error: unknown) => void };
/** Every command the window sent, in order: `[command, args]`, with the way to answer it. */
const sent: { command: string; args: unknown[]; answer: () => void; refuse: (error: unknown) => void }[] = [];
let resolveAtOnce = false;

function record(command: string, args: unknown[], act: () => unknown): Promise<unknown> {
  let deferred!: Deferred;
  const promise = new Promise((resolve, reject) => { deferred = { resolve, reject }; });
  const entry = { command, args, answer: () => deferred.resolve(act()), refuse: (error: unknown) => deferred.reject(error) };
  sent.push(entry);
  if (resolveAtOnce) entry.answer();
  return promise;
}

beforeEach(() => {
  delivered.workspace.length = 0;
  sent.length = 0;
  resolveAtOnce = false;
  Object.assign(mac, { spec: START, rev: 10, undo: [], redo: [] });
  window.location.hash = `#/session/${SESSION}`;
  vi.mocked(getSessionView).mockReset();
  vi.mocked(getTemplateView).mockReset();
  vi.mocked(getSessionView).mockImplementation(async () => sessionViewOf(mac.spec, mac.rev));
  vi.mocked(getTemplateView).mockImplementation(async () => templateViewOf(mac.spec, mac.rev));
  vi.mocked(classifyPhoto).mockImplementation((id, to, requestId) => record('classify', [id, to, requestId], () => {
    macStep(macClassify(id, to as 'main' | 'condition'));
    return { sessions: [], active_photo_id: null, rev: mac.rev };
  }) as never);
  vi.mocked(deletePhoto).mockImplementation((id, requestId) => record('delete', [id, requestId], () => {
    macStep(macDelete(id));
    return { sessions: [], active_photo_id: null, rev: mac.rev };
  }) as never);
  vi.mocked(historyUndo).mockImplementation((session, requestId) => record('undo', [session, requestId], () => {
    mac.redo.push(mac.spec);
    mac.spec = mac.undo.pop()!;
    mac.rev += 1;
    return { label: 'Classify', direction: 'undone', sessions: [], active_photo_id: null, rev: mac.rev };
  }) as never);
  vi.mocked(historyRedo).mockImplementation((session, requestId) => record('redo', [session, requestId], () => {
    mac.undo.push(mac.spec);
    mac.spec = mac.redo.pop()!;
    mac.rev += 1;
    return { label: 'Classify', direction: 'redone', sessions: [], active_photo_id: null, rev: mac.rev };
  }) as never);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** The open session as the app has it: the workspace with the history's keys (⌘Z, ⌘⇧Z). */
function Open() {
  useHistory(SESSION);
  useHistoryKeys(SESSION);
  return <WorkspacePage sessionId={SESSION} assignOpen={false} onAssignOpenChange={() => undefined} navigate={() => undefined} />;
}

const ids = (region: string) => [...screen.getByRole('region', { name: region }).querySelectorAll('[data-photo-id]')].map(tile => Number(tile.getAttribute('data-photo-id')));
const mainOrder = () => ids('Main images');
const conditionOrder = () => ids('Condition');
const shotEmpty = (final: number) => document.querySelector(`[data-container="${final}"][data-empty="true"]`) !== null;
function activeTile(): number | null {
  const tile = document.querySelector('.photo-panel [aria-current="true"]');
  return tile ? Number(tile.getAttribute('data-photo-id')) : null;
}
const press = (key: string, extra: Partial<KeyboardEventInit> = {}) => act(() => { fireEvent.keyDown(window, { key, ...extra }); });
const undoKey = () => press('z', { metaKey: true });
const redoKey = () => press('z', { metaKey: true, shiftKey: true });
const REQUEST = /^([a-z0-9]{8})-(\d+)$/;
const requestOf = (index: number) => sent[index].args[sent[index].args.length - 1] as string;
const pageOf = (id: string) => REQUEST.exec(id)?.[1];
const numberOf = (id: string) => Number(REQUEST.exec(id)?.[2]);
/** Lets the command sent `index`-th answer (the fake Mac acts then), and waits for what follows to settle. */
async function answer(index: number) {
  await act(async () => { sent[index].answer(); });
}

/** Opens the session and makes `photoId` the active photo (a click on its tile). */
async function openAt(photoId: number) {
  render(<Open />);
  await waitFor(() => expect(document.querySelectorAll('.photo-panel [data-photo-id]').length).toBe(5));
  await waitFor(() => expect(document.querySelector('[data-container]')).not.toBeNull());
  fireEvent.click(document.querySelector(`.photo-panel [data-photo-id="${photoId}"]`)!);
  await waitFor(() => expect(activeTile()).toBe(photoId));
}

describe('CR21·C9 a review action shows at once', () => {
  it('cr21_c9a_condition_on_back_shows_at_once', async () => {
    await openAt(BACK_PHOTO);
    press('c');
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2, BACK_PHOTO]);
    expect(shotEmpty(2)).toBe(true);
    // The next photo in display order (`nextAfterAction`): the extra after Back's photo.
    expect(activeTile()).toBe(EXTRA);
    expect(sent.map(entry => entry.command)).toEqual(['classify']);
    expect(classifyPhoto).toHaveBeenCalledOnce();
    expect(classifyPhoto).toHaveBeenCalledWith(BACK_PHOTO, 'condition', expect.stringMatching(REQUEST));
    expect(numberOf(requestOf(0))).toBe(1);
  });

  it('cr21_c9b_main_on_a_condition_photo_goes_to_the_extras_end', async () => {
    await openAt(CONDITION_1);
    press('a');
    expect(mainOrder()).toEqual([FRONT_PHOTO, BACK_PHOTO, EXTRA, CONDITION_1]);
    expect(conditionOrder()).toEqual([CONDITION_2]);
    expect(activeTile()).toBe(CONDITION_2);
    expect(classifyPhoto).toHaveBeenCalledExactlyOnceWith(CONDITION_1, 'main', expect.stringMatching(REQUEST));
  });

  it('cr21_c9c_delete_on_front_shows_at_once_with_its_toast', async () => {
    await openAt(FRONT_PHOTO);
    press('Backspace');
    expect(mainOrder()).not.toContain(FRONT_PHOTO);
    expect(conditionOrder()).not.toContain(FRONT_PHOTO);
    expect(shotEmpty(1)).toBe(true);
    expect(activeTile()).toBe(BACK_PHOTO);
    expect(toast).toHaveBeenCalledWith('Photo denied · Undo ⌘Z', expect.objectContaining({ id: 'photo-deleted' }));
    expect(deletePhoto).toHaveBeenCalledExactlyOnceWith(FRONT_PHOTO, expect.stringMatching(REQUEST));
  });
});

describe('CR21·C10 the lane sends one at a time, in order', () => {
  it('cr21_c10a_three_actions_show_at_once_and_go_one_at_a_time', async () => {
    await openAt(BACK_PHOTO);
    press('c'); // Back's photo → Condition; the extra opens
    press('c'); // the extra → Condition; the first Condition photo opens
    press('Backspace'); // it is denied
    expect(conditionOrder()).toEqual([CONDITION_2, BACK_PHOTO, EXTRA]);
    expect(mainOrder()).toEqual([FRONT_PHOTO]);
    expect(sent.map(entry => entry.command)).toEqual(['classify']);
    await answer(0);
    await waitFor(() => expect(sent).toHaveLength(2));
    expect(sent[1].command).toBe('classify');
    await answer(1);
    await waitFor(() => expect(sent).toHaveLength(3));
    expect(sent[2].command).toBe('delete');
    expect(sent.map(entry => entry.args.slice(0, -1))).toEqual([[BACK_PHOTO, 'condition'], [EXTRA, 'condition'], [CONDITION_1]]);
    const page = pageOf(requestOf(0));
    expect(page).toBeDefined();
    expect([0, 1, 2].map(requestOf)).toEqual([`${page}-1`, `${page}-2`, `${page}-3`]);
  });
});

describe('CR21·C11 a refusal puts the photo back', () => {
  it('cr21_c11a_a_refused_action_leaves_and_the_rest_stay', async () => {
    await openAt(BACK_PHOTO);
    press('c');
    press('c');
    press('Backspace');
    await answer(0);
    await waitFor(() => expect(sent).toHaveLength(2));
    await act(async () => { sent[1].refuse({ code: 'invalid_value', message: "the denied photo's file was deleted" }); });
    expect(toast.error).toHaveBeenCalledWith("the denied photo's file was deleted");
    // The extra is back where it is stored (Main, after Front's photo); the delete still predicts and was sent.
    await waitFor(() => expect(sent).toHaveLength(3));
    expect(sent[2].command).toBe('delete');
    expect(mainOrder()).toEqual([FRONT_PHOTO, EXTRA]);
    expect(conditionOrder()).toEqual([CONDITION_2, BACK_PHOTO]);
    await answer(2);
    expect(conditionOrder()).toEqual([CONDITION_2, BACK_PHOTO]);
    expect(mainOrder()).toEqual([FRONT_PHOTO, EXTRA]);
  });

  it('cr21_c11b_what_was_stacked_on_a_refused_action_is_never_sent', async () => {
    await openAt(BACK_PHOTO);
    press('c');
    fireEvent.click(document.querySelector(`.photo-panel [data-photo-id="${BACK_PHOTO}"]`)!);
    press('Backspace');
    expect(conditionOrder()).not.toContain(BACK_PHOTO);
    await act(async () => { sent[0].refuse({ code: 'not_found', message: 'That photo is no longer in the session' }); });
    expect(toast.error).toHaveBeenCalledWith('That photo is no longer in the session');
    await waitFor(() => expect(mainOrder()).toEqual([FRONT_PHOTO, BACK_PHOTO, EXTRA]));
    expect(shotEmpty(2)).toBe(false);
    expect(deletePhoto).not.toHaveBeenCalled();
    expect(sent).toHaveLength(1);
  });
});

describe('CR21·C12 an answered action leaves by revision', () => {
  it('cr21_c12a_it_stays_until_the_stored_views_hold_it', async () => {
    await openAt(BACK_PHOTO);
    press('c');
    // The Mac acts and answers rev 12 (a change of its own came first, rev 11); its next read answers rev 11.
    const stale = sessionViewOf(START, 11);
    let release!: () => void;
    vi.mocked(getSessionView).mockImplementationOnce(async () => stale);
    vi.mocked(getSessionView).mockImplementationOnce(() => new Promise(resolve => { release = () => resolve(sessionViewOf(mac.spec, mac.rev)); }));
    vi.mocked(getTemplateView).mockImplementationOnce(async () => templateViewOf(START, 11));
    mac.rev = 11;
    await act(async () => { sent[0].answer(); });
    await waitFor(() => expect(getSessionView).toHaveBeenCalledTimes(3));
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2, BACK_PHOTO]);
    await act(async () => { release(); });
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2, BACK_PHOTO]);
    // Nothing is pending any more: a later stored view (the change undone elsewhere, rev 13) shows as it is.
    Object.assign(mac, { spec: START, rev: 13 });
    await act(async () => { delivered.revisions.forEach(handler => handler({ session_id: SESSION, rev: 13 })); });
    await waitFor(() => expect(mainOrder()).toEqual([FRONT_PHOTO, BACK_PHOTO, EXTRA]));
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2]);
  });
});

describe('CR21·C13 undo and redo in the lane', () => {
  it('cr21_c13a_undo_while_the_action_is_unanswered', async () => {
    await openAt(BACK_PHOTO);
    press('c');
    undoKey();
    expect(shotEmpty(2)).toBe(false);
    expect(mainOrder()).toEqual([FRONT_PHOTO, BACK_PHOTO, EXTRA]);
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2]);
    expect(activeTile()).toBe(BACK_PHOTO);
    expect(historyUndo).not.toHaveBeenCalled();
    await answer(0);
    await waitFor(() => expect(historyUndo).toHaveBeenCalledOnce());
    const page = pageOf(requestOf(0));
    expect(historyUndo).toHaveBeenCalledWith(SESSION, `${page}-2`);
  });

  it('cr21_c13b_five_classifies_then_two_undos', async () => {
    await openAt(FRONT_PHOTO);
    resolveAtOnce = true;
    for (const key of ['c', 'c', 'c', 'a', 'a']) {
      press(key);
      await act(async () => undefined);
    }
    await waitFor(() => expect(sent.filter(entry => entry.command === 'classify')).toHaveLength(5));
    expect(sent.map(entry => entry.args.slice(0, -1))).toEqual([
      [FRONT_PHOTO, 'condition'], [BACK_PHOTO, 'condition'], [EXTRA, 'condition'], [CONDITION_1, 'main'], [CONDITION_2, 'main'],
    ]);
    await waitFor(() => expect(mainOrder()).toEqual([CONDITION_1, CONDITION_2]));
    resolveAtOnce = false;
    undoKey();
    undoKey();
    // The last two photos are back where they were; the first three are still moved.
    expect(mainOrder()).toEqual([]);
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2, FRONT_PHOTO, BACK_PHOTO, EXTRA]);
    expect(sent.map(entry => entry.command)).toEqual(['classify', 'classify', 'classify', 'classify', 'classify', 'undo']);
    await answer(5);
    await waitFor(() => expect(sent).toHaveLength(7));
    expect(sent.map(entry => entry.command)).toEqual(['classify', 'classify', 'classify', 'classify', 'classify', 'undo', 'undo']);
    await answer(6);
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2, FRONT_PHOTO, BACK_PHOTO, EXTRA]);
  });

  it('cr21_c13c_undo_of_a_stored_action', async () => {
    await openAt(BACK_PHOTO);
    press('c');
    await answer(0);
    await waitFor(() => expect(getSessionView).toHaveBeenCalledTimes(2));
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2, BACK_PHOTO]);
    vi.mocked(historyUndo).mockImplementation(() => new Promise(() => undefined));
    undoKey();
    expect(shotEmpty(2)).toBe(false);
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2]);
    expect(activeTile()).toBe(BACK_PHOTO);
    expect(historyUndo).toHaveBeenCalledOnce();
  });

  it('cr21_c13d_redo', async () => {
    await openAt(BACK_PHOTO);
    press('c');
    await answer(0);
    undoKey();
    await waitFor(() => expect(sent).toHaveLength(2));
    await answer(1);
    await waitFor(() => expect(getSessionView).toHaveBeenCalledTimes(3));
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2]);
    vi.mocked(historyRedo).mockImplementation(() => new Promise(() => undefined));
    redoKey();
    expect(conditionOrder()).toEqual([CONDITION_1, CONDITION_2, BACK_PHOTO]);
    expect(shotEmpty(2)).toBe(true);
    expect(historyRedo).toHaveBeenCalledOnce();
  });
});
