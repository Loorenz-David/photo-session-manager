import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
vi.mock('@/services/search', () => ({ openSearchWindowOnUrl: vi.fn(async () => undefined) }));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn(async () => undefined) }));
vi.mock('sonner', () => ({ toast: { error: vi.fn() } }));
import { ResearchLink } from '@/components/ResearchLink';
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
