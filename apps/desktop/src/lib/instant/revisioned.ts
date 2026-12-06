/**
 * IA8 (`master_plan_corrections.md` §5 IA8; SY3, book 10J LV-D23 (4)): reading a revisioned view, once per change.
 * Moved from the phone's `sync.ts` (`SessionSync`, which re-exports it), generic over the view. Whoever reads tags
 * every view with its revision (`rev`, SY1, IA4) and keeps:
 * - `shown`: the `rev` of the view on screen (`null` before the first view and after each `opened`);
 * - `wanted`: the highest `rev` a change signal announced;
 * - `reading`: reads in flight; `acting`: actions in flight.
 *
 * 1. A view with a `rev` is applied iff `shown` is `null` or `rev ≥ shown`; then `shown = rev`. A view
 *    without `rev` (an older Mac; the tests' fake) is applied and leaves `shown` as it was.
 * 2. A signal whose `rev ≤ shown` starts nothing; otherwise `wanted = max(wanted, rev)`, and a
 *    read starts now iff nothing is being read or acted on.
 * 3. When a read returns: (1) applies; then one more read iff `wanted > shown` (CR21: unless that read brought no
 *    newer `rev` than the one shown before it: the chase ends there, and the next signal reads again).
 * 4. When an action answer returns: its view, if present, is offered to (1); then one read iff
 *    `wanted > shown` or the answer had no view (CR15 SY3 (4) v9: except an answer that carries
 *    none by design, `sessionless`, which reads only when `wanted > shown`).
 * 5. `opened` (the phone's socket open) → `shown = null`, then one read.
 * So a burst of signals during a read costs at most one more read, and the reader's own actions
 * cost none.
 */

/** A view as its owner answers it, with its revision. */
export type RevisionedView<V> = { session: V | null; rev?: number };
/** An action's answer: its revision and, when it carries one, the view (an older Mac answers without either). */
export type RevisionedAnswer<V> = { rev?: number; session?: V | null };

/** What the reader stands on: the owner's read, and where an applied view goes. */
export type RevisionedHost<V> = {
  read: () => Promise<RevisionedView<V>>;
  /**
   * A view (1) accepted. `read` is the number of the read that brought it (reads are numbered from
   * 1 in the order they start), `null` for an action's answer.
   */
  apply: (view: RevisionedView<V>, read: number | null) => void;
  /** A read that failed. */
  failed: (error: unknown) => void;
};

export class RevisionedRead<V = unknown> {
  private shown: number | null = null;
  private wanted = -Infinity;
  /**
   * A view without `rev` holds what was announced before its request started; this is the highest
   * such `wanted`, so rule 3's "one more read" also ends for an older Mac.
   */
  private covered = -Infinity;
  /** A read was asked while one was in flight (a message without `rev`, an answer without a session). */
  private again = false;
  private reading = 0;
  private acting = 0;
  private started = 0;

  constructor(private readonly host: RevisionedHost<V>) {}

  /** The `rev` of the view on screen (`null`: none yet, or none since the socket opened). */
  get shownRev(): number | null {
    return this.shown;
  }
  /** How many reads have started so far (the next one is this + 1). */
  get readsStarted(): number {
    return this.started;
  }

  /** What the view on screen is known to hold. */
  private held(): number {
    return Math.max(this.shown ?? -Infinity, this.covered);
  }

  /** Rule 1; `wantedAtStart` is `wanted` when the request that brought `view` started. */
  private offer(view: RevisionedView<V>, wantedAtStart: number, read: number | null): boolean {
    if (view.rev === undefined) {
      this.covered = Math.max(this.covered, wantedAtStart);
    } else if (this.shown === null || view.rev >= this.shown) {
      this.shown = view.rev;
    } else return false;
    this.host.apply(view, read);
    return true;
  }

  /** Rules 3 and 4: one more read when something announced is not on screen yet. */
  private follow(): void {
    if (this.reading > 0 || this.acting > 0) return;
    if (this.again || this.wanted > this.held()) void this.read();
  }

  /** One read now (rules 3, 5, and the first load). Resolves `true` when the Mac answered. */
  async read(): Promise<boolean> {
    const number = ++this.started;
    const wantedAtStart = this.wanted;
    this.again = false;
    this.reading += 1;
    let view: RevisionedView<V>;
    try {
      view = await this.host.read();
    } catch (error) {
      this.reading -= 1;
      this.host.failed(error);
      return false;
    }
    this.reading -= 1;
    const before = this.shown;
    this.offer(view, wantedAtStart, number);
    // A read that brought nothing newer ends the chase (the owner has nothing newer yet; the next signal reads again),
    // so an announced revision the owner never reaches costs one read, not a loop.
    if (view.rev !== undefined && before !== null && view.rev <= before) this.wanted = Math.min(this.wanted, before);
    this.follow();
    return true;
  }

  /** A read when none is in flight; otherwise one more after it (a refusal: the Mac is asked what is true). */
  refresh(): void {
    if (this.reading > 0) this.again = true;
    else void this.read();
  }

  /** Rule 2: a `session` message. */
  message(rev: number | undefined): void {
    if (rev === undefined) this.again = true;
    else if (this.shown !== null && rev <= this.shown) return;
    else this.wanted = Math.max(this.wanted, rev);
    if (this.reading === 0 && this.acting === 0) void this.read();
  }

  /**
   * Rule 5: the socket opened. What happened while it was away is not replayed, and a relaunched
   * Mac counts again from its own start (its revisions may be lower), so nothing shown or announced
   * before counts.
   */
  opened(): Promise<boolean> {
    this.shown = null;
    this.wanted = -Infinity;
    this.covered = -Infinity;
    return this.read();
  }

  /**
   * IA8, rule 4 for an answer that carries a revision and no view (the Mac's instant commands): while `send` runs
   * nothing is read; its revision is then wanted (unless the view on screen holds it) and one read follows (or one more
   * after the one in flight). A refusal is thrown on after one read (IA5 (b): the subject is read once).
   */
  async actRevision(send: () => Promise<number | null | undefined>): Promise<number | null | undefined> {
    this.acting += 1;
    let rev: number | null | undefined;
    try {
      rev = await send();
    } catch (error) {
      this.acting -= 1;
      this.refresh();
      throw error;
    }
    this.acting -= 1;
    if (typeof rev === 'number' && (this.shown === null || rev > this.shown)) this.wanted = Math.max(this.wanted, rev);
    this.refresh();
    return rev;
  }

  /**
   * Rule 4: an action request. `send` is the request; `onAnswer` sees the answer after its session
   * was offered and before any read it causes starts. A refusal is thrown on (its handler decides
   * what the person is told); messages that arrived meanwhile are read then.
   */
  async act<T extends RevisionedAnswer<V>>(send: () => Promise<T>, onAnswer?: (answer: T) => void, options?: { sessionless?: boolean }): Promise<T> {
    this.acting += 1;
    const wantedAtStart = this.wanted;
    let answer: T;
    try {
      answer = await send();
    } catch (error) {
      this.acting -= 1;
      this.follow();
      throw error;
    }
    this.acting -= 1;
    const carried = answer !== null && typeof answer === 'object' && answer.session !== undefined;
    if (carried) this.offer({ session: answer.session ?? null, rev: answer.rev }, wantedAtStart, null);
    onAnswer?.(answer);
    if (carried || options?.sessionless) this.follow();
    else this.refresh();
    return answer;
  }
}
