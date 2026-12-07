// CR25·U2 — the phone's Reframe says the frame it framed on (`plans/CR25_split_frame_and_rule_units.md` row CR25·C8(a);
// `master_plan_corrections.md` §5 FM1, FM7; book 10G §16 decision 2, "and on the phone"). Fixture K (`composedSession`:
// session 7, photo 201 at revision 1, its composition's frame 2560 × 1707); the editor opened from the Preview of 201.
import { screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { advance, composedSession, lift, phoneEnv, press, slide, startPhone } from './helpers';

const X_B = 44;
const Y = 742;
const editor = () => screen.queryByTestId('reframe-editor');

async function click(element: HTMLElement): Promise<void> {
  element.click();
  await advance(0);
}

test('cr25_c8a_done_sends_the_frame_reframe_framed_on', async () => {
  const env = phoneEnv();
  await startPhone(env, composedSession());
  press(screen.getByTestId('dock'), X_B, Y);
  lift(screen.getByTestId('dock'), X_B, Y);
  await advance(0);
  await click(within(screen.getByTestId('preview')).getByRole('button', { name: 'Photo details' }));
  await click(within(screen.getByTestId('photo-drawer')).getByRole('button', { name: 'Reframe' }));
  expect(editor()).not.toBeNull();
  env.mac.requests.length = 0;
  const stage = screen.getByTestId('reframe-stage');
  press(stage, 195, 260);
  slide(stage, 229.2, 260);
  lift(stage, 229.2, 260);
  await click(within(editor()!).getByRole('button', { name: 'Done' }));
  const posts = env.mac.allPosts() as [string, { session_id: number; revision: number; values: unknown; made_on: unknown }][];
  expect(posts.map(post => post[0])).toEqual(['/photos/201/composition']);
  const body = posts[0][1];
  expect(Object.keys(body).sort()).toEqual(['made_on', 'revision', 'session_id', 'values']);
  expect([body.session_id, body.revision, body.made_on]).toEqual([7, 1, { w: 2560, h: 1707 }]);
});
