# Backlog: MG7_completion_outbox (reviewer notes; none of them blocks)

- **MG7 reviewer r1 (note): a keychain read error at the publish commit drops the completion silently.**
  - `PublishWork::completion_wanted` (`services/work/outbox.rs`) reads the key with `self.key_stored().unwrap_or(false)`.
    If the keychain read fails (it does not answer "absent"), the publish commits without a `work_completions` row.
    Nothing logs this and nothing in Health shows it. MC-MG12 §2 says "a key is stored", and an unreadable keychain is
    not "no key".
  - Why it matters: this is the "lost completion" failure M-MG2 exists to prevent, and it would be invisible. It is
    rare, since the same keychain is read on every activity call. Route: MG9 or a small production fix (log a
    `work.outbox` warning, or treat a read error as "key stored" so the sender's own key check decides later).
- **MG7 reviewer r1 (note, low): a delivery in flight while its session is deleted can recreate a `work_items` row.**
  - `deliver` holds the row in memory with its `item_id` across up to two 15 s calls. If Delete session runs in that
    window, `session_delete` detaches the stored row (ST.3). But the in-memory row still has `item_id`, so an `open`
    status or a 200 answer then calls `set_work_ref(item_id, …)`, an UPSERT into `work_items` for an item that no
    longer exists. The result is an orphan row: a17's "no trace of the session" fails, and the id could be reused.
  - Why it matters: it leaves a small data trace and is otherwise harmless. Route: none unless seen. The fix is to
    re-read the row's `item_id` before `set_work_ref`, or to write the ref only `WHERE EXISTS (SELECT 1 FROM items …)`.
- **MG7 reviewer r1 (note): `attempts` is not reset when a held row is released.**
  - Released rows keep their attempt count (a declared assumption). So a row that was in backoff, was then held and
    released, and then meets a 5xx waits `outbox_backoff_ms(attempts+1)`, possibly minutes, instead of 1 s. MC-MG12
    §5 counts the backoff "per row" and is silent on release. Route: owner narrative (done); the book can say so if
    the owner prefers.
- **MG7 reviewer r1 (note, test): `mg7_c6a` compares two wall-clock publish durations within ±100 ms.**
  - The test also asserts that no Manager call is made while publishing, and that is the real proof of M-MG5. The
    ±100 ms comparison between two different apps' 12-tick drains can flake on a loaded Mac. Route: if it flakes,
    keep the "no call" assertion and widen or drop the timing.
- **MG7 reviewer r1 (note, test): `mg7_c6d`'s ordering check cannot discriminate under `ManualClock`.**
  - `row.created_at <= observedAt` holds even when both equal the frozen clock. The row's outcome is still proved:
    the published-item `set` follows only from the commit, and the row is in that same transaction. Not a B2. Route:
    none.
- **MG7 reviewer r1 (carry-forward → MG8): Health's window has no friendly name for `work_completions_held`.**
  - The backend Health item and its detail exist. `HealthPage.tsx` was outside MG7's perimeter (handoff Deviations).
    Route: MG8 (the held rows' screen).
- **MG7 reviewer r1 (note, plan lesson): C12(b)'s arithmetic, and a guide citation.**
  - With 1 s doubling the 10th wait is 512 s and the 11th is the first capped 600 s. The plan said "10th and 11th =
    600 s". The implementer asserted the book's values (MC-MG12 §5), which is correct. Future plans should derive
    backoff rows from the formula. Also, `docs/guide/03_rules_and_principles.md` cites "MC-MG12 §5" for "the outbox
    never wakes Manager", but the rule is §4 (never wakes) and §6 (asleep). Fold this into the next guide touch.
