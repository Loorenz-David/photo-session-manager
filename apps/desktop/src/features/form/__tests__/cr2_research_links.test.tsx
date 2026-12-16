import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
vi.mock('@/services/search', () => ({ openSearchWindowOnUrl: vi.fn(async () => undefined) }));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn(async () => undefined) }));
vi.mock('sonner', () => ({ toast: { error: vi.fn() } }));
vi.mock('@/features/form/ProductNote', () => ({ ProductNote: () => null }));
import { ResearchLink } from '@/components/ResearchLink';
import { ResearchPanel } from '@/features/form/ResearchPanel';
import { AiPopover } from '@/features/form/AiPopover';
import { openSearchWindowOnUrl } from '@/services/search';
import { openUrl } from '@tauri-apps/plugin-opener';
import { toast } from 'sonner';
const url = 'https://www.pamono.se/x';
afterEach(() => { cleanup(); vi.clearAllMocks(); });
it('cr2_c5a_plain_source_link_opens_search_window', () => {
  render(<ResearchLink sessionId={5} href={url} />);
  fireEvent.click(screen.getByRole('link'));
  expect(openSearchWindowOnUrl).toHaveBeenCalledExactlyOnceWith(5, url);
  expect(openUrl).not.toHaveBeenCalled();
});
it('cr2_c5a_ai_popover_source_opens_search_window', async () => {
  render(<AiPopover sessionId={5} label="Designer" value={{ item_id: 8, key: 'designer', value: '"Wegner"', valid: true, provenance: 'ai', ai_confidence: 'high', ai_status: 'suggested', ai_reason: 'Found on dealer page', ai_sources: [url], ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true }}
    onLooksRight={async () => undefined} onClear={async () => undefined} onSeeResearch={() => undefined} />);
  fireEvent.click(screen.getByRole('button'));
  fireEvent.click(await screen.findByRole('link', { name: url }));
  expect(openSearchWindowOnUrl).toHaveBeenCalledExactlyOnceWith(5, url);
  expect(openUrl).not.toHaveBeenCalled();
});
it('cr2_c5b_command_click_in_ai_popover_uses_browser', async () => {
  render(<AiPopover sessionId={5} label="Designer" value={{ item_id: 8, key: 'designer', value: '"Wegner"', valid: true, provenance: 'ai', ai_confidence: 'high', ai_status: 'suggested', ai_reason: null, ai_sources: [url], ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true }}
    onLooksRight={async () => undefined} onClear={async () => undefined} onSeeResearch={() => undefined} />);
  fireEvent.click(screen.getByRole('button'));
  fireEvent.click(await screen.findByRole('link', { name: url }), { metaKey: true });
  await waitFor(() => expect(openUrl).toHaveBeenCalledExactlyOnceWith(url));
  expect(openSearchWindowOnUrl).not.toHaveBeenCalled();
});
it('cr2_c5b_command_click_uses_browser', async () => {
  render(<ResearchLink sessionId={5} href={url} />);
  fireEvent.click(screen.getByRole('link'), { metaKey: true });
  await waitFor(() => expect(openUrl).toHaveBeenCalledExactlyOnceWith(url));
  expect(openSearchWindowOnUrl).not.toHaveBeenCalled();
});
it('cr2_c5e_no_photo_falls_back_but_other_refusal_toasts', async () => {
  vi.mocked(openSearchWindowOnUrl).mockRejectedValueOnce({ code: 'no_photo' });
  render(<ResearchLink sessionId={5} href={url} />);
  fireEvent.click(screen.getByRole('link'));
  await waitFor(() => expect(openUrl).toHaveBeenCalledExactlyOnceWith(url));
  expect(toast.error).not.toHaveBeenCalled();
  vi.mocked(openSearchWindowOnUrl).mockRejectedValueOnce({ code: 'search_tab_refused', message: 'x' });
  fireEvent.click(screen.getByRole('link'));
  await waitFor(() => expect(toast.error).toHaveBeenCalledWith('Could not open the link: x'));
  expect(openUrl).toHaveBeenCalledTimes(1);
});
it('cr2_c5e_ai_popover_refusals_fallback_only_for_no_photo', async () => {
  render(<AiPopover sessionId={5} label="Designer" value={{ item_id: 8, key: 'designer', value: '"Wegner"', valid: true, provenance: 'ai', ai_confidence: 'high', ai_status: 'suggested', ai_reason: null, ai_sources: [url], ai_prior: null, updated_at: 1, conflict: false, waits_for_review: true }}
    onLooksRight={async () => undefined} onClear={async () => undefined} onSeeResearch={() => undefined} />);
  fireEvent.click(screen.getByRole('button'));
  const link = await screen.findByRole('link', { name: url });
  vi.mocked(openSearchWindowOnUrl).mockRejectedValueOnce({ code: 'no_photo' });
  fireEvent.click(link);
  await waitFor(() => expect(openUrl).toHaveBeenCalledExactlyOnceWith(url));
  expect(toast.error).not.toHaveBeenCalled();
  vi.mocked(openSearchWindowOnUrl).mockRejectedValueOnce({ code: 'search_tab_refused', message: 'x' });
  fireEvent.click(link);
  await waitFor(() => expect(toast.error).toHaveBeenCalledWith('Could not open the link: x'));
  expect(openUrl).toHaveBeenCalledTimes(1);
});
it('cr2_c5d_research_step_source_opens_search_window', async () => {
  render(<ResearchPanel sessionId={5} status={{ reason: null, run: null, fields_filled: 0, to_review: 0, can_run: false, wait_ends_at: null, queue: null,
    steps: [{ seq: 1, stage: 'read', kind: 'read', summary: 'Read dealer', detail: '', source_url: url, source_title: 'Pamono', photo_ids: [], field_keys: [], unread: false }] }}
    fields={[]} focusKey={null} onFocus={() => undefined} onRun={async () => undefined} onAcceptAll={async () => undefined} onClose={() => undefined} />);
  fireEvent.click(screen.getByRole('link', { name: 'Pamono' }));
  await waitFor(() => expect(openSearchWindowOnUrl).toHaveBeenCalledExactlyOnceWith(5, url));
  expect(openUrl).not.toHaveBeenCalled();
});
