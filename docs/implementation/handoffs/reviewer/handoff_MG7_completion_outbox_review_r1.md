---
plan: MG7_completion_outbox
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# MG7 — The completion outbox: review r1

The verdict is **APPROVED_WITH_NOTES**. The work holds against 09D §7, MC-MG12 and MC-MG13 §3. All 48 rows have a
boundary test that fails on a wrong outcome. There are no blocking findings and seven backlog notes.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Nothing needs the owner.

## Gate
- Plan Tracker read `IMPLEMENTED`.
- Checkpoints `8b257c75` (U1), `b9a4ab6a` (U2), `2112773f` (U3) and close `6132981e` are in `git log`.
- The worktree was clean at review start.

## Verified correct
- **Perimeter.** `git diff --stat 8b257c75^ 6132981e` lists exactly the handoff's declared files:
  - 15 production files (core domain/mechanisms/ports/services, infra store/ensure/session_delete, integrations
    lib/work/wire, testkit `test_app.rs`);
  - 6 test files;
  - 3 guide files, the plan and the handoff.

  The files beyond the plan's lists are disclosed as deviations. `ports/work.rs` is in the plan's list but unchanged,
  because `PublishWork` already existed.
- **Checks.** Review mode was run once: `cargo test -p psm-testkit --test suite -- manager:: a17_delete_session
  p01_storage_identity cr32_query_plans h3_publish_after_bring_back h4_details_only_publish` gave **311 passed, 0
  failed** (31 s). The implementer's stamp stands: build, the workspace suite after the `p50 c5e` fix and its re-run,
  clippy, fmt, typecheck, `npm test` 303/2173. Nothing contradicts it.
- **The row in the commit** (MC-MG12 §1–§3, R-MG8).
  - `confirm` freezes `frozen_worker()` into every `publish_items` literal.
  - At `done`, `outbox::new_completion` returns `None` in three cases: no frozen worker, the switch off, or no key read
    fresh at the commit. Otherwise it builds the row from `completion_ref`: the item ref at the commit (MC-MG14 §1),
    `work_ref` from `work_items`, and `untracked` = no `task_first_at`.
  - `SqliteStore::complete_publish_item` runs the INSERT inside its own `tx` before `commit`, not after it. C4(a)'s
    `RAISE(ABORT)` trigger leaves neither the row nor `published_at`/`published_seq`.
- **The sender.**
  - `outbox_tick` runs one row per turn behind a process-wide `try_lock` lane. C7(a) runs three threads with an
    overlap counter and sees at most one call in flight.
  - `work_completion_due` reads only the lowest-id `pending` row, and only when it is due. So held rows never block
    (C7(b)), and later rows wait behind a backing-off head (C12(b)).
  - The status read and the completion are both `Background`.
  - `outbox.rs` never calls `wake`, never calls `wake_status` and never joins a wake. C13(b) and C14(c) observe zero
    wake calls from the outbox.
  - The mark comes only from `mark_wanted(status, row.untracked)` = `Open ∧ Pending ∧ untracked`.
  - `photographyRef` is the status's ref when open, else the row's. The open ref is stored in `work_items`
    (MC-MG13 §2).
  - A mismatch clears and persists the row's ref, then resends once without it (the wire now omits a null ref). A
    second mismatch is `held invalid_request`.
  - The answer table `failed()` matches §7 exactly: final, held with the plan's reasons, 5xx/bad reply as backoff, and
    asleep. A 200 stores its ref unless the row is detached (C19(b)).
- **Asleep and Stockholm's hours** (MC-MG12 §6, WJ.3).
  - Outside the hours the row waits for `next_start_ms` from `integrations/work/manager/hours.rs`
    (`chrono_tz::Europe::Stockholm`, not a fixed offset), with `asleep_since` set to the monotonic instant.
  - `AwakeWatch` wraps every Manager API call (not the wake service or previews). It records `last_awake` on any
    non-asleep answer, and the wake's `READY` records it too. The strict `awake > since` comparison releases the head
    row early (C14(b), C14(c)). The outbox's own status read, answered just before an asleep completion, cannot release
    its own wait.
  - Inside the hours the row uses the backoff (C14(d)).
  - DST and weekend were verified at real UTC instants (C15(a): Sun 2027-03-28 08:00 UTC = 10:00 CEST).
- **Lifecycle.**
  - No key: the sender finds the due row first and only then reads the key, so it idles (C16(a); `p50 c5e` stays green).
  - Retention runs at the first tick of the process and after every final answer (C18).
  - `session_delete` deletes the final rows and detaches the pending/held ones before the session is deleted. a17's
    schema-wide trace check is clean (C19(a)).
  - Health `work_completions_held` is set and cleared with the held count (C20(a)(b)). Release happens on every save
    (the picker included), on key set and on key clear.
  - The lane runs only with `run_startup`, every 1 s, and is joined within `BACKGROUND_JOIN_BOUND` (C20(c)).
