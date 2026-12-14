// MGCa·U3 — Manager's hits on the phone's own item row (plan MGCa_header_avatar_and_cards; book 09D §5, E36;
// master_plan_manager.md §12 SC): rows MGCa·C11. Fixture (the harness of `mg8_phone_manager.test.tsx`): `hello.features`
// with "sessions" and "start_session"; no active session; the Mac's own items find nothing; the shop finds `PSMT-09`
// "Oak chair"; `GET /items/search/manager?q=…` as each test says. The Mac still sends a hit's upholstery (until MGCb):
// the phone reads no such field. The Mac is the tests' `FakeMac` (never the network).
import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { ItemHit, ManagerHit } from '../api';
import { advance, type PhoneEnv, phoneEnv, startPhone } from './helpers';

const FEATURES = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions', 'start_session'];
const API = '/api/phone/v1';
const PREVIEW = 'data:image/jpeg;base64,AAAA';
const SHOP_ROW: ItemHit = { kind: 'shop', external_id: 'gid://shop/9', sku: 'PSMT-09', title: 'Oak chair', item_type: 'Chair', barcode: null };
/** A hit as the Mac sends it today: with Manager's upholstery, which the phone's own type no longer names. */
const sent = (hit: ManagerHit, upholstery: { name: string; code: string | null } | null) => ({ ...hit, upholstery });
const ARMCHAIR: ManagerHit = sent({ kind: 'manager', supplier_id: 'itm_1', sku: 'PSMT-01', barcode: 'PSMA-01', category: 'Armchair', proposed_type: 'Armchair', folded: null }, { name: 'Velvet Moss', code: 'VM-1' });
const PLAIN: ManagerHit = sent({ kind: 'manager', supplier_id: 'itm_3', sku: 'PSMT-03', barcode: 'PSMA-03', category: null, proposed_type: null, folded: null }, null);
const NO_SKU: ManagerHit = sent({ kind: 'manager', supplier_id: 'itm_5', sku: null, barcode: 'PSMA-05', category: null, proposed_type: 'Chair', folded: null }, null);

const manager = (q: string) => `/items/search/manager?q=${encodeURIComponent(q)}`;
const image = (q: string, id: string) => `/items/search/manager/image?q=${encodeURIComponent(q)}&supplier_id=${id}&which=preview`;
const hits = (items: ManagerHit[]) => ({ state: 'hits', items, truncated: false, phase: null });
const box = () => screen.getByPlaceholderText('SKU, title or barcode') as HTMLInputElement;
const group = () => screen.getByTestId('manager-group');
const managerRows = () => Array.from(group().querySelectorAll<HTMLButtonElement>('[data-testid="manager-row"]'));
/** A row's text block, span by span: its classes and its text. */
const text = (row: HTMLElement) => Array.from(row.querySelector('.ph-session-text')!.children).map(span => [span.className, span.textContent]);

/** A paired phone with `start_session`, no active session; `facts`: whether the New item facts (the next SKU) arrive. */
async function start(found: ManagerHit[], facts = true): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: FEATURES };
  env.mac.answer(`GET ${API}/sessions?page=1`, 200, { rows: [], page: 1, pages: 1 });
  env.mac.answer(`GET ${API}/sessions/search?q=PSMT`, 200, { rows: [] });
  env.mac.answer(`GET ${API}/items/search?q=PSMT`, 200, { items: [] });
  env.mac.answer(`GET ${API}/items/search/shop?q=PSMT`, 200, { items: [SHOP_ROW] });
  if (facts) env.mac.answer(`GET ${API}/items/new`, 200, { sku: 'PSM-0502', types: ['Armchair', 'Chair'], types_failed: false });
  else env.mac.answer(`GET ${API}/items/new`, 503, { error: { code: 'unavailable', message: 'not yet' } });
  env.mac.answer(`GET ${API}${manager('PSMT')}`, 200, hits(found));
  await startPhone(env, null);
  return env;
}
async function type(value: string): Promise<void> {
  fireEvent.change(box(), { target: { value } });
  await advance(300);
  await advance(0);
}

test('mgca_c11a_the_same_row_as_a_shop_hit', async () => {
  const env = await start([ARMCHAIR]);
  env.mac.answer(`GET ${API}${image('PSMT', 'itm_1')}`, 200, { data_url: PREVIEW });
  await type('PSMT');
  const shopRow = within(screen.getByTestId('items-found')).getByTestId('item-row');
  expect(text(shopRow)).toEqual([['ph-mono ph-session-sku', 'PSMT-09'], ['ph-session-title', 'Oak chair'], ['ph-session-meta', 'in the shop']]);
  expect(managerRows()).toHaveLength(1);
  const row = managerRows()[0];
  expect(row.tagName).toBe('BUTTON');
  expect(row.className).toBe(shopRow.className);
  expect(row.className).toBe('ph-session-row');
  // The same classes in the same order as the shop row's.
  expect(text(row)).toEqual([['ph-mono ph-session-sku', 'PSMT-01'], ['ph-session-title', 'PSMT-01'], ['ph-session-meta', 'in Manager']]);
  // Before the text, the cover holding Manager's preview.
  expect(Array.from(row.children).map(child => child.className)).toEqual(['ph-session-cover', 'ph-session-text']);
  expect(Array.from(row.querySelectorAll('.ph-session-cover img')).map(img => img.getAttribute('src'))).toEqual([PREVIEW]);
  for (const gone of ['PSMA-01', 'Armchair', 'Velvet Moss']) expect(group().textContent, gone).not.toContain(gone);
  expect(env.mac.requests.filter(request => request.path.includes('which=swatch'))).toEqual([]);
  expect(env.mac.gets(image('PSMT', 'itm_1'))).toHaveLength(1);
});

test('mgca_c11b_no_picture_and_a_hit_without_sku_still_starts', async () => {
  const env = await start([PLAIN, NO_SKU], false);
  env.mac.answer(`GET ${API}${image('PSMT', 'itm_3')}`, 200, { data_url: null });
  await type('PSMT');
  const [plain, noSku] = managerRows();
  expect(text(plain)[0]).toEqual(['ph-mono ph-session-sku', 'PSMT-03']);
  const cover = plain.querySelector('.ph-session-cover')!;
  expect(cover.childElementCount).toBe(0);
  expect(cover.textContent).toBe('');
  // MGCd (09D §5): no SKU of its own and no New item facts: still tappable (the sheet's SKU box takes one).
  expect(text(noSku)[0]).toEqual(['ph-mono ph-session-sku', 'PSMA-05']);
  expect(noSku.disabled).toBe(false);
});

test('mgca_c11c_tapping_opens_the_new_item_sheet_prefilled', async () => {
  await start([ARMCHAIR]);
  await type('PSMT');
  expect(managerRows()[0].disabled).toBe(false);
  managerRows()[0].click();
  await advance(0);
  const sheet = screen.getByTestId('new-item-sheet');
  expect((within(sheet).getByLabelText('SKU') as HTMLInputElement).value).toBe('PSMT-01');
  expect(within(sheet).getByTestId('new-item-barcode').textContent).toBe('PSMA-01');
  expect(within(sheet).getByRole('radio', { name: 'Armchair' }).getAttribute('aria-checked')).toBe('true');
  expect(within(sheet).getByRole('radio', { name: 'Chair' }).getAttribute('aria-checked')).toBe('false');
});
