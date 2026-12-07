import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { SpendingReport } from '@/services/research';

vi.mock('@/services/research', async importOriginal => ({ ...(await importOriginal<typeof import('@/services/research')>()), researchSpending: vi.fn() }));
import { SpendingSection } from '../SpendingSection';
import { researchSpending } from '@/services/research';

const period = (total_micro_usd: number) => ({
  total_micro_usd,
  by_source: [{ source: 'research', micro_usd: total_micro_usd }, { source: 'writer', micro_usd: 0 }, { source: 'search_window', micro_usd: 0 }],
  by_stage: [],
  earlier_micro_usd: 0,
});
const report: SpendingReport = {
  today: period(3_700_000), month: period(3_700_000), total: period(3_700_000),
  sessions: [
    { session_id: 12, name: 'Chair', sku: 'C1-281126', micro_usd: 2_500_000 },
    { session_id: null, name: '', sku: '', micro_usd: 1_200_000 },
  ],
};
beforeEach(() => { window.location.hash = '#/settings'; vi.mocked(researchSpending).mockResolvedValue(report); });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it('cr4_c10a_a_deleted_session_shows_as_text_not_a_button', async () => {
  render(<SpendingSection active />);
  const costliest = await screen.findByRole('region', { name: 'Costliest sessions' });
  const items = within(costliest).getAllByRole('listitem');
  expect(items).toHaveLength(2);
  const live = within(items[0]).getByRole('button');
  expect(live).toHaveTextContent('Chair · C1-281126 $2.50');
  fireEvent.click(live);
  expect(window.location.hash).toBe('#/session/12');
  expect(items[1]).toHaveTextContent('Deleted session $1.20');
  expect(within(items[1]).queryByRole('button')).not.toBeInTheDocument();
});
