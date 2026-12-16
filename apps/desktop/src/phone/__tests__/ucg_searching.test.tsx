/**
 * UCg·C8(b) — the phone's tape drawer shows the new `searching` status (`plans/UCg_tape_attends.md` U3; book 10I
 * §Corrections 14 "the status while searching says what to do", D-R5). A regression guard for the new wire value; the
 * muted dot is the `[data-status='searching']` selector in the phone's `measuring.css`. The phone runs against the fake
 * Mac; the tape's state arrives as the Mac's tape message.
 */
import { screen } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { advance, phoneEnv } from './helpers';
import { measuringPhone, tapeOf } from './mt4_helpers';

describe('UCg·C8(b) the phone drawer while the tape is searched for', () => {
  test('ucg_c8b_the_drawer_shows_searching_with_its_dot', async () => {
    const env = phoneEnv();
    await measuringPhone(env, { tape: tapeOf({ status: 'connected', text: 'Connected' }) });
    await env.socket().text({ type: 'tape', status: 'searching', text: "Searching — press the tape's button" });
    const more = screen.getByRole('button', { name: 'More options' });
    expect(more.getAttribute('data-needs-action')).toBeNull();
    more.click();
    await advance(0);
    const drawer = screen.getByRole('dialog', { name: 'More options' });
    expect(screen.getByTestId('tape-status').textContent).toBe("Searching — press the tape's button");
    expect(drawer.querySelector('.pm-dot')!.getAttribute('data-status')).toBe('searching');
  });
});
