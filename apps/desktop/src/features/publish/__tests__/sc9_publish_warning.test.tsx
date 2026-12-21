// SC9·C5(b) (`plans/SC9_cleanup_in_editor_and_shooting.md`; book `10M` MC-SR12 §3, `10L` SR10): the publish
// confirmation lists the Check clean-up photos with their reasons on a line of their own, and Publish stays enabled.
import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';

vi.mock('@/services/publish', async importOriginal => ({
  ...(await importOriginal<typeof import('@/services/publish')>()),
  publishPreview: vi.fn(),
  publishConfirm: vi.fn(),
}));
vi.mock('@/services/sessions', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/sessions')>()), previewUrl: (path: string) => path }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn() } }));

import { publishPreview } from '@/services/publish';
import { PublishPopover } from '../PublishPopover';

afterEach(() => { cleanup(); vi.clearAllMocks(); });

const item = {
  session_id: 7, name: 'Chair', sku: 'S7', main: [4, 2], condition: [], main_thumbnails: ['/4.jpg', '/2.jpg'], condition_thumbnails: [],
  details_filled: 3, details_total: 8, unreviewed: 0, announced_removals: [], create_item: false, n_withheld: 0, conflicts: [], researching: false,
};

it('sc9_c5b_the_check_clean_up_photo_is_listed_with_its_reasons_and_publish_stays_enabled', async () => {
  vi.mocked(publishPreview).mockResolvedValue({
    summary: 'Publish 2 images · Check clean-up: DSC01234.ARW (set outline unknown; roller near a part of similar colour)',
    items: [item],
  } as never);
  render(<PublishPopover sessionIds={[7]} onClose={() => undefined} />);
  const line = await screen.findByText('Check clean-up: DSC01234.ARW (set outline unknown; roller near a part of similar colour)');
  expect(line).toBeInTheDocument();
  expect(screen.getByTestId('publish-summary')).toHaveTextContent(/^Publish 2 images$/);
  expect(screen.getByRole('button', { name: 'Publish 2 images' })).toBeEnabled();
});

it('sc9_c5b_without_a_check_clean_up_photo_there_is_no_line', async () => {
  vi.mocked(publishPreview).mockResolvedValue({ summary: 'Publish 2 images', items: [item] } as never);
  render(<PublishPopover sessionIds={[7]} onClose={() => undefined} />);
  await screen.findByRole('button', { name: 'Publish 2 images' });
  expect(screen.queryByText(/Check clean-up/)).toBeNull();
});
