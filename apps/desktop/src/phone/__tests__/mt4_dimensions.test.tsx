/**
 * MT4·C5–C8 — Dimensions on the phone: the highest `rev` kept, reads at a socket reopen, typing and notices, the drawing
 * and its zoom, the card and the list, typing by the keypad, the count question, Done (`plans/MT4_phone_measuring.md`
 * U2; book 10I §The design, MC-MT6, MC-MT7, MC-MT8, MC-MT11). The phone runs for real against the fake Mac; snapshots
 * arrive as the Mac's `measuring` socket messages.
 */
import { fireEvent, screen } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { zoomTo } from '@/lib/measuring/zoom';
import type { MeasuringSnapshot } from '../api';
import { PHONE_ZOOM_MARGIN, STAGE } from '../components/measuring/PhoneDrawing';
import { advance, type PhoneEnv, phoneEnv, TOKEN } from './helpers';
import { API, measuringPhone, page, postsTo, RUN, runOf, stepOf, tapeOf } from './mt4_helpers';

type Run = NonNullable<MeasuringSnapshot['run']>;

/** A Dimensions snapshot of run 3 at `rev`. */
const dims = (run: Partial<Run>, rev: number) => runOf({ page: 'dimensions', phase: 'ready', ...run }, rev);
const send = (env: PhoneEnv, snapshot: MeasuringSnapshot) => env.socket().text({ type: 'measuring', ...snapshot });
const card = () => screen.getByTestId('measuring-card');
const cardValue = () => screen.getByTestId('card-value').textContent;
const rows = () => Array.from(document.querySelectorAll<HTMLButtonElement>('.pm-row'));
const row = (name: string) => rows().find(candidate => candidate.querySelector('.pm-row-name')!.textContent === name)!;
const doneNote = () => screen.getByTestId('done-note').textContent;

/** Width (current, empty unless given) and Depth. */
const TWO = (width: string | null) => [stepOf({ index: 0, label: 'Width', value: width }), stepOf({ index: 1, label: 'Depth' })];

/** 4 available steps (Width and Depth valued; Depth current), Extensions a list of count 2 with one entry. */
const FOUR = [
  stepOf({ index: 0, label: 'Width', value: '120' }),
  stepOf({ index: 1, label: 'Depth', value: '60', hint: 'Across the top, front to back.' }),
  stepOf({ index: 2, label: 'Height' }),
  stepOf({ index: 3, label: 'Extensions', kind: 'decimal_list', count: 2, entries: [{ index: 1, value: '45', beyond_count: false }, { index: 2, value: null, beyond_count: false }] }),
];

