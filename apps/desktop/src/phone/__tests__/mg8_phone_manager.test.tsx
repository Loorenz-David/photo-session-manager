// MG8·U3 — the phone's "In Manager" group (plan MG8_search_and_correction_screens; book 09D §5, MC-MG14 §2–§4, MC-MG15;
// master_plan_manager.md §4.9, §11): rows MG8·C10–C13. Fixture: `hello.features` with "sessions" and "start_session"; no
// active session; `GET /items/search?q=PSM` → the Mac item 31 (`PSMT-01` "Green armchair"); the shop finds nothing;
// `GET /items/new` → `{sku: "PSM-0502", types: ["Armchair", "Chair"]}`; `GET /items/search/manager?q=…` as each test
// says. The Mac is the tests' `FakeMac` (never the network).
// @ts-expect-error The frontend tsconfig omits Node types; Vitest runs this test in Node.
import { readFileSync } from 'node:fs';
import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { ItemHit, ManagerHit } from '../api';
import { advance, type PhoneEnv, phoneEnv, startPhone } from './helpers';

const phoneCss = readFileSync('src/phone/phone.css', 'utf8') as string;
const managerGroupSource = readFileSync('src/phone/components/ManagerGroup.tsx', 'utf8') as string;

const FEATURES = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions', 'start_session'];
const API = '/api/phone/v1';
const MAC_ITEM = 31;
const PREVIEW = 'data:image/jpeg;base64,AAAA';
const SWATCH = 'data:image/png;base64,BBBB';
const MAC_ROW: ItemHit = { kind: 'item', item_id: MAC_ITEM, sku: 'PSMT-01', title: 'Green armchair', item_type: 'Armchair', barcode: null };
const ARMCHAIR: ManagerHit = { kind: 'manager', supplier_id: 'itm_1', sku: 'PSMT-01', barcode: 'PSMA-01', category: 'Armchair', upholstery: { name: 'Velvet Moss', code: 'VM-1' }, proposed_type: 'Armchair', folded: null };
const FOLDED: ManagerHit = { ...ARMCHAIR, folded: { kind: 'item', item_id: MAC_ITEM } };
const PLAIN: ManagerHit = { kind: 'manager', supplier_id: 'itm_3', sku: 'PSMT-03', barcode: 'PSMA-03', category: null, upholstery: null, proposed_type: null, folded: null };
const CHAIR: ManagerHit = { ...PLAIN, category: 'Chair', proposed_type: 'Chair' };
const NO_SKU: ManagerHit = { ...PLAIN, supplier_id: 'itm_5', sku: null, barcode: 'PSMA-05', proposed_type: 'Chair' };

const manager = (q: string) => `/items/search/manager?q=${encodeURIComponent(q)}`;
const image = (q: string, id: string, which: string) => `/items/search/manager/image?q=${encodeURIComponent(q)}&supplier_id=${id}&which=${which}`;
const hits = (items: ManagerHit[], truncated = false) => ({ state: 'hits', items, truncated, phase: null });
const state = (name: string) => ({ state: name, items: [], truncated: false, phase: name === 'waking' ? 'server' : null });

const box = () => screen.getByPlaceholderText('SKU, title or barcode') as HTMLInputElement;
const toast = () => screen.getByTestId('toast').textContent;
const back = () => screen.queryByRole('button', { name: 'Sessions' });
const group = () => screen.queryByTestId('manager-group');
const headings = () => Array.from(document.querySelectorAll('.ph-sessions-heading')).map(heading => heading.textContent);
/** The text of each row of the group, in order. */
const rows = () => Array.from(group()?.querySelectorAll('[data-testid="manager-row"]') ?? []).map(row => row.textContent);
const macRow = () => within(screen.getByTestId('items-found')).getByTestId('item-row');

async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}

