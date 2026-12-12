/**
 * MG2 (book 09D §4, card 1; `master_plan_manager.md` §4.9): the exact texts of Settings → Manager and of the header's
 * "Who's shooting?" picker. The refusals (a bad address, a list while Manager sleeps) are the Mac's own texts and are
 * shown as they come.
 */
import type { StatusTone } from '@/components/settings-kit';
import type { WorkSettings, WorkState, WorkTest } from '@/services/work';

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
  choose: "Choose who's shooting in the header",
  idleRange: 'Idle pause after must be 1 to 120 minutes',
  picker: "Who's shooting?",
  nobody: 'Nobody',
} as const;

/** A list in words: `X`, `X and Y`, `X, Y and Z`. */
function listed(parts: string[]): string {
  return parts.length <= 1 ? parts.join('') : `${parts.slice(0, -1).join(', ')} and ${parts[parts.length - 1]}`;
}

/**
 * §12 SN (09D §4, E37): what the time tracking switch still needs, in words; `null` when it may turn on. `Needs …`
 * names what is missing of a stored key, a listed photographer and a pause reason; with photographers listed and
 * nobody chosen it says where to choose. The two are joined by ` · `.
 */
export function switchNote(settings: Pick<WorkSettings, 'key_stored' | 'photographers' | 'current' | 'pause_reason'>): string | null {
  const missing = [
    settings.key_stored ? null : 'a key',
    settings.photographers.length > 0 ? null : 'a photographer',
    settings.pause_reason !== null ? null : 'a pause reason',
  ].filter((part): part is string => part !== null);
  const notes = [
    missing.length > 0 ? `Needs ${listed(missing)}` : null,
    settings.photographers.length > 0 && settings.current === null ? TEXTS.choose : null,
  ].filter((part): part is string => part !== null);
  return notes.length > 0 ? notes.join(' · ') : null;
}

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

/**
 * MG5 (book 09D §6.4, §6.7, wake §3.4; `master_plan_manager.md` §4.9): the header time indicator's exact words.
 */
export const INDICATOR = {
  tracking: 'Tracking',
  published: 'published',
  noTask: 'no Photography task',
  cannotTell: "Manager can't tell which item",
  resumed: 'Tracking resumed',
  stopped: 'Tracking was stopped in Manager',
  superseded: 'Continued on another device',
  unavailable: 'Time tracking unavailable',
  offline: 'Time tracking offline',
  notReady: 'Manager is not ready yet',
  waking: 'Starting Manager… time tracking starts when it is ready',
  wakeFailed: "Manager couldn't start",
  operator: 'contact the Manager admin',
  tooLong: 'Manager is taking too long to start',
  managerUnavailable: 'Manager unavailable',
  off: 'Time tracking off',
  continue: 'Continue',
  trackHere: 'Track here',
  tryAgain: 'Try again',
  settings: 'Settings',
} as const;

/** The wake's phase in words (wake §3.4); a phase the Mac does not name is `Starting…`. */
const PHASES: Record<string, string> = {
  database: 'Starting the database',
  server: 'Starting the server',
  application: 'Starting Manager',
  health_check: 'Final checks',
};
const PHASE_UNKNOWN = 'Starting…';

/** What the state offers: `continue` (Continue and Track here are one command, D3), `retry` (Try again), `settings`
 *  (a button that opens Settings → Manager) or `link` (the indicator itself opens Settings → Manager, D4). */
export type IndicatorAction = { kind: 'continue' | 'retry' | 'settings' | 'link'; label: string };
export type IndicatorView = { text: string; detail?: string; tone: StatusTone; action?: IndicatorAction };

/** Off because nothing is set up or the switch is off (D4); every other off reason is a refusal by Manager. */
const OFF_QUIET = new Set(['disabled', 'not_configured']);

/**
 * The one mapping from the tracker's state to what the indicator shows (§4.9): its words, the quiet line under them,
 * the tone and the action. `null`: nothing is shown (idle, no tracked item, or a state this window does not know).
 * No time is computed or shown here (09D §6.4).
 */
export function stateView(state: WorkState): IndicatorView | null {
  switch (state.state) {
    case 'tracking': {
      const item = `${INDICATOR.tracking} · ${state.sku ?? ''}`;
      if (state.note === 'no_task') return { text: `${item} · ${INDICATOR.noTask}`, tone: 'warn' };
      if (state.note === 'cannot_tell') return { text: `${item} · ${INDICATOR.cannotTell}`, tone: 'warn' };
      return { text: state.kind === 'published' ? `${item} · ${INDICATOR.published}` : item, tone: 'ok' };
    }
    case 'resumed': return { text: INDICATOR.resumed, tone: 'ok' };
    case 'stopped_in_manager': return { text: INDICATOR.stopped, tone: 'warn', action: { kind: 'continue', label: INDICATOR.continue } };
    case 'superseded': return { text: INDICATOR.superseded, tone: 'warn', action: { kind: 'continue', label: INDICATOR.trackHere } };
    case 'offline': return { text: INDICATOR.offline, tone: 'warn' };
    case 'not_ready': return { text: INDICATOR.notReady, tone: 'warn' };
    case 'waking': return { text: INDICATOR.waking, detail: (state.phase && PHASES[state.phase]) || PHASE_UNKNOWN, tone: 'busy' };
    case 'wake_failed': return { text: INDICATOR.wakeFailed, detail: state.needs_operator ? INDICATOR.operator : undefined, tone: 'error', action: { kind: 'retry', label: INDICATOR.tryAgain } };
    case 'wake_too_long': return { text: INDICATOR.tooLong, tone: 'error' };
    case 'unavailable': return { text: INDICATOR.managerUnavailable, tone: 'error' };
    case 'wake_refused': return { text: INDICATOR.unavailable, tone: 'error', action: { kind: 'settings', label: INDICATOR.settings } };
    case 'off':
      return state.note === null || OFF_QUIET.has(state.note)
        ? { text: INDICATOR.off, tone: 'neutral', action: { kind: 'link', label: INDICATOR.off } }
        : { text: INDICATOR.unavailable, tone: 'error', action: { kind: 'settings', label: INDICATOR.settings } };
    default: return null;
  }
}

