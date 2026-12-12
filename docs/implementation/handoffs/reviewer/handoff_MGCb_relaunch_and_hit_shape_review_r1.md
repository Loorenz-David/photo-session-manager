---
plan: MGCb_relaunch_and_hit_shape
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-12
actor: opus
---
# Handoff: MGCb_relaunch_and_hit_shape, review r1

APPROVED_WITH_NOTES. All 25 rows (2 units) hold at their boundaries. Review-mode checks are green, and the live check
was re-run on the clean committed tree (31/31, both MGCb·C5 rows PASS). There are no blocking findings and three notes.
Tracker → APPROVED; narrative written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate.** Tracker IMPLEMENTED; checkpoints `b8291072` (U1), `f204ad1a` (U1 follow-up), `b33203af` (U2), `ebf1e841`
  (close) present.
- **Perimeter.** `git diff --stat b8291072^ ebf1e841` = 33 paths, equal to the handoff's declared list: the plan's
  files, the declared re-derivations, and two disclosed table registries (`cr32_query_plans.rs` `SETTLED`,
  `p01_storage_identity.rs` `c1a`), which only add the new `work_instance` table. `fake_manager.rs` unchanged.
- **Checks (reviewer, once, on `85035f40`, which has the same code as `ebf1e841`).**
  - `cargo test -p psm-testkit --test suite -- manager::` → 236 passed, 0 failed.
  - `cargo test -p psm-desktop --lib work` → 7 passed.
  - `npm run typecheck` → clean.
  - The implementer's full closing stamp stands: suite 2565, desktop lib 158, clippy, fmt, npm 309 files / 2232.
- **C5 (live).** The committed evidence was written at 17:44 on `b8291072` plus uncommitted changes, before U2's
  commit (17:45), so it did not meet the Review mode's "dated after the last commit". Production code did not change
  after `b33203af`. The reviewer ran `tools/manager_local/run.sh live` on the clean tree `85035f40`: **31 passed,
  0 failed**, including `MGCb·C5(a)` (takeOver true, applied, owner the new instance) and `MGCb·C5(b)` (PSMT-01
  booked without Track here). The run started and stopped its own local Manager, dropped `psm_local_manager`, and
  made 79 calls, all to 127.0.0.1.
- **The launch's ownership rule (difficulty: high).**
  - `launch()`'s first statement is `swap_work_instance(instance_id, now)`. An error there logs
    `work.launch previous=unreadable` and counts as no previous.
  - An `Err` read returns before any `set`, so the launch never wakes Manager.
  - The launch `set`'s `takeOver` is `launch_take_over(&state, previous)`, and nothing else can set it. No other
    tracker line changed, so no other `takeOver` cause moved.
  - `launch_take_over` = `current.is_some()` ∧ previous non-empty ∧ previous == `owner_instance_id`. Its unit table
    covers the false side of each condition.
  - `swap_work_instance` runs as one transaction (read, upsert `id=1`, commit, return the old id), and
    `CHECK (id = 1)` keeps it to one row.
- **Rows C1–C4 discriminate.**
  - Each asserts the outcome at the fake's request log, the fake's applied owner and `lastSequence`, or the SQLite row.
  - If the launch always sent false, C2(a) and C3(a) would fail. If it always sent true, or claimed any id it had ever
    recorded, C2(b), C2(d), C2(e) and C4(a)(b) would fail.
  - If the swap came after the read, C2(f) would fail: the row would stay I1. C2(f)'s call list also covers the wake
    host, because `FakeCall` records every host.
  - Assumption 2 (C2(f) asserts "row changed", not "row = I2") therefore still proves the order the row cares about.
