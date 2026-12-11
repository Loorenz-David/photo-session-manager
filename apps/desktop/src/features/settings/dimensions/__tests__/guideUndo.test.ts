import { expect, it, vi } from 'vitest';
import type { DimensionGuide } from '@/services/dimensionGuide';

// VA3b·U5 core mechanism (plan VA3b_views_by_hand; master_plan_settings.md §5 UD.3, UD.4): `inverseOfViews`, the
// inverse of one Views page change as the page's commands. Lines are named by their measurement's key and resolved to
// ids when the undo runs, so an undo still means the same line after the Mac gave it another id.

vi.mock('@/services/dimensionGuide', async () => (await import('../../__tests__/va3b_mocks')).dimensionGuide());

import { inverseOfViews, type GuideCommands } from '../guideUndo';

const dim = (id: number, attribute_key: string) => ({ id, attribute_key, label: null, hint: null, required: false, field_missing: false });
const line = (id: number, dimension_id: number, spec: Record<string, unknown>) => ({ id, view_id: 3, dimension_id, spec: JSON.stringify(spec) });
const WIDTH = { rule: 'extent', side: 'bottom', row: 0 };
const SUM_SLOT = 2 ** 50;
const guide = (lines: DimensionGuide['lines'], dimensions = [dim(1, 'width'), dim(2, 'height'), dim(3, 'depth')]): DimensionGuide =>
  ({ item_type: 'Tables', dimensions, views: [{ id: 3, name: 'Front', container_id: 1, detail_of: null }], lines, references: [] });

/** The page's commands as spies; `now` is the guide the page shows when the undo runs. */
function page(now: DimensionGuide | null, answers: Partial<GuideCommands> = {}): GuideCommands {
  const shown = async () => now as DimensionGuide;
  return {
    guide: () => now, viewAdd: vi.fn(shown), viewUpdate: vi.fn(shown), viewDrop: vi.fn(shown), viewsReorder: vi.fn(shown), lineSet: vi.fn(shown), lineSumAdd: vi.fn(shown),
    lineDrop: vi.fn(shown), lineRestore: vi.fn(shown), dimensionAdd: vi.fn(shown), draftAdd: vi.fn(), draftUpdate: vi.fn(), draftRemove: vi.fn(), ...answers,
  };
}

it('va3b_c19_a_views_name_and_shot_go_back_to_the_values_before', async () => {
  const before = guide([]);
  const commands = page({ ...before, views: [{ id: 3, name: 'Front view', container_id: 2, detail_of: null }] });
  await inverseOfViews({ kind: 'view_update', viewId: 3 }, before, commands)();
  expect(vi.mocked(commands.viewUpdate).mock.calls).toEqual([[3, 'Front', 1]]);
});

it('va3b_c19_a_spec_change_writes_the_spec_before_to_the_line_the_key_means_now', async () => {
  const before = guide([line(11, 1, WIDTH)]);
  // Since the change the shop field was removed and added again: Width is measurement 9 now, its line 31.
  const now = guide([line(31, 9, { ...WIDTH, side: 'top' })], [dim(9, 'width'), dim(2, 'height')]);
  const commands = page(now);
  await inverseOfViews({ kind: 'line_spec', lines: [{ viewId: 3, key: 'width' }] }, before, commands)();
  expect(vi.mocked(commands.lineSet).mock.calls).toEqual([[3, 9, WIDTH]]);
});

it('va3b_c19_a_confirm_is_undone_by_removing_the_line_then_adding_the_draft_again', async () => {
  const draft = { a: { x: 0.2, y: 0.5 }, b: { x: 0.6, y: 0.5 }, kind: 'single', placement: 'outside', side: 'bottom', sum_of: [] };
  const commands = page(guide([line(100, 3, WIDTH)]));
  await inverseOfViews({ kind: 'line_confirmed', line: { viewId: 3, key: 'depth' }, draft }, guide([]), commands)();
  expect(vi.mocked(commands.lineDrop).mock.calls).toEqual([[100]]);
  expect(vi.mocked(commands.draftAdd).mock.calls).toEqual([[3, draft]]);
  expect(vi.mocked(commands.lineDrop).mock.invocationCallOrder[0]).toBeLessThan(vi.mocked(commands.draftAdd).mock.invocationCallOrder[0]);
});

it('va3b_c19_a_removed_sum_line_is_added_again_with_its_placement', async () => {
  const SUM = { rule: 'extent', side: 'bottom', row: 2, sum_of: [1, 3] };
  const before = guide([line(20, SUM_SLOT, SUM)]);
  // The Mac adds the sum on a row of its own choice; the undo then writes the placement it had.
  const added = guide([line(40, SUM_SLOT, { rule: 'extent', side: 'bottom', row: 0, sum_of: [1, 3] })]);
  const commands = page(guide([]), { lineSumAdd: vi.fn(async () => added) });
  await inverseOfViews({ kind: 'line_removed', line: { viewId: 3, sum: ['width', 'depth'] } }, before, commands)();
  expect(vi.mocked(commands.lineSumAdd).mock.calls).toEqual([[3, [1, 3]]]);
  expect(vi.mocked(commands.lineSet).mock.calls).toEqual([[3, SUM_SLOT, SUM]]);
});

it('va3b_c19_in_a_set_a_left_out_line_is_restored_not_written_again', async () => {
  const before = guide([line(12, 2, WIDTH)]);
  const commands = page(guide([]));
  await inverseOfViews({ kind: 'line_removed', line: { viewId: 3, key: 'height' }, leftOut: 12 }, before, commands)();
  expect(vi.mocked(commands.lineRestore).mock.calls).toEqual([[12]]);
  expect(commands.lineSet).not.toHaveBeenCalled();

  // And bringing one back is undone by leaving it out again.
  await inverseOfViews({ kind: 'line_restored', lineId: 12 }, guide([]), commands)();
  expect(vi.mocked(commands.lineDrop).mock.calls).toEqual([[12]]);
});

it('va3b_c19_an_undo_whose_line_is_gone_is_refused_and_writes_nothing', async () => {
  const before = guide([line(11, 1, WIDTH)]);
  const commands = page(guide([]));
  await expect(inverseOfViews({ kind: 'line_spec', lines: [{ viewId: 3, key: 'width' }] }, before, commands)()).rejects.toThrow('This change can no longer be undone: the line is not on the view.');
  expect(commands.lineSet).not.toHaveBeenCalled();
});
