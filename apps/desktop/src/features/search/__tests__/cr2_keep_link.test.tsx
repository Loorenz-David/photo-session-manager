import '@testing-library/jest-dom/vitest';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
vi.mock('@/services/search', () => ({
  sourceField: vi.fn(async () => ({ key: 'custom.sources', label: 'Sources', kind: 'list' })),
  keepLink: vi.fn(async () => ({ outcome: 'added', stored: null, previous: null })),
  placeBrowser: vi.fn(async () => undefined), goTo: vi.fn(async () => undefined), browserStep: vi.fn(async () => undefined), startLens: vi.fn(async () => undefined), giveUpLens: vi.fn(), lensResults: vi.fn(async () => false), readSelection: vi.fn(async () => ({ selection: { text: 'Wegner', url: 'https://www.pamono.se/x', title: 'Chair' }, refused: null })), researchMatches: vi.fn(async () => []), visualSearch: vi.fn(async () => []), savedPages: vi.fn(async () => []), savePage: vi.fn(), removePage: vi.fn(), putText: vi.fn(async () => ({ stored: {}, previous: null })), putBack: vi.fn(async () => undefined), putValue: vi.fn(async () => ({ stored: {}, previous: null })), zoomPage: vi.fn(), closeTab: vi.fn(), openAiReview: vi.fn(), askAi: vi.fn(), onSearchEvents: vi.fn(),
}));
vi.mock('@/services/photos', () => ({ getSessionView: vi.fn() }));
vi.mock('@/services/attributes', () => ({ getForm: vi.fn() }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => path }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn(), message: vi.fn() } }));
vi.mock('@/components/ui/sonner', () => ({ Toaster: () => null }));
import { SearchWindow } from '../SearchWindow';
import * as search from '@/services/search';
import { getSessionView } from '@/services/photos';
import { getForm } from '@/services/attributes';
import { toast } from 'sonner';

