// MGCd·U2 — the phone's New item sheet: an editable, required SKU box that follows the type, and "New item" and every
// Manager hit always startable (plan MGCd_sku_box_follows_type; book 05B §"MC-22 amended" Where it shows, 09D §5, E38;
// master_plan_manager.md §13 FT, D35–D38). Rows MGCd·C6–C8. The Mac is the tests' `FakeMac` (never the network); the
// fixture is `mgca_phone_cards.test.tsx`'s `start` with the facts and `GET /items/sku?item_type=…` as each row says.
import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { ManagerHit } from '../api';
import { SKU_FOLLOW_MS } from '../components/NewItemSheet';
import { advance, type PhoneEnv, phoneEnv, startPhone } from './helpers';

const FEATURES = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions', 'start_session'];
const API = '/api/phone/v1';
const TYPES = ['Chair', 'Dining Chairs', 'Sofas'];
const skuRoute = (type: string) => `/items/sku?item_type=${encodeURIComponent(type)}`;
const manager = (q: string) => `/items/search/manager?q=${encodeURIComponent(q)}`;
const hits = (items: ManagerHit[]) => ({ state: 'hits', items, truncated: false, phase: null });
const NO_SKU: ManagerHit = { kind: 'manager', supplier_id: 'itm_5', sku: null, barcode: 'PSMA-05', category: 'Dining Chairs', proposed_type: 'Dining Chairs', folded: null };
const OWN_SKU: ManagerHit = { kind: 'manager', supplier_id: 'itm_1', sku: 'PSMT-01', barcode: 'PSMA-01', category: 'Chair', proposed_type: 'Chair', folded: null };

type Setup = { facts?: { sku: string | null } | 'refused'; q?: string; found?: ManagerHit[] };
/** A paired phone with `start_session`, no active session, the box's text typed and every search answered. */
async function start({ facts = { sku: 'PSM-0502' }, q = 'oak', found = [] }: Setup = {}): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: FEATURES };
  env.mac.answer(`GET ${API}/sessions?page=1`, 200, { rows: [], page: 1, pages: 1 });
  env.mac.answer(`GET ${API}/sessions/search?q=${q}`, 200, { rows: [] });
  env.mac.answer(`GET ${API}/items/search?q=${q}`, 200, { items: [] });
  env.mac.answer(`GET ${API}/items/search/shop?q=${q}`, 200, { items: [] });
  if (facts === 'refused') env.mac.answer(`GET ${API}/items/new`, 503, { error: { code: 'unavailable', message: 'not yet' } });
  else env.mac.answer(`GET ${API}/items/new`, 200, { sku: facts.sku, types: TYPES, types_failed: false });
  env.mac.answer(`GET ${API}${manager(q)}`, 200, hits(found));
  env.mac.answer(`GET ${API}${skuRoute('Dining Chairs')}`, 200, { sku: 'Ch1-141226' });
  env.mac.answer(`GET ${API}${skuRoute('Sofas')}`, 200, { sku: 'Sf1-141226' });
  env.mac.answer(`GET ${API}${skuRoute('Chair')}`, 200, { sku: null });
  await startPhone(env, null);
  fireEvent.change(screen.getByPlaceholderText('SKU, title or barcode'), { target: { value: q } });
  await advance(300);
  await advance(0);
  return env;
}
async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}
const sheet = () => screen.getByTestId('new-item-sheet');
const skuBox = () => within(sheet()).getByLabelText('SKU') as HTMLInputElement;
const startButton = () => within(sheet()).getByRole('button', { name: 'Start shooting' }) as HTMLButtonElement;
const managerRows = () => Array.from(screen.getByTestId('manager-group').querySelectorAll<HTMLButtonElement>('[data-testid="manager-row"]'));
/** Chooses `type` in the sheet and lets the follow delay pass, then every answer land. */
async function choose(type: string): Promise<void> {
  await click(within(sheet()).getByRole('radio', { name: type }));
  await advance(SKU_FOLLOW_MS);
  await advance(0);
}
async function edit(value: string): Promise<void> {
  fireEvent.change(skuBox(), { target: { value } });
  await advance(0);
}
const askedTypes = (env: PhoneEnv) => env.mac.requests.filter(r => r.method === 'GET' && r.path.startsWith(`${API}/items/sku`)).map(r => r.path.replace(API, ''));

test('mgcd_c6a_new_item_without_a_proposal_is_offered_and_opens_an_empty_box', async () => {
  await start({ facts: { sku: null } });
  await click(screen.getByRole('button', { name: 'New item' }));
  expect(skuBox().value).toBe('');
  expect(startButton().disabled).toBe(true);
});

test('mgcd_c6b_new_item_with_a_proposal_reads_as_before', async () => {
  await start();
  expect(screen.getByRole('button', { name: 'New item · PSM-0502' })).toBeTruthy();
});

test('mgcd_c6c_a_hit_without_sku_or_type_can_be_tapped', async () => {
  await start({ facts: { sku: null }, q: 'PSMT', found: [{ ...NO_SKU, category: null, proposed_type: null }] });
  const [row] = managerRows();
  expect(row.disabled).toBe(false);
  await click(row);
  expect(skuBox().value).toBe('');
  expect(within(sheet()).getByTestId('new-item-barcode').textContent).toBe('PSMA-05');
});

test('mgcd_c6d_refused_facts_still_open_the_sheet_with_a_typed_type', async () => {
  await start({ facts: 'refused', q: 'PSMT', found: [{ ...NO_SKU, proposed_type: null }] });
  const [row] = managerRows();
  expect(row.disabled).toBe(false);
  await click(row);
  expect(skuBox().value).toBe('');
  expect(within(sheet()).queryByRole('radiogroup')).toBeNull();
  expect(within(sheet()).getByLabelText('Type').tagName).toBe('INPUT');
});