- **`shooting` (C8).**
  - Rule: a listed explicit choice wins, else the sole listed photographer, else none.
  - It is applied in `config()`, so every settings read gets it, including the tracker's `cached()`, the outbox and the
    correction. It is also applied in `save_with` after the patch and before `complete`, so it is stored.
  - Rows C8(a)–(e) are asserted at `settings()`, at `save`'s answer and the stored slot, and at the tracker's
    `/workers/wrk-a/activity` route.
  - MGCa's avatar panel offers Nobody only with two or more photographers (`ManagerAvatar.tsx` ~45), so the rule
    leaves no dead option.
- **Hit shape (C6, C7).**
  - No `upholstery` or `swatch` is left in `crates/core`, `crates/integrations` or `apps/desktop/src-tauri`, except
    C7(a)'s test literal and the unrelated Shopify `upholstery` metafield fixtures.
  - The wire no longer reads Manager's field and tolerates it; the fake still sends it.
  - C6(a)(b) assert exact key sets. C6(c) checks the generated bindings. C7(a) checks the IPC enum. C7(b) checks that
    a swatch request gets the same status and body as an unknown kind, that no request reaches the swatch image, and
    that the preview still answers.
- **Declared re-derivations** match the plan:
  - `mg3_c19a` renamed, with its doc naming E36.
  - `mg1_c11b` now expects `"current": "wrk-a"`.
  - The `mg6_search` and `mg6_phone` expectations drop the removed fields.
  - `mg6_c10d` is deleted.
  - The two TS fixtures changed types only.
- **Guide** 02/03/04 are updated as the plan lists (instance line, launch rule, takeOver rule, hit shape, change-impact
  row for `work_instance`).
- **Assumptions 1–7.** None contradicts 09D §4 (E37), §5 (E36), §6.5 (E36) or card MG3-1 (b); they are told to the owner
  in the narrative.
- **H1–H8 hold.** There is no commerce write. No pixel or RAW work is involved. Core names no contract word:
  `work_instance` and `launch_take_over` are generic, and `instance_id` and `owner_instance_id` already existed in
  core. The commands only lost a variant (H8).

## Findings
None blocking (B1–B4: none).

## Notes written to backlog
The three notes are in `docs/implementation/backlog_manager/MGCb_relaunch_and_hit_shape.md`, with one index line in
`docs/implementation/backlog.md`:
1. Stale swatch and upholstery comments remain in `apps/desktop/src/services/work.ts` (~92, ~109) and
   `apps/desktop/src/phone/__tests__/mgca_phone_cards.test.tsx` (~4, ~15; the fixture adds an extra key the phone
   ignores). Route: the next phase that touches them.
2. A launch interrupted between its swap and its `set` (a second crash within seconds) gives up the claim for the
   next launch. That launch fails closed and falls back to Track here; it never takes over wrongly. Route: none unless
   seen in use.
3. Plan lesson: a live row run inside a unit cannot be "dated after the last commit". Put the live run in the closing
   gate, or have the reviewer run it (about a minute). Route: coordinator.

## Lessons for the plans
- See note 3. Also, the review prompt says to put notes in `backlog.md`, while the plan says
  `backlog_manager/<phase>.md`. I followed the track's convention: the file, plus an index line in `backlog.md`.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 stale comments | next phase touching `services/work.ts` / phone cards' tests |
| 2 interrupted launch | none (owner's use; fail closed) |
| 3 live row placement | coordinator, plan template |

## Write perimeter
- `docs/implementation/plans/MGCb_relaunch_and_hit_shape.md`: the tracker line and the Review r1 entry.
- `docs/implementation/backlog_manager/MGCb_relaunch_and_hit_shape.md` (new).
- `docs/implementation/backlog.md`: one appended line.
- `docs/implementation/narratives/MGCb_relaunch_and_hit_shape.md`.
- This handoff.
- `docs/intention/evidence/manager_live_check.md`, rewritten by the reviewer's live run. Only the date, the commit
  (`85035f40`) and the duration changed; the result is still 31/31.

No production file was touched. No mutation probes were run (flow.md §4). Nothing was committed. The local Manager
database `psm_local_manager` was created and dropped by the live run itself.
