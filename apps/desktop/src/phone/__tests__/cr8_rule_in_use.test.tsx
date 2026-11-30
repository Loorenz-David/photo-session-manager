// CR8·C23(b), C23(c) — the phone's Item drawer names the property rule in use, or the type's
// template, for a templated session only (book 10G §11 rule 5; `master_plan_corrections.md` §5 RU7, §6).
import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { advance, chairSession, macChanges, phoneEnv, startPhone } from './helpers';

const rows = () => Array.from(screen.getByTestId('item-drawer').querySelectorAll('.ph-row')).map(row => [row.querySelector('dt')!.textContent, row.querySelector('dd')!.textContent]);
const template = () => rows().filter(([label]) => label === 'Template');
async function openMenu(): Promise<void> {
  screen.getByRole('button', { name: 'Item' }).click();
  await advance(0);
}

test('cr8_c23b_the_item_drawer_names_the_rule_or_the_type_template', async () => {
  const env = phoneEnv();
  await startPhone(env, chairSession(s => {
    s.rule = 'Quantity 7–12';
  }));
  await openMenu();
  expect(template()).toEqual([['Template', 'Quantity 7–12']]);
  await macChanges(env, chairSession(s => {
    s.rule = null;
  }));
  await advance(400);
  expect(template()).toEqual([['Template', 'Chair template']]);
});

test('cr8_c23c_an_untemplated_session_has_no_template_row', async () => {
  const env = phoneEnv();
  await startPhone(env, chairSession(s => {
    s.templated = false;
    s.current = null;
    s.shots = [];
    s.rule = null;
  }));
  await openMenu();
  expect(rows().length).toBeGreaterThan(0);
  expect(template()).toEqual([]);
});
