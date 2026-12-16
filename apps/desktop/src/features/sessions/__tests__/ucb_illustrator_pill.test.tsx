import '@testing-library/jest-dom/vitest';
import { act, cleanup, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { SessionResearch } from '@/services/research';
import type { SessionList, SessionRow as SessionRowData } from '@/services/sessions';
import type { LabelRow as LabelRowData } from '@/services/labels';

// UCb·C5–C6 (book 08D §27.6; master plan uc illustrator §4.4, §6 QS.4, QS.6): the illustrator pill in the sessions list
// row, the session header and the labels list row, and the one-time "Drawings ready" notice. `services/research`
// (`researchOverview`), `services/events` and sonner mocked; the outcome is what is shown and the toasts raised.

let refresh: (() => void) | undefined;
vi.mock('@/services/research', () => ({ researchOverview: vi.fn() }));
vi.mock('@/services/events', () => ({
  onSessionsChanged: vi.fn(async (handler: () => void) => { refresh = handler; return () => undefined; }),
}));
vi.mock('@/services/sessions', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/sessions')>()),
  sessionRow: vi.fn(), arrangeNext: vi.fn(),
}));
vi.mock('@/services/export', () => ({ integrationKind: vi.fn(async () => null), onExportProgress: vi.fn(async () => () => undefined), openExportFolder: vi.fn(), runExport: vi.fn() }));
vi.mock('@/features/publish/usePublish', () => ({ usePublish: () => ({ failedCount: 0, label: null, notifications: [], refresh: async () => undefined }) }));
vi.mock('@/features/publish/NotificationsDrawer', () => ({ NotificationsDrawer: () => null }));
vi.mock('@/features/publish/PublishProgress', () => ({ PublishProgress: () => null }));
vi.mock('@/features/settings/StorageSection', () => ({ DiskWarning: () => null }));
vi.mock('@/features/history/HistoryButtons', () => ({ HistoryButtons: () => null }));
vi.mock('@/features/shell/CameraDot', () => ({ CameraDot: () => null }));
vi.mock('@/features/shell/ThemeToggle', () => ({ ThemeToggle: () => null }));
vi.mock('@/features/sessions/HoverPreview', () => ({ HoverPreview: ({ children }: { children: React.ReactNode }) => children, Thumb: () => null }));
vi.mock('@/features/sessions/StatusPill', () => ({ StatusPill: () => null }));
vi.mock('@/features/sessions/DeleteSession', () => ({ SessionActionsMenu: () => null }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn(), loading: vi.fn() } }));

import { toast } from 'sonner';
import { Header } from '@/features/shell/Header';
import { LabelRow } from '@/features/labels/LabelRow';
import { researchOverview } from '@/services/research';
import { sessionRow } from '@/services/sessions';
import { forgetViews } from '@/lib/instant/changes';
import { IllustratorToasts, illustratorLabel } from '../ResearchPill';
import { SessionRow } from '../SessionRow';

type Illustrator = NonNullable<SessionResearch['illustrator']>;
type Row = SessionList['groups'][number]['rows'][number];

beforeEach(() => { refresh = undefined; });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

const drawings = (partial: Partial<Illustrator>): Illustrator => ({ state: 'done', before: null, needs: 0, failed: 0, sku: 'Ch3-151226', ...partial });
/** A session listed by research (AI done), its writer idle, and its drawings in `illustrator`. */
const research = (illustrator: Partial<Illustrator> | null, session_id = 5, state = 'done'): SessionResearch =>
  ({ session_id, state, position: null, to_review: 0, reason: null, writer: null, illustrator: illustrator === null ? undefined : drawings(illustrator) }) as SessionResearch;
const row = { id: 5, sku: 'Ch3-151226', item_type: 'Chair', title: 'Chair', main_count: 1, condition_count: 0, unreviewed_count: 0, status: 'ready',
  label: { kind: 'ready' }, progress: null, last_activity_at: 1, created_at: 1, cover_preview_path: null, publish: null, arranged: false } as Row;

/** The pills of a sessions list row for `illustrator`, in order. */
function rowPills(illustrator: Partial<Illustrator>): string[] {
  const shown = render(<SessionRow row={row} selected={false} onToggle={() => undefined} onOpen={() => undefined} now={1} research={research(illustrator)} />);
  const pills = Array.from(shown.container.querySelectorAll('.row-pills .pill')).map(pill => pill.textContent ?? '');
  shown.unmount();
  return pills;
}

it('ucb_c5a_drawing_pill_with_its_dot_beside_research_and_writer', () => {
  const shown = render(<SessionRow row={row} selected={false} onToggle={() => undefined} onOpen={() => undefined} now={1}
    research={{ ...research({ state: 'drawing' }), state: 'researching', writer: { state: 'writing', sku: 'Ch3-151226' } } as SessionResearch} />);
  const pills = Array.from(shown.container.querySelectorAll('.row-pills .pill'));
  expect(pills.map(pill => pill.textContent)).toEqual(['AI researching…', 'Writing texts…', 'Drawing…']);
  expect(pills[2]).toHaveClass('pill', 'research-pill');
  expect(pills[2].querySelector('.research-pill-dot')).not.toBeNull();
});

it('ucb_c5b_waiting_pill_says_its_place_in_line', () => {
  expect(rowPills({ state: 'waiting', before: 2 })).toEqual(['AI done', 'Drawing waits · 2 before it']);
  expect(rowPills({ state: 'waiting', before: 0 })).toEqual(['AI done', 'Drawing waits · next']);
});

