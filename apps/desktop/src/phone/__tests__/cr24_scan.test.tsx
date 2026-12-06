// CR24·U2 — the photo barcode scan (master_plan_corrections §5 PS11, §6 v13; book 10J LV-D26 (5)): rows CR24·C11. The
// decoder never runs here: `../barcode` is a fake whose `loadDecoder` answers a fake decoder. Fixture: `hello.features`
// with "sessions" and "start_session"; no active session.
import { fireEvent, screen } from '@testing-library/react';
import { beforeEach, expect, test, vi } from 'vitest';
import { loadDecoder } from '../barcode';
import { advance, type PhoneEnv, phoneEnv, startPhone } from './helpers';

vi.mock('../barcode', () => ({ loadDecoder: vi.fn() }));

const FEATURES = ['live', 'capture', 'focus', 'current_shot', 'move', 'sessions', 'start_session'];
const API = '/api/phone/v1';
const CODE = '7350000000017';

const box = () => screen.getByPlaceholderText('SKU, title or barcode') as HTMLInputElement;
const fileInput = () => screen.getByTestId('scan-input') as HTMLInputElement;
const toast = () => screen.getByTestId('toast').textContent;
const load = vi.mocked(loadDecoder);

beforeEach(() => {
  load.mockReset();
});

async function start(): Promise<PhoneEnv> {
  const env = phoneEnv();
  env.mac.hello = { ...env.mac.hello, features: FEATURES };
  env.mac.answer(`GET ${API}/sessions?page=1`, 200, { rows: [], page: 1, pages: 1 });
  env.mac.answer(`GET ${API}/items/new`, 200, { sku: 'PSM-0502', types: [], types_failed: false });
  await startPhone(env, null);
  return env;
}

/** The scan button tapped, then `file` chosen in the picture input it opens. */
async function scan(file: File): Promise<ReturnType<typeof vi.spyOn>> {
  const opened = vi.spyOn(fileInput(), 'click');
  screen.getByRole('button', { name: 'Scan a barcode' }).click();
  fireEvent.change(fileInput(), { target: { files: [file] } });
  await advance(0);
  return opened;
}

test('cr24_c11a_a_scanned_barcode_fills_the_box_and_searches', async () => {
  const env = await start();
  const decoder = vi.fn(async () => CODE);
  load.mockResolvedValue(decoder);
  expect(load).not.toHaveBeenCalled();
  expect(fileInput().getAttribute('accept')).toBe('image/*');
  expect(fileInput().getAttribute('capture')).toBe('environment');
  const file = new File([new Uint8Array([0xff, 0xd8, 0xff, 0xd9])], 'label.jpg', { type: 'image/jpeg' });
  const opened = await scan(file);
  expect(opened).toHaveBeenCalledTimes(1);
  expect(load).toHaveBeenCalledTimes(1);
  expect(decoder).toHaveBeenCalledTimes(1);
  expect(decoder).toHaveBeenCalledWith(file);
  expect(box().value).toBe(CODE);
  expect(env.mac.gets(`/sessions/search?q=${CODE}`)).toHaveLength(0);
  await advance(75);
  expect(env.mac.gets(`/sessions/search?q=${CODE}`)).toHaveLength(1);
  expect(env.mac.gets(`/items/search?q=${CODE}`)).toHaveLength(1);
});

test('cr24_c11b_nothing_read_says_so_and_keeps_the_box', async () => {
  await start();
  load.mockResolvedValue(vi.fn(async () => null));
  fireEvent.change(box(), { target: { value: 'oak' } });
  await advance(0);
  await scan(new File([new Uint8Array([1, 2, 3])], 'blank.jpg', { type: 'image/jpeg' }));
  expect(toast()).toBe('No barcode found');
  expect(box().value).toBe('oak');
});
