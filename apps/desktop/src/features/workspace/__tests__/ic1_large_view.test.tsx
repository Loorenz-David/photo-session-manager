import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { ItemDto_Serialize } from '@/services/bindings';
import type { FileDropEvent, PhotoEvent, WorkspaceEvent } from '@/services/events';
import type { Photo, SessionView } from '@/services/photos';

/** Handlers the app registered with the (mocked) Tauri event services, so a test can deliver events. */
const delivered = vi.hoisted(() => ({
  workspace: [] as ((event: WorkspaceEvent) => void)[],
  photoAdded: [] as ((event: PhotoEvent) => void)[],
  fileDrop: [] as ((event: FileDropEvent) => void)[],
  /** CR21 IA8: the window's one `session_rev` listener (made once per file, so never cleared). */
  revisions: [] as ((event: { session_id: number; rev: number }) => void)[],
  rev: 100,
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
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(),
  activeSession: vi.fn(),
  createSession: vi.fn(),
  activateSession: vi.fn(),
  deactivateSession: vi.fn(),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/items', () => ({ searchItems: vi.fn(), searchItemsShop: vi.fn(async () => []), nextSku: vi.fn(), createItem: vi.fn(), adoptItem: vi.fn(), listItemTypes: vi.fn(async () => { throw { code: 'no_integration' }; }), refreshItem: vi.fn() }));
vi.mock('@/services/camera', () => ({ cameraStatus: vi.fn(), cameraRetry: vi.fn() }));
vi.mock('@/services/events', () => ({
  onSessionRev: vi.fn(async (handler: (event: { session_id: number; rev: number }) => void) => {
    delivered.revisions.push(handler);
    return () => undefined;
  }),
  onSessionsChanged: vi.fn(async () => () => undefined),
  onCameraStatus: vi.fn(async () => () => undefined),
  onWorkspaceEvents: vi.fn(async (handler: (event: WorkspaceEvent) => void) => {
    delivered.workspace.push(handler);
    return () => undefined;
  }),
  onPhotoAdded: vi.fn(async (handler: (event: PhotoEvent) => void) => {
    delivered.photoAdded.push(handler);
    return () => undefined;
  }),
  onFileDrop: vi.fn(async (handler: (event: FileDropEvent) => void) => {
    delivered.fileDrop.push(handler);
    return () => undefined;
  }),
}));

vi.mock('@/services/history', () => ({
  historyGet: vi.fn(async () => ({ undo: null, redo: null })),
  historyUndo: vi.fn(),
  historyRedo: vi.fn(),
  editMenuSet: vi.fn(async () => undefined),
  onHistoryChanged: vi.fn(async () => () => undefined),
  onEditMenu: vi.fn(async () => () => undefined),
}));

vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(), illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined),
  illustrationRemove: vi.fn(async () => undefined), illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined),
  illustrationCancelSource: vi.fn(async () => undefined), illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(() => new Promise(() => undefined)), illustrationPointsSet: vi.fn(), illustrationPointsReset: vi.fn(),
  illustrationSendBack: vi.fn(), illustrationKeepAsGuide: vi.fn(), illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async () => () => undefined),
}));

import App from '@/App';
import { historyUndo } from '@/services/history';
import { illustrationPointsGet, illustrationsList } from '@/services/illustrations';
import type { IllustrationCard } from '@/services/illustrations';
// @ts-expect-error The frontend tsconfig omits Node types; Vitest runs in Node.
import { readFileSync } from 'node:fs';
import { cameraStatus } from '@/services/camera';
import {
  classifyPhoto,
  copyPhotos,
  deletePhoto,
  getSessionView,
  importPhotos,
  movePhotos,
  reorderPhoto,
} from '@/services/photos';
import { activateSession, activeSession, deactivateSession, listSessions } from '@/services/sessions';

/** CR21 IA3: the session lane sends each review action and undo/redo with its request id `<page>-<n>`. */

// jsdom lacks these browser APIs, which cmdk, Radix and dnd-kit use.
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

/** A change on the Mac as the window hears it (CR21 IA4, IA8): the event, and the session's signal with the next revision. */
function announce(event: WorkspaceEvent) {
  delivered.workspace.forEach(handler => handler(event));
  delivered.revisions.forEach(handler => handler({ session_id: event.session_id, rev: ++delivered.rev }));
}
const ITEM: ItemDto_Serialize = { id: 50, sku: 'OAK-1', folder_key: 'OAK-1', barcode: null, item_type: 'Chair', title: 'Oak chair', origin: 'local', external_id: null, created_at: 0, updated_at: 0 };

