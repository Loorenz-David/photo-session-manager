/**
 * MG2 (book 09D §4, card 1; `master_plan_manager.md` §4.9): the exact texts of Settings → Manager and of the header's
 * "Who's shooting?" picker. The refusals (a bad address, a list while Manager sleeps) are the Mac's own texts and are
 * shown as they come.
 */
import type { StatusTone } from '@/components/settings-kit';
import type { WorkSettings, WorkTest } from '@/services/work';

export const TEXTS = {
  page: 'Manager',
  server: 'Server address',
  wake: 'Wake address',
  key: 'API key',
  photographers: 'Photographers',
  reason: 'Published-item work is booked as',
  tracking: 'Time tracking',
  idle: 'Idle pause after',
  minutes: 'minutes',
  test: 'Test connection',
  add: 'Add photographer',
  remove: 'Remove',
  switchNeeds: 'Needs a key, a photographer and a pause reason',
  idleRange: 'Idle pause after must be 1 to 120 minutes',
  picker: "Who's shooting?",
  nobody: 'Nobody',
} as const;

/** The idle pause's range in minutes (09D MC-MG9 §2; the Mac refuses anything else too). */
export const IDLE_MIN = 1;
export const IDLE_MAX = 120;

export type Pill = { tone: StatusTone; text: string };

type Connection = WorkSettings['status']['connection'];

/** The connection pill per state. `configured` (a key is stored and no Test connection has answered since) and the
 *  moment a test runs have no text in §4.9: `Not tested yet`, `Testing…` (MG2 assumptions). */
export function connectionPill(connection: Connection, detail: string | null): Pill {
  switch (connection) {
    case 'not_connected': return { tone: 'neutral', text: 'Not connected' };
    case 'configured': return { tone: 'neutral', text: 'Not tested yet' };
    case 'connected': return { tone: 'ok', text: 'Connected' };
    case 'key_refused': return { tone: 'error', text: 'Key refused' };
    case 'not_ready': return { tone: 'warn', text: 'Manager is not ready yet' };
    case 'waking': return { tone: 'busy', text: 'Starting Manager…' };
    case 'network': return { tone: 'error', text: `Network error: ${detail ?? 'Manager did not answer'}` };
  }
}

/** Test connection's answer as the pill (the same five states). */
export function testPill(test: WorkTest): Pill {
  return connectionPill(test.result, test.detail);
}

export const TESTING: Pill = { tone: 'busy', text: 'Testing…' };

/** Why tracking is off, as the page says it under the pill (`disabled` and `not_configured` say nothing here: the
 *  switch and its hint already do). */
const OFF: Record<string, string> = {
  key_refused: 'Manager refused the key',
  worker_refused: 'Manager does not know this photographer',
  worker_unknown: 'Manager does not know this photographer',
  worker_not_allowed: 'This photographer is not in Photography in Manager',
  reason_refused: 'Manager refused the pause reason',
  invalid_request: 'Manager refused a request (logged)',
};

export function offText(off: string | null): string | undefined {
  return off === null ? undefined : OFF[off];
}
