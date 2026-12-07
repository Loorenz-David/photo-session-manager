import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { SessionList } from '@/services/sessions';
import type { PreviewDto } from '@/services/publish';

vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), listSessions: vi.fn(), sessionsPage: vi.fn(), previewUrl: (path: string) => path }));
vi.mock('@/services/publish', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/publish')>()), publishPreview: vi.fn(), publishConfirm: vi.fn() }));
vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchOverview: vi.fn(async () => []) }));
vi.mock('@/services/photos', () => ({ getSessionView: vi.fn() }));
vi.mock('@/services/attributes', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/attributes')>()), getForm: vi.fn() }));
vi.mock('@/services/events', () => ({ onSessionsChanged: vi.fn(async () => () => undefined), onResearchChanged: vi.fn(async () => () => undefined) }));
vi.mock('@/features/sessions/HoverPreview', () => ({ HoverPreview: ({ children }: { children: React.ReactNode }) => children, Thumb: () => null }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn(), loading: vi.fn() } }));

import { SessionsPage } from '../SessionsPage';
import { listSessions, sessionsPage } from '@/services/sessions';
import { publishPreview, publishConfirm, confirmedText, shownOf, withheldLine } from '@/services/publish';
import { getSessionView } from '@/services/photos';
import { getForm } from '@/services/attributes';
import { answerFromList } from './pageFromList';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
const names = ['Chair', 'Table', 'Lamp'];
const rows = [4, 5, 6].map((id, i) => ({ id, sku: `S${id}`, item_type: names[i], title: names[i], main_count: 1, condition_count: 0, unreviewed_count: 0, status: 'ready', label: { kind: 'ready' }, progress: null, last_activity_at: Date.now(), created_at: Date.now(), cover_preview_path: null, cover_pending: false, arranged: false, publish: null, changes: null }));
const list = { groups: [{ label: 'Today', rows }], counts: { open: 3, published: 0, all: 3 }, unassigned_count: 0 } as SessionList;
const preview: PreviewDto = { summary: 'Publish three items', items: [4, 5, 6].map((session_id, i) => ({ session_id, name: names[i], sku: `S${session_id}`, main: [session_id], condition: [], main_thumbnails: [null], condition_thumbnails: [], details_filled: 1, details_total: 2, unreviewed: 0, announced_removals: [], create_item: true, n_withheld: session_id === 5 ? 2 : 0, conflicts: [], researching: session_id === 6 })) };
beforeEach(() => { vi.mocked(listSessions).mockResolvedValue(list); answerFromList(sessionsPage, listSessions); vi.mocked(publishPreview).mockResolvedValue(preview); vi.mocked(publishConfirm).mockResolvedValue(1); });
afterEach(() => { cleanup(); vi.clearAllMocks(); });
async function selectAndOpen() {
  render(<SessionsPage navigate={() => undefined} />);
  for (const name of names) fireEvent.click(await screen.findByRole('checkbox', { name: `Select ${name}` }));
  fireEvent.click(screen.getByRole('button', { name: 'Review & publish 3' }));
  return screen.findByRole('dialog', { name: 'Review publish' });
}

it('cr1_c4a_selection_opens_one_confirmation_without_forms', async () => {
  await selectAndOpen();
  await waitFor(() => expect(publishPreview).toHaveBeenCalledExactlyOnceWith([4, 5, 6]));
  expect(getForm).not.toHaveBeenCalled(); expect(getSessionView).not.toHaveBeenCalled();
  expect(screen.queryByRole('button', { name: 'Confirm & next' })).not.toBeInTheDocument();
});

it('cr1_c4b_each_preview_item_has_its_heading_and_warnings', async () => {
  const dialog = await selectAndOpen();
  await within(dialog).findByText('Chair · S4');
  expect([...dialog.querySelectorAll('[data-session] h3')].map(heading => heading.textContent)).toEqual(['Chair · S4', 'Table · S5', 'Lamp · S6']);
  expect(within(dialog.querySelector('[data-session="5"]') as HTMLElement).getByText(withheldLine(2))).toBeInTheDocument();
  expect(within(dialog.querySelector('[data-session="6"]') as HTMLElement).getByText('Research is still running for this item. Its suggestions are not in this publish unless you wait.')).toBeInTheDocument();
});

it('cr1_c4c_confirm_publishes_all_and_clears_selection', async () => {
  const dialog = await selectAndOpen();
  fireEvent.click(await within(dialog).findByRole('button', { name: 'Publish 3 images' }));
  await waitFor(() => expect(publishConfirm).toHaveBeenCalledExactlyOnceWith([4, 5, 6], confirmedText(preview), shownOf(preview)));
  await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Review publish' })).not.toBeInTheDocument());
  expect(screen.queryByRole('toolbar', { name: 'Selected sessions' })).not.toBeInTheDocument();
  expect(sessionsPage).toHaveBeenCalledTimes(2);
});

it('cr1_c4d_cancel_keeps_the_selection', async () => {
  const dialog = await selectAndOpen();
  fireEvent.click(await within(dialog).findByRole('button', { name: 'Cancel' }));
  expect(publishConfirm).not.toHaveBeenCalled();
  await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Review publish' })).not.toBeInTheDocument());
  expect(screen.getByRole('toolbar', { name: 'Selected sessions' })).toHaveTextContent('3 selected');
});