it('ucb_c5c_needs_you_failed_and_done', () => {
  expect(rowPills({ state: 'needs_you', needs: 3 })).toEqual(['AI done', 'Drawings need you · 3']);
  expect(rowPills({ state: 'failed', failed: 1 })).toEqual(['AI done', 'Drawing failed']);
  expect(rowPills({ state: 'failed', failed: 2 })).toEqual(['AI done', '2 drawings failed']);
  expect(rowPills({ state: 'done' })).toEqual(['AI done']);
});

it('ucb_c5d_the_session_header_shows_the_pill', async () => {
  vi.mocked(sessionRow).mockResolvedValue({ id: 5, sku: 'Ch3-151226', item_type: 'Chair', title: 'Chair', arranged: false, label: { kind: 'ready' } } as SessionRowData);
  // A session listed only for its drawings: research says nothing (A24's `none`).
  vi.mocked(researchOverview).mockResolvedValue([research({ state: 'waiting', before: 1 }, 5, 'none')]);
  render(<Header sessionId={5} theme="light" onThemeChange={() => undefined} onNewSession={() => undefined} onDetails={() => undefined} onReview={() => undefined} />);
  expect(await screen.findByText('Drawing waits · 1 before it')).toHaveClass('pill', 'research-pill');
});

it('ucb_c5e_a_label_row_shows_the_same_pill', () => {
  const label: LabelRowData = {
    product_id: '9', commerce_id: 'gid://shopify/Product/9', sku: 'Ch3-151226', title: 'Chair', product_type: 'Chairs', price_minor: 890000,
    marker: { status: 'not_printed', printed_at: null, has_price: true, reset: null }, created_at: 1, picture_path: null,
    session: { ...row, cover_pending: false, changes: null } as LabelRowData['session'],
  };
  const shown = render(<LabelRow row={label} now={1} selected={false} onToggle={() => undefined} navigate={() => undefined}
    pictures={{ cover: () => undefined, search: () => undefined }} research={research({ state: 'drawing' })} labelsAccess={null} onChanged={() => undefined} />);
  const pill = within(shown.container.querySelector('.row-pills') as HTMLElement).getByText('Drawing…');
  expect(pill).toHaveClass('pill', 'research-pill');
  expect(pill.querySelector('.research-pill-dot')).not.toBeNull();
});

it('ucb_c5e_word_table', () => {
  expect(illustratorLabel(drawings({ state: 'drawing' }))).toBe('Drawing…');
  expect(illustratorLabel(drawings({ state: 'waiting', before: 3 }))).toBe('Drawing waits · 3 before it');
  expect(illustratorLabel(drawings({ state: 'waiting', before: 0 }))).toBe('Drawing waits · next');
  expect(illustratorLabel(drawings({ state: 'needs_you', needs: 1 }))).toBe('Drawings need you · 1');
  expect(illustratorLabel(drawings({ state: 'failed', failed: 1 }))).toBe('Drawing failed');
  expect(illustratorLabel(drawings({ state: 'failed', failed: 4 }))).toBe('4 drawings failed');
  expect(illustratorLabel(drawings({ state: 'done' }))).toBeNull();
  expect(illustratorLabel(undefined)).toBeNull();
});

/** A new app run: the window's kept answers and its bridge start over (as `forgetViews` does between tests). */
function restart() {
  cleanup();
  vi.clearAllMocks();
  forgetViews();
  refresh = undefined;
}

/** Mounts the notices over `first`, then answers each of `next` in turn on a change message. */
async function overviewReads(first: SessionResearch[], ...next: SessionResearch[][]) {
  vi.mocked(researchOverview).mockResolvedValue(first);
  render(<IllustratorToasts />);
  await waitFor(() => expect(refresh).toBeDefined());
  await waitFor(() => expect(researchOverview).toHaveBeenCalledTimes(1));
  for (const [at, answer] of next.entries()) {
    vi.mocked(researchOverview).mockResolvedValue(answer);
    await act(async () => refresh!());
    await waitFor(() => expect(researchOverview).toHaveBeenCalledTimes(at + 2));
    await act(async () => undefined);
  }
}

it('ucb_c6a_drawings_ready_once', async () => {
  await overviewReads([research({ state: 'drawing' })], [research({ state: 'needs_you', needs: 1 })], [research({ state: 'needs_you', needs: 1 })]);
  expect(vi.mocked(toast.success).mock.calls).toEqual([['Drawings ready for Ch3-151226']]);
  expect(toast.error).not.toHaveBeenCalled();
});

it('ucb_c6b_no_toast_on_load_or_failure_one_when_the_row_goes', async () => {
  await overviewReads([research({ state: 'done' })], [research({ state: 'done' })]);
  expect(toast.success).not.toHaveBeenCalled();
  restart();

  await overviewReads([research({ state: 'drawing' }, 6)], [research({ state: 'failed', failed: 1 }, 6)]);
  expect(toast.success).not.toHaveBeenCalled();
  restart();

  await overviewReads([research({ state: 'waiting', before: 0, sku: 'Ta1-161226' }, 8)], []);
  expect(vi.mocked(toast.success).mock.calls).toEqual([['Drawings ready for Ta1-161226']]);
});
