/**
 * MTC3·C1–C3(b), C5, C6 (`plans/MTC3_phone_corrections.md` U1; book 10I §Corrections after the hardware check 4, 6–8):
 * the phone's Fill item properties page on Dimensions. The phone runs for real against the fake Mac (`helpers.ts`):
 * the requests it makes, and what the page shows, are the boundary. `env.mac.hold()` plays a Mac that has not answered
 * (the POST never resolves while the test looks).
 */
import { fireEvent, screen } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { INVALID_NUMBER, NOT_MEASURED, START_OVER, START_OVER_ENTRY, START_OVER_QUESTION } from '@/lib/measuring/words';
import type { MeasuringSnapshot } from '../api';
import { advance, type PhoneEnv, phoneEnv } from './helpers';
import { API, measuringPhone, postsTo, RUN, runOf, stepOf } from './mt4_helpers';

type Run = NonNullable<MeasuringSnapshot['run']>;

const dims = (run: Partial<Run>, rev: number) => runOf({ page: 'dimensions', phase: 'ready', ...run }, rev);
const send = (env: PhoneEnv, snapshot: MeasuringSnapshot) => env.socket().text({ type: 'measuring', ...snapshot });
const card = () => screen.getByTestId('measuring-card');
const cardName = () => card().querySelector('.pm-card-name')!.textContent;
const rows = () => Array.from(document.querySelectorAll<HTMLButtonElement>('.pm-row'));
const row = (name: string) => rows().find(candidate => candidate.querySelector('.pm-row-name')!.textContent === name)!;
const rowValue = (name: string) => (row(name).querySelector('.pm-row-value') ?? row(name).querySelector('.pm-row-missing'))!.textContent;
const keypad = () => screen.getByLabelText('Type a value in cm') as HTMLInputElement;

/** Taps the card's value (the keypad opens) and types `text`. */
async function typeInCard(text: string) {
  screen.getByTestId('card-value').click();
  await advance(0);
  fireEvent.change(keypad(), { target: { value: text } });
}

describe('MTC3·C1 a typed value is sent without Return', () => {
  test('mtc3_c1a_blur_sends_the_typed_value_once_and_the_row_shows_it_at_once', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' })], position: { key: 'width' }, empty_count: 2 }, 10) });
    env.mac.hold();
    await typeInCard('120');
    fireEvent.blur(keypad());
    await advance(0);
    const posts = postsTo(env, '/measuring/type');
    expect(posts.map(post => post.body)).toEqual([{ run_id: RUN, key: 'width', text: '120' }]);
    expect(posts[0].request).toMatch(/^[0-9a-z]{8}-\d+$/);
    expect(rowValue('Width')).toBe('120 cm');
    expect(cardName()).toBe('Depth');
  });

  test('mtc3_c1b_choosing_another_row_sends_the_typed_value_first_and_keeps_it', async () => {
    const env = phoneEnv();
    // Height empty above; Width measured; the card on Depth (the last step).
    const steps = [stepOf({ index: 0, label: 'Height' }), stepOf({ index: 1, label: 'Width', value: '120', measured: true }), stepOf({ index: 2, label: 'Depth' })];
    await measuringPhone(env, { snapshot: dims({ steps, position: { key: 'depth' }, empty_count: 2 }, 10) });
    env.mac.hold();
    await typeInCard('80');
    row('Height').click();
    await advance(0);
    // Shown at once (the prediction), while the Mac has not answered.
    expect(rowValue('Depth')).toBe('80 cm');
    expect(cardName()).toBe('Height');
    // In order, one after the other (MTC3 tidy-up): the choose leaves once the type has answered.
    await env.mac.release();
    await advance(0);
    const posts = env.mac.allPosts().filter(([path]) => path === '/measuring/type' || path === '/measuring/choose');
    expect(posts).toEqual([['/measuring/type', { run_id: RUN, key: 'depth', text: '80' }], ['/measuring/choose', { run_id: RUN, key: 'height' }]]);
    // The keypad's blur after the choose sends nothing again.
    expect(postsTo(env, '/measuring/type')).toHaveLength(1);
  });

  test('mtc3_c1c_an_invalid_number_shows_the_notice_keeps_the_text_and_writes_nothing', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' })], position: { key: 'width' }, empty_count: 2 }, 10) });
    await typeInCard('12,5x');
    fireEvent.blur(keypad());
    await advance(0);
    expect(card().querySelector('[role="status"]')!.textContent).toBe(INVALID_NUMBER);
    expect(keypad().value).toBe('12,5x');
    expect(postsTo(env, '/measuring/type')).toEqual([]);
    expect(cardName()).toBe('Width');
    expect(rowValue('Depth')).toBe('—'); // ahead of the card: not marked (MTC3 tidy-up)
  });
});

