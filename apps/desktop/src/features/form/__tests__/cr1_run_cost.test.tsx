import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { ResearchPanel } from '../ResearchPanel';
import type { ResearchStatus } from '@/services/research';

afterEach(cleanup);

function panel(cost: number | null) {
  const status: ResearchStatus = {
    reason: null,
    run: cost === null ? null : { id: 1, cost_micro_usd: cost, state: 'finished', trigger: 'arranged', stage_reached: null, error: null },
    steps: [], fields_filled: 0, to_review: 0, can_run: false, wait_ends_at: null, queue: null,
  };
  return render(<ResearchPanel status={status} fields={[]} focusKey={null} onFocus={() => undefined}
    onRun={async () => undefined} onAcceptAll={async () => undefined} onClose={() => undefined} />);
}

it('cr1_c9b_shows_a_run_cost', () => {
  panel(120_000);
  expect(screen.getByText('Cost $0.12')).toHaveAttribute('data-run-cost');
});

it('cr1_c9c_shows_a_small_run_cost', () => {
  panel(5_000);
  expect(screen.getByText('Cost < $0.01')).toHaveAttribute('data-run-cost');
});

it('cr1_c9d_hides_cost_without_a_run', () => {
  const view = panel(null);
  expect(view.container.querySelector('[data-run-cost]')).toBeNull();
});
