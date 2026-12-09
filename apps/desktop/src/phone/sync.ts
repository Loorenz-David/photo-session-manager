/**
 * SY3 (`master_plan_corrections.md` §5; book 10J LV-D23 (4)): the phone's reading rules. The Mac
 * tags every session it sends with its revision (`rev`, SY1); the phone keeps:
 * - `shown`: the `rev` of the view on screen (`null` before the first view and after each socket open);
 * - `wanted`: the highest `rev` a `session` message announced;
 * - `reading`: session reads in flight; `acting`: action requests in flight.
 *
 * 1. A view with a `rev` is applied iff `shown` is `null` or `rev ≥ shown`; then `shown = rev`. A view
 *    without `rev` (an older Mac; the tests' fake) is applied and leaves `shown` as it was.
 * 2. A `session` message whose `rev ≤ shown` starts nothing; otherwise `wanted = max(wanted, rev)`, and a
 *    read starts now iff nothing is being read or acted on.
 * 3. When a read returns: (1) applies; then one more read iff `wanted > shown`.
 * 4. When an action answer returns: its `session`, if present, is offered to (1); then one read iff
 *    `wanted > shown` or the answer had no `session` (CR15 SY3 (4) v9: except the capture's answer, which carries
 *    none by design: its state arrives with its `capture` message, so only `wanted > shown` reads).
 * 5. A socket open → `shown = null`, then one read.
 * So a burst of `session` messages during a read costs at most one more read, and the phone's own
 * actions cost none.
 */
import { RevisionedRead, type RevisionedAnswer, type RevisionedHost, type RevisionedView } from '@/lib/instant/revisioned';
import type { PhoneSession } from './api';
import { forgetPhoneSession } from './query';

/** A session as the Mac sends it: from `GET /session`, or inside an action's answer. */
export type SyncView = RevisionedView<PhoneSession>;
/** SY2: an action's answer; an older Mac answers without `rev` and `session`. */
export type ActionAnswer = RevisionedAnswer<PhoneSession>;
/** What the sync stands on: the Mac's read (`GET /session`), and where an applied view goes. */
export type SyncHost = RevisionedHost<PhoneSession>;

/**
 * IA8: the phone's reading rules are `RevisionedRead` (`lib/instant/revisioned.ts`), moved there unchanged. CR31 QC9 (b):
 * the phone's reads are `fetchQuery`s of `pk.session()` (`readPhoneSession`), and a socket open (rule 5) also forgets the
 * kept view before its read, so a relaunched Mac's lower revisions are kept too.
 */
export class SessionSync extends RevisionedRead<PhoneSession> {
  override opened(): Promise<boolean> {
    forgetPhoneSession();
    return super.opened();
  }
}
