/**
 * DS13·C6–C7 — "Dimensions to take" on the session's header, and the other ways into a session (`plans/DS13_sequence_on_mac.md`;
 * book 10I rule 21, MC-MT15, MC-MT20). C6 mounts the photo panel (whose header carries it) beside the popup host, the
 * session's view kept in the window's client as the workspace keeps it. C7 mounts the window as `App` composes it
 * (header, Sessions page or workspace; CR22·C10's harness) and the tape button, with the services mocked at the boundary.
 */
import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SessionRowResponse_Serialize } from '@/services/bindings';
import type { Photo, SessionView } from '@/services/photos';
import type { SessionList } from '@/services/sessions';
import type { TemplateView } from '@/services/templates';

vi.mock('@/services/measuring', async () => ({ ...(await import('@/features/measuring/__tests__/serviceMock')).measuringMock(), sessionSequenceBegin: vi.fn() }));
vi.mock('@/services/dimensionGuide', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/dimensionGuide')>()), dimensionGuideGet: vi.fn(() => new Promise(() => undefined)) }));
vi.mock('@/services/illustrations', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/illustrations')>()),
  illustrationsList: vi.fn(() => new Promise(() => undefined)), onIllustrationsChanged: vi.fn(async () => () => undefined),
}));
vi.mock('@/services/photos', () => ({
  getSessionView: vi.fn(), classifyPhoto: vi.fn(), deletePhoto: vi.fn(), reorderPhoto: vi.fn(), movePhotos: vi.fn(), copyPhotos: vi.fn(),
  importPhotos: vi.fn(), assignUnassigned: vi.fn(), pickImportFiles: vi.fn(),
}));
vi.mock('@/services/templates', () => ({ getTemplateView: vi.fn(), templateDrop: vi.fn(), templateBack: vi.fn(), templateShiftBack: vi.fn() }));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  listSessions: vi.fn(), sessionRow: vi.fn(), sessionsPage: vi.fn(), arrangeNext: vi.fn(), createSession: vi.fn(),
  previewUrl: (path: string) => `asset://${path}`,
}));
vi.mock('@/services/remote', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/remote')>()),
  getRemote: vi.fn(async () => null), refreshRemote: vi.fn(), bringBack: vi.fn(),
}));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/publish', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/publish')>()), notificationsList: vi.fn(async () => []) }));
vi.mock('@/services/history', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/history')>()),
  historyGet: vi.fn(async () => ({ undo: null, redo: null })), historyUndo: vi.fn(), historyRedo: vi.fn(), editMenuSet: vi.fn(async () => undefined),
}));
vi.mock('@/services/previews', () => ({ setPreviewFocus: vi.fn() }));
vi.mock('@/services/export', () => ({ integrationKind: vi.fn(async () => null), onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/services/items', () => ({
  searchItems: vi.fn(async () => []), searchItemsShop: vi.fn(async () => []), nextSku: vi.fn(async () => 'SKU-1'), createItem: vi.fn(), adoptItem: vi.fn(),
  listItemTypes: vi.fn(async () => ['Sideboard']), refreshItem: vi.fn(),
}));
vi.mock('@/features/form/FormDialog', () => ({ FormDialog: () => null }));
vi.mock('@/features/publish/NotificationsDrawer', () => ({ NotificationsDrawer: () => null }));
vi.mock('@/features/publish/PublishProgress', () => ({ PublishProgress: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => null }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => null }));
vi.mock('@/features/shell/CameraDot', () => ({ CameraDot: () => null }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null }));
vi.mock('@/features/sessions/HoverPreview', () => ({ HoverPreview: ({ children }: { children: React.ReactNode }) => children, Thumb: () => null }));
vi.mock('sonner', () => ({ toast: Object.assign(vi.fn(), { error: vi.fn(), success: vi.fn(), loading: vi.fn(), dismiss: vi.fn() }) }));

import { qk, windowClient } from '@/lib/query';
import { measuringOpen, sessionSequenceBegin, type MeasuringSnapshot } from '@/services/measuring';
import { getSessionView, movePhotos } from '@/services/photos';
import { listSessions, sessionRow, sessionsPage } from '@/services/sessions';
import { getTemplateView } from '@/services/templates';
import { MeasuringHost } from '@/features/measuring/MeasuringHost';
import { TapeButton } from '@/features/measuring/TapeButton';
import { snapshotOf, stepOf } from '@/features/measuring/__tests__/fixtures';
import { measuringEvents, resetMeasuringEvents } from '@/features/measuring/__tests__/serviceMock';
import { answerFromList } from '@/features/sessions/__tests__/pageFromList';
import { SessionsPage } from '@/features/sessions/SessionsPage';
import { Header } from '@/features/shell/Header';
import { PhotoPanel } from '../PhotoPanel';
import { WorkspacePage } from '../WorkspacePage';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };

