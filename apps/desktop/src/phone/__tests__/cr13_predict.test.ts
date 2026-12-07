// CR13·U2 — the phone's prediction against the Mac's recorded answers (master_plan_corrections §5 PL2, PL3;
// book 10J LV-D23 (1)): rows CR13·C5 (every case of `fixtures/prediction_cases.json`, written by the suite's
// `cr13_prediction_cases.rs` from the Mac's routes) and CR13·C6 (`nextStep` skips a shot on its way).
import { describe, expect, test } from 'vitest';
import type { PhoneImage, PhoneSession, PhoneShot } from '../api';
import { type PhoneAction, predict } from '../predict';
import { nextStep } from '../state';
import cases from './fixtures/prediction_cases.json';

type Case = { name: string; before: PhoneSession; action: PhoneAction; after: PhoneSession | { refused: string } };
const all = cases as unknown as Case[];

/** The fields the prediction owns (PL3): each shot's photo id and `incoming`, `current`, the groups' ids in order, `counts`. */
function owned(view: PhoneSession) {
  return {
    shots: view.shots.map(shot => [shot.container_id, shot.photo?.photo_id ?? null, shot.incoming]),
    current: view.current,
    extras: view.extras.map(image => image.photo_id),
    condition: view.condition.map(image => image.photo_id),
    counts: view.counts,
  };
}

/** Each image's composition values (`kind` … `rect`, without its frame and state), by photo. */
function compositions(view: PhoneSession) {
  const images: PhoneImage[] = [...view.shots.flatMap(shot => (shot.photo ? [shot.photo] : [])), ...view.extras, ...view.condition];
  return images.map(image => {
    const c = image.composition;
    return [image.photo_id, c ? { kind: c.kind, shape: c.shape, orientation: c.orientation, quarter_turns: c.quarter_turns, flip: c.flip, straighten: c.straighten, rect: c.rect } : null];
  });
}

/** CR16 QF7: each shot's quick picture as the prediction owns it: its exposure, revision and composition values. */
function quicks(view: PhoneSession) {
  return view.shots.map(shot => {
    const q = shot.quick;
    if (!q || 'local' in q) return [shot.container_id, null];
    const c = q.composition;
    return [shot.container_id, q.exposure_id, q.revision, c ? { kind: c.kind, shape: c.shape, orientation: c.orientation, quarter_turns: c.quarter_turns, flip: c.flip, straighten: c.straighten, rect: c.rect } : null];
  });
}

/** `predict(before, action)` equals the Mac's `after` on the owned fields, or refuses with the same code. */
function expectTheMacs(entry: Case, withCompositions = false, withIncoming = false, withQuick = false) {
  const result = predict(entry.before, entry.action);
  if ('refused' in entry.after) {
    expect(result, entry.name).toEqual({ refused: entry.after.refused });
    return;
  }
  expect('view' in result, `${entry.name}: refused ${'refused' in result ? result.refused : ''}`).toBe(true);
  if (!('view' in result)) return;
  expect(owned(result.view), entry.name).toEqual(owned(entry.after));
  if (withCompositions) expect(compositions(result.view), entry.name).toEqual(compositions(entry.after));
  // CR14 C14(b): a shutter also owns the waiting tiles of the groups (PH6b's counts).
  if (withIncoming) expect(result.view.incoming, entry.name).toEqual(entry.after.incoming);
  // CR16 C11(b): a framing on a quick picture owns that picture's composition values and revision.
  if (withQuick) expect(quicks(result.view), entry.name).toEqual(quicks(entry.after));
}

const named = (names: string[]) => names.map(name => {
  const entry = all.find(candidate => candidate.name === name);
  if (!entry) throw new Error(`no case ${name} in prediction_cases.json`);
  return entry;
});

describe('CR13·C5 predict equals the Mac', () => {
  test.each(named(['choose_empty_shot', 'choose_filled_shot', 'choose_shot_on_its_way', 'choose_free', 'choose_untemplated', 'choose_not_in_template']))(
    'cr13_c5a_choose_$name', entry => expectTheMacs(entry),
  );
  test.each(named(['retake_filled_shot', 'retake_empty_shot']))('cr13_c5b_retake_$name', entry => expectTheMacs(entry));
  test.each(named(['swap_two_filled_shots', 'shot_photo_onto_empty_current_shot', 'extra_onto_filled_shot', 'condition_onto_empty_current_shot', 'extra_insert', 'condition_insert', 'insert_out_of_range']))(
    'cr13_c5c_move_$name', entry => expectTheMacs(entry),
  );
  test.each(named(['shot_photo_to_condition', 'condition_to_main', 'extra_to_main_nothing', 'extra_to_condition']))('cr13_c5d_classify_$name', entry => expectTheMacs(entry));
  test.each(named(['delete_extra', 'delete_condition']))('cr13_c5e_delete_$name', entry => expectTheMacs(entry));
  test.each(named(['compose', 'compose_reset', 'compose_without_frame']))('cr13_c5f_reframe_$name', entry => expectTheMacs(entry, true));
  // CR14·C14(b) (QP7, CS5): the shutter — the current shot on its way and the next not taken current; in Free one more
  // Condition on its way and the first not taken current.
  test.each(named(['capture_on_current_shot', 'capture_in_free']))('cr14_c14b_capture_$name', entry => expectTheMacs(entry, false, true));
  // CR15·C14(b) (PL2 v9, SF3): a shutter that names its shot binds there (C on its way), and the current shot is the
  // next not taken after C.
  test.each(named(['capture_named_shot']))('cr15_c14b_capture_$name', entry => expectTheMacs(entry, false, true));
  // CR16·C11(b) (QF7, PL2 v9): Done on B's quick picture before its photo (29), and Reset then Done after it (30).
  test.each(named(['compose_quick', 'compose_quick_reset']))('cr16_c11b_reframe_$name', entry => expectTheMacs(entry, true, false, true));
  test('cr13_c5g_another_sessions_action_is_refused_session_changed', () => {
    const [entry] = named(['other_session']);
    expect(predict(entry.before, entry.action)).toEqual({ refused: 'session_changed' });
    expectTheMacs(entry);
  });
});

// ---- CR13·C6: Next skips a shot whose photo is on its way ----

function shot(container_id: number, photo: number | null, incoming = false): PhoneShot {
  return {
    container_id, final_no: container_id, shoot_no: container_id, name: `S${container_id}`, ratio: 1, split: false, zoom: 0,
    frame_position: { x: 50, y: 50 }, example: false, photo: photo === null ? null : { photo_id: photo, revision: 0, ratio: 1, preview: null }, incoming,
  };
}
function session(shots: PhoneShot[]): PhoneSession {
  return {
    id: 1, item: { name: 'Chair', sku: 'C1', article_number: null, item_type: 'Chair' }, templated: true,
    current: { kind: 'shot', container_id: 1 }, shots, extras: [], condition: [],
    counts: { main: shots.filter(s => s.photo).length, condition: 0 }, incoming: { extras: 0, condition: 0 }, rule: null,
  };
}

test('cr13_c6a_next_skips_a_shot_on_its_way', () => {
  expect(nextStep(session([shot(1, null), shot(2, null, true), shot(3, null), shot(4, 40)]))).toEqual({ enabled: true, label: 'Next shot', container_id: 3 });
});

test('cr13_c6b_free_shot_after_the_last_untaken', () => {
  expect(nextStep(session([shot(1, null), shot(2, null, true), shot(3, 30), shot(4, 40)]))).toEqual({ enabled: true, label: 'Free shot', container_id: null });
});
