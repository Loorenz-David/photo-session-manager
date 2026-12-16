/**
 * MT4 (`plans/MT4_phone_measuring.md` §How to work, "Test homes"): the measuring page's tests stand on the phone harness
 * (`helpers.ts`: `FakeMac` answers by `"METHOD path"`, `FakeSocket` messages, `startPhone`), so `api.ts` and `socket.ts`
 * run for real. The Mac here has the `measuring` feature; snapshots are built with MT2's fixtures (MC-MT11's shape).
 */
import { screen, within } from '@testing-library/react';
import type { MeasuringProperties, MeasuringSnapshot, TapeState } from '../api';
import { propertiesOf, snapshotOf, stepOf, tapeOf } from '@/features/measuring/__tests__/fixtures';
import { advance, chairSession, type PhoneEnv, startPhone } from './helpers';

export { propertiesOf, snapshotOf, stepOf, tapeOf };

/** The active session of the plan's rows. */
export const SESSION = 12;
/** The run the page joins. */
export const RUN = 3;

export const API = '/api/phone/v1';

type Run = NonNullable<MeasuringSnapshot['run']>;

/** A snapshot of run 3 on session 12, viewed by the Mac and this phone (pairing 1). */
export function runOf(run: Partial<Run> = {}, rev = 1000): MeasuringSnapshot {
  return snapshotOf({ rev, run: { run_id: RUN, session_id: SESSION, views: { mac: true, phones: [1] }, drawings_rev: 0, ...run } });
}

/** Taps a button of the item drawer (`Item` opens it). */
export async function tapFillItemProperties(): Promise<void> {
  screen.getByRole('button', { name: 'Item' }).click();
  await advance(0);
  within(screen.getByTestId('item-drawer')).getByRole('button', { name: 'Fill item properties' }).click();
  await advance(0);
}

/**
 * A paired phone on session 12 whose Mac measures: `open` answers `snapshot` (nested under `measuring`, as §4.6 says),
 * `GET /measuring` the same, `GET /tape` `tape`, the Properties read `properties`. With `open: true` the page is opened.
 */
export async function measuringPhone(env: PhoneEnv, given: { snapshot?: MeasuringSnapshot; properties?: MeasuringProperties; tape?: TapeState; open?: boolean } = {}): Promise<void> {
  const snapshot = given.snapshot ?? runOf();
  env.mac.hello = { ...env.mac.hello, features: [...env.mac.hello.features, 'measuring'] };
  env.mac.answer(`POST ${API}/measuring/open`, 200, { measuring: snapshot, rev: 1 });
  env.mac.answer(`GET ${API}/measuring`, 200, snapshot);
  env.mac.answer(`GET ${API}/tape`, 200, given.tape ?? tapeOf());
  env.mac.answer(`GET ${API}/measuring/properties?session_id=${SESSION}`, 200, given.properties ?? propertiesOf({ item_type: 'Dining table' }));
  await startPhone(env, chairSession(session => { session.id = SESSION; }));
  if (given.open ?? true) await tapFillItemProperties();
}

/** Every POST to `path` (after `/api/phone/v1`), with its request id. */
export function postsTo(env: PhoneEnv, path: string): { body: unknown; request: string | null }[] {
  return env.mac.requests.filter(r => r.method === 'POST' && r.path === `${API}${path}`).map(r => ({ body: r.body, request: r.request }));
}

/** The page, or null when it is closed. */
export const page = () => screen.queryByTestId('properties-page');