function photo(id: number, classification: Photo['classification'], extra: Partial<Photo> = {}): Photo {
  return {
    id,
    session_id: SESSION,
    classification,
    position: null,
    captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`,
    adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`,
    thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1,
    source: 'capture',
    integrity: 'ok',
    upload_state: null,
    quick_preview_path: null,
    exposure_id: null,
    ...extra,
  };
}

function view(photos: Photo[], sessionId = SESSION): SessionView {
  return {
    /** The fake Mac answers at the session's current revision, ≥ every signal it sent (IA8). */
    get rev() { return delivered.rev; },
    session: {
      id: sessionId,
      item_id: sessionId === 1 ? null : ITEM.id,
      published_at: null,
      arranged_at: null,
      published_seq: 0,
      change_seq: 0,
      dirty: false,
      last_activity_at: 0,
      created_at: 0,
      photo_count: photos.length,
      unreviewed_count: photos.filter(p => p.classification === 'unreviewed').length,
      main_count: photos.filter(p => p.classification === 'main').length,
      condition_count: photos.filter(p => p.classification === 'condition').length,
      publish: null, changes: null,
    },
    item: sessionId === 1 ? null : ITEM,
    photos: photos.map(p => ({ ...p, session_id: sessionId })),
  };
}

const reviewed = { sessions: [], active_photo_id: null, rev: 0 };

/** Opens the workspace of `sessionId`; `getSessionView` answers with each view in turn, then keeps the last. */
async function openWorkspace(views: SessionView[], sessionId = SESSION) {
  const mocked = vi.mocked(getSessionView);
  views.forEach(v => mocked.mockResolvedValueOnce(v));
  mocked.mockResolvedValue(views[views.length - 1]);
  window.location.hash = `#/session/${sessionId}`;
  render(<App />);
  await waitFor(() => expect(document.querySelectorAll('.photo-panel [data-photo-id]').length).toBe(views[0].photos.length));
}

/** The highlighted (active) tile of the photo panel. */
function activeTile(): number | null {
  const tile = document.querySelector('.photo-panel [aria-current="true"]');
  return tile ? Number(tile.getAttribute('data-photo-id')) : null;
}
beforeEach(() => {
  delivered.workspace.length = 0;
  delivered.photoAdded.length = 0;
  delivered.fileDrop.length = 0;
  vi.mocked(listSessions).mockResolvedValue({ groups: [], counts: { open: 0, published: 0, all: 0 }, unassigned_count: 0 });
  vi.mocked(activeSession).mockResolvedValue(null);
  vi.mocked(activateSession).mockResolvedValue();
  vi.mocked(deactivateSession).mockResolvedValue();
  vi.mocked(cameraStatus).mockResolvedValue({ kind: 'connected', name: 'Sony ZV-E10', link: 'cable' });
  vi.mocked(classifyPhoto).mockResolvedValue(reviewed);
  vi.mocked(reorderPhoto).mockResolvedValue(reviewed);
  vi.mocked(deletePhoto).mockResolvedValue(reviewed);
  vi.mocked(movePhotos).mockResolvedValue(reviewed);
  vi.mocked(copyPhotos).mockResolvedValue(reviewed);
  vi.mocked(importPhotos).mockResolvedValue();
  vi.mocked(illustrationsList).mockResolvedValue(illustrations());
  window.location.hash = '#/';
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.clearAllMocks();
  vi.mocked(getSessionView).mockReset();
});

function illustrations() { return { needs_approval:true, item_type:'Chair', cards:[{
  illustration_id:21, view_id:1, name:'Front', shot:1, detail_of:null, state:'to_check', approved:false, approved_by_publish:false,
  reason:null, webp_path:'/drawings/front.webp', other_attempt:false, unplaced:[], corrections_today:0,
  max_corrections:5, source_photo_id:1, style_note:null,
} satisfies IllustrationCard]}; }
async function openLarge(views:SessionView[]) {
  await openWorkspace(views);
  const card=await screen.findByRole('article',{name:'Front'});
  fireEvent.click(within(card).getByRole('button',{name:'Open Front'}));
  return screen.findByRole('dialog',{name:'Front drawing'});
}
function stagePhoto() { return within(screen.getByRole('region',{name:'Stage'})).getByRole('img',{name:'Adjusted'}); }
const first=()=>photo(1,'main',{position:1});
const second=()=>photo(2,'main',{position:2});
const clickTile=(id:number)=>fireEvent.click(document.querySelector(`.photo-panel [data-photo-id="${id}"]`)!);

