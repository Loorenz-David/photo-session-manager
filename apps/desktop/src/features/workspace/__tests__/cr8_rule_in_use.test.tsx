// CR10·C15(a) (was CR8·C23(a)) — the Mac's Template window names the set in use, or the Original (book 10G §11 rule 5,
// §12 rule 1; `master_plan_corrections.md` §5 RU7 amended, §6 v7).
import '@testing-library/jest-dom/vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import type { TemplateView } from '@/services/templates';
import { TemplateInfoDialog } from '../TemplateInfoDialog';

globalThis.ResizeObserver ??= class {
  observe() {}
  unobserve() {}
  disconnect() {}
};

afterEach(cleanup);

function tableView(rule_name: string | null): TemplateView {
  return {
    rev: 0,
    templated: true,
    template_id: 8,
    containers: [{
      id: 101, final_no: 1, shoot_no: 1, example_file: null, example_path: null,
      presets: { split: false, shape: null, zoom: 0, frame_position: { x: 50, y: 50 } }, name: 'Front', description: null,
    }],
    photos: [],
    differs: 0,
    can_shift_back: false,
    next_shot: 1,
    rule_name,
    item_type: 'Table',
    incoming: [],
  };
}

it('cr10_c15a_the_template_window_names_the_set_in_use', () => {
  const { rerender } = render(<TemplateInfoDialog view={tableView('Extensions is 2')} open onOpenChange={() => undefined} />);
  expect(screen.getByTestId('template-rule')).toHaveTextContent(/^Set in use: Extensions is 2$/);
  rerender(<TemplateInfoDialog view={tableView(null)} open onOpenChange={() => undefined} />);
  expect(screen.getByTestId('template-rule')).toHaveTextContent(/^Set in use: Original$/);
});