/** Sessions A (Oak sideboard) and B (Walnut desk), each with two photos. */
const A = 5;
const B = 7;
const TITLES: Record<number, string> = { [A]: 'Oak sideboard', [B]: 'Walnut desk' };
/** The fake Mac's photos and revision per session (a move changes both). */
const mac: { photos: Record<number, number[]>; rev: number } = { photos: {}, rev: 30 };
const PHOTOS: Record<number, number[]> = { [A]: [51, 52], [B]: [71, 72] };

function photo(id: number, sessionId: number, position: number): Photo {
  return {
    id, session_id: sessionId, classification: 'main', position, captured_at: id * 10, original_preview_path: null, adjusted_preview_path: null, thumbnail_path: null,
    composition: { photo_id: id, kind: 'normal', shape: '1:1', orientation: 'named', quarter_turns: 0, flip: 'none', straighten: 0, rect: null, frame: null, frame_source: null, origin: 'default', revision: 0, state: 'ok', review_reason: null, updated_at: 0 },
    orientation: 1, source: 'capture', integrity: 'ok', upload_state: null, quick_preview_path: null, exposure_id: null,
  };
}
const sessionView = (sessionId: number, dimensionsToTake: string[] = []): SessionView => ({
  rev: mac.rev,
  session: { id: sessionId, item_id: sessionId * 10, published_at: null, arranged_at: null, published_seq: 0, change_seq: 0, dirty: false, last_activity_at: 0, created_at: 0, photo_count: 2, unreviewed_count: 0, main_count: 2, condition_count: 0, publish: null, changes: null },
  item: null,
  photos: (mac.photos[sessionId] ?? PHOTOS[sessionId]).map((id, index) => photo(id, sessionId, index + 1)),
  dimensions_to_take: dimensionsToTake,
} as unknown as SessionView);
const templateView = (): TemplateView => ({ rev: mac.rev, templated: false, template_id: null, containers: [], photos: [], differs: 0, can_shift_back: false, next_shot: null, rule_name: null, item_type: '', incoming: [] });
function row(id: number): SessionRowResponse_Serialize {
  return {
    id, sku: `SKU-${id}`, item_type: '', title: TITLES[id], main_count: 2, condition_count: 0, unreviewed_count: 0, status: 'in_progress',
    label: { kind: 'in_progress', value: 0 }, progress: null, last_activity_at: 0, created_at: 0, cover_preview_path: null, cover_pending: false,
    arranged: false, publish: null, changes: null,
  };
}
const LIST: SessionList = { groups: [{ label: 'Today', rows: [row(A), row(B)] }], counts: { open: 2, published: 0, all: 2 }, unassigned_count: 0 };

beforeEach(() => {
  Object.assign(mac, { photos: { ...PHOTOS }, rev: 30 });
  vi.mocked(getSessionView).mockImplementation(async id => sessionView(id, ['Depth']));
  vi.mocked(getTemplateView).mockImplementation(async () => templateView());
  vi.mocked(listSessions).mockResolvedValue(LIST);
  vi.mocked(sessionRow).mockImplementation(async id => LIST.groups[0].rows.find(candidate => candidate.id === id) ?? null);
  answerFromList(sessionsPage, listSessions);
});
afterEach(() => { cleanup(); vi.clearAllMocks(); resetMeasuringEvents(); });

const button = () => screen.queryByRole('button', { name: 'Dimensions to take' });
const popup = () => screen.queryByRole('dialog', { name: 'Sideboard' });