test('mgcd_c7a_the_sheet_has_an_editable_sku_box', async () => {
  await start();
  await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
  expect(skuBox().value).toBe('PSM-0502');
  expect(skuBox().placeholder).toBe('Required');
  await edit('PSM-0503');
  expect(skuBox().value).toBe('PSM-0503');
});

test('mgcd_c7b_c7c_the_box_is_required_and_its_trimmed_value_is_sent', async () => {
  const env = await start();
  await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
  await choose('Sofas');
  await edit('');
  expect(startButton().disabled).toBe(true);
  await edit('   ');
  expect(startButton().disabled).toBe(true);
  await edit('MY-1');
  expect(startButton().disabled).toBe(false);
  // C7(c)
  await edit('  MY-1 ');
  env.mac.hold();
  await click(startButton());
  expect(env.mac.posts('/sessions/start')).toEqual([{ from: { kind: 'new', sku: 'MY-1', title: 'oak', item_type: 'Sofas' }, open_when_no_fields: true }]);
});

test('mgcd_c8a_c8b_the_box_follows_the_type', async () => {
  const env = await start();
  await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
  await choose('Dining Chairs');
  expect(skuBox().value).toBe('Ch1-141226');
  await choose('Sofas');
  expect(skuBox().value).toBe('Sf1-141226');
  expect(askedTypes(env)).toEqual([skuRoute('Dining Chairs'), skuRoute('Sofas')]);
  // C8(b): a type without a house prefix and no fallback → empty, and Start waits for a SKU.
  await choose('Chair');
  expect(skuBox().value).toBe('');
  expect(startButton().disabled).toBe(true);
});

test('mgcd_c8a_start_posts_the_followed_sku', async () => {
  const env = await start();
  await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
  await choose('Dining Chairs');
  await choose('Sofas');
  env.mac.hold();
  await click(startButton());
  expect(env.mac.posts('/sessions/start')).toEqual([{ from: { kind: 'new', sku: 'Sf1-141226', title: 'oak', item_type: 'Sofas' }, open_when_no_fields: true }]);
});

test('mgcd_c8c_a_typed_sku_is_kept', async () => {
  const env = await start();
  await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
  await choose('Dining Chairs');
  expect(skuBox().value).toBe('Ch1-141226');
  await edit('MY-3');
  await choose('Sofas');
  await advance(SKU_FOLLOW_MS);
  await advance(0);
  expect(skuBox().value).toBe('MY-3');
  env.mac.hold();
  await click(startButton());
  expect(env.mac.posts('/sessions/start')).toEqual([{ from: { kind: 'new', sku: 'MY-3', title: 'oak', item_type: 'Sofas' }, open_when_no_fields: true }]);
});

test('mgcd_c8d_only_the_type_chosen_last_is_applied', async () => {
  const env = await start();
  await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
  env.mac.hold();
  await choose('Dining Chairs');
  await choose('Sofas');
  expect(askedTypes(env)).toEqual([skuRoute('Dining Chairs'), skuRoute('Sofas')]);
  await env.mac.releaseOne(`GET ${API}${skuRoute('Sofas')}`);
  await env.mac.releaseOne(`GET ${API}${skuRoute('Dining Chairs')}`);
  await advance(0);
  expect(skuBox().value).toBe('Sf1-141226');
});

test('mgcd_c8e_a_manager_hit_without_sku_gets_the_house_sku_of_its_type', async () => {
  const env = await start({ facts: { sku: null }, q: 'PSMT', found: [NO_SKU] });
  await click(managerRows()[0]);
  expect(askedTypes(env)).toEqual([]);
  await advance(SKU_FOLLOW_MS);
  await advance(0);
  expect(askedTypes(env)).toEqual([skuRoute('Dining Chairs')]);
  expect(skuBox().value).toBe('Ch1-141226');
  env.mac.hold();
  await click(startButton());
  expect(env.mac.posts('/sessions/start')).toEqual([{
    from: { kind: 'supplier', supplier_id: 'itm_5', folded: null, sku: 'Ch1-141226', title: '', item_type: 'Dining Chairs', barcode: 'PSMA-05' },
    open_when_no_fields: true,
  }]);
});

test('mgcd_c8f_a_hit_with_its_own_sku_keeps_it', async () => {
  const env = await start({ q: 'PSMT', found: [OWN_SKU] });
  await click(managerRows()[0]);
  expect(skuBox().value).toBe('PSMT-01');
  await choose('Sofas');
  expect(skuBox().value).toBe('PSMT-01');
  env.mac.hold();
  await click(startButton());
  expect(env.mac.posts('/sessions/start')).toEqual([{
    from: { kind: 'supplier', supplier_id: 'itm_1', folded: null, sku: 'PSMT-01', title: '', item_type: 'Sofas', barcode: 'PSMA-01' },
    open_when_no_fields: true,
  }]);
});

for (const [run, status, body] of [['failed', 503, { error: { code: 'unavailable', message: 'no' } }], ['malformed', 200, { ok: true }]] as const) {
  test(`mgcd_c8g_a_${run}_answer_keeps_the_box`, async () => {
    const env = await start();
    env.mac.answer(`GET ${API}${skuRoute('Sofas')}`, status, body);
    await click(screen.getByRole('button', { name: 'New item · PSM-0502' }));
    await choose('Dining Chairs');
    expect(skuBox().value).toBe('Ch1-141226');
    await choose('Sofas');
    expect(askedTypes(env)).toContain(skuRoute('Sofas'));
    expect(skuBox().value).toBe('Ch1-141226');
    expect(screen.queryByTestId('toast')?.textContent ?? '').toBe('');
  });
}
