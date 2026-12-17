import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Photo, SessionView } from '@/services/photos';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';

/**
 * UCm·U2 (plans/UCm_use_another_shot.md rows C7–C10; book 08D §30.4; master plan uc_1217 §6 SC.5–SC.6): "Use another
 * shot" on every drawing card but a drawing one, the picker of the session's photos from the kept session view, "Shot
 * chosen by you" and "Back to shot N". Services mocked; the session's kept view answers M1, M2 (main, session order M2
 * then M1), K1 (condition), U1 (unreviewed), D1 (deleted).
 */

const listeners: Array<(sessionId: number) => void> = [];

vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined), illustrationTapPiece: vi.fn(async () => undefined),
  illustrationNotOnPiece: vi.fn(async () => undefined), illustrationShowAgain: vi.fn(async () => undefined),
  illustrationShotChoose: vi.fn(async () => undefined), illustrationShotFollow: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(() => new Promise(() => undefined)), illustrationPointsSet: vi.fn(), illustrationPointsReset: vi.fn(),
  illustrationSendBack: vi.fn(), illustrationKeepAsGuide: vi.fn(() => new Promise(() => undefined)),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async (handler: (sessionId: number) => void) => { listeners.push(handler); return () => undefined; }),
}));
vi.mock('@/services/photos', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/photos')>()),
  getSessionView: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { illustrationShotChoose, illustrationShotFollow, illustrationsList } from '@/services/illustrations';
import { getSessionView } from '@/services/photos';
import { windowClient } from '@/lib/query/client';
import { qk } from '@/lib/query/keys';
import { FormPhotosProvider } from '@/features/form/FormPhotos';
import { ReviewDrawings } from '@/features/form/ReviewDrawings';
import { DimensionsStrip } from '../DimensionsStrip';
import { DIMENSION_STAGE_ROOT } from '../DimensionStage';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

const SESSION = 7;
const SIDE = 2;
const [M1, M2, K1, U1, D1] = [101, 102, 103, 104, 105];
const list = vi.mocked(illustrationsList);

function photo(id: number, classification: Photo['classification'], position: number | null): Photo {
  return {
    id, session_id: SESSION, classification, position, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}
/** The session's kept view: listed out of order so the picker's order is its own (D1 deleted, U1 unreviewed). */
const sessionView = { photos: [photo(D1, 'deleted', null), photo(U1, 'unreviewed', null), photo(K1, 'condition', 3), photo(M1, 'main', 2), photo(M2, 'main', 1)] } as unknown as SessionView;

function card(name: string, view_id: number, state: string, extra: Partial<IllustrationCard> = {}): IllustrationCard {
  const drawn = !['waiting', 'preparing', 'ready', 'removed'].includes(state);
  return {
    illustration_id: ['waiting', 'preparing', 'ready'].includes(state) ? null : 100 + view_id, view_id, name, shot: view_id, detail_of: null, state,
    approved: false, approved_by_publish: false, reason: state === 'failed' || state === 'needs_check' ? 'A reason' : null,
    webp_path: drawn ? `/data/illustrations/${name}.webp` : null, other_attempt: false, unplaced: state === 'needs_points' ? ['Width'] : [],
    corrections_today: 0, max_corrections: 5, source_photo_id: M1, style_note: null, ...extra,
  };
}
const strip = (cards: IllustrationCard[], needs_approval = true): IllustrationsView => ({ needs_approval, item_type: 'Chair', cards });

/** The session's drawings and its view are kept (as the window left them); a new read answers the same. */
function seed(cards: IllustrationCard[]) {
  windowClient().setQueryData(qk.drawings(SESSION), strip(cards));
  list.mockResolvedValue(strip(cards));
  windowClient().setQueryData(qk.sessionView(SESSION), sessionView);
  vi.mocked(getSessionView).mockResolvedValue(sessionView);
}
async function showStrip(cards: IllustrationCard[]) {
  seed(cards);
  render(<DimensionsStrip sessionId={SESSION} />);
  return screen.findByRole('article', { name: cards[0].name });
}
const article = (name: string) => screen.getByRole('article', { name });
const actions = (scope: HTMLElement) => Array.from(scope.querySelectorAll<HTMLElement>('.dimension-card-actions button, .dimension-stage-actions button')).map(button => button.textContent);
const pickerPhotos = (dialog: HTMLElement) => Array.from(dialog.querySelectorAll<HTMLElement>('[data-photo-id]')).map(button => Number(button.dataset.photoId));
const busy = (state: 'drawing' | 'waiting') => ({ code: 'illustration_busy', message: `illustration_busy: ${state}`, data: { state } });

async function openPicker(name = 'Side') {
  fireEvent.click(within(article(name)).getByRole('button', { name: 'Use another shot' }));
  return screen.findByRole('dialog', { name: `Use another shot for ${name}` });
}

beforeEach(() => { listeners.length = 0; });
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  windowClient().clear();
  document.getElementById(DIMENSION_STAGE_ROOT)?.remove();
});

