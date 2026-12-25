/**
 * DS11 core mechanism (`plans/DS11_steps_by_key.md`): the screens' mirror of `next_empty` with the steps that joined late
 * (book 10I MC-MT18), and what `predictRun` shows where a value may change the list (A3). Input → output.
 */
import { describe, expect, it } from 'vitest';
import type { RunView } from '@/services/measuring';
import { snapshotOf, stepOf } from '@/features/measuring/__tests__/fixtures';
import { nextEmpty, predictRun } from '../run';

const width = stepOf({ index: 0, label: 'Width' });
const depth = stepOf({ index: 1, label: 'Depth' });
const height = stepOf({ index: 2, label: 'Height' });
const seat = stepOf({ index: 3, label: 'Seat' });
const late = <T extends object>(step: T) => ({ ...step, late: true });
const filled = <T extends object>(step: T, value = '50') => ({ ...step, value });
const list = (count: number | null, values: (string | null)[]) => stepOf({
  index: 1, label: 'Extensions', kind: 'decimal_list', count, count_key: 'extension_count',
  entries: values.map((value, at) => ({ index: at + 1, value, beyond_count: false })),
});
const at = (key: string, entry: number | null = null) => ({ key, entry });
const run = (partial: Partial<RunView>): RunView => snapshotOf({ run: { page: 'dimensions', phase: 'ready', ...partial } }).run!;

describe('nextEmpty', () => {
  it('goes_forward_first_then_to_the_first_late_step_and_never_to_a_skipped_one', () => {
    // Width was skipped, Depth joined late; the run is on Height.
    expect(nextEmpty([width, late(depth), height, seat], at('height'))).toEqual(at('seat'));
    expect(nextEmpty([width, late(depth), height, filled(seat)], at('height'))).toEqual(at('depth'));
    expect(nextEmpty([width, depth, height, filled(seat)], at('height'))).toBeNull();
  });

  it('from_a_late_step_goes_only_to_its_own_entries_and_the_other_late_ones', () => {
    expect(nextEmpty([late(width), depth, late(height), seat], at('width'))).toEqual(at('height'));
    expect(nextEmpty([late(width), depth, height], at('width'))).toBeNull();
    expect(nextEmpty([late(width), late(list(2, ['40', null])), height], at('extensions', 1))).toEqual(at('extensions', 2));
  });

  it('a_field_no_longer_listed_has_no_next', () => {
    expect(nextEmpty([width, depth], at('height'))).toBeNull();
  });
});

describe('predictRun where a value may change the list', () => {
  it('a_typed_value_shows_on_its_step_and_the_run_waits_there', () => {
    const steps = [{ ...width, chooses_set: true }, depth];
    const shown = predictRun(run({ steps, position: at('width'), empty_count: 2 }), { kind: 'type', key: 'width', entry: null, text: '182' });
    expect(shown).toMatchObject({ view: { phase: 'reviewing', position: at('width'), empty_count: 1, steps: [{ key: 'width', value: '182' }, { key: 'depth', value: null }] } });
    // On another step it moves on at once, as before.
    const other = predictRun(run({ steps: [width, depth], position: at('width') }), { kind: 'type', key: 'width', entry: null, text: '182' });
    expect(other).toMatchObject({ view: { phase: 'ready', position: at('depth') } });
  });

  it('a_count_shows_and_the_question_stays_until_the_answer', () => {
    const steps = [width, { ...list(null, []), chooses_set: true }];
    const shown = predictRun(run({ steps, phase: 'asking_count', position: at('extensions') }), { kind: 'count', key: 'extensions', count: 2 });
    expect(shown).toMatchObject({ view: { phase: 'asking_count', position: at('extensions'), steps: [{}, { count: 2 }] } });
  });

  it('start_over_empties_the_rows_and_stays_when_the_list_may_change', () => {
    const steps = [filled({ ...width, chooses_set: true }), filled(depth), height];
    const shown = predictRun(run({ steps, position: at('height') }), { kind: 'start_over' });
    expect(shown).toMatchObject({ view: { position: at('height'), empty_count: 3, steps: [{ value: null }, { value: null }, { value: null }] } });
    const plain = predictRun(run({ steps: [filled(width), filled(depth), height], position: at('height') }), { kind: 'start_over' });
    expect(plain).toMatchObject({ view: { position: at('width') } });
  });

  it('a_field_that_left_the_list_is_refused_and_a_hand_choice_ends_the_late_visit', () => {
    const steps = [late(width), depth, late(height)];
    expect(predictRun(run({ steps, position: at('width') }), { kind: 'choose', key: 'seat', entry: null })).toEqual({ refused: 'step_gone' });
    const chosen = predictRun(run({ steps, position: at('width') }), { kind: 'choose', key: 'depth', entry: null });
    expect(chosen).toMatchObject({ view: { position: at('depth'), steps: [{ late: false }, { late: false }, { late: true }] } });
  });
});