- **Test quality.** Every row's test asserts exact values at the row's boundary:
  - stored `work_completions`/`publish_items`/`work_items` columns;
  - the fake's call log (path, query SKU, `X-Beyo-Activity`, key presence, body fields);
  - `settings().held`, the Health item and wake calls.

  Each test would fail on a wrong outcome. No call counts on internals, no mocks of internal collaborators.
- **H1–H8 and the no-live-services rule hold.**
  - H1: a completion only follows a confirmed publish.
  - H4: a crash after Manager accepted but before the row update resends, and Manager answers `already_completed`.
  - H7: core uses work vocabulary only; wire names stay in integrations.
  - H8: no Tauri dependency.
  - The key is never logged, and the suite uses only the fake transport.
- **Guide** §Publish/§Manager/§Persistence, the rules and the change-impact rows are updated (one citation slip is
  noted).

## Assumptions (implementer) — none contradicts the intention
- `sessionRef` = the session id in decimal, as MC-MG13 §1 says.
- A failed status read uses the delivery's answer table. This is MC-MG13 §3's "retried like the delivery". A 401 or
  not-deployed on the read is held, which is consistent with the completion.
- Any other 422 or an unknown refusal → `invalid_request`, which is §7's "any 422". A bad reply → backoff, and
  `NotConfigured` → idle.
- The picker, key set and key clear release held rows (D7). This is harmless, since with no key the sender is idle.
- The asleep wait is kept in memory only. After a restart the row waits for its stored `next_at` (the morning).
  Reported in the narrative.
- The open status's ref is stored in `work_items`, as MC-MG13 §2 says.
- `frozen_worker` is frozen whatever the switch. The switch and key are decided at the commit (MC-MG12 §2).
- `attempts` is not reset on release. Reported in the narrative and the backlog.
- C6 baseline = `TestApp::with_fake_shop()`, because a publish needs commerce.
- Due row before the key read (the `p50` fix).

## Deviation assessed
- **C12(b).** The plan row says "the 10th and 11th waits are 600 s". MC-MG12 §5 (1 s doubling, at most 10 min) gives
  512 s for the 10th and 600 s from the 11th. The test asserts the book's values over twelve answers, which is
  correct. This is a plan arithmetic slip (lesson below), not a finding.

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
All seven are in `docs/implementation/backlog_manager/MG7_completion_outbox.md`, with a pointer line in
`docs/implementation/backlog.md`.
1. **A keychain read error at the commit silently drops the completion.** `completion_wanted` uses
   `key_stored().unwrap_or(false)`, with no log and no Health item. It is rare. Route: MG9 or a small production fix.
2. **An in-flight delivery during Delete session can recreate an orphan `work_items` row.** The in-memory `item_id` is
   stale, and `set_work_ref` UPSERTs. Low impact. Route: none unless seen.
3. **`attempts` is not reset on release.** A released row's next 5xx waits `backoff(attempts+1)`. Route: owner
   narrative (done).
4. **`mg7_c6a`'s ±100 ms wall-clock comparison between two apps may flake.** Its "no Manager call" assertion is the
   real proof.
5. **`mg7_c6d`'s `created_at <= observedAt` cannot discriminate under `ManualClock`.** The outcome is still proved by
   the transaction.
6. **Carry-forward → MG8:** Health's window name for `work_completions_held` (`HealthPage.tsx`).
7. **Plan lesson:** C12(b) arithmetic, and guide 03 cites MC-MG12 §5 for "never wakes" (should be §4/§6).

| Note | Destination |
|---|---|
| 1 keychain error drops completion | MG9 (live check) or a fix plan |
| 2 orphan `work_items` on a racing delete | none unless seen |
| 3 `attempts` not reset | owner (narrative) |
| 4 c6a timing flake | next touch of `mg7_row.rs` |
| 5 c6d non-discriminating order check | none |
| 6 Health window name | MG8 |
| 7 plan lesson / guide citation | coordinator / next guide touch |

## Lessons for the plans
- Derive backoff rows from the formula, not from intuition. "10th = cap" is wrong for 1 s doubling to 600 s.
- The plan's Unit 1 file list named `ports/work.rs`, which was unchanged, and omitted `domain/{publish,work}.rs`,
  `services/publish.rs` and `test_app.rs`, which were needed. List the domain types a new port method returns.
- Rows that assert ordering against a `ManualClock` (C6(d)) need an observable sequence such as call order, not
  timestamps.

## Write perimeter (this review)
- `docs/implementation/plans/MG7_completion_outbox.md` (Tracker line, Review log entry)
- `docs/implementation/narratives/MG7_completion_outbox.md`
- `docs/implementation/backlog_manager/MG7_completion_outbox.md` (new)
- `docs/implementation/backlog.md` (one pointer line)
- this handoff

No production or test file was touched. No probes (no mutation regime, flow.md §4). No database, settings or
tool-recorded state was changed. Nothing was committed; the runner commits.
