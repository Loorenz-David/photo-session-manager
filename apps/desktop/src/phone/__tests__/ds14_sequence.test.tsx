/**
 * DS14·C1–C5 — New session on the phone goes on into Properties and Dimensions (book 10I rules 17, 18, 21; MC-MT15,
 * MC-MT16, MC-MT19). The phone runs for real against the fake Mac (`helpers.ts`: `api.ts` and `socket.ts` are real, the
 * Mac's answers are given by `"METHOD path"`); a row's outcome is the exact request, or what the page shows.
 *
 * Fixture: `hello.features` with `sessions`, `start_session` and `measuring`; no active session; `GET /items/search?q=oak`
 * → Q (`T-200`, a Mac item), `GET /items/new` → `PSM-0502` with the types Lamps and Tables. The Mac answers the start of
 * session 12 (`SESSION`) with the page and the run (3, `RUN`) the test names; its session view is then session 12.
 */
import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import type { ItemHit, MeasuringSnapshot } from '../api';
import { advance, chairSession, type PhoneEnv, phoneEnv, startPhone } from './helpers';
import { API, measuringPhone, page, postsTo, propertiesOf, RUN, runOf, SESSION, stepOf, tapeOf } from './mt4_helpers';

const FEATURES = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions', 'start_session', 'measuring'];
const Q: ItemHit = { kind: 'item', item_id: 31, sku: 'T-200', title: 'Side lamp', item_type: 'Tables', barcode: null };

const session12 = () => chairSession(session => { session.id = SESSION; });
const drawer = () => screen.getByTestId('item-drawer');
const doneButton = () => within(screen.getByTestId('measuring-dimensions')).getByRole('button', { name: /^(Open session|Done)$/ }) as HTMLButtonElement;
const doneNote = () => screen.getByTestId('done-note').textContent;

async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}

/** The Mac's run for session 12, armed by New session unless told otherwise. */
function sequenceRun(run: Parameters<typeof runOf>[0] = {}, rev = 1000): MeasuringSnapshot {
  return runOf({ origin: 'new_session', views: { mac: false, phones: [1] }, ...run }, rev);
}

/** A paired phone on the Sessions screen whose Mac starts sessions and measures; the measuring reads answered. */
async function sessionsScreen(snapshot: MeasuringSnapshot | null): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: FEATURES };
  env.mac.answer(`GET ${API}/sessions?page=1`, 200, { rows: [], page: 1, pages: 1 });
  env.mac.answer(`GET ${API}/sessions/search?q=oak`, 200, { rows: [] });
  env.mac.answer(`GET ${API}/items/search?q=oak`, 200, { items: [Q] });
  env.mac.answer(`GET ${API}/items/search/shop?q=oak`, 200, { items: [] });
  env.mac.answer(`GET ${API}/items/search/manager?q=oak`, 200, { state: 'off', items: [], truncated: false, phase: null });
  env.mac.answer(`GET ${API}/items/new`, 200, { sku: 'PSM-0502', types: ['Lamps', 'Tables'], types_failed: false });
  if (snapshot) env.mac.answer(`GET ${API}/measuring`, 200, snapshot);
  env.mac.answer(`GET ${API}/tape`, 200, tapeOf());
  env.mac.answer(`GET ${API}/measuring/properties?session_id=${SESSION}`, 200, propertiesOf({ item_type: 'Dining table' }));
  await startPhone(env, null);
  return env;
}

/** The Mac answers the start with `page` and `snapshot` (its run), and then shows session 12. */
function startAnswers(env: PhoneEnv, page: 'properties' | 'dimensions' | 'session', snapshot: MeasuringSnapshot | null): void {
  env.mac.answer(`POST ${API}/sessions/start`, 200, { session_id: SESSION, page, measuring: snapshot, rev: 500, session: session12() });
  env.mac.view = { session: session12(), rev: 500 };
}

/** Types `oak` (the searches answer) and taps Q. */
async function pickQ(): Promise<void> {
  fireEvent.change(screen.getByPlaceholderText('SKU, title or barcode'), { target: { value: 'oak' } });
  await advance(300);
  const row = within(screen.getByTestId('items-found')).getAllByTestId('item-row').find(r => r.textContent?.includes('T-200'))!;
  await click(row);
  await advance(0);
}