it('ic1_c10a_other_tile_closes_large_view_and_shows_photo',async()=>{
  await openLarge([view([first(),second()])]);
  clickTile(2);
  await waitFor(()=>expect(screen.queryByRole('dialog',{name:'Front drawing'})).toBeNull());
  expect(activeTile()).toBe(2);
  expect(stagePhoto()).toHaveAttribute('src','asset:///previews/2/adjusted-1.jpg');
});
it('ic1_c10b_arrow_right_from_large_view_changes_photo_and_closes',async()=>{
  const large=await openLarge([view([first(),second()])]);
  fireEvent.keyDown(large,{key:'ArrowRight'});
  await waitFor(()=>expect(screen.queryByRole('dialog',{name:'Front drawing'})).toBeNull());
  expect(activeTile()).toBe(2);
});
it('ic1_c10c_photo_added_and_undo_jump_close_large_view',async()=>{
  await openLarge([view([first()]),view([first(),second()])]);
  await act(async()=>{announce({kind:'photo_added',photo_id:2,session_id:SESSION});});
  await waitFor(()=>expect(screen.queryByRole('dialog',{name:'Front drawing'})).toBeNull());
  expect(activeTile()).toBe(2);
  cleanup();
  vi.mocked(getSessionView).mockReset();
  await openLarge([view([first(),second()])]);
  clickTile(2);
  const card=await screen.findByRole('article',{name:'Front'});
  fireEvent.click(within(card).getByRole('button',{name:'Open Front'}));
  vi.mocked(historyUndo).mockResolvedValue({label:'Delete 01',direction:'undone',sessions:[],active_photo_id:1,rev:0});
  fireEvent.keyDown(window,{key:'z',metaKey:true});
  await waitFor(()=>expect(screen.queryByRole('dialog',{name:'Front drawing'})).toBeNull());
  expect(activeTile()).toBe(1);
});
it('ic1_c10d_same_tile_click_closes_large_view',async()=>{
  await openLarge([view([first(),second()])]);
  clickTile(1);
  await waitFor(()=>expect(screen.queryByRole('dialog',{name:'Front drawing'})).toBeNull());
  expect(activeTile()).toBe(1);
});
it('ic1_c11a_large_view_and_place_points_keep_actions_outside_shrinking_body',async()=>{
  const css=document.createElement('style');css.textContent=readFileSync('src/features/workspace/workspace.css','utf8');document.head.append(css);
  const large=await openLarge([view([first(),second()])]);
  const check=()=>{
    const actions=large.querySelector('.dimension-stage-actions')!;
    const body=large.querySelector('.dimension-stage-body')!;
    expect(body.contains(actions)).toBe(false);
    expect(getComputedStyle(actions).flexShrink).toBe('0');
    expect(getComputedStyle(body).minHeight).toBe('0');
    expect(getComputedStyle(body).overflow).toBe('hidden');
    const stage=getComputedStyle(large);
    expect(stage.position).toBe('absolute');
    expect(stage.inset).toBe('0');
  };
  check();
  fireEvent.click(within(large).getByRole('button',{name:'Place points'}));
  await screen.findByRole('group',{name:'Place points'});
  check();css.remove();
});
it('ic1_c11b_photo_review_keys_stay_held_by_large_view',async()=>{
  const large=await openLarge([view([first(),second()])]);
  fireEvent.keyDown(large,{key:'a'});
  fireEvent.keyDown(large,{key:'Delete'});
  expect(classifyPhoto).not.toHaveBeenCalled();
  expect(deletePhoto).not.toHaveBeenCalled();
  expect(activeTile()).toBe(1);
});
it('ic1_c11b_place_points_arrow_nudge_keeps_large_view_and_photo',async()=>{
  vi.mocked(illustrationPointsGet).mockResolvedValue({
    drawing_path:'/drawings/front.webp',width:100,height:100,
    lines:[{line_id:1,name:'Width',side:'bottom',direction:'straight',a:{x:0.2,y:0.8},b:{x:0.8,y:0.8},origin:'human',part:null}],
  });
  const cards=illustrations();
  cards.cards[0].illustration_id=21;
  vi.mocked(illustrationsList).mockResolvedValue(cards);
  const large=await openLarge([view([first(),second()])]);
  fireEvent.click(within(large).getByRole('button',{name:'Place points'}));
  await screen.findByRole('group',{name:'Place points'});
  const end=screen.getByRole('button',{name:'End 1 of Width'});
  end.focus();
  fireEvent.keyDown(window,{key:'ArrowRight'});
  await waitFor(()=>expect(end).toHaveStyle({left:'20.5%'}));
  expect(screen.getByRole('dialog',{name:'Front drawing'})).toBeInTheDocument();
  expect(activeTile()).toBe(1);
});
