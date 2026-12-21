// SC10 — the wide plate on the phone (book 10L SR17, N14; 10M MC-SR7 §1, §5, MC-SR8 §4): rows SC10·C1, SC10·C3(a),
// SC10·C4(a). Fixture: the chair session (id 7; template shots B 12, A 11, C 13); its feed's `wide_plate` as each row
// says; `hello.features` with "plates" unless the row says otherwise. The plate's time is 09:12 on this phone's clock.
import { render, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { PhoneSession } from '../api';
import { WidePlateRow } from '../components/WidePlateRow';
import { advance, chairSession, type PhoneEnv, phoneEnv, startPhone } from './helpers';

const PLATES = ['live', 'capture', 'focus', 'current_shot', 'move', 'plates'];
const AT_0912 = new Date(2026, 11, 21, 9, 12).getTime();
type Plate = NonNullable<PhoneSession['wide_plate']>;
const missing: Plate = { state: 'missing', taken_at: null, armed: false };
const present: Plate = { state: 'present', taken_at: AT_0912, armed: false };
const armed: Plate = { state: 'present', taken_at: AT_0912, armed: true };
const withPlate = (plate: Plate | undefined) => chairSession(session => {
  if (plate) session.wide_plate = plate;
});

async function start(session: PhoneSession, features: string[] = PLATES): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features };
  await startPhone(env, session);
  return env;
}
async function openMenu(): Promise<void> {
  screen.getByRole('button', { name: 'Item' }).click();
  await advance(0);
}
const plateCalls = (env: PhoneEnv) => env.mac.requests.filter(request => request.path.includes('/plates'));

// ---- C1: the row, one test per state ----

test('sc10_c1_present_reads_wide_plate_and_its_time_with_retake', () => {
  render(<WidePlateRow plate={present} onArm={() => undefined} onCancel={() => undefined} />);
  const row = screen.getByTestId('wide-plate-row');
  expect(within(row).getByRole('status').textContent).toBe('Wide plate · 09:12');
  expect(within(row).getAllByRole('button').map(button => button.textContent)).toEqual(['Retake wide plate']);
});

test('sc10_c1_missing_reads_no_wide_plate_yet_with_take', () => {
  render(<WidePlateRow plate={missing} onArm={() => undefined} onCancel={() => undefined} />);
  const row = screen.getByTestId('wide-plate-row');
  expect(within(row).getByRole('status').textContent).toBe('No wide plate yet');
  expect(within(row).getAllByRole('button').map(button => button.textContent)).toEqual(['Take wide plate']);
});

// ---- C3(a): nothing per template shot, nothing in the dock ----

test.each([['missing', missing], ['present', present], ['armed', armed]] as const)(
  'sc10_c3a_no_plate_chip_line_or_button_on_any_shot_or_in_the_dock_when_%s',
  async (_name, plate) => {
    await start(withPlate(plate));
    const dock = screen.getByTestId('dock');
    // The dock shows the three template shots, the extra and the Condition image.
    expect(dock.querySelectorAll('[data-dock-k]').length).toBeGreaterThanOrEqual(5);
    expect(dock.textContent ?? '').not.toMatch(/\bplate/i);
    expect(dock.querySelectorAll('[class*="-plate"], [data-testid*="plate"]')).toHaveLength(0);
    // The whole screen outside the item drawer (shot list, dock, control bar, overlay) says nothing of a plate.
    const drawer = screen.getByTestId('item-drawer');
    const outside = Array.from(document.body.querySelectorAll('*')).filter(element => !drawer.contains(element) && element.children.length === 0);
    expect(outside.map(element => element.textContent ?? '').filter(text => /\bplate/i.test(text))).toEqual([]);
    expect(outside.filter(element => /\bplate/i.test(`${element.getAttribute('class') ?? ''} ${element.getAttribute('data-testid') ?? ''} ${element.getAttribute('aria-label') ?? ''}`))).toEqual([]);
  },
);

// ---- C4(a): no row without the Mac's `plates` feature (and none for a feed without a wide plate) ----

test('sc10_c4a_no_wide_plate_row_without_the_plates_feature', async () => {
  const env = await start(withPlate(present), PLATES.filter(feature => feature !== 'plates'));
  await openMenu();
  const drawer = screen.getByTestId('item-drawer');
  expect(within(drawer).queryByTestId('wide-plate-row')).toBeNull();
  expect(drawer.textContent ?? '').not.toMatch(/\bplate/i);
  expect(plateCalls(env)).toEqual([]);
});

// A Capture One session: the Mac's feed has no `wide_plate` key (SC10·C4(b), `phone_view.rs`).
test('sc10_c4a_a_capture_one_session_whose_feed_carries_no_wide_plate_shows_no_row', async () => {
  const env = await start(withPlate(undefined));
  await openMenu();
  const drawer = screen.getByTestId('item-drawer');
  expect(within(drawer).queryByTestId('wide-plate-row')).toBeNull();
  expect(drawer.textContent ?? '').not.toMatch(/\bplate/i);
  expect(plateCalls(env)).toEqual([]);
});