describe('DS14·C1 a picked item opens the page the Mac answered', () => {
  test('ds14_c1a_an_item_answered_properties_opens_properties_with_its_run', async () => {
    const snapshot = sequenceRun({ page: 'properties', steps: [stepOf({ index: 0, label: 'Width' })], empty_count: 1 });
    const env = await sessionsScreen(snapshot);
    startAnswers(env, 'properties', snapshot);
    await pickQ();
    expect(postsTo(env, '/sessions/start').map(post => post.body)).toEqual([{ from: { kind: 'item', item_id: 31 } }]);
    expect(page()).not.toBeNull();
    expect(screen.getByTestId('measuring-properties')).toBeTruthy();
    expect(screen.getByRole('heading', { name: 'Properties' })).toBeTruthy();
    // The run the start answered, viewed already: the page does not ask to join it.
    expect(postsTo(env, '/measuring/open')).toEqual([]);
    expect(screen.getByRole('button', { name: 'Continue to measure' })).toBeTruthy();
    // No Start shooting step.
    expect(screen.queryByTestId('start-step')).toBeNull();
    expect(screen.queryByText('Start shooting')).toBeNull();
  });

  test('ds14_c1b_an_item_answered_dimensions_opens_dimensions_with_its_run', async () => {
    const snapshot = sequenceRun({
      page: 'dimensions', phase: 'ready', position: { key: 'depth', entry: null }, empty_count: 1, blocking: ['Depth'],
      steps: [stepOf({ index: 0, label: 'Width', value: '160', measured: true }), stepOf({ index: 1, label: 'Depth', required: true, blocks: true })],
    });
    const env = await sessionsScreen(snapshot);
    startAnswers(env, 'dimensions', snapshot);
    await pickQ();
    expect(postsTo(env, '/sessions/start')).toHaveLength(1);
    expect(postsTo(env, '/measuring/open')).toEqual([]);
    const dimensions = screen.getByTestId('measuring-dimensions');
    expect(within(screen.getByTestId('measuring-card')).getByText('Depth')).toBeTruthy();
    expect(within(dimensions).getByText('Width')).toBeTruthy();
    expect(screen.queryByTestId('measuring-properties')).toBeNull();
    expect(screen.queryByTestId('start-step')).toBeNull();
  });
});

describe('DS14·C2 nothing to ask, and a new item', () => {
  test('ds14_c2a_an_item_answered_session_opens_the_camera_view_of_that_session', async () => {
    const env = await sessionsScreen(null);
    startAnswers(env, 'session', null);
    await pickQ();
    expect(page()).toBeNull();
    expect(screen.queryByTestId('sessions-screen')).toBeNull();
    expect(screen.getByTestId('viewport')).toBeTruthy();
    expect(screen.queryByTestId('dock-skeleton')).toBeNull();
    expect(screen.getByRole('button', { name: 'Sessions' }).textContent).toBe('‹ BEY-123');
    expect(postsTo(env, '/measuring/open')).toEqual([]);
  });

  test('ds14_c2b_a_new_item_opens_the_page_the_answer_names', async () => {
    const snapshot = sequenceRun({ page: 'dimensions', phase: 'ready', position: { key: 'width', entry: null }, empty_count: 1, steps: [stepOf({ index: 0, label: 'Width' })] });
    const env = await sessionsScreen(snapshot);
    startAnswers(env, 'dimensions', snapshot);
    fireEvent.change(screen.getByPlaceholderText('SKU, title or barcode'), { target: { value: 'oak' } });
    await advance(300);
    await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
    const sheet = screen.getByTestId('new-item-sheet');
    await click(within(sheet).getByRole('radio', { name: 'Tables' }));
    await click(within(sheet).getByRole('button', { name: 'Start shooting' }));
    await advance(0);
    expect(postsTo(env, '/sessions/start').map(post => post.body)).toEqual([{ from: { kind: 'new', sku: 'PSM-0502', title: 'oak', item_type: 'Tables' } }]);
    expect(screen.getByTestId('measuring-dimensions')).toBeTruthy();
    expect(within(screen.getByTestId('measuring-card')).getByText('Width')).toBeTruthy();
  });
});

describe('DS14·C3 Properties', () => {
  const FIELDS = propertiesOf({
    item_type: 'Dining table',
    fields: [
      { key: 'shape', label: 'Shape', kind: 'choice', choices: ['rectangular', 'round'], unit: null, value: 'round' },
      { key: 'extensions', label: 'Extensions', kind: 'integer', choices: [], unit: null, value: 2 },
    ],
  });

  test('ds14_c3a_the_answers_fields_only_and_continue_goes_to_dimensions', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: sequenceRun({ steps: [stepOf({ index: 0, label: 'Width' })], empty_count: 1 }), properties: FIELDS });
    const properties = screen.getByTestId('measuring-properties');
    // Item type (in the header and the sub line), the set field and the count: nothing else (no Width).
    expect(screen.getByTestId('measuring-type').textContent).toBe('Dining table');
    expect(Array.from(properties.querySelectorAll('label, .pm-label')).map(label => label.textContent)).toEqual(['Shape', 'Extensions']);
    expect(within(properties).queryByLabelText('Width')).toBeNull();
    await click(screen.getByRole('button', { name: 'Continue to measure' }));
    expect(postsTo(env, '/measuring/continue').map(post => post.body)).toEqual([{ run_id: RUN }]);
    await env.socket().text({ type: 'measuring', ...sequenceRun({ page: 'dimensions', phase: 'ready', position: { key: 'width', entry: null }, steps: [stepOf({ index: 0, label: 'Width' })], empty_count: 1 }, 2000) });
    expect(screen.getByTestId('measuring-dimensions')).toBeTruthy();
    expect(screen.queryByTestId('measuring-properties')).toBeNull();
  });

  test('ds14_c3b_nothing_left_to_measure_reads_open_session_which_ends_the_run', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: sequenceRun({ steps: [stepOf({ index: 0, label: 'Width', value: '160', measured: true })], empty_count: 0, blocking: [] }), properties: FIELDS });
    expect(screen.queryByRole('button', { name: 'Continue to measure' })).toBeNull();
    await click(screen.getByRole('button', { name: 'Open session' }));
    expect(postsTo(env, '/measuring/done').map(post => post.body)).toEqual([{ run_id: RUN }]);
    expect(postsTo(env, '/measuring/continue')).toEqual([]);
  });

  test('ds14_c3c_a_tool_run_keeps_continue_to_measure', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: runOf({ origin: 'tool', empty_count: 0 }), properties: FIELDS });
    expect(screen.getByRole('button', { name: 'Continue to measure' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Open session' })).toBeNull();
  });
});