/** MGCa (book 09D §6.4, E37; `master_plan_manager.md` §12 AV): the header avatar and its panel, word for word. */
export const AVATAR = {
  settings: 'Manager settings',
  attention: 'Time tracking needs attention',
} as const;

/** The avatar's accessible name: who is shooting, or the question while nobody is; the dot's reason when it shows. */
export function avatarName(username: string | null, attention: boolean): string {
  const who = username === null ? TEXTS.picker : `Who's shooting: ${username}`;
  return attention ? `${who} · ${AVATAR.attention}` : who;
}

/** The panel's line for completions Manager refused (D21: a count; their list is on Settings → Manager). */
export function heldCount(count: number): string {
  return count === 1 ? '1 completion waiting' : `${count} completions waiting`;
}

/** Manager cannot be reached, or its start failed or gave up (§12 DOT). */
const UNREACHABLE = new Set(['wake_refused', 'offline', 'wake_failed', 'wake_too_long', 'unavailable']);

/**
 * §12 DOT (09D §6.4 as amended 2026-12-12): whether the avatar carries its dot. True exactly when Manager refused
 * tracking (off with a note that is not a choice), Manager is unreachable or its start failed or gave up, or a
 * completion is held. Never for off by choice, starting, idle, another device tracking, or tracking itself (D24).
 */
export function needsAttention(state: WorkState | null | undefined, held: readonly unknown[]): boolean {
  if (held.length > 0) return true;
  if (!state) return false;
  if (state.state === 'off') return state.note !== null && !OFF_QUIET.has(state.note);
  return UNREACHABLE.has(state.state);
}

/** MG8 (book 09D §5; `master_plan_manager.md` §4.9): the New session search's "In Manager" group, word for word. */
export const SEARCH = {
  group: 'In Manager',
  more: 'More in Manager: type more',
  nothing: 'Nothing in Manager',
  unavailable: 'Manager unavailable',
  folded: '· in Manager',
  /** Where a Manager hit was found, on its card's line (as a shop result's `in the shop`). */
  where: 'in Manager',
  waking: 'Starting Manager…',
} as const;

/** MG8 (book 09D §8; `master_plan_manager.md` §4.9, D10): "Time on this item was wrong…", word for word. */
export const CORRECTION = {
  menu: 'Time on this item was wrong…',
  title: 'Time on this item was wrong?',
  confirm: 'Mark time as wrong',
  cancel: 'Cancel',
  close: 'Close',
  done: 'Manager will use the typical time',
  noTime: 'Manager has no time for this item',
  waking: 'Starting Manager…',
  failed: 'Manager unavailable',
  /** Sent and not answered yet (no text in §4.9; MG8 assumption). */
  sending: 'Sending…',
} as const;

export function correctionBody(sku: string | null): string {
  return `Manager will stop using the photography time it recorded for ${sku ?? 'this item'} and use the typical time instead. This can't be undone.`;
}

/** The correction's answer as the dialog's pill, per state (D10: anything else Manager said is `failed`). */
export function correctionPill(state: string): Pill {
  switch (state) {
    case 'done': return { tone: 'ok', text: CORRECTION.done };
    case 'no_time': return { tone: 'neutral', text: CORRECTION.noTime };
    case 'waking': return { tone: 'busy', text: CORRECTION.waking };
    case 'idle': return { tone: 'busy', text: CORRECTION.sending };
    default: return { tone: 'error', text: CORRECTION.failed };
  }
}

/** MG8 (MC-MG12 §7; §4.9): completions Manager refused, on Settings → Manager. */
export const HELD = {
  section: 'Completions waiting',
  footnote: 'Saving this page sends them again.',
} as const;

const HELD_REASONS: Record<string, string> = {
  key_refused: 'Manager refused the key',
  invalid_request: 'Manager refused the request',
  worker_unknown: 'Manager does not know this photographer',
  worker_not_allowed: 'This photographer is not in Photography in Manager',
  item_unclear: "Manager can't tell which item",
  not_deployed: 'Manager is not ready yet',
};

/** A held completion's line: `<SKU> · <reason>` (a reason this window does not know is shown as it came). */
export function heldLine(row: { sku: string; reason: string }): string {
  return `${row.sku} · ${HELD_REASONS[row.reason] ?? row.reason}`;
}