describe('MT4·C5 the snapshot on the phone', () => {
  test('mt4_c5a_the_page_keeps_the_highest_rev', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: TWO(null), position: { step: 0 } }, 10) });
    await send(env, dims({ steps: TWO('20'), position: { step: 0 } }, 20));
    expect(cardValue()).toBe('20 cm');
    await send(env, dims({ steps: TWO('19'), position: { step: 0 } }, 19));
    expect(cardValue()).toBe('20 cm');
    await send(env, dims({ steps: TWO('21'), position: { step: 0 } }, 21));
    expect(cardValue()).toBe('21 cm');
  });

  test('mt4_c5b_a_reopened_socket_reads_the_run_and_the_tape_once_each', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: TWO(null), position: { step: 0 } }, 10) });
    const before = { measuring: env.mac.gets('/measuring').length, tape: env.mac.gets('/tape').length };
    await env.socket().drop();
    // While away the Mac moved on: Width measured, and the tape needs Bluetooth.
    env.mac.answer(`GET ${API}/measuring`, 200, dims({ steps: TWO('88'), position: { step: 0 } }, 50));
    env.mac.answer(`GET ${API}/tape`, 200, tapeOf({ status: 'needs_action', text: 'Turn Bluetooth on' } as never));
    await advance(500);
    await env.socket().accept();
    expect(env.mac.gets('/measuring').length - before.measuring).toBe(1);
    expect(env.mac.gets('/tape').length - before.tape).toBe(1);
    expect(cardValue()).toBe('88 cm');
    expect(screen.getByRole('button', { name: 'More options' }).getAttribute('data-needs-action')).toBe('true');
  });

  test('mt4_c5c_a_write_types_in_at_60_ms_a_digit_and_a_notice_shows_once_for_1_6_s', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: TWO(null), position: { step: 0 } }, 10) });
    await send(env, dims({ steps: TWO('121'), position: { step: 0 }, phase: 'reviewing', last_write: { step: 0, value: '121', rev: 30 } }, 30));
    await advance(60);
    expect(cardValue()).toBe('1 cm');
    await advance(60);
    expect(cardValue()).toBe('12 cm');
    await advance(60);
    expect(cardValue()).toBe('121 cm');
    const notice = { id: 7, code: 'syncing' as const, text: 'Tape memory still loading' };
    await send(env, dims({ steps: TWO('121'), position: { step: 0 }, last_write: { step: 0, value: '121', rev: 30 }, notice }, 31));
    expect(card().querySelector('[role="status"]')!.textContent).toBe('Tape memory still loading');
    expect(screen.queryByTestId('card-value')).toBeNull();
    await advance(1600);
    expect(screen.queryByText('Tape memory still loading')).toBeNull();
    expect(cardValue()).toBe('121 cm');
    // The same notice id again shows nothing.
    await send(env, dims({ steps: TWO('121'), position: { step: 0 }, last_write: { step: 0, value: '121', rev: 30 }, notice }, 32));
    expect(screen.queryByText('Tape memory still loading')).toBeNull();
  });
});

describe('MT4·C6 the drawing, the card and the list', () => {
  const FRONT = { view_id: 5, view_name: 'Front', line_id: 9 };
  const LINES = [
    { line_id: 8, a: { x: 0.1, y: 0.8 }, b: { x: 0.9, y: 0.8 } },
    { line_id: 9, a: { x: 0.2, y: 0.3 }, b: { x: 0.6, y: 0.3 } },
  ];

  test('mt4_c6a_the_stage_shows_the_steps_drawing_zoomed_to_its_line', async () => {
    const env = phoneEnv();
    env.mac.answer(`GET ${API}/measuring/lines?view_id=5`, 200, LINES);
    await measuringPhone(env, { snapshot: dims({ steps: [stepOf({ index: 0, label: 'Width', drawing: FRONT })], position: { step: 0 } }, 10) });
    const image = screen.getByTestId('measuring-stage').querySelector('img')!;
    expect(image.getAttribute('src')).toBe(`${API}/measuring/drawing?view_id=5&line_id=9&pair=${TOKEN}`);
    expect(env.mac.gets('/measuring/lines?view_id=5')).toHaveLength(1);
    const zoom = zoomTo(LINES[1], STAGE, PHONE_ZOOM_MARGIN);
    expect(zoom.scale).toBeGreaterThan(1);
    expect(screen.getByTestId('measuring-stage').querySelector('.pm-stage-layer')!.getAttribute('data-zoom')).toBe(`${zoom.scale},${zoom.x},${zoom.y}`);
    const name = screen.getByTestId('measuring-stage').querySelector('.pm-stage-name')!;
    expect(name.textContent).toBe('Front');
    expect(name.classList.contains('pm-caps')).toBe(true);
  });

  test('mt4_c6b_a_drawing_the_mac_cannot_serve_leaves_a_plain_square_with_the_view_name', async () => {
    const env = phoneEnv();
    // The drawing route answers 404: the browser's image load fails (jsdom loads no image; its `error` is the 404).
    env.mac.answer(`GET ${API}/measuring/drawing?view_id=5&line_id=9`, 404, { error: { code: 'not_found' } });
    await measuringPhone(env, { snapshot: dims({ steps: [stepOf({ index: 0, label: 'Width', drawing: FRONT })], position: { step: 0 } }, 10) });
    const stage = screen.getByTestId('measuring-stage');
    fireEvent.error(stage.querySelector('img')!);
    await advance(0);
    expect(stage.querySelector('img')).toBeNull();
    expect(stage.querySelector('.pm-stage-name')!.textContent).toBe('Front');
  });

  test('mt4_c6c_the_card_and_one_row_per_step_and_entry_choose_what_is_measured', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: FOUR, position: { step: 1 }, empty_count: 2 }, 10) });
    expect(card().querySelector('.pm-caps')!.textContent).toBe('2 of 4');
    expect(card().querySelector('.pm-card-name')!.textContent).toBe('Depth');
    expect(cardValue()).toBe('60 cm');
    expect(rows().map(r => [r.querySelector('.pm-row-number')!.textContent, r.querySelector('.pm-row-name')!.textContent, r.querySelector('.pm-row-value')!.textContent]))
      .toEqual([['1', 'Width', '120 cm'], ['3', 'Height', '—'], ['4', 'Extensions 1', '45 cm'], ['', 'Extensions 2', '—']]);
    // The list's order: Width, the card (Depth), Height, Extensions 1 and 2, then Done.
    const order = Array.from(document.querySelector('.pm-list')!.children).map(child => child.classList.contains('pm-card') ? 'card' : child.textContent);
    expect(order).toEqual(['1Width120 cm', 'card', '3Height—', '4Extensions 145 cm', 'Extensions 2—', 'Done', '2 not measured · next: session photos']);
    row('Height').click();
    await advance(0);
    row('Extensions 2').click();
    await advance(0);
    expect(postsTo(env, '/measuring/choose').map(post => post.body)).toEqual([{ run_id: RUN, step: 2 }, { run_id: RUN, step: 3, entry: 2 }]);
  });
});

