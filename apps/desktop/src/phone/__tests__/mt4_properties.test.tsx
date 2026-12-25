/**
 * MT4·C1, C3, C4 — the Fill item properties page: opening and leaving it, Properties drawn by kind and written at
 * once, the header (`plans/MT4_phone_measuring.md` U1; book 10I §The phone, §The design, MC-MT6, MC-MT7, MC-MT12).
 * The phone runs for real against the fake Mac; a row's outcome is the exact request, its request id, or what shows.
 */
import { fireEvent, screen } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { advance, chairSession, phoneEnv, startPhone } from './helpers';
import { measuringPhone, page, postsTo, propertiesOf, RUN, runOf, SESSION, stepOf, tapFillItemProperties } from './mt4_helpers';

const drawer = () => screen.getByTestId('item-drawer');

describe('MT4·C1 opening and leaving the page', () => {
  test('mt4_c1a_fill_item_properties_attaches_the_phone_and_reads_the_properties', async () => {
    const env = phoneEnv();
    await measuringPhone(env);
    const opens = postsTo(env, '/measuring/open');
    expect(opens.map(open => open.body)).toEqual([{ session_id: SESSION }]);
    expect(opens[0].request).toMatch(/.+-\d+$/);
    expect(env.mac.gets(`/measuring/properties?session_id=${SESSION}`)).toHaveLength(1);
    expect(page()).not.toBeNull();
    expect(screen.getByTestId('measuring-properties')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Continue to measure' })).toBeTruthy();
  });

  // DS14 re-derivation (10I MC-MT15 "Leaving with ‹ … at any page opens the session"): it closed to the item drawer.
  test('mt4_c1b_back_on_properties_leaves_the_run_and_opens_the_session', async () => {
    const env = phoneEnv();
    await measuringPhone(env);
    screen.getByRole('button', { name: 'Back to the session' }).click();
    await advance(0);
    expect(postsTo(env, '/measuring/leave').map(leave => leave.body)).toEqual([{ run_id: RUN }]);
    expect(postsTo(env, '/measuring/leave')[0].request).not.toBeNull();
    expect(page()).toBeNull();
    expect(drawer().style.transform).toBe('translateY(105%)');
  });

  test('mt4_c1c_a_done_snapshot_closes_the_page_to_the_sessions_photos', async () => {
    const env = phoneEnv();
    await measuringPhone(env);
    expect(page()).not.toBeNull();
    await env.socket().text({ type: 'measuring', rev: 2000, run: null, closed: { run_id: RUN, why: 'done' } });
    expect(page()).toBeNull();
    // The session's photos: the item drawer went too.
    expect(drawer().style.transform).toBe('translateY(105%)');
    expect(screen.getByTestId('viewport')).toBeTruthy();
  });

  test('mt4_c1c_a_session_switched_snapshot_closes_the_page', async () => {
    const env = phoneEnv();
    await measuringPhone(env);
    expect(page()).not.toBeNull();
    await env.socket().text({ type: 'measuring', rev: 2000, run: null, closed: { run_id: RUN, why: 'session_switched' } });
    expect(page()).toBeNull();
  });

  test('mt4_c1d_an_older_mac_without_measuring_gets_the_empty_container_and_no_request', async () => {
    // `FakeMac.hello.features` without "measuring".
    const older = phoneEnv();
    await startPhone(older, chairSession(session => { session.id = SESSION; }));
    const before = older.mac.requests.length;
    await tapFillItemProperties();
    expect(older.mac.requests.slice(before)).toEqual([]);
    expect(screen.getByTestId('properties-container').childElementCount).toBe(0);
  });
});

describe('MT4·C3 Properties', () => {
  const FIELDS = propertiesOf({
    item_type: 'Dining table',
    fields: [
      { key: 'shape', label: 'Shape', kind: 'choice', choices: ['rectangular', 'round', 'oval'], unit: null, value: 'rectangular' },
      { key: 'glass', label: 'Glass', kind: 'boolean', choices: [], unit: null, value: true },
      { key: 'extensions', label: 'Extensions', kind: 'integer', choices: [], unit: null, value: 2 },
      { key: 'top_width', label: 'Top width', kind: 'decimal', choices: [], unit: null, value: '120' },
    ],
  });
  const TABLE = runOf({ steps: [stepOf({ index: 0, label: 'Top width' }), stepOf({ index: 1, label: 'Height' })] });

  test('mt4_c3a_fields_are_drawn_by_kind', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: TABLE, properties: FIELDS });
    expect(screen.getByRole('heading', { name: 'Properties' })).toBeTruthy();
    const shape = screen.getByLabelText('Shape') as HTMLSelectElement;
    expect(shape.tagName).toBe('SELECT');
    expect(shape.classList.contains('pm-select')).toBe(true);
    expect(shape.value).toBe('rectangular');
    expect(Array.from(shape.options).map(option => option.value)).toEqual(['', 'rectangular', 'round', 'oval']);
    const glass = screen.getByLabelText('Glass') as HTMLSelectElement;
    expect(glass.tagName).toBe('SELECT');
    expect(Array.from(glass.options).map(option => option.textContent)).toEqual(['—', 'Yes', 'No']);
    expect(glass.value).toBe('yes');
    expect((screen.getByLabelText('Extensions') as HTMLInputElement).value).toBe('2');
    expect(screen.getByRole('button', { name: 'One fewer extensions' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'One more extensions' })).toBeTruthy();
    const width = screen.getByLabelText('Top width') as HTMLInputElement;
    expect(width.value).toBe('120');
    expect(width.getAttribute('inputmode')).toBe('decimal');
    expect(width.parentElement!.textContent).toBe('cm');
  });

  test('mt4_c3b_a_choice_and_a_plus_are_written_at_once_each_with_its_request_id', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: TABLE, properties: FIELDS });
    fireEvent.change(screen.getByLabelText('Shape'), { target: { value: 'round' } });
    await advance(0);
    screen.getByRole('button', { name: 'One more extensions' }).click();
    await advance(0);
    const writes = postsTo(env, '/measuring/field');
    expect(writes.map(write => write.body)).toEqual([
      { run_id: RUN, key: 'shape', value: 'round' },
      { run_id: RUN, key: 'extensions', value: 3 },
    ]);
    expect(writes[0].request).not.toBeNull();
    expect(writes[1].request).not.toBeNull();
    expect(writes[0].request).not.toBe(writes[1].request);
    // Shown at once.
    expect((screen.getByLabelText('Shape') as HTMLSelectElement).value).toBe('round');
    expect((screen.getByLabelText('Extensions') as HTMLInputElement).value).toBe('3');
  });

  test('mt4_c3b_at_0_the_minus_sends_nothing', async () => {
    const env = phoneEnv();
    const zero = { ...FIELDS, fields: FIELDS.fields.map(field => (field.key === 'extensions' ? { ...field, value: 0 } : field)) };
    await measuringPhone(env, { snapshot: TABLE, properties: zero });
    fireEvent.click(screen.getByRole('button', { name: 'One fewer extensions' }));
    await advance(0);
    expect(postsTo(env, '/measuring/field')).toEqual([]);
    expect((screen.getByLabelText('Extensions') as HTMLInputElement).value).toBe('0');
  });

  test('mt4_c3c_an_item_without_a_type_chooses_one', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: runOf({ header: { item_type: '', id_line: '4412' } }), properties: propertiesOf({ item_type: '', fields: [], item_types: ['table', 'chair'] }) });
    fireEvent.change(screen.getByLabelText('Item type'), { target: { value: 'table' } });
    await advance(0);
    expect(postsTo(env, '/measuring/item_type').map(write => write.body)).toEqual([{ run_id: RUN, item_type: 'table' }]);
  });

  test('mt4_c3d_continue_to_measure_sends_continue', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: TABLE, properties: FIELDS });
    screen.getByRole('button', { name: 'Continue to measure' }).click();
    await advance(0);
    expect(postsTo(env, '/measuring/continue').map(post => post.body)).toEqual([{ run_id: RUN }]);
  });
});

describe('MT4·C4 the header', () => {
  test('mt4_c4a_the_header_centres_the_item_type_and_its_id_line_in_monospace', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: runOf({ header: { item_type: 'Dining table', id_line: '4412' } }) });
    expect(screen.getByTestId('measuring-type').textContent).toBe('Dining table');
    const id = screen.getByTestId('measuring-id');
    expect(id.textContent).toBe('4412');
    expect(id.classList.contains('pm-mono')).toBe(true);
  });

  // DS14 re-derivation (10I MC-MT15): ‹ on Dimensions went back to Properties; it now leaves and opens the session too.
  test('mt4_c4b_back_on_dimensions_leaves_the_run_and_opens_the_session', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: runOf({ page: 'dimensions', phase: 'at_done' }) });
    screen.getByRole('button', { name: 'Back to the session' }).click();
    await advance(0);
    expect(postsTo(env, '/measuring/back')).toEqual([]);
    expect(postsTo(env, '/measuring/leave').map(post => post.body)).toEqual([{ run_id: RUN }]);
    expect(page()).toBeNull();
    expect(drawer().style.transform).toBe('translateY(105%)');
  });
});