/** A paired phone with `start_session`, no active session, the fixture's answers. */
async function start(): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: FEATURES };
  env.mac.answer(`GET ${API}/sessions?page=1`, 200, { rows: [], page: 1, pages: 1 });
  for (const q of ['PS', 'PSM', 'PSMT', 'PSMX']) {
    env.mac.answer(`GET ${API}/sessions/search?q=${q}`, 200, { rows: [] });
    env.mac.answer(`GET ${API}/items/search?q=${q}`, 200, { items: [MAC_ROW] });
    env.mac.answer(`GET ${API}/items/search/shop?q=${q}`, 200, { items: [] });
  }
  env.mac.answer(`GET ${API}/items/new`, 200, { sku: 'PSM-0502', types: ['Armchair', 'Chair'], types_failed: false });
  await startPhone(env, null);
  return env;
}
/** The images the Mac has for a hit of `q` (every other image is `null`). */
function images(env: PhoneEnv, q: string, id: string, preview: string | null, swatch: string | null) {
  env.mac.answer(`GET ${API}${image(q, id, 'preview')}`, 200, { data_url: preview });
  env.mac.answer(`GET ${API}${image(q, id, 'swatch')}`, 200, { data_url: swatch });
}
/** Types `text` and waits for the shop's delay (the Manager search's too). */
async function type(text: string): Promise<void> {
  fireEvent.change(box(), { target: { value: text } });
  await advance(300);
}

// ---- C10: the search and its rows ----

test('mg8_c10a_manager_is_asked_from_three_characters_at_the_shops_pace_and_a_stale_answer_is_dropped', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([PLAIN]));
  env.mac.answer(`GET ${API}${manager('PSMX')}`, 200, hits([]));
  await type('PS');
  expect(env.mac.gets('/items/search/shop?q=PS')).toHaveLength(1);
  expect(env.mac.requests.filter(request => request.path.includes('/items/search/manager'))).toHaveLength(0);
  fireEvent.change(box(), { target: { value: 'PSM' } });
  await advance(299);
  expect(env.mac.gets(manager('PSM'))).toHaveLength(0);
  // The answer for PSM is held back; the box moves on to PSMX meanwhile.
  env.mac.hold();
  await advance(1);
  expect(env.mac.gets(manager('PSM'))).toHaveLength(1);
  fireEvent.change(box(), { target: { value: 'PSMX' } });
  await advance(0);
  await env.mac.releaseOne(`GET ${API}${manager('PSM')}`);
  expect(group()).toBeNull();
  expect(screen.queryByText('PSMT-03')).toBeNull();
  await env.mac.release();
  await advance(300);
  expect(env.mac.gets(manager('PSMX'))).toHaveLength(1);
  expect(screen.getByText('Nothing in Manager')).toBeTruthy();
});

test('mg8_c10b_unfolded_hits_form_the_group_and_a_folded_one_marks_its_mac_row', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([FOLDED, PLAIN]));
  await type('PSM');
  expect(headings()).toEqual(['Start a new session', 'In Manager', 'New item · PSM-0502']);
  expect(rows()).toEqual(['PSMT-03PSMA-03']);
  expect(macRow().textContent).toBe('PSMT-01Green armchair · in Manager');
});

test('mg8_c10c_more_nothing_unavailable_and_off', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([ARMCHAIR], true));
  env.mac.answer(`GET ${API}${manager('PSMT')}`, 200, state('unavailable'));
  env.mac.answer(`GET ${API}${manager('PSMX')}`, 200, hits([]));
  await type('PSM');
  expect(rows()).toEqual(['PSMT-01ArmchairPSMA-01Velvet Moss']);
  expect(screen.getByText('More in Manager: type more')).toBeTruthy();
  expect(screen.queryByText('Nothing in Manager')).toBeNull();
  await type('PSMX');
  expect(group()).not.toBeNull();
  expect(rows()).toEqual([]);
  expect(screen.getByText('Nothing in Manager')).toBeTruthy();
  expect(screen.queryByText('More in Manager: type more')).toBeNull();
  await type('PSMT');
  expect(screen.getByText('Manager unavailable')).toBeTruthy();
  expect(group()).toBeNull();
  expect(macRow().textContent).toBe('PSMT-01Green armchair');
  // Off: no group, no note; the Mac's own rows as before.
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, state('off'));
  await type('PSM');
  expect(env.mac.gets(manager('PSM'))).toHaveLength(2);
  expect(group()).toBeNull();
  expect(screen.queryByText('Manager unavailable')).toBeNull();
  expect(headings()).toEqual(['Start a new session', 'New item · PSM-0502']);
  expect(macRow().textContent).toBe('PSMT-01Green armchair');
});

