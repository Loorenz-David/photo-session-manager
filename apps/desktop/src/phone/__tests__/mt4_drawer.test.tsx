/**
 * MT4·C2 — the measuring page's ⋯ and its tape drawer (`plans/MT4_phone_measuring.md` U1; book 10I §The design "Phone",
 * MC-MT5, MC-MT11). The phone runs for real against the fake Mac; the tape's state arrives as the Mac sends it.
 */
import { screen, within } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { advance, phoneEnv } from './helpers';
import { measuringPhone, postsTo, tapeOf } from './mt4_helpers';

const more = () => screen.getByRole('button', { name: 'More options' });
const drawer = () => screen.queryByRole('dialog', { name: 'More options' });

async function openDrawer(): Promise<void> {
  more().click();
  await advance(0);
}

describe('MT4·C2 the tape drawer', () => {
  test('mt4_c2a_the_dots_open_the_measuring_tape_drawer_with_status_battery_and_reconnect', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { tape: tapeOf({ status: 'connected', text: 'Connected', battery: 82 }) });
    expect(drawer()).toBeNull();
    await openDrawer();
    const sheet = within(drawer()!);
    expect(sheet.getByText('Measuring tape').classList.contains('pm-caps')).toBe(true);
    expect(sheet.getByText('Status')).toBeTruthy();
    expect(screen.getByTestId('tape-status').textContent).toBe('Connected');
    expect(drawer()!.querySelector('.pm-dot')!.getAttribute('data-status')).toBe('connected');
    expect(sheet.getByText('Battery')).toBeTruthy();
    expect(screen.getByTestId('tape-battery').textContent).toBe('82%');
    expect(sheet.getByRole('button', { name: 'Reconnect tape' })).toBeTruthy();
    screen.getByRole('button', { name: 'Close menu' }).click();
    await advance(0);
    expect(drawer()).toBeNull();
  });

  test('mt4_c2a_the_battery_is_hidden_while_unknown', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { tape: tapeOf({ status: 'disconnected', reason: 'away', text: 'Tape away — press its button, or Reconnect tape', battery: null } as never) });
    await openDrawer();
    expect(screen.getByTestId('tape-status').textContent).toBe('Tape away — press its button, or Reconnect tape');
    expect(within(drawer()!).queryByText('Battery')).toBeNull();
    expect(screen.queryByTestId('tape-battery')).toBeNull();
  });

  test('mt4_c2b_reconnect_tape_sends_reconnect', async () => {
    const env = phoneEnv();
    await measuringPhone(env);
    await openDrawer();
    within(drawer()!).getByRole('button', { name: 'Reconnect tape' }).click();
    await advance(0);
    const sent = postsTo(env, '/tape/reconnect');
    expect(sent).toHaveLength(1);
    expect(sent[0].request).not.toBeNull();
  });

  test('mt4_c2c_a_tape_message_that_needs_action_shows_its_text_and_marks_the_dots', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { tape: tapeOf({ status: 'connected', text: 'Connected' }) });
    expect(more().getAttribute('data-needs-action')).toBeNull();
    await env.socket().text({ type: 'tape', status: 'needs_action', reason: 'bluetooth_off', text: 'Turn Bluetooth on' });
    expect(more().getAttribute('data-needs-action')).toBe('true');
    await openDrawer();
    expect(screen.getByTestId('tape-status').textContent).toBe('Turn Bluetooth on');
  });
});
