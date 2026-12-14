// CR24·U2 — starting a session on the phone (master_plan_corrections §5 PS5, PS9, PS10, PS4, §6 v13; book 10J LV-D26
// (1), (4), (7)): rows CR24·C8–C10. Fixture: `hello.features` = the five of today, "sessions" and "start_session"; no
// active session; `GET /sessions/search?q=oak` → B (`PSM-4413` "Oak table", published); `GET /items/search?q=oak` → Q
// (`T-200` "Side lamp", a Mac item); `GET /items/search/shop?q=oak` → P (`T-100` "Oak bench", a shop product);
// `GET /items/new` → `{sku: "PSM-0502", types: ["Lamps", "Tables"], types_failed: false}`. "Held" = the Mac has not
// answered yet (`FakeMac.hold`).
import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { ItemHit, SessionRow } from '../api';
import { advance, chairSession, type PhoneEnv, phoneEnv, startPhone } from './helpers';

const FEATURES = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions', 'start_session'];
const API = '/api/phone/v1';
const P_ID = 'gid://shopify/Product/100';
const Q_ID = 31;
const S = 51;
const EXT = 'custom.extensions';
const B: SessionRow = { id: 43, sku: 'PSM-4413', title: 'Oak table', item_type: 'Tables', photos: 3, published: true, arranged: false, cover: null };
const Q: ItemHit = { kind: 'item', item_id: Q_ID, sku: 'T-200', title: 'Side lamp', item_type: 'Lamps', barcode: null };
const P: ItemHit = { kind: 'shop', external_id: P_ID, sku: 'T-100', title: 'Oak bench', item_type: 'Tables', barcode: '7350000000017' };

const box = () => screen.getByPlaceholderText('SKU, title or barcode') as HTMLInputElement;
const shutter = () => screen.queryByRole('button', { name: 'Capture' });
const back = () => screen.queryByRole('button', { name: 'Sessions' });
const toast = () => screen.getByTestId('toast').textContent;
const headings = () => Array.from(document.querySelectorAll('.ph-sessions-heading')).map(heading => heading.textContent);
const skus = (container: HTMLElement) => Array.from(container.querySelectorAll('.ph-session-sku')).map(sku => sku.textContent);

async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}

/** A paired phone with `start_session`, no active session, the fixture's answers. */
async function start(): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: FEATURES };
  env.mac.answer(`GET ${API}/sessions?page=1`, 200, { rows: [], page: 1, pages: 1 });
  env.mac.answer(`GET ${API}/sessions/search?q=oak`, 200, { rows: [B] });
  env.mac.answer(`GET ${API}/items/search?q=oak`, 200, { items: [Q] });
  env.mac.answer(`GET ${API}/items/search/shop?q=oak`, 200, { items: [P] });
  env.mac.answer(`GET ${API}/items/new`, 200, { sku: 'PSM-0502', types: ['Lamps', 'Tables'], types_failed: false });
  await startPhone(env, null);
  return env;
}

/** Types `oak` and waits for the shop's search too. */
async function searchOak(): Promise<void> {
  fireEvent.change(box(), { target: { value: 'oak' } });
  await advance(300);
}

const itemRow = (sku: string) => within(screen.getByTestId('items-found')).getAllByTestId('item-row').find(row => row.textContent?.includes(sku))!;

// ---- C8: the search's groups (PS5) ----

test('cr24_c8a_the_three_groups_in_order_with_their_debounces', async () => {
  const env = await start();
  fireEvent.change(box(), { target: { value: 'oak' } });
  await advance(74);
  expect(env.mac.gets('/sessions/search?q=oak')).toHaveLength(0);
  expect(env.mac.gets('/items/search?q=oak')).toHaveLength(0);
  await advance(1);
  expect(env.mac.gets('/sessions/search?q=oak')).toHaveLength(1);
  expect(env.mac.gets('/items/search?q=oak')).toHaveLength(1);
  expect(env.mac.gets('/items/search/shop?q=oak')).toHaveLength(0);
  await advance(224);
  expect(env.mac.gets('/items/search/shop?q=oak')).toHaveLength(0);
  await advance(1);
  expect(env.mac.gets('/items/search/shop?q=oak')).toHaveLength(1);
  expect(headings()).toEqual(['Sessions', 'Start a new session', 'New item · PSM-0502']);
  expect(skus(screen.getByTestId('sessions-found'))).toEqual(['PSM-4413']);
  const items = screen.getByTestId('items-found');
  expect(skus(items)).toEqual(['T-200', 'T-100']);
  expect(within(itemRow('T-100')).getByText('in the shop')).toBeTruthy();
  expect(within(itemRow('T-200')).queryByText('in the shop')).toBeNull();
});

