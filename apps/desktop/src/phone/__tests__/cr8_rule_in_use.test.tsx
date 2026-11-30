// CR10·C15(b) (was CR8·C23(b)), CR8·C23(c) — the phone's Item drawer row "Set" names the set in use, or the Original,
// for a templated session only (book 10G §11 rule 5, §12 rule 1; `master_plan_corrections.md` §5 RU7 amended, §6 v7).
import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { advance, chairSession, macChanges, phoneEnv, startPhone } from './helpers';

const rows = () => Array.from(screen.getByTestId('item-drawer').querySelectorAll('.ph-row')).map(row => [row.querySelector('dt')!.textContent, row.querySelector('dd')!.textContent]);
const set = () => rows().filter(([label]) => label === 'Set');
async function openMenu(): Promise<void> {
  screen.getByRole('button', { name: 'Item' }).click();
  await advance(0);
}

test('cr10_c15b_the_item_drawer_names_the_set_or_the_original', async () => {
  const env = phoneEnv();
  await startPhone(env, chairSession(s => {
    s.rule = 'Quantity 7–12';
  }));
  await openMenu();
  expect(set()).toEqual([['Set', 'Quantity 7–12']]);
  await macChanges(env, chairSession(s => {
    s.rule = null;
  }));
  await advance(400);
  expect(set()).toEqual([['Set', 'Original']]);
  expect(rows().filter(([label]) => label === 'Template')).toEqual([]);
});

test('cr8_c23c_an_untemplated_session_has_no_set_row', async () => {
  const env = phoneEnv();
  await startPhone(env, chairSession(s => {
    s.templated = false;
    s.current = null;
    s.shots = [];
    s.rule = null;
  }));
  await openMenu();
  expect(rows().length).toBeGreaterThan(0);
  expect(set()).toEqual([]);
});
