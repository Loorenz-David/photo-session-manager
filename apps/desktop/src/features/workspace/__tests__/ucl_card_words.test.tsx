import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Photo } from '@/services/photos';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';

/**
 * UCl·C10 (book 08D §30.3; master plan uc_1217 §4.3, D7): what a card without a drawing says about its shot, and the
 * Draw a ready card offers. The Dimensions strip with `illustrationsList` mocked, as `id3_strip.test.tsx`.
 */

const listeners: Array<(sessionId: number) => void> = [];

vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined), illustrationUnapprove: vi.fn(async () => undefined), illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined), illustrationCancel: vi.fn(async () => undefined), illustrationCancelSource: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined), illustrationUseOther: vi.fn(async () => undefined),
  illustrationPointsGet: vi.fn(() => new Promise(() => undefined)), illustrationPointsSet: vi.fn(), illustrationPointsReset: vi.fn(),
  illustrationSendBack: vi.fn(), illustrationKeepAsGuide: vi.fn(() => new Promise(() => undefined)),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async (handler: (sessionId: number) => void) => { listeners.push(handler); return () => undefined; }),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

import { illustrationDraw, illustrationsList } from '@/services/illustrations';
import { PhotoPanel } from '../PhotoPanel';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

const list = vi.mocked(illustrationsList);
beforeEach(() => { listeners.length = 0; });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

/** A card without a drawing (no row): view `view_id`, named `name`, on shot `shot`. */
function card(view_id: number, name: string, state: string, shot: number | null): IllustrationCard {
  return {
    illustration_id: null, view_id, name, shot, detail_of: null, state, approved: false, approved_by_publish: false, reason: null, webp_path: null,
    other_attempt: false, unplaced: [], corrections_today: 0, max_corrections: 5, source_photo_id: state === 'waiting' ? null : 12, style_note: null,
  };
}
const strip = (cards: IllustrationCard[]): IllustrationsView => ({ needs_approval: true, item_type: 'Chairs', cards });

function photo(id: number): Photo {
  return {
    id, session_id: 7, classification: 'main', position: id - 10, captured_at: id * 10,
    original_preview_path: `/previews/${id}/original.jpg`, adjusted_preview_path: `/previews/${id}/adjusted-1.jpg`, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}

async function showCards(cards: IllustrationCard[]) {
  list.mockResolvedValue(strip(cards));
  render(
    <PhotoPanel photos={[photo(12)]} templateView={null} sessionId={7} onFold={() => undefined} onImport={async () => undefined}
      sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />,
  );
  return Promise.all(cards.map(c => screen.findByRole('article', { name: c.name })));
}
const actions = (within_: HTMLElement) => Array.from(within_.querySelectorAll<HTMLElement>('.dimension-card-actions button')).map(button => button.textContent);
const stateLine = (within_: HTMLElement) => within_.querySelector('.dimension-card-state')?.textContent ?? null;

it('ucl_c10a_cards_without_a_drawing_say_what_their_shot_is_doing', async () => {
  const shown = await showCards([
    card(1, 'Waiting two', 'waiting', 2),
    card(2, 'Waiting none', 'waiting', null),
    card(3, 'Preparing two', 'preparing', 2),
    card(4, 'Preparing none', 'preparing', null),
    card(5, 'Ready two', 'ready', 2),
  ]);
  expect(shown.map(stateLine)).toEqual([
    'Waiting for shot 2', 'Waiting for its shot', 'Preparing shot 2…', 'Preparing its shot…', 'Shot 2 is ready',
  ]);
  expect(shown.map(actions)).toEqual([['Use another shot'], ['Use another shot'], ['Use another shot'], ['Use another shot'], ['Draw', 'Use another shot']]);
});

it('ucl_c10b_draw_on_a_ready_card_draws_and_says_waiting', async () => {
  vi.mocked(illustrationDraw).mockImplementationOnce(() => new Promise(() => undefined));
  const [shown] = await showCards([card(5, 'Side flat', 'ready', 2)]);
  fireEvent.click(within(shown).getByRole('button', { name: 'Draw' }));
  const article = () => screen.getByRole('article', { name: 'Side flat' });
  expect(await within(article()).findByText('Waiting…')).toBeInTheDocument();
  expect(within(article()).queryByText('Shot 2 is ready')).toBeNull();
  expect(illustrationDraw).toHaveBeenCalledTimes(1);
  expect(illustrationDraw).toHaveBeenCalledWith(7, 5);
});