const STATES = ['waiting', 'preparing', 'ready', 'queued', 'drawing', 'needs_points', 'needs_check', 'to_check', 'out_of_date', 'failed', 'removed'];

it('ucm_c7a_every_card_but_drawing_offers_use_another_shot', async () => {
  await showStrip(STATES.map((state, at) => card(`V ${state}`, at + 1, state)));
  const offering = STATES.filter(state => actions(article(`V ${state}`)).includes('Use another shot'));
  expect(offering).toEqual(STATES.filter(state => state !== 'drawing'));
  expect(offering).toHaveLength(10);
});

it('ucm_c7b_the_large_view_offers_use_another_shot', async () => {
  await showStrip([card('Side', SIDE, 'to_check')]);
  fireEvent.click(within(article('Side')).getByRole('button', { name: 'Open Side' }));
  const large = await screen.findByRole('dialog', { name: 'Side drawing' });
  expect(actions(large)).toContain('Use another shot');
});

it('ucm_c7c_the_ai_reviews_failed_drawing_offers_use_another_shot', async () => {
  seed([card('Front', 1, 'to_check', { approved: true }), card('Side', SIDE, 'failed')]);
  render(<FormPhotosProvider photos={[]}><ReviewDrawings sessionId={SESSION} /></FormPhotosProvider>);
  const listed = await screen.findByRole('article', { name: 'Side' });
  expect(actions(listed)).toContain('Use another shot');
});

it('ucm_c8a_the_picker_lists_main_condition_unreviewed_and_marks_the_photo_in_use', async () => {
  await showStrip([card('Side', SIDE, 'to_check', { source_photo_id: M1 })]);
  const dialog = await openPicker();
  await waitFor(() => expect(pickerPhotos(dialog)).toEqual([M2, M1, K1, U1]));
  const inUse = Array.from(dialog.querySelectorAll<HTMLElement>('[data-in-use]'));
  expect(inUse.map(button => Number(button.dataset.photoId))).toEqual([M1]);
  expect(within(inUse[0]).getByText('In use')).toBeInTheDocument();
  expect(within(dialog).getAllByText('In use')).toHaveLength(1);
});

it('ucm_c8b_picking_a_photo_asks_for_it_and_the_card_says_waiting', async () => {
  vi.mocked(illustrationShotChoose).mockImplementationOnce(() => new Promise(() => undefined));
  await showStrip([card('Side', SIDE, 'to_check')]);
  const dialog = await openPicker();
  await waitFor(() => expect(pickerPhotos(dialog)).toContain(K1));
  fireEvent.click(dialog.querySelector<HTMLElement>(`[data-photo-id="${K1}"]`)!);
  expect(illustrationShotChoose).toHaveBeenCalledTimes(1);
  expect(illustrationShotChoose).toHaveBeenCalledWith(SESSION, SIDE, K1);
  await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Use another shot for Side' })).toBeNull());
  expect(await within(article('Side')).findByText('Waiting…')).toBeInTheDocument();
});

