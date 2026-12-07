import { expect, it, vi } from 'vitest';
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => undefined) }));
import { listen } from '@tauri-apps/api/event';
import { onSearchEvents } from '@/services/search';

it('cr2_c6c_another_sessions_open_url_event_is_ignored', async () => {
  const listeners = new Map<string, (event: { payload: unknown }) => void>();
  vi.mocked(listen).mockImplementation(async (name, handler) => {
    listeners.set(name, handler as (event: { payload: unknown }) => void);
    return () => undefined;
  });
  const openUrl = vi.fn();
  await onSearchEvents(7, { page: vi.fn(), lens: vi.fn(), photo: vi.fn(), openUrl });
  listeners.get('search_open_url')!({ payload: { session_id: 8, url: 'https://a.se/p' } });
  expect(openUrl).not.toHaveBeenCalled();
});