// ---- C11: waking, images ----

test('mg8_c11a_waking_asks_again_every_three_seconds_while_the_box_holds_the_text', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSMT')}`, 200, state('waking'));
  env.mac.answer(`GET ${API}${manager('PSMX')}`, 200, state('waking'));
  await type('PSMT');
  expect(within(group()!).getByText('Starting Manager…')).toBeTruthy();
  expect(env.mac.gets(manager('PSMT'))).toHaveLength(1);
  await advance(2999);
  expect(env.mac.gets(manager('PSMT'))).toHaveLength(1);
  await advance(1);
  expect(env.mac.gets(manager('PSMT'))).toHaveLength(2);
  expect(within(group()!).getByText('Starting Manager…')).toBeTruthy();
  // Manager is up: the next ask answers the hits.
  env.mac.answer(`GET ${API}${manager('PSMT')}`, 200, hits([PLAIN]));
  await advance(3000);
  expect(env.mac.gets(manager('PSMT'))).toHaveLength(3);
  expect(screen.queryByText('Starting Manager…')).toBeNull();
  expect(rows()).toEqual(['PSMT-03PSMA-03']);
  await advance(6000);
  expect(env.mac.gets(manager('PSMT'))).toHaveLength(3);

  // A waking text the box no longer holds is not asked again.
  await type('PSMX');
  expect(env.mac.gets(manager('PSMX'))).toHaveLength(1);
  fireEvent.change(box(), { target: { value: 'PS' } });
  await advance(9000);
  expect(env.mac.gets(manager('PSMX'))).toHaveLength(1);
  expect(group()).toBeNull();
});

test('mg8_c11b_images_are_shown_only_as_data_and_a_lost_one_leaves_a_neutral_tile', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([ARMCHAIR, PLAIN, { ...CHAIR, supplier_id: 'itm_4', sku: 'PSMT-04', barcode: 'PSMA-04' }]));
  images(env, 'PSM', 'itm_1', PREVIEW, SWATCH);
  images(env, 'PSM', 'itm_3', null, null);
  // The Mac only answers `data:` addresses; anything else would never be put in an image.
  images(env, 'PSM', 'itm_4', 'https://img.test/preview.jpg', null);
  await type('PSM');
  await advance(0);
  expect(rows()).toHaveLength(3);
  expect(env.mac.gets(image('PSM', 'itm_1', 'preview'))).toHaveLength(1);
  expect(Array.from(group()!.querySelectorAll('img')).map(img => img.getAttribute('src'))).toEqual([PREVIEW, SWATCH]);
  expect(group()!.innerHTML).not.toContain('https:');
  const lost = group()!.querySelectorAll('[data-testid="manager-row"]')[1].querySelector('[data-manager-image="preview"]')!;
  expect(lost.className).toBe('ph-session-cover');
  expect(lost.childElementCount).toBe(0);
});

// ---- C12: tapping ----

test('mg8_c12a_tapping_an_unfolded_hit_opens_the_new_item_sheet_prefilled_and_confirming_starts_it', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([FOLDED, CHAIR]));
  await type('PSM');
  await click(within(group()!).getByTestId('manager-row'));
  const sheet = screen.getByTestId('new-item-sheet');
  expect(within(sheet).getByText('PSMT-03')).toBeTruthy();
  expect(within(sheet).getByTestId('new-item-barcode').textContent).toBe('PSMA-03');
  expect(within(sheet).getByRole('radio', { name: 'Chair' }).getAttribute('aria-checked')).toBe('true');
  expect(within(sheet).getByRole('radio', { name: 'Armchair' }).getAttribute('aria-checked')).toBe('false');
  expect(env.mac.posts('/sessions/start')).toEqual([]);
  env.mac.hold();
  await click(within(sheet).getByRole('button', { name: 'Start shooting' }));
  expect(env.mac.posts('/sessions/start')).toEqual([{
    from: { kind: 'supplier', supplier_id: 'itm_3', folded: null, sku: 'PSMT-03', title: '', item_type: 'Chair', barcode: 'PSMA-03' },
    open_when_no_fields: true,
  }]);
  expect(back()?.textContent).toBe('‹ PSMT-03');
});

