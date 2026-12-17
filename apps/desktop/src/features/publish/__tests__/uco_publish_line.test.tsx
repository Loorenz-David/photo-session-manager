import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import type { PreviewDto } from '@/services/publish';

/** UCo·C10 (book 08D §31.1, §25.3; master plan uc_1217 §4.6, CP.6): the drawings it sends with lines missing. */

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

function item(extra: Partial<Item> = {}): Item {
  const main = [1, 2, 3, 4, 5, 6];
  const condition = [7, 8];
  return {
    session_id: 9, name: 'Dining chair', sku: 'DC-1', main, condition, main_thumbnails: main.map(id => `/${id}.jpg`), condition_thumbnails: condition.map(id => `/${id}.jpg`),
    details_filled: 3, details_total: 3, unreviewed: 0, announced_removals: [], create_item: false, n_withheld: 0, conflicts: [], researching: false,
    ...extra,
  };
}
const show = async (extra: Partial<Item>) => {
  vi.mocked(publishPreview).mockResolvedValue({ summary: 'Publish session 9.', items: [item(extra)] });
  render(<PublishPopover sessionIds={[9]} onClose={() => undefined} />);
};

afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('uco_c10a_the_line_counts_drawings_approved_with_lines_missing', async () => {
  await show({ drawings_sent: 2, drawings_approved_now: 2, drawings_flagged_now: 1, drawings_lines_missing: 1 });
  expect(await screen.findByText('Dimension drawings: 2 sent, 2 approved by this publish (1 flagged by the check) · 1 approved with lines missing')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Check' })).toBeEnabled();
});

it('uco_c10b_lines_missing_beside_not_ready', async () => {
  await show({ drawings_sent: 1, drawings_approved_now: 0, drawings_lines_missing: 1, drawings_not_ready: 1 });
  expect(await screen.findByText('Dimension drawings: 1 sent · 1 approved with lines missing · 1 not ready, not sent')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Check' })).toBeEnabled();
});

it('uco_c10c_without_the_count_the_line_is_as_today', async () => {
  await show({ drawings_sent: 2, drawings_approved_now: 1, drawings_flagged_now: 1, drawings_not_ready: 0 });
  expect(await screen.findByText('Dimension drawings: 2 sent, 1 approved by this publish (1 flagged by the check)')).toBeInTheDocument();
  expect(screen.queryByText(/lines missing/)).not.toBeInTheDocument();
});

it('uco_c10d_lines_missing_alone_offers_check', async () => {
  await show({ drawings_sent: 1, drawings_approved_now: 0, drawings_lines_missing: 1 });
  expect(await screen.findByText('Dimension drawings: 1 sent · 1 approved with lines missing')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Check' })).toBeEnabled();
});
