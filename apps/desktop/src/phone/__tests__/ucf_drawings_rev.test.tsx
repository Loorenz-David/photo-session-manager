import '@testing-library/jest-dom/vitest';
import { act, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { advance, type PhoneEnv, phoneEnv, TOKEN } from './helpers';
import { API, measuringPhone, runOf, stepOf } from './mt4_helpers';

class FakeImage extends EventTarget {
  static made: FakeImage[] = [];
  src = '';
  constructor() { super(); FakeImage.made.push(this); }
}
const realImage = globalThis.Image;
beforeEach(() => { FakeImage.made = []; globalThis.Image = FakeImage as unknown as typeof Image; });
afterEach(() => { globalThis.Image = realImage; });

const path = (sha: string) => `${API}/measuring/view_drawing?run_id=3&view_id=1&sha=${sha}`;
const src = (sha: string) => `${path(sha)}&pair=${TOKEN}`;
const answer = (sha: string) => ({ views: [{
  view_id: 1, view_name: 'Front', drawing: { path: path(sha), sha, width: 100, height: 80 },
  lines: [{ line_id: 5, dimension_id: 100, a: { x: 0.1, y: 0.2, words: null }, b: { x: 0.8, y: 0.2, words: null } }],
}] });
const snapshot = (drawings_rev: number, rev: number) => runOf({
  page: 'dimensions', phase: 'ready', position: { key: 'width', entry: null }, drawings_rev,
  steps: [stepOf({ index: 0, label: 'Width', drawing: { view_id: 1, view_name: 'Front', line_id: 5 } })],
}, rev);
const image = () => screen.getByTestId('measuring-stage').querySelector<HTMLImageElement>('.pm-stage-image');
const loaded = async (sha: string) => act(async () => {
  for (const img of FakeImage.made.filter(i => i.src === src(sha))) img.dispatchEvent(new Event('load'));
});
const move = (env: PhoneEnv, drawingsRev: number, rev: number) => env.socket().text({ type: 'measuring', ...snapshot(drawingsRev, rev) });

test('ucf_c8a_phone_socket_revision_reads_again_and_shows_the_new_drawing', async () => {
  const env = phoneEnv();
  env.mac.answer(`GET ${API}/measuring/drawings`, 200, answer('one'));
  await measuringPhone(env, { snapshot: snapshot(0, 1000) });
  await advance(0);
  expect(image()).toHaveAttribute('src', src('one'));
  await loaded('one');
  env.mac.answer(`GET ${API}/measuring/drawings`, 200, answer('two'));
  await move(env, 1, 1001);
  await advance(0);
  expect(env.mac.gets('/measuring/drawings')).toHaveLength(2);
  await loaded('two');
  await advance(0);
  expect(image()).toHaveAttribute('src', src('two'));
});

test('ucf_c8b_phone_keeps_the_first_image_while_the_second_fetch_waits', async () => {
  const env = phoneEnv();
  env.mac.answer(`GET ${API}/measuring/drawings`, 200, answer('one'));
  await measuringPhone(env, { snapshot: snapshot(0, 1000) });
  await advance(0);
  expect(image()).toHaveAttribute('src', src('one'));
  await loaded('one');
  env.mac.hold();
  env.mac.answer(`GET ${API}/measuring/drawings`, 200, answer('two'));
  await move(env, 1, 1001);
  await advance(0);
  expect(env.mac.gets('/measuring/drawings')).toHaveLength(2);
  expect(image()).toHaveAttribute('src', src('one'));
  await env.mac.release();
  expect(image()).toHaveAttribute('src', src('one'));
  await loaded('two');
  await advance(0);
  expect(image()).toHaveAttribute('src', src('two'));
});
