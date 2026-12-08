/**
 * QC3 (`master_plan_corrections.md` §5 QC3; book 11 rule 7 "The change messages are listened to once for the whole
 * window and update the kept answers"): the window's change messages, subscribed once per window by the first hook of
 * the client layer and kept. Each entry updates the keys it affects whether their screen is mounted or not; no screen
 * subscribes to a message for its data any more. The table (guide 04 "change messages ↔ query keys"):
 *
 * | Message | Keys | What |
 * |---|---|---|
 * | `illustrations_changed {s}` | `drawings(s)` | marked stale; read again now (the newest read wins, DS1) while a strip shows it |
 */
import type { UnlistenFn } from '@tauri-apps/api/event';
import { onIllustrationsChanged } from '@/services/illustrations';
import { refreshIllustrations } from '@/features/workspace/illustrationsCache';
import { windowClient } from './client';
import { qk } from './keys';

let started = false;
let subscriptions: Promise<UnlistenFn | undefined>[] = [];
const stops: (() => void)[] = [];

/** One subscription; a window without the event (a test's mock without it) hears nothing of it. */
function subscribe(start: () => Promise<UnlistenFn>): void {
  try {
    subscriptions.push(Promise.resolve(start()).catch(() => undefined));
  } catch {
    // No such event in this window.
  }
}

/** Whether a mounted part of the window shows `key` now. */
function observed(key: readonly unknown[]): boolean {
  return (windowClient().getQueryCache().find({ queryKey: key, exact: true })?.getObserversCount() ?? 0) > 0;
}

/** `illustrations_changed {s}` → `drawings(s)`: marked stale, and read again now while it is shown (DS1: the newest read wins). */
function drawingsChanged(sessionId: number): void {
  const key = qk.drawings(sessionId);
  void windowClient().invalidateQueries({ queryKey: key, exact: true, refetchType: 'none' });
  if (observed(key)) void refreshIllustrations(sessionId);
}

/** QC3: the window's one subscription to its change messages (idempotent; kept for the life of the window). */
export function ensureWindowBridge(): void {
  if (started) return;
  started = true;
  subscribe(() => onIllustrationsChanged(drawingsChanged));
}

/** Tests only (through `forgetViews()`): ends the subscriptions, so the next test's first hook starts them again. */
export function stopWindowBridge(): void {
  if (!started) return;
  started = false;
  const ending = subscriptions;
  subscriptions = [];
  ending.forEach(subscription => void subscription.then(unlisten => unlisten?.()));
  stops.splice(0).forEach(stop => stop());
}