describe('DS13·C6 "Dimensions to take" on the session header', () => {
  function panel() {
    render(<>
      <PhotoPanel photos={[]} templateView={null} sessionId={B} onFold={() => undefined} onImport={async () => undefined}
        sessionsOpen={false} onToggleSessions={() => undefined} activeId={null} selection={new Set()} onOpen={() => undefined} onToggleSelected={() => undefined} onMenu={() => undefined} />
      <MeasuringHost />
    </>);
  }
  const keep = (dimensionsToTake: string[]) => act(() => { windowClient().setQueryData(qk.sessionView(B), sessionView(B, dimensionsToTake)); });

  it('ds13_c6_shown_while_depth_is_missing_gone_when_empty_and_it_starts_dimensions', async () => {
    panel();
    await keep(['Depth']);
    expect(within(screen.getByRole('complementary', { name: 'Photos' })).getByRole('button', { name: 'Dimensions to take' })).toBeInTheDocument();
    await keep([]);
    expect(button()).toBeNull();

    await keep(['Depth']);
    await waitFor(() => expect(measuringEvents.measuring.length).toBeGreaterThan(0));
    const measuring: MeasuringSnapshot = snapshotOf({
      rev: 10, run: {
        session_id: B, origin: 'new_session', header: { item_type: 'Sideboard', id_line: 'SKU-7' }, page: 'dimensions', phase: 'ready', position: { key: 'depth', entry: null },
        steps: [stepOf({ index: 0, label: 'Depth', required: true, blocks: true })], empty_count: 1, blocking: ['Depth'],
      },
    });
    vi.mocked(sessionSequenceBegin).mockResolvedValue({ page: 'dimensions', measuring } as Awaited<ReturnType<typeof sessionSequenceBegin>>);
    fireEvent.click(button()!);
    await waitFor(() => expect(popup()).not.toBeNull());
    expect(sessionSequenceBegin).toHaveBeenCalledExactlyOnceWith(B, 'dimensions_to_take');
    expect(within(popup()!).getByText('0 of 1 measured')).toBeInTheDocument();
    expect(within(popup()!).getByRole('button', { name: 'Open session' })).toBeDisabled();
  });
});

describe('DS13·C7 other ways into a session start no sequence', () => {
  /** The window as `App` composes it: the header, then the Sessions page or the session's workspace. */
  function Window() {
    const [sessionId, setSessionId] = useState<number | undefined>(undefined);
    return <>
      <Header sessionId={sessionId} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} />
      {sessionId === undefined
        ? <SessionsPage navigate={setSessionId} />
        : <WorkspacePage key={sessionId} sessionId={sessionId} assignOpen={false} onAssignOpenChange={() => undefined} navigate={setSessionId} />}
    </>;
  }
  const listRow = (sessionId: number) => [...document.querySelectorAll<HTMLElement>('button.row-main')].find(element => element.textContent?.includes(TITLES[sessionId]));
  const shownPhotos = () => [...document.querySelectorAll('.photo-panel [data-photo-id]')].map(tile => Number(tile.getAttribute('data-photo-id')));

  it('ds13_c7a_opening_from_the_list_and_moving_photos_start_no_sequence', async () => {
    vi.mocked(movePhotos).mockImplementation(async (ids, target) => {
      mac.photos = { ...mac.photos, [A]: mac.photos[A].filter(id => !ids.includes(id)), [target]: [...mac.photos[target], ...ids] };
      mac.rev += 1;
      return { sessions: [], active_photo_id: null, rev: mac.rev } as never;
    });
    render(<Window />);
    await waitFor(() => expect(listRow(A)).toBeDefined());
    fireEvent.click(listRow(A)!);
    await waitFor(() => expect(shownPhotos()).toEqual(PHOTOS[A]));
    // The reminder shows (its missing values), and nothing was started by opening the session.
    expect(button()).not.toBeNull();

    fireEvent.contextMenu(document.querySelector('.photo-panel [data-photo-id="51"]')!);
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Move to session…' }));
    const picker = await screen.findByRole('dialog', { name: 'Move to session' });
    fireEvent.click(await within(picker).findByText(TITLES[B]));
    await waitFor(() => expect(movePhotos).toHaveBeenCalledWith([51], B, expect.any(String)));
    await act(async () => { await new Promise(resolve => setTimeout(resolve, 20)); });
    expect(sessionSequenceBegin).not.toHaveBeenCalled();
    expect(measuringOpen).not.toHaveBeenCalled();
  });

  it('ds13_c7b_the_tape_button_opens_measuring_as_today', async () => {
    vi.mocked(measuringOpen).mockResolvedValue(snapshotOf({ rev: 10, run: { session_id: B, origin: 'tool', header: { item_type: 'Sideboard', id_line: 'SKU-7' }, page: 'properties' } }));
    render(<><TapeButton sessionId={B} itemType="Sideboard" /><MeasuringHost /></>);
    fireEvent.click(screen.getByRole('button', { name: 'Measure with the tape' }));
    await waitFor(() => expect(popup()).not.toBeNull());
    expect(measuringOpen).toHaveBeenCalledExactlyOnceWith(B);
    expect(sessionSequenceBegin).not.toHaveBeenCalled();
    expect(within(popup()!).getByRole('button', { name: 'Continue to measure' })).toBeInTheDocument();
  });
});
