// CR8·C23(a) — the Mac's Template window names the property rule in use, or says the type's
// template is in use (book 10G §11 rule 5; `master_plan_corrections.md` §5 RU7, §6).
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
  };
}

it('cr8_c23a_the_template_window_names_the_rule_in_use', () => {
  const { rerender } = render(<TemplateInfoDialog view={tableView('Extensions is 2')} open onOpenChange={() => undefined} />);
  expect(screen.getByTestId('template-rule')).toHaveTextContent(/^Rule in use: Extensions is 2$/);
  rerender(<TemplateInfoDialog view={tableView(null)} open onOpenChange={() => undefined} />);
  expect(screen.getByTestId('template-rule')).toHaveTextContent(/^Table template \(no rule applies\)$/);
});
