/**
 * IA1, IA3, IA5 (`master_plan_corrections.md` §5 IA1, IA3, IA5): a subject's lane. Its actions are sent in the order
 * made, **one at a time** (the next when the one before is answered or has left pending), each with a request id
 * `<page>-<n>` (PL4's form: `page` 8 base-36 characters drawn when the lane is made, `n` from 1). The lane keeps the
 * pending list (`Pending<A>`); the subject's owner folds it over its stored view (`pending.ts`) and decides, at a
 * refusal, which later actions leave with it. The Mac has no resend and no bound (IA5 (c)): a local command always
 * answers or rejects. A lane outlives the view that made it (what was made is still sent after the view closes);
 * `registerLane` makes it the subject's lane for other parts of the window (the header's "Arranged — next").
 */
import type { Pending } from './pending';

/** PL4's page: 8 base-36 characters from `Math.random()` (no secure-context API). */
export function drawPage(): string {
  return `${Math.random().toString(36).slice(2)}00000000`.slice(0, 8);
}

/** An answer without a revision leaves at the next stored view applied (PL5 (a)). */
export const ANSWERED_WITHOUT_REV = 0;

/**
 * IA3, PL4: a page's request ids, `<page>-<n>` (`n` from 1). The Mac's lanes each draw a page; the phone draws one per
 * page load and gives all its actions (its queue and its captures) ids from it.
 */
export function requestIds(page: string = drawPage()): () => string {
  let count = 0;
  return () => `${page}-${++count}`;
}

/**
 * IA1: the next action to send, one at a time in the order made: the first not answered that `skip` does not pass over
 * (`-1`: none). The Mac's `Lane` skips what was sent; the phone's transport (CR22) skips what it sends outside the
 * order (its captures) and a capture the Mac accepted, and keeps an action it must send again unsent.
 */
export function nextToSend<E extends { answered_rev: number | null }>(pending: readonly E[], skip: (entry: E) => boolean): number {
  return pending.findIndex(entry => entry.answered_rev === null && !skip(entry));
}

export type LaneTransport<A> = {
  /** Sends one action with its id: resolves with the answer's revision (none: an answer without `rev`), rejects with the refusal. */
  send: (action: A, request_id: string) => Promise<number | null | undefined> | number | null | undefined;
  /** The pending list changed. */
  changed: (pending: readonly Pending<A>[]) => void;
  /** `entry` was answered with `rev` (its `answered_rev` set). */
  answered?: (entry: Pending<A>, rev: number) => void;
  /**
   * IA5 (b): `entry` was refused with `error`; answers the pending list that stays (`pending` still holds `entry`:
   * the owner drops it and its dependants, `dropWithDependants`).
   */
  refused: (entry: Pending<A>, error: unknown, pending: readonly Pending<A>[]) => readonly Pending<A>[];
};

export class Lane<A> {
  private readonly nextId = requestIds();
  private list: Pending<A>[] = [];
  private inFlight: string | null = null;

  constructor(readonly subject: string, private readonly transport: LaneTransport<A>) {}

  /** IA3: the next request id of this lane, `<page>-<n>`. */
  requestId(): string {
    return this.nextId();
  }

  get pending(): readonly Pending<A>[] {
    return this.list;
  }

  /** An action is being sent and not yet answered. */
  get busy(): boolean {
    return this.inFlight !== null;
  }

  private set(next: Pending<A>[]): void {
    this.list = next;
    this.transport.changed(next);
  }

  /** IA2: a new action, shown at once (its owner folds it); sent when the ones before it are done. */
  add(action: A): Pending<A> {
    const entry: Pending<A> = { request_id: this.requestId(), action, sent: false, answered_rev: null };
    this.set([...this.list, entry]);
    this.pump();
    return entry;
  }

  /** IA11: an action not yet sent leaves unsent (nothing is sent for it). `false` when it was sent (or is gone). */
  withdraw(request_id: string): boolean {
    const entry = this.list.find(candidate => candidate.request_id === request_id);
    if (!entry || entry.sent) return false;
    this.set(this.list.filter(candidate => candidate !== entry));
    return true;
  }

  /** IA5 (a): the answered actions the stored parts now hold leave (`keep` answers the list that stays). */
  settle(keep: (pending: readonly Pending<A>[]) => Pending<A>[]): void {
    const next = keep(this.list);
    if (next.length !== this.list.length || next.some((entry, index) => entry !== this.list[index])) this.set(next);
  }

  /** IA1: sends the first unsent action when none is in flight. */
  private pump(): void {
    if (this.inFlight !== null) return;
    const next = this.list[nextToSend(this.list, entry => entry.sent)];
    if (!next) return;
    const id = next.request_id;
    this.inFlight = id;
    this.set(this.list.map(entry => (entry.request_id === id ? { ...entry, sent: true } : entry)));
    let answer: ReturnType<LaneTransport<A>['send']>;
    try {
      answer = this.transport.send(next.action, id);
    } catch (error) {
      answer = Promise.reject(error);
    }
    Promise.resolve(answer).then(
      rev => {
        this.inFlight = null;
        const answered = rev ?? ANSWERED_WITHOUT_REV;
        const entry = this.list.find(candidate => candidate.request_id === id);
        if (entry) {
          const done = { ...entry, answered_rev: answered };
          this.set(this.list.map(candidate => (candidate.request_id === id ? done : candidate)));
          this.transport.answered?.(done, answered);
        }
        this.pump();
      },
      error => {
        this.inFlight = null;
        const entry = this.list.find(candidate => candidate.request_id === id);
        if (entry) this.set([...this.transport.refused(entry, error, this.list)]);
        this.pump();
      },
    );
  }
}

/** IA1: the lane of each subject in use in this window (one per subject). */
const lanes = new Map<string, Lane<unknown>>();

/** `lane` is its subject's lane until the returned function is called (by the view that made it, when it closes). */
export function registerLane<A>(lane: Lane<A>): () => void {
  lanes.set(lane.subject, lane as Lane<unknown>);
  return () => {
    if (lanes.get(lane.subject) === lane) lanes.delete(lane.subject);
  };
}

/** The lane of `subject`, when a view in use keeps one. */
export function laneOf<A>(subject: string): Lane<A> | undefined {
  return lanes.get(subject) as Lane<A> | undefined;
}

/** Forgets every registered lane (as a reload of the app does; the tests call it between tests). */
export function forgetLanes(): void {
  lanes.clear();
}