describe('MTC3·C2 the count\'s OK', () => {
  test('mtc3_c2_ok_sends_the_prefilled_count_and_opens_the_first_missing_entry_and_no_question_later', async () => {
    const env = phoneEnv();
    const extensions = (count: number | null) => stepOf({ index: 1, label: 'Extensions', kind: 'decimal_list', count,
      entries: [{ index: 1, value: null, beyond_count: false }, { index: 2, value: null, beyond_count: false }] });
    const width = stepOf({ index: 0, label: 'Width', value: '120', measured: true });
    await measuringPhone(env, { snapshot: dims({ steps: [width, extensions(2)], phase: 'asking_count', position: { key: 'extensions' }, empty_count: 1 }, 10) });
    expect((screen.getByLabelText('How many extensions?') as HTMLInputElement).value).toBe('2');
    env.mac.answer(`POST ${API}/measuring/count`, 200, { measuring: dims({ steps: [width, extensions(2)], position: { key: 'extensions', entry: 1 }, empty_count: 1 }, 11), rev: 1 });
    screen.getByRole('button', { name: 'OK' }).click();
    await advance(0);
    expect(postsTo(env, '/measuring/count').map(post => post.body)).toEqual([{ run_id: RUN, key: 'extensions', count: 2 }]);
    expect(postsTo(env, '/measuring/count')[0].request).not.toBeNull();
    expect(cardName()).toBe('Extensions 1');
    expect(screen.queryByText('How many extensions?')).toBeNull();
    // Away to Width (the Mac's snapshot), then back to the list's step: no question.
    await send(env, dims({ steps: [width, extensions(2)], position: { key: 'width' }, empty_count: 1 }, 12));
    expect(cardName()).toBe('Width');
    env.mac.hold();
    row('Extensions 1').click();
    await advance(0);
    expect(cardName()).toBe('Extensions 1');
    expect(screen.queryByText('How many extensions?')).toBeNull();
    expect(postsTo(env, '/measuring/count')).toHaveLength(1);
  });
});

describe('MTC3·C3 instant on the phone', () => {
  const STEPS = [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' }), stepOf({ index: 2, label: 'Height' })];

  test('mtc3_c3a_a_tapped_row_and_a_typed_value_show_at_once_with_one_call_each', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: STEPS, position: { key: 'width' }, empty_count: 3 }, 10) });
    env.mac.hold();
    row('Depth').click();
    await advance(0);
    expect(cardName()).toBe('Depth');
    await typeInCard('45,5');
    fireEvent.blur(keypad());
    await advance(0);
    expect(rowValue('Depth')).toBe('45.5 cm');
    expect(cardName()).toBe('Height');
    // Sent one after the other (orchestrator tidy-up, MTC3 N2): the type waits for the choose's answer.
    expect(postsTo(env, '/measuring/type')).toEqual([]);
    await env.mac.release();
    await advance(0);
    await env.mac.release();
    await advance(0);
    const choose = postsTo(env, '/measuring/choose');
    const typed = postsTo(env, '/measuring/type');
    expect(choose.map(post => post.body)).toEqual([{ run_id: RUN, key: 'depth' }]);
    expect(typed.map(post => post.body)).toEqual([{ run_id: RUN, key: 'depth', text: '45,5' }]);
    expect(choose[0].request).not.toBeNull();
    expect(typed[0].request).not.toBeNull();
    expect(typed[0].request).not.toBe(choose[0].request);
  });

  test('mtc3_c3b_a_refused_typed_value_puts_the_stored_run_back_says_why_and_reads_again', async () => {
    const env = phoneEnv();
    const stored = dims({ steps: STEPS, position: { key: 'width' }, empty_count: 3 }, 10);
    await measuringPhone(env, { snapshot: stored });
    env.mac.answer(`POST ${API}/measuring/type`, 409, { error: { code: 'run_changed' } });
    const reads = env.mac.gets('/measuring').length;
    await typeInCard('60');
    fireEvent.blur(keypad());
    await advance(0);
    expect(cardName()).toBe('Width');
    expect(rowValue('Depth')).toBe('—'); // ahead of the card: not marked (MTC3 tidy-up)
    expect(screen.getByTestId('toast').textContent).toBe('The measuring changed on another screen');
    expect(env.mac.gets('/measuring').length).toBe(reads + 1);
  });
});

