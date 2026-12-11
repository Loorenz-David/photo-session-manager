import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { Photo } from '@/services/photos';
import type { IllustrationCard, IllustrationsView } from '@/services/illustrations';

const listeners: Array<(sessionId: number) => void> = [];

vi.mock('@/services/illustrations', () => ({
  illustrationsList: vi.fn(),
  illustrationApprove: vi.fn(async () => undefined),
  illustrationUnapprove: vi.fn(async () => undefined),
  illustrationRemove: vi.fn(async () => undefined),
  illustrationRedraw: vi.fn(async () => undefined),
  illustrationCancel: vi.fn(async () => undefined),
  illustrationDraw: vi.fn(async () => undefined),
  illustrationUrl: (path: string) => `asset://${path}`,
  onIllustrationsChanged: vi.fn(async (handler: (sessionId: number) => void) => {
    listeners.push(handler);
    return () => undefined;
  }),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  previewUrl: (path: string) => `asset://${path}`,
}));

import { illustrationApprove, illustrationRedraw, illustrationRemove, illustrationsList } from '@/services/illustrations';
import { PhotoPanel } from '../PhotoPanel';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

const list = vi.mocked(illustrationsList);

beforeEach(() => {
  listeners.length = 0;
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

function card(partial: Partial<IllustrationCard>): IllustrationCard {
  return {
    illustration_id: null,
    view_id: 1,
    name: 'Front',
    shot: 1,
    detail_of: null,
    state: 'waiting',
    approved: false, approved_by_publish: false,
    reason: null,
    webp_path: null,
    other_attempt: false,
    unplaced: [],
    corrections_today: 0,
    max_corrections: 3,
    source_photo_id: null,
    style_note: null,
    ...partial,
  };
}

const front = (partial: Partial<IllustrationCard> = {}) =>
  card({ illustration_id: 21, view_id: 1, name: 'Front', shot: 1, state: 'to_check', webp_path: '/data/illustrations/ab/ab12.webp', ...partial });
const side = card({ view_id: 2, name: 'Side', shot: 2, state: 'waiting' });

function strip(cards: IllustrationCard[]): IllustrationsView {
  return { needs_approval: true, item_type: 'Dining tables', cards };
}

function photo(id: number, classification: Photo['classification'], position: number | null): Photo {
  return {
    id,
    session_id: 7,
    classification,
    position,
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
  };
}

function panel() {
  render(
    <PhotoPanel
      photos={[photo(11, 'main', 1), photo(12, 'condition', 1)]}
      templateView={null}
      sessionId={7}
      onFold={() => undefined}
      onImport={async () => undefined}
      sessionsOpen={false}
      onToggleSessions={() => undefined}
      activeId={null}
      selection={new Set()}
      onOpen={() => undefined}
      onToggleSelected={() => undefined}
      onMenu={() => undefined}
    />,
  );
}

it('ID2·C32(a) the Dimensions section below Condition: Front with its drawing, Side waiting for shot 2', async () => {
  list.mockResolvedValue(strip([front(), side]));
  panel();
  const section = await screen.findByRole('region', { name: 'Dimensions' });
  const condition = screen.getByRole('region', { name: 'Condition' });
  expect(condition.compareDocumentPosition(section) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  const frontCard = within(section).getByRole('article', { name: 'Front' });
  expect(within(frontCard).getByRole('img', { name: 'Front drawing' })).toHaveAttribute('src', 'asset:///data/illustrations/ab/ab12.webp');
  const sideCard = within(section).getByRole('article', { name: 'Side' });
  expect(within(sideCard).getByText('waiting for shot 2')).toBeInTheDocument();
  expect(within(sideCard).queryByRole('img')).toBeNull();
  expect(list).toHaveBeenCalledWith(7);
});

it('ID2·C32(b) an empty list renders no section', async () => {
  list.mockResolvedValue(strip([]));
  panel();
  await waitFor(() => expect(list).toHaveBeenCalledWith(7));
  await act(async () => undefined);
  expect(screen.queryByRole('region', { name: 'Dimensions' })).toBeNull();
  expect(screen.queryByText('Dimensions')).toBeNull();
});

it('ID2·C32(c) a needs-check card shows its reason', async () => {
  list.mockResolvedValue(strip([front({ state: 'needs_check', reason: "The drawing's shape differs from the photo" })]));
  panel();
  const frontCard = await screen.findByRole('article', { name: 'Front' });
  expect(within(frontCard).getByText("The drawing's shape differs from the photo")).toBeInTheDocument();
});

it('ID2·C33(a) Approve calls the command once and the reload shows the approved mark', async () => {
  list.mockResolvedValueOnce(strip([front()])).mockResolvedValue(strip([front({ approved: true })]));
  panel();
  const frontCard = await screen.findByRole('article', { name: 'Front' });
  expect(within(frontCard).queryByText('Approved')).toBeNull();
  fireEvent.click(within(frontCard).getByRole('button', { name: 'Approve' }));
  // ID3: the approved mark is the card's "Approved" pill.
  await waitFor(() => expect(within(screen.getByRole('article', { name: 'Front' })).getByText('Approved')).toBeInTheDocument());
  expect(illustrationApprove).toHaveBeenCalledTimes(1);
  expect(illustrationApprove).toHaveBeenCalledWith(21);
});

it('ID2·C33(b) Remove asks first; Keep it does nothing, Remove removes', async () => {
  list.mockResolvedValue(strip([front()]));
  panel();
  const frontCard = await screen.findByRole('article', { name: 'Front' });
  fireEvent.click(within(frontCard).getByRole('button', { name: 'Remove' }));
  let dialog = await screen.findByRole('dialog');
  fireEvent.click(within(dialog).getByRole('button', { name: 'Keep it' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(illustrationRemove).not.toHaveBeenCalled();
  fireEvent.click(within(screen.getByRole('article', { name: 'Front' })).getByRole('button', { name: 'Remove' }));
  dialog = await screen.findByRole('dialog');
  fireEvent.click(within(dialog).getByRole('button', { name: 'Remove' }));
  await waitFor(() => expect(illustrationRemove).toHaveBeenCalledWith(21));
  expect(illustrationRemove).toHaveBeenCalledTimes(1);
});

it('ID2·C33(c) Redraw on a failed card calls the command', async () => {
  list.mockResolvedValue(strip([front({ state: 'failed', reason: 'The drawing could not be made.', webp_path: null })]));
  panel();
  const frontCard = await screen.findByRole('article', { name: 'Front' });
  expect(within(frontCard).queryByRole('button', { name: 'Approve' })).toBeNull();
  fireEvent.click(within(frontCard).getByRole('button', { name: 'Redraw' }));
  await waitFor(() => expect(illustrationRedraw).toHaveBeenCalledWith(21));
});

it("ID2·C33(d) this session's event reloads once; another session's does not", async () => {
  list.mockResolvedValue(strip([front()]));
  panel();
  await screen.findByRole('article', { name: 'Front' });
  await waitFor(() => expect(listeners.length).toBeGreaterThan(0));
  const before = list.mock.calls.length;
  await act(async () => listeners.forEach(handler => handler(8)));
  expect(list.mock.calls.length).toBe(before);
  await act(async () => listeners.forEach(handler => handler(7)));
  await waitFor(() => expect(list.mock.calls.length).toBe(before + 1));
});