describe('MT4·C7 typing and the count', () => {
  test('mt4_c7a_tapping_the_value_opens_the_keypad_and_enter_sends_the_text', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: FOUR, position: { step: 1 } }, 10) });
    screen.getByTestId('card-value').click();
    await advance(0);
    const input = screen.getByLabelText('Type a value in cm') as HTMLInputElement;
    expect(input.tagName).toBe('INPUT');
    expect(input.getAttribute('inputmode')).toBe('decimal');
    expect(document.activeElement).toBe(input);
    fireEvent.change(input, { target: { value: '45,5' } });
    fireEvent.keyDown(input, { key: 'Enter' });
    await advance(0);
    expect(postsTo(env, '/measuring/type').map(post => post.body)).toEqual([{ run_id: RUN, step: 1, text: '45,5' }]);
    expect(postsTo(env, '/measuring/type')[0].request).not.toBeNull();
  });

  test('mt4_c7b_a_refused_text_stays_and_the_notice_slot_says_why_for_1_6_s', async () => {
    const env = phoneEnv();
    env.mac.answer(`POST ${API}/measuring/type`, 400, { error: { code: 'invalid_number', message: 'Type a number of 0 or more' } });
    await measuringPhone(env, { snapshot: dims({ steps: FOUR, position: { step: 1 } }, 10) });
    screen.getByTestId('card-value').click();
    await advance(0);
    const input = screen.getByLabelText('Type a value in cm') as HTMLInputElement;
    fireEvent.change(input, { target: { value: 'abc' } });
    fireEvent.keyDown(input, { key: 'Enter' });
    await advance(0);
    expect(card().querySelector('[role="status"]')!.textContent).toBe('Type a number of 0 or more');
    expect((screen.getByLabelText('Type a value in cm') as HTMLInputElement).value).toBe('abc');
    await advance(1600);
    expect(screen.queryByText('Type a number of 0 or more')).toBeNull();
    expect((screen.getByLabelText('Type a value in cm') as HTMLInputElement).value).toBe('abc');
  });

  test('mt4_c7c_the_count_question_sends_one_count_800_ms_after_the_last_plus', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: FOUR, position: { step: 3 }, phase: 'asking_count' }, 10) });
    expect(card().querySelector('.pm-count-question')!.textContent).toBe('How many extensions?');
    const count = screen.getByLabelText('How many extensions?') as HTMLInputElement;
    expect(count.value).toBe('2');
    screen.getByRole('button', { name: 'One more extensions' }).click();
    await advance(0);
    screen.getByRole('button', { name: 'One more extensions' }).click();
    await advance(0);
    expect((screen.getByLabelText('How many extensions?') as HTMLInputElement).value).toBe('4');
    await advance(799);
    expect(postsTo(env, '/measuring/count')).toEqual([]);
    await advance(1);
    expect(postsTo(env, '/measuring/count').map(post => post.body)).toEqual([{ run_id: RUN, step: 3, count: 4 }]);
    await advance(2000);
    expect(postsTo(env, '/measuring/count')).toHaveLength(1);
  });
});