globalThis.ResizeObserver ??= class { observe() {} unobserve() {} disconnect() {} };
type Handlers = { page: (event: { session_id: number; tab: number; url: string; title: string; loading: boolean }) => void };
let handlers: Handlers;
const baseView = { session: { id: 7 }, item: { id: 8, item_type: 'Chair', title: 'Chair', sku: 'C-1' }, photos: [{ id: 12, classification: 'main', position: 1, captured_at: 1, adjusted_preview_path: '/p.jpg', original_preview_path: null, thumbnail_path: null, orientation: null, source: 'capture', integrity: 'ok', composition: { quarter_turns: 0, flip: 'none' } }] };
const definition = { key: 'custom.designer', label: 'Designer', writable: true, core_type: 'text', group: 'details', integration: 'shopify', choices: [], validations: '{}', description: null };
const form = { item_id: 8, groups: [{ group: 'details', fields: [{ definition, value: null, is_default: false, is_severity: false, selected: null, default: null, saved: [] }], filled: 0, total: 1 }] };
beforeEach(() => {
  vi.mocked(getSessionView).mockResolvedValue(baseView as never);
  vi.mocked(getForm).mockResolvedValue(form as never);
  vi.mocked(search.sourceField).mockResolvedValue({ key: 'custom.sources', label: 'Sources', kind: 'list' });
  vi.mocked(search.onSearchEvents).mockImplementation(async (_sid, next) => { handlers = next as Handlers; return () => undefined; });
  vi.mocked(search.readSelection).mockResolvedValue({ selection: { text: 'Wegner', url: 'https://www.pamono.se/x', title: 'Chair' }, refused: null });
  vi.mocked(search.keepLink).mockResolvedValue({ outcome: 'added', stored: null, previous: null });
});
afterEach(() => { cleanup(); vi.clearAllMocks(); });
async function open(url = 'https://www.pamono.se/x#a') {
  render(<SearchWindow sessionId={7} initialPhotoId={12} />);
  await waitFor(() => expect(handlers).toBeDefined());
  await act(async () => handlers.page({ session_id: 7, tab: 1, url, title: 'Chair', loading: false }));
  await screen.findByRole('button', { name: 'Put in Designer' });
}
async function put() { fireEvent.click(screen.getByRole('button', { name: 'Put in Designer' })); await waitFor(() => expect(search.putText).toHaveBeenCalled()); }
it('cr2_c10a_without_a_source_field_there_is_no_keep_action_or_question', async () => {
  vi.mocked(search.sourceField).mockResolvedValue(null);
  await open(); await put();
  expect(screen.queryByRole('button', { name: 'Keep link' })).toBeNull();
  expect(toast.message).not.toHaveBeenCalledWith(expect.stringContaining('Keep this page'), expect.anything());
});
it('cr2_c10b_keep_link_uses_page_address_and_undo', async () => {
  await open();
  fireEvent.click(screen.getByRole('button', { name: 'Keep link' }));
  await waitFor(() => expect(search.keepLink).toHaveBeenCalledWith(7, 'https://www.pamono.se/x'));
  const [title, options] = vi.mocked(toast.success).mock.calls.at(-1)! as unknown as [string, { action: { onClick: () => void } }];
  expect(title).toBe('Link kept in Sources');
  options.action.onClick();
  await waitFor(() => expect(search.putBack).toHaveBeenCalledWith(7, 'custom.sources', null));
});
it('cr2_c10c_google_pages_cannot_be_kept_or_prompted', async () => {
  await open('https://www.google.com/search?q=chair');
  for (const url of ['https://www.google.com/search?q=chair', 'https://lens.google.com/upload', 'https://consent.google.com/x']) {
    act(() => handlers.page({ session_id: 7, tab: 1, url, title: 'Google', loading: false }));
    expect(screen.getByRole('button', { name: 'Keep link' })).toBeDisabled();
    fireEvent.click(await screen.findByRole('button', { name: 'Put in Designer' }));
    await waitFor(() => expect(search.putText).toHaveBeenCalled());
  }
  expect(vi.mocked(toast.message).mock.calls.some(([title]) => String(title).startsWith('Keep this page'))).toBe(false);
});
it('cr2_c10d_put_in_asks_once_and_keep_calls_the_command', async () => {
  await open(); await put();
  const [title, options] = vi.mocked(toast.message).mock.calls.at(-1)! as unknown as [string, { action: { onClick: () => void } }];
  expect(title).toBe("Keep this page's link in Sources?");
  options.action.onClick();
  await waitFor(() => expect(search.keepLink).toHaveBeenCalledWith(7, 'https://www.pamono.se/x'));
});
it('cr2_c10e_no_answer_still_asks_once_per_page', async () => {
  await open(); await put();
  const first = vi.mocked(toast.message).mock.calls.filter(([title]) => String(title).startsWith('Keep this page')).length;
  fireEvent.click(await screen.findByRole('button', { name: 'Put in Designer' }));
  await waitFor(() => expect(search.putText).toHaveBeenCalledTimes(2));
  expect(vi.mocked(toast.message).mock.calls.filter(([title]) => String(title).startsWith('Keep this page'))).toHaveLength(first);
  act(() => handlers.page({ session_id: 7, tab: 1, url: 'https://www.pamono.se/y', title: 'Another', loading: false }));
  fireEvent.click(await screen.findByRole('button', { name: 'Put in Designer' }));
  await waitFor(() => expect(vi.mocked(toast.message).mock.calls.filter(([title]) => String(title).startsWith('Keep this page'))).toHaveLength(first + 1));
  act(() => handlers.page({ session_id: 7, tab: 1, url: 'https://www.pamono.se/x', title: 'Chair', loading: false }));
  fireEvent.click(await screen.findByRole('button', { name: 'Put in Designer' }));
  await waitFor(() => expect(search.putText).toHaveBeenCalledTimes(4));
  expect(vi.mocked(toast.message).mock.calls.filter(([title]) => String(title).startsWith('Keep this page'))).toHaveLength(first + 1);
});
it('cr2_c10f_manual_keep_suppresses_later_question', async () => {
  await open(); fireEvent.click(screen.getByRole('button', { name: 'Keep link' }));
  await waitFor(() => expect(search.keepLink).toHaveBeenCalled());
  await put();
  expect(vi.mocked(toast.message).mock.calls.some(([title]) => String(title).startsWith('Keep this page'))).toBe(false);
});
it('cr2_c10h_already_link_toasts_without_undo', async () => {
  vi.mocked(search.keepLink).mockResolvedValue({ outcome: 'already', stored: null, previous: null });
  await open(); fireEvent.click(screen.getByRole('button', { name: 'Keep link' }));
  await waitFor(() => expect(toast.message).toHaveBeenCalledWith('Already in Sources'));
  expect(toast.success).not.toHaveBeenCalledWith(expect.stringContaining('Link kept'), expect.anything());
});
it('cr2_c10i_existing_address_suppresses_question', async () => {
  vi.mocked(getForm).mockResolvedValue({ ...form, groups: [{ ...form.groups[0], fields: [form.groups[0].fields[0], { ...form.groups[0].fields[0], definition: { ...definition, key: 'custom.sources', label: 'Sources', core_type: 'tags' }, value: { value: '["https://www.pamono.se/x"]' } }] }] } as never);
  await open(); await put();
  expect(vi.mocked(toast.message).mock.calls.some(([title]) => String(title).startsWith('Keep this page'))).toBe(false);
});
it('cr2_c10g_accepted_fill_from_ask_ai_prompts_for_the_page', async () => {
  vi.mocked(search.askAi).mockResolvedValue({ suggested: [{ key: 'custom.designer', label: 'Designer', value: 'Wegner' }], not_written: [], answer: null, found: [], cost_micro_usd: 0 });
  await open();
  fireEvent.click(screen.getByRole('button', { name: /Ask AI/ }));
  fireEvent.click(screen.getByRole('radio', { name: /Fill fields/ }));
  fireEvent.change(screen.getByLabelText('Instruction for AI'), { target: { value: 'Who designed it?' } });
  fireEvent.click(screen.getByRole('button', { name: 'Send to AI' }));
  await waitFor(() => expect(toast.message).toHaveBeenCalledWith("Keep this page's link in Sources?", expect.anything()));
});
it('cr2_c10g_answer_mode_put_in_also_prompts_for_its_page', async () => {
  vi.mocked(search.askAi).mockResolvedValue({ suggested: [], not_written: [], answer: 'Wegner', found: [{ key: 'custom.designer', label: 'Designer', value: 'Wegner', value_json: '"Wegner"', quote: 'Wegner' }], cost_micro_usd: 0 });
  await open('https://www.pamono.se/r');
  fireEvent.click(screen.getByRole('button', { name: /Ask AI/ }));
  fireEvent.change(screen.getByLabelText('Instruction for AI'), { target: { value: 'Who designed it?' } });
  fireEvent.click(screen.getByRole('button', { name: 'Send to AI' }));
  const card = await screen.findByRole('region', { name: 'AI answer' });
  expect(card).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: /Put “Wegner” in Designer/ }));
  await waitFor(() => expect(search.putValue).toHaveBeenCalledWith(7, 'custom.designer', '"Wegner"'));
  await waitFor(() => expect(toast.message).toHaveBeenCalledWith("Keep this page's link in Sources?", expect.anything()));
});