test('cr24_c8b_the_shop_down_says_so_and_the_rest_shows', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}/items/search/shop?q=oak`, 500, { error: { code: 'internal', message: 'x' } });
  await searchOak();
  expect(headings()).toEqual(['Sessions', 'Start a new session', 'New item · PSM-0502']);
  const startHeading = Array.from(document.querySelectorAll('.ph-sessions-heading')).find(heading => heading.textContent === 'Start a new session')!;
  const after = [];
  for (let node = startHeading.nextElementSibling; node && !node.classList.contains('ph-sessions-heading'); node = node.nextElementSibling) after.push(node);
  expect(after.some(node => node.textContent === 'Shop unavailable')).toBe(true);
  expect(skus(screen.getByTestId('sessions-found'))).toEqual(['PSM-4413']);
  expect(skus(screen.getByTestId('items-found'))).toEqual(['T-200']);
});

// ---- C9: start at the tap (PS9) and the set-fields step (PS10) ----

test('cr24_c9a_a_shop_product_starts_at_the_tap', async () => {
  const env = await start();
  await searchOak();
  env.mac.hold();
  await click(itemRow('T-100'));
  expect(back()?.textContent).toBe('‹ T-100');
  const skeleton = screen.getByTestId('dock-skeleton');
  expect(skeleton.querySelectorAll('[data-dock-k]')).toHaveLength(0);
  expect(skeleton.querySelectorAll('.ph-photo-wait').length).toBeGreaterThan(0);
  expect(shutter()?.getAttribute('aria-disabled')).toBe('true');
  const starts = env.mac.requests.filter(request => request.method === 'POST' && request.path === `${API}/sessions/start`);
  expect(starts.map(request => request.body)).toEqual([{ from: { kind: 'shop', external_id: P_ID }, open_when_no_fields: true }]);
  expect(starts[0].request).toMatch(/^[0-9a-z]{8}-\d+$/);
});

test('cr24_c9b_an_opened_start_shows_its_session', async () => {
  const env = await start();
  await searchOak();
  const chair = chairSession();
  env.mac.answer(`POST ${API}/sessions/start`, 200, { session_id: chair.id, opened: true, fields: [], set_in_use: null, rev: 500, session: chair });
  env.mac.view = { session: chair, rev: 500 };
  await click(itemRow('T-200'));
  await advance(0);
  expect(screen.queryByTestId('dock-skeleton')).toBeNull();
  const tiles = Array.from(screen.getByTestId('dock').querySelectorAll<HTMLElement>('[data-dock-k]')).map(tile => tile.dataset.dockK);
  expect(tiles).toEqual(['p201', 's11', 's13', 'p202', 'free', 'p203']);
  expect(shutter()?.getAttribute('aria-disabled')).not.toBe('true');
  expect(back()?.textContent).toBe('‹ BEY-123');
});

test('cr24_c9c_the_set_fields_step_writes_and_starts_shooting', async () => {
  const env = await start();
  await searchOak();
  env.mac.answer(`POST ${API}/sessions/start`, 200, {
    session_id: S, opened: false, set_in_use: 'Extensions is 2', rev: 500, session: null,
    fields: [{ key: EXT, label: 'Extensions', kind: 'integer', choices: [], unit: null, value: 2 }],
  });
  env.mac.answer(`POST ${API}/sessions/${S}/fields/${EXT}`, 200, {
    field: { key: EXT, label: 'Extensions', kind: 'integer', choices: [], unit: null, value: 3 }, set_in_use: null, rev: 501, session: null,
  });
  env.mac.view = { session: null, rev: 501 };
  await click(itemRow('T-100'));
  await advance(0);
  const step = screen.getByTestId('start-step');
  expect(within(step).getByText('T-100')).toBeTruthy();
  expect(within(step).getByText('Oak bench')).toBeTruthy();
  const fields = step.querySelectorAll('[data-field]');
  expect(fields).toHaveLength(1);
  const input = within(step).getByLabelText('Extensions') as HTMLInputElement;
  expect(input.value).toBe('2');
  expect(screen.getByTestId('set-in-use').textContent).toBe('Set in use: Extensions is 2');
  expect(within(step).getByRole('button', { name: 'Start shooting' })).toBeTruthy();

  fireEvent.change(input, { target: { value: '3' } });
  fireEvent.blur(input);
  await advance(0);
  expect(env.mac.posts(`/sessions/${S}/fields/${EXT}`)).toEqual([{ value: 3 }]);
  expect(screen.getByTestId('set-in-use').textContent).toBe('Set in use: Original');

  await click(within(step).getByRole('button', { name: 'Start shooting' }));
  expect(env.mac.allPosts().map(([path]) => path)).toEqual(['/sessions/start', `/sessions/${S}/fields/${EXT}`, `/sessions/${S}/open`]);
});

// ---- C10: New item (PS9) and a SKU taken meanwhile (PS4) ----

test('cr24_c10a_new_item_starts_with_the_next_sku_and_a_type', async () => {
  const env = await start();
  await searchOak();
  await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
  const sheet = screen.getByTestId('new-item-sheet');
  expect((within(sheet).getByLabelText('SKU') as HTMLInputElement).value).toBe('PSM-0502');
  expect(within(sheet).getAllByRole('radio').map(option => option.textContent)).toEqual(['Lamps', 'Tables']);
  await click(within(sheet).getByRole('radio', { name: 'Lamps' }));
  env.mac.hold();
  await click(within(sheet).getByRole('button', { name: 'Start shooting' }));
  expect(env.mac.posts('/sessions/start')).toEqual([{ from: { kind: 'new', sku: 'PSM-0502', item_type: 'Lamps', title: 'oak' }, open_when_no_fields: true }]);
  expect(back()?.textContent).toBe('‹ PSM-0502');
});

test('cr24_c10b_a_sku_taken_meanwhile_goes_back_with_the_notice', async () => {
  const env = await start();
  await searchOak();
  env.mac.answer(`POST ${API}/sessions/start`, 409, { error: { code: 'sku_collision', message: 'taken' } });
  await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
  const sheet = screen.getByTestId('new-item-sheet');
  await click(within(sheet).getByRole('radio', { name: 'Lamps' }));
  await click(within(sheet).getByRole('button', { name: 'Start shooting' }));
  await advance(0);
  expect(toast()).toBe('That SKU is taken. Try again.');
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
});
