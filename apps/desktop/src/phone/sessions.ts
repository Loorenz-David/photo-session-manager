/**
 * CR23 PS2 (`master_plan_corrections.md` §5 PS2; book 10J LV-D26 (1), (7)): the session the phone is going to, worked
 * out at the tap, and the views it can show for it before the Mac has opened it.
 */
import type { PhoneSession } from './api';
import { type PhoneAction, STARTING } from './predict';

/** The views kept per session (memory only). */
export const VIEW_CACHE_SIZE = 8;

/**
 * PS2: the phone's target. The last session action in `pending` decides: `open(id)` → `id`; `leave`, `finish` → none
 * (`null`); CR24: `start` before its answer → `STARTING` (its SKU shows, PS9), answered `opened: true` → its session,
 * answered `opened: false` → none (the set-fields step shows); `field` decides nothing; with none, `macId` (the Mac's
 * active session in the last stored view; `null`: none).
 */
export function targetOf(macId: number | null, pending: readonly { action: PhoneAction }[]): number | null {
  for (let index = pending.length - 1; index >= 0; index -= 1) {
    const action = pending[index].action;
    if (action.kind === 'open') return action.session_id;
    if (action.kind === 'leave' || action.kind === 'finish') return null;
    if (action.kind === 'start') return action.started === undefined ? STARTING : action.started.opened ? action.started.session_id : null;
  }
  return macId;
}

/** PS2: the SKU the phone shows for `target` while the Mac has not opened it: the last `open`'s (or `start`'s), else `null`. */
export function targetSku(target: number, pending: readonly { action: PhoneAction }[]): string | null {
  for (let index = pending.length - 1; index >= 0; index -= 1) {
    const action = pending[index].action;
    if (action.kind === 'open' && action.session_id === target) return action.sku;
    if (action.kind === 'start' && (action.started === undefined ? STARTING : action.started.session_id) === target) return action.sku;
  }
  return null;
}

/** PS2: the last stored view of each session, the newest `VIEW_CACHE_SIZE` sessions (memory only). */
export class ViewCache {
  private readonly views = new Map<number, PhoneSession>();

  constructor(private readonly size = VIEW_CACHE_SIZE) {}

  put(view: PhoneSession): void {
    this.views.delete(view.id);
    this.views.set(view.id, view);
    while (this.views.size > this.size) {
      const oldest = this.views.keys().next().value;
      if (oldest === undefined) break;
      this.views.delete(oldest);
    }
  }

  get(session_id: number): PhoneSession | null {
    return this.views.get(session_id) ?? null;
  }
}