it('ucm_c8c_a_busy_refusal_says_already_drawing', async () => {
  vi.mocked(illustrationShotChoose).mockRejectedValueOnce(busy('drawing'));
  await showStrip([card('Side', SIDE, 'to_check')]);
  const dialog = await openPicker();
  await waitFor(() => expect(pickerPhotos(dialog)).toContain(K1));
  fireEvent.click(dialog.querySelector<HTMLElement>(`[data-photo-id="${K1}"]`)!);
  expect(await within(article('Side')).findByText('Already drawing')).toBeInTheDocument();
});

it('ucm_c9a_a_chosen_shot_says_so_and_offers_back_to_its_shot', async () => {
  await showStrip([
    card('Side', SIDE, 'to_check', { chosen_photo_id: K1, shot: 2 }),
    card('Loose', 3, 'to_check', { chosen_photo_id: K1, shot: null }),
    card('Front', 1, 'to_check'),
  ]);
  const side = article('Side');
  expect(side.querySelector('[data-shot-chosen]')).toHaveTextContent('Shot chosen by you');
  expect(actions(side)).toContain('Back to shot 2');
  expect(actions(article('Loose'))).toContain('Back to its shot');
  const front = article('Front');
  expect(front.querySelector('[data-shot-chosen]')).toBeNull();
  expect(actions(front).some(label => label?.startsWith('Back to'))).toBe(false);
});

it('ucm_c9b_back_to_shot_follows_the_container_and_says_waiting', async () => {
  vi.mocked(illustrationShotFollow).mockImplementationOnce(() => new Promise(() => undefined));
  await showStrip([card('Side', SIDE, 'to_check', { chosen_photo_id: K1, shot: 2 })]);
  fireEvent.click(within(article('Side')).getByRole('button', { name: 'Back to shot 2' }));
  expect(illustrationShotFollow).toHaveBeenCalledTimes(1);
  expect(illustrationShotFollow).toHaveBeenCalledWith(SESSION, SIDE);
  expect(await within(article('Side')).findByText('Waiting…')).toBeInTheDocument();
});

it('ucm_c10_the_kept_list_shows_the_chosen_shot_waiting_in_the_card_and_the_large_view', async () => {
  await showStrip([card('Side', SIDE, 'to_check')]);
  fireEvent.click(within(article('Side')).getByRole('button', { name: 'Open Side' }));
  await screen.findByRole('dialog', { name: 'Side drawing' });
  const answered = strip([card('Side', SIDE, 'queued', { chosen_photo_id: K1, queue_before: 0 })]);
  list.mockResolvedValue(answered);
  const dialog = await openPicker();
  await waitFor(() => expect(pickerPhotos(dialog)).toContain(K1));
  fireEvent.click(dialog.querySelector<HTMLElement>(`[data-photo-id="${K1}"]`)!);
  // The bridge's `illustrations_changed` for the session: the kept list is read again.
  await waitFor(() => expect(listeners.length).toBeGreaterThan(0));
  await act(async () => listeners.forEach(handler => handler(SESSION)));
  const side = article('Side');
  await waitFor(() => expect(within(side).getByText('Waiting · next')).toBeInTheDocument());
  expect(side.querySelector('[data-shot-chosen]')).toHaveTextContent('Shot chosen by you');
  const large = screen.getByRole('dialog', { name: 'Side drawing' });
  expect(within(large).getByText('Waiting · next')).toBeInTheDocument();
  expect(large.querySelector('[data-shot-chosen]')).toHaveTextContent('Shot chosen by you');
  expect(windowClient().getQueryData(qk.drawings(SESSION))).toEqual(answered);
});