describe('DS14·C4 Open session and Done on Dimensions', () => {
  const STEPS = [stepOf({ index: 0, label: 'Width', value: '160', measured: true }), stepOf({ index: 1, label: 'Depth', required: true, blocks: true })];

  test('ds14_c4a_open_session_is_held_while_depth_is_missing_then_wakes_up', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: sequenceRun({ page: 'dimensions', phase: 'at_done', steps: STEPS, empty_count: 1, blocking: ['Depth'] }) });
    expect(doneButton().textContent).toBe('Open session');
    expect(doneButton().disabled).toBe(true);
    expect(doneNote()).toBe('Still needed: Depth');
    // The required step is marked.
    const depthRow = Array.from(screen.getByTestId('measuring-dimensions').querySelectorAll('.pm-row')).find(row => row.textContent?.includes('Depth'))!;
    expect(depthRow.querySelector('.pm-required')?.textContent).toBe(' Required');
    // Depth measured: the Mac's snapshot has nothing blocking.
    const measured = [STEPS[0], { ...STEPS[1], value: '45', measured: true, blocks: false }];
    await env.socket().text({ type: 'measuring', ...sequenceRun({ page: 'dimensions', phase: 'at_done', steps: measured, empty_count: 0, blocking: [] }, 2000) });
    expect(doneButton().textContent).toBe('Open session');
    expect(doneButton().disabled).toBe(false);
    expect(doneNote()).toBe('Next: session photos');
  });

  test('ds14_c4b_a_run_opened_from_the_drawer_ends_in_done', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: runOf({ origin: 'tool', page: 'dimensions', phase: 'at_done', steps: STEPS, empty_count: 1, blocking: ['Depth'] }) });
    expect(doneButton().textContent).toBe('Done');
    expect(doneButton().disabled).toBe(false);
    expect(doneNote()).toBe('1 not measured · next: session photos');
  });
});

describe('DS14·C5 leaving, and a refused Open session', () => {
  test('ds14_c5a_back_on_properties_opens_the_session_and_leaves_the_run', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: sequenceRun({ steps: [stepOf({ index: 0, label: 'Width' })], empty_count: 1 }) });
    await click(screen.getByRole('button', { name: 'Back to the session' }));
    expect(postsTo(env, '/measuring/leave').map(post => post.body)).toEqual([{ run_id: RUN }]);
    expect(page()).toBeNull();
    expect(drawer().style.transform).toBe('translateY(105%)');
    expect(screen.getByTestId('viewport')).toBeTruthy();
  });

  test('ds14_c5b_back_on_dimensions_opens_the_session_and_leaves_the_run', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { snapshot: sequenceRun({ page: 'dimensions', phase: 'at_done', steps: [stepOf({ index: 0, label: 'Width' })], empty_count: 1 }) });
    await click(screen.getByRole('button', { name: 'Back to the session' }));
    expect(postsTo(env, '/measuring/leave').map(post => post.body)).toEqual([{ run_id: RUN }]);
    expect(postsTo(env, '/measuring/back')).toEqual([]);
    expect(page()).toBeNull();
    expect(drawer().style.transform).toBe('translateY(105%)');
  });

  test('ds14_c5c_a_refused_open_session_keeps_the_page_with_the_names', async () => {
    const env = phoneEnv();
    // The phone saw nothing blocking; the Mac knows Depth is missing.
    await measuringPhone(env, { snapshot: sequenceRun({ page: 'dimensions', phase: 'at_done', steps: [stepOf({ index: 0, label: 'Depth', required: true })], empty_count: 1, blocking: [] }) });
    env.mac.answer(`POST ${API}/measuring/done`, 409, { error: { code: 'values_missing', message: 'Still needed: Depth' } });
    await click(doneButton());
    expect(postsTo(env, '/measuring/done')).toHaveLength(1);
    expect(page()).not.toBeNull();
    expect(screen.getByTestId('measuring-dimensions')).toBeTruthy();
    expect(doneNote()).toBe('Still needed: Depth');
    expect(screen.getByTestId('toast').textContent).not.toBe('That did not work. Try again.');
  });
});