describe('MT4·C8 Done', () => {
  test('mt4_c8a_the_note_under_done_counts_what_is_empty', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: dims({ steps: FOUR, position: { step: 2 }, empty_count: 2 }, 10) });
    expect(doneNote()).toBe('2 not measured · next: session photos');
    await send(env, dims({ steps: FOUR, phase: 'at_done', position: null, empty_count: 0 }, 11));
    expect(doneNote()).toBe('Next: session photos');
  });

  test('mt4_c8b_done_ends_the_run_and_the_closing_snapshot_shows_the_sessions_photos', async () => {
    const env = phoneEnv();
    env.mac.answer(`POST ${API}/measuring/done`, 200, { measuring: { rev: 20, run: null, closed: { run_id: RUN, why: 'done' } }, rev: 5 });
    await measuringPhone(env, { snapshot: dims({ steps: FOUR, phase: 'at_done', position: null }, 10) });
    const done = screen.getByRole('button', { name: 'Done' });
    expect(done.classList.contains('pm-pill')).toBe(true);
    done.click();
    await advance(0);
    expect(postsTo(env, '/measuring/done').map(post => post.body)).toEqual([{ run_id: RUN }]);
    expect(page()).toBeNull();
    expect(screen.getByTestId('item-drawer').style.transform).toBe('translateY(105%)');
  });

  test('mt4_c8c_no_save_skip_retake_confirm_or_cancel_and_no_line_under_the_reading', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: runOf({}, 10) });
    const forbidden = /^(save|skip|retake|confirm|cancel)\b/i;
    const names = () => screen.getAllByRole('button').map(button => button.getAttribute('aria-label') ?? button.textContent ?? '');
    expect(names().filter(name => forbidden.test(name.trim()))).toEqual([]);
    const phases: Partial<Run>[] = [
      { phase: 'ready', position: { step: 1 } },
      { phase: 'reviewing', position: { step: 1 }, last_write: { step: 1, value: '60', rev: 12 } },
      { phase: 'asking_count', position: { step: 3 } },
      { phase: 'at_done', position: null },
    ];
    let rev = 10;
    for (const phase of phases) {
      await send(env, dims({ steps: FOUR, ...phase }, ++rev));
      await advance(300);
      expect(names().filter(name => forbidden.test(name.trim()))).toEqual([]);
      const current = screen.queryByTestId('measuring-card');
      if (!current) continue;
      // The card holds its top row, the hint, and (asking) the count question; nothing else.
      const parts = Array.from(current.children).map(child => child.className);
      const allowed = phase.phase === 'asking_count' ? ['pm-card-top', 'pm-count'] : ['pm-card-top', 'pm-card-hint'];
      expect(parts.filter(part => !allowed.includes(part))).toEqual([]);
    }
  });
});
