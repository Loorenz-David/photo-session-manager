import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { PreviewDto } from '@/services/publish';

vi.mock('@/services/publish', async importOriginal => {
  const real = await importOriginal<typeof import('@/services/publish')>();
  return { ...real, publishPreview: vi.fn(), publishConfirm: vi.fn(), publishActivity: vi.fn(), publishCancel: vi.fn() };
});
vi.mock('@/services/attributes', () => ({ resolveConflict: vi.fn() }));
vi.mock('@/services/sessions', () => ({ previewUrl: (path: string) => path }));
vi.mock('sonner', () => ({ toast: { error: vi.fn(), success: vi.fn() } }));

import { PublishPopover } from '../PublishPopover';
import { publishPreview } from '@/services/publish';

type Item = PreviewDto['items'][number];

/** The preview of ID4·C7(a) (Front sent, Side not checked) for a session with 6 main and 2 condition images. */
function item(extra: Partial<Item> = {}): Item {
  const main = [1, 2, 3, 4, 5, 6];
  const condition = [7, 8];
  return {
    session_id: 9, name: 'Dining chair', sku: 'DC-1', main, condition, main_thumbnails: main.map(id => `/${id}.jpg`), condition_thumbnails: condition.map(id => `/${id}.jpg`),
    details_filled: 3, details_total: 3, unreviewed: 0, announced_removals: [], create_item: false, n_withheld: 0, conflicts: [], researching: false,
    drawings_sent: 1, drawings_not_checked: 1, ...extra,
  };
}

afterEach(() => { cleanup(); vi.clearAllMocks(); window.location.hash = ''; });

it('id4_c7c_drawings_line_with_check_and_the_three_part_count', async () => {
  vi.mocked(publishPreview).mockResolvedValue({ summary: 'Publish session 9.', items: [item()] });
  const onClose = vi.fn();
  render(<PublishPopover sessionIds={[9]} onClose={onClose} />);
  const line = (await screen.findByText('Dimension drawings 1 sent · 1 not checked, not sent')).closest('[data-drawings]') as HTMLElement;
  expect(line).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Publish 6 + 2 + 1' })).toBeEnabled();
  // "Check" opens the session, where the Dimensions strip is.
  fireEvent.click(screen.getByRole('button', { name: 'Check' }));
  expect(window.location.hash).toBe('#/session/9');
  expect(onClose).toHaveBeenCalled();
});

it('id4_c7c_without_drawings_nothing_changes', async () => {
  vi.mocked(publishPreview).mockResolvedValue({ summary: 'Publish session 9.', items: [item({ drawings_sent: undefined, drawings_not_checked: undefined })] });
  render(<PublishPopover sessionIds={[9]} onClose={() => undefined} />);
  expect(await screen.findByRole('button', { name: 'Publish 8 images' })).toBeEnabled();
  expect(screen.queryByText(/Dimension drawings/)).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Check' })).not.toBeInTheDocument();
});

it('id4_c7c_all_checked_shows_no_check_button', async () => {
  vi.mocked(publishPreview).mockResolvedValue({ summary: 'Publish session 9.', items: [item({ drawings_sent: 2, drawings_not_checked: 0 })] });
  render(<PublishPopover sessionIds={[9]} onClose={() => undefined} />);
  expect(await screen.findByText('Dimension drawings 2 sent')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Publish 6 + 2 + 2' })).toBeEnabled();
  expect(screen.queryByRole('button', { name: 'Check' })).not.toBeInTheDocument();
});