test('mg8_c12b_a_hit_without_sku_starts_with_the_macs_next_sku', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([NO_SKU]));
  await type('PSM');
  expect(rows()).toEqual(['PSMA-05']);
  await click(within(group()!).getByTestId('manager-row'));
  const sheet = screen.getByTestId('new-item-sheet');
  expect(within(sheet).getByText('PSM-0502')).toBeTruthy();
  expect(within(sheet).getByTestId('new-item-barcode').textContent).toBe('PSMA-05');
  env.mac.hold();
  await click(within(sheet).getByRole('button', { name: 'Start shooting' }));
  expect(env.mac.posts('/sessions/start')).toEqual([{
    from: { kind: 'supplier', supplier_id: 'itm_5', folded: null, sku: 'PSM-0502', title: '', item_type: 'Chair', barcode: 'PSMA-05' },
    open_when_no_fields: true,
  }]);
});

test('mg8_c12c_tapping_a_folded_mac_row_starts_through_the_pick_and_opens_as_that_row_does', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([FOLDED]));
  await type('PSM');
  expect(macRow().textContent).toBe('PSMT-01Green armchair · in Manager');
  env.mac.hold();
  await click(macRow());
  expect(env.mac.posts('/sessions/start')).toEqual([{
    from: { kind: 'supplier', supplier_id: 'itm_1', folded: { kind: 'item', item_id: MAC_ITEM }, sku: 'PSMT-01', title: 'Green armchair', item_type: 'Armchair', barcode: 'PSMA-01' },
    open_when_no_fields: true,
  }]);
  // As a Mac-row tap: the session's place shows at once, no sheet in between.
  expect(screen.queryByTestId('new-item-sheet')).toBeNull();
  expect(back()?.textContent).toBe('‹ PSMT-01');
});

// ---- C13: refusals, the look ----

test('mg8_c13a_a_refused_start_goes_back_with_the_phones_notice', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([CHAIR]));
  // 05B "<SKU> is already in the shop": the wire's code for both SKU refusals is `sku_collision` (MG6·U4).
  env.mac.answer(`POST ${API}/sessions/start`, 409, { error: { code: 'sku_collision', message: 'sku_in_shop: PSMT-03 is already in the shop' } });
  await type('PSM');
  await click(within(group()!).getByTestId('manager-row'));
  await click(within(screen.getByTestId('new-item-sheet')).getByRole('button', { name: 'Start shooting' }));
  await advance(0);
  expect(env.mac.posts('/sessions/start')).toHaveLength(1);
  expect(toast()).toBe('That SKU is taken. Try again.');
  expect(screen.getByTestId('sessions-screen')).toBeTruthy();
  expect(back()).toBeNull();
});

test('mg8_c13b_the_group_uses_the_phones_classes_and_tokens_only', async () => {
  const env = await start();
  env.mac.answer(`GET ${API}${manager('PSM')}`, 200, hits([ARMCHAIR], true));
  images(env, 'PSM', 'itm_1', PREVIEW, SWATCH);
  await type('PSM');
  await advance(0);
  const elements = [group()!, ...Array.from(group()!.querySelectorAll<HTMLElement>('*'))];
  expect(elements.length).toBeGreaterThan(8);
  // No inline style anywhere in the group, and every class is one of `phone.css`.
  expect(elements.filter(element => element.hasAttribute('style'))).toEqual([]);
  const classes = new Set(elements.flatMap(element => Array.from(element.classList)));
  expect(Array.from(classes).filter(name => !name.startsWith('ph-') || !phoneCss.includes(`.${name}`))).toEqual([]);
  expect(managerGroupSource).not.toMatch(/style=/);
  // The group's own rules name colours only through the phone's tokens.
  const own = phoneCss.slice(phoneCss.indexOf('/* MG8·U3'));
  expect(own.length).toBeGreaterThan(100);
  const colours = Array.from(own.matchAll(/(?:color|background)\s*:\s*([^;]+);/g)).map(match => match[1].trim());
  expect(colours.length).toBeGreaterThan(0);
  expect(colours.filter(value => !/^var\(--ph-[a-z-]+\)$/.test(value))).toEqual([]);
});