describe('MTC3·C5 the not-measured mark', () => {
  test('mtc3_c5_only_the_step_not_measured_shows_the_mark', async () => {
    const env = phoneEnv();
    const steps = [
      stepOf({ index: 0, label: 'Width', value: '120', measured: true }),
      stepOf({ index: 1, label: 'Depth' }),
      stepOf({ index: 2, label: 'Height', measured: false }),
      stepOf({ index: 3, label: 'Length', value: '80', measured: true }),
    ];
    // Only rows already passed are marked (MTC3 tidy-up): the card stands after Height.
    await measuringPhone(env, { snapshot: dims({ steps: [steps[0], steps[2], steps[1], steps[3]].map((s, i) => ({ ...s, index: i })), position: { key: 'depth' }, empty_count: 2 }, 10) });
    const marked = rows().filter(candidate => candidate.querySelector('.pm-row-missing')).map(candidate => candidate.querySelector('.pm-row-name')!.textContent);
    expect(marked).toEqual(['Height']);
    expect(rowValue('Height')).toBe(NOT_MEASURED);
    expect(row('Height').querySelector('.pm-row-missing-dot')).not.toBeNull();
  });
});

describe('MTC3·C6 Start over on the phone', () => {
  const MEASURED = [
    stepOf({ index: 0, label: 'Width', value: '120', measured: true }),
    stepOf({ index: 1, label: 'Depth', value: '60', measured: true }),
    stepOf({ index: 2, label: 'Height' }),
  ];

  test('mtc3_c6_start_over_asks_then_empties_every_row_and_stands_on_step_1_at_once', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: MEASURED, position: { key: 'height' }, empty_count: 1 }, 10) });
    screen.getByRole('button', { name: 'More options' }).click();
    await advance(0);
    screen.getByRole('button', { name: START_OVER_ENTRY }).click();
    await advance(0);
    const sheet = screen.getByTestId('confirm-sheet');
    expect(sheet.querySelector('.ph-confirm-text')!.textContent).toBe(START_OVER_QUESTION);
    env.mac.hold();
    screen.getByRole('button', { name: START_OVER }).click();
    await advance(0);
    const posts = postsTo(env, '/measuring/start_over');
    expect(posts.map(post => post.body)).toEqual([{ run_id: RUN }]);
    expect(posts[0].request).not.toBeNull();
    expect(cardName()).toBe('Width');
    expect(screen.getByTestId('card-value').textContent).toBe('— cm');
    expect(rowValue('Depth')).toBe('—'); // ahead of the card: not marked (MTC3 tidy-up)
    expect(rowValue('Height')).toBe('—');
  });

  test('mtc3_c6_start_over_is_disabled_with_nothing_measured', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: [stepOf({ index: 0, label: 'Width' }), stepOf({ index: 1, label: 'Depth' })], position: { key: 'width' }, empty_count: 2 }, 10) });
    screen.getByRole('button', { name: 'More options' }).click();
    await advance(0);
    expect((screen.getByRole('button', { name: START_OVER_ENTRY }) as HTMLButtonElement).disabled).toBe(true);
  });
});
