---
plan: MTC1_corrections_backend
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-12
actor: opus
---
# Review — MTC1_corrections_backend, round 1

**Verdict: CHANGES_REQUESTED.** One blocking finding, B1-1. A list step whose count is unknown, shown while its "How
many?" question is open, reports `measured = true` and is left out of `empty_count`. The other ten rows hold at their
boundaries:
- the drawings read on the Mac and the phone, the guide-set points, the steps' view and line, and the retired routes;
- the count order and the count field winning;
- the snapshot mark on the Mac event, the phone GET and the phone socket;
- the T1M connecting without a sync window.

The reviewer's checks are green and H1–H8 hold. Four notes are in
`docs/implementation/backlog_tape/MTC1_corrections_backend.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- The plan's Tracker line read `IMPLEMENTED 2026-12-12 (codex)`.
- Checkpoints `1d2502f5` (partial) and `29d35ae4` (continuation) are in `git log`. HEAD `78dfb162` adds only the
  prompt and handoff, and the tree was clean.
- Intention RATIFIED. The gate passed.

## Verified correct
- **Perimeter.** `1d2502f5` (9 paths) and `29d35ae4` (18 paths) are the U1 Files, plus these declared deviations:
  - `mt_tests.rs`: the D44 fixture;
  - `tape_check_bin.rs`: the retired flag;
  - `features/measuring/__tests__/fixtures.ts`: the new required field;
  - `master_plan_tape.md` §4.11: the registry.

  The superseded tests are named: `mt1_writes.rs` C14(a)/(b) and the `mt3_phone.rs` C8(a)–(d) removal, both
  superseded by D46. There are no undeclared paths.
- **Checks.** The reviewer ran these on clean `78dfb162`, one cargo command at a time. All were green:

  | Command | Result |
  |---|---|
  | `cargo test -p psm-testkit --test suite tape::` | 131 passed |
  | `cargo test -p psm-testkit --test suite illustrator::` | 144 passed |
  | `cargo test -p psm-testkit --test suite phone` | 188 passed |
  | `cargo test -p psm-integrations --lib` | 191 passed |
  | `cargo test -p psm-integrations --test tape_check_bin` | 2 passed |
  | `cargo test -p psm-core --lib measuring` | 6 passed |
  | `cargo test -p psm-desktop mt_tests` | 6 passed |
  | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
  | `cargo fmt --all -- --check` | clean |
  | `npm run typecheck` | clean |
  | `npx vitest run src/features/measuring src/lib/measuring src/phone` | 57 files, 545 tests |

  The implementer's full-suite stamp stands: its sandbox-only failures are outside this diff.
- **C1(a)–(c).** `AppHandles::measuring_drawings`:
  - It sorts the guide's views by position.
  - It takes the ready example of each view's own shot (`example_get` + `example_path`, `state = Ready`, sha
    present) and reads its width and height from the PNG IHDR.
  - It maps `lines_on_example(view, set_id)` 1:1. `set_id` is the session's `rule_id`, so a guide set's points are
    used (C1(b) moves a line to x = 0.11).

  The tests compare against `lines_on_example` itself and check the order, the size, V2's `null` drawing and its
  listed line, and the per-step view and line with step 4 `null`. Each would fail on a wrong view order, the wrong set
  or a missing line.
- **C1(d).** The phone `drawings` read rewrites each path to a run-scoped `view_drawing` URL. `view_drawing` refuses
  another run and serves the ready example. `file()` marks the response `immutable` only when the URL's sha equals the
  current one, so a regenerated example is never cached under an old sha. The old routes are gone from `routes.rs`,
  and the test asserts 404 on both.
- **C2(a)–(c).** In `step_views` (not current) and `read_count` (on entering), the order is: field, then the answer
  for this step (`answered_counts`, set in `answer_count`, kept for the run), then a non-empty stored length. This
  matches 10I §Corrections 4 as amended. Each test isolates its own cause:
  - C2(a): no field, no answer;
  - C2(b): answer 2 against a stored list of 1;
  - C2(c): field 3 against a stored list of 2.
- **C3.** `measured = has_value(view)`, the same predicate `empty_count` uses. It is asserted on the run, the emitted
  `MeasuringChanged`, the phone GET and the phone socket.
- **C4(a)–(c).** The adapter emits `Connected` instead of `SyncRequested` unless `request_memory`. C4(b) writes width
  121 from a press 500 ms after subscribing, which a sync window would have turned into a stored reading. `manual`
  still emits `sync` (`mt5_c5a`).
- **Assumptions.** None contradicts the intention:
  - a separate read;
  - the original PNG for the phone (no smaller copy);
  - `StepDrawing.view_name` kept until MTC2/MTC3;
  - the answer map kept in memory and not serialised.
- **Hard constraints.**
  - H3: no pixel work. Only IHDR bytes are read.
  - H7: the core types name no device or platform.
  - H8: the Tauri command and the phone handlers are thin over one `AppHandles` read.
  - There is no secret and no live service.

## Findings

### B1-1 · A list step being asked its count reports `measured = true` (route: production)
- **What is wrong.** In `MeasuringService::step_views` (`crates/core/src/services/measuring.rs` ~246–249), the current
  step's count is `run.current_count.or_else(|| (phase == AskingCount).then_some(list.len()))`. Since MTC1,
  `asking_count` happens only when there is no field count, no answer and an empty stored list. That makes the count
  `Some(0)`, so `has_value` returns true (0 entries ≥ 0).
- **Effect.** The step being asked is marked measured, and `empty_count` leaves it out. The Mac shows
  `total − empty_count` "of" `total` measured.
- **Reviewer probe.** A temporary test on the `table()` fixture with nothing stored, reverted afterwards with the
  file checksum identical:
  - `continue_to_dimensions`, then `choose(3)` → `AskingCount`, `count Some(0)`, `measured true`, `empty_count 3`
    (of 4 available, nothing measured).
  - Leaving the step → `count None`, `measured false`, `empty_count 4`.
- **Authority.** Book 10I §Corrections 4 ("so '6 of 7' always shows which one is missing"). MC-MT7: a list step with
  an unknown count counts as without a value. Plan Goal 2 (the total and Done's note use the count rule; the step asks
  only when none of the three exists) and Goal 3. The outcome is observable on the Mac event and the phone snapshot
  and socket.
- **Correction.** While the step is in `asking_count`, its count is unknown (`None`): drop the `list.len()` fallback.
  The step then reports `measured = false` and counts in `empty_count`. `CountQuestion` and `PhoneCard` already fall
  back to the stored length, or no prefill, when `count` is `None`. Add the asking state to a C2/C3 test: while asked,
  `measured == false` and `empty_count` includes it.
- **Files the fix may touch.**
  - `crates/core/src/services/measuring.rs`
  - `crates/testkit/tests/suite/tape/mtc1_corrections.rs`
  - optionally `docs/guide/02_architecture.md` (note N1)

## Notes written to backlog
`docs/implementation/backlog_tape/MTC1_corrections_backend.md`, with a pointer line in `docs/implementation/backlog.md`:
- **N1:** the guide states the old count order.
- **N2:** C1(a) is tested through `AppHandles`, not the Mac command; the DTO transcode was checked by reading. → MTC2.
- **N3:** one missing or damaged example PNG fails the whole drawings read. → MTC2 or a tidy-up.
- **N4:** `measured` is false for unavailable steps. → MTC2/MTC3.

## Lessons for the plans
- Count and mark rows should list the step's states: not current, current and ready, current and asking. C3's fixture
  put the empty step out of the asking state, so the row could not observe B1-1.

## Write perimeter (this session)
- `docs/implementation/handoffs/reviewer/handoff_MTC1_corrections_backend_review_r1.md` (this file)
- `docs/implementation/plans/MTC1_corrections_backend.md`: the Tracker line and the Review log entry
- `docs/implementation/backlog_tape/MTC1_corrections_backend.md` (new)
- `docs/implementation/backlog.md`: one appended line
- **Probe.** `crates/testkit/tests/suite/tape/mtc1_corrections.rs` was touched temporarily for one scratch test, then
  restored with `git checkout`. Its sha1 `13e771d5…` was identical before and after. No production file was touched,
  and there was no database or state side effect.

Nothing was committed (the runner commits).
