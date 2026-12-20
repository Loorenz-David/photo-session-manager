---
plan: NE2_engine_ports_and_lane
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-20
actor: opus
---
# NE2 — engine ports and the lane: review r1

**Summary.** APPROVED_WITH_NOTES. The perimeter matches the 20 declared files. All 19 criterion rows are implemented
and each test bites. H1–H8 hold, and every check the plan's review mode names is green. There are no blocking findings
and six backlog notes. One full-suite test (`p01_storage_identity::c1a`) has been red since NE1. NE2 did not cause it,
and its fix lies outside this perimeter, so it is routed to the orchestrator.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Gate:** the Tracker read IMPLEMENTED, and checkpoint `8fa783c4` exists.
- **Perimeter:** `git show --stat 8fa783c4` lists exactly the handoff's 20 files: the plan's Files list plus L12's
  `crates/infra/src/sqlite/develop.rs`. Nothing is extra and nothing is missing.
- **Checks** (HEAD `58cd9cfa`; production tree identical to `8fa783c4`):
  - `cargo test -p psm-testkit --test suite -- native:: cr32_query_plans:: p01_storage_identity::`: 84 passed,
    1 failed (`p01…c1a`, see below).
  - clippy `-D warnings`: clean. fmt `--check`: clean.
  - `cargo test -p psm-core --lib`: 340 passed.
  - `npm run typecheck`: clean. `vitest src/features/health`: 4 passed.
  - The implementer's full-suite stamp stands.
- **`p01_storage_identity::c1a`:** the assertion diff is exactly NE1's four tables (`looks`, `look_revisions`,
  `camera_baselines`, `session_develop`). NE2 adds no table or ensure step, so the failure is NE1's debt.
- **Rows** (production code read first, then its test):
  - **C1(a), C1(b), C1(c):** `take_next` orders by `(rank, display_index | seq, seq)`. The tests assert exact served
    lists. The C1(c) photo ids 7, 5, 9 defeat an id-sorted queue, and C1(b) fails under FIFO.
  - **C2(a), C2(b):** latest-wins drops only queued non-durable entries of the same `(photo, purpose)`. The tests check
    exact served and completion lists.
  - **C2(c):** `is_current` is checked after the render. The test holds k1 in flight on the real lane thread; k1's
    completion is never called and k2 is delivered.
  - **C3(a):** the job spec is read from the source hook at the start of the step, not at claim. The test changes
    state after the claim and sees served [1, 2], both rows `done`.
  - **C3(b):** an unclaimed row survives the kill and is served once. Claimed but unserved rows are covered by the
    existing `requeue_running_jobs` at each start.
  - **C4(a):** the lane holds `serving` through the completion. The test proves the second `develop` waits for the
    first completion.
  - **C4(b):** estimate = px × 36 (2.17 GB), and both `admits` checks match L9.
  - **C5(a), C5(b):** `engine_requests` uses the spec alone (no photo id). Requests go through the runtime on the FIFO
    output lane. If the clean-up ref were lost, recorded pair 0 would equal pair 2.
  - **C6(a), C6(b), C7(a):** exact.
  - **C7(b), C7(c):** the identity check runs at `bind` and `set_engine`, and NoEngine keeps the stored build, so the
    restart order NoEngine → fakes compares correctly. The tests check the exact sentence, that no job row or engine
    call is added, and that no entry appears on first start or with the same build. I also read the L6 carry across a
    settings rebuild in `lib.rs`.
  - **C8(a):** `start_lane` spawns the thread and returns; warm-up runs before the first step.
  - **C8(b):** the request fails with `engine_unavailable` and Health `engine` is set. Binding the fakes clears the
    entry, and the next request is served.
- **Assumptions 1–12:** checked against 10M MC-ND15 §1–§5 and MC-ND11 §1–§2. None contradicts the book (no B1). They
  are reported to the owner in the narrative.
- **H1–H8:** no external write (H1). No RAW is touched; fake scenes live in temp dirs (H2). Pixels go only through the
  ports (H3). Rows are durable and requeued at start (H4). The H7 grep over core, infra, integrations and src-tauri
  finds nothing. No Tauri in the runtime (H8). No secrets and no live services.

## Findings
None blocking (no B1–B4 attributable to this phase).

**For the orchestrator (not a finding against NE2):** `p01_storage_identity::c1a_open_creates_all_domain_columns`
keeps `cargo test --workspace` red on this branch until its expected set gains NE1's four tables. It is a one-line edit
in `crates/testkit/tests/suite/p01_storage_identity.rs`. Authorise it as a small fix, or put the file into NE3's
perimeter. No owner decision is needed.

## Notes written to backlog
All six are in `docs/implementation/backlog.md`, in the NE2 entry:
1. `p01…c1a` has been red since NE1 (routed to the orchestrator above).
2. `testkit/src/lib.rs` gained its modules in alphabetical order instead of appended at the end (master plan native §3
   registry rule).
3. `LaneQueue.current` is never pruned. NE4 should replace it with `photo_develop.render_key` (L3) or prune it.
4. `render_now` called from inside a completion while no lane thread runs deadlocks on the non-reentrant `serving`
   lock. NE4 and later phases must not call it from a sink.
5. Guide placement: NE1's note 3 is still unfixed, and the NE2 paragraph extends that section.
6. `TestApp::tick`'s count omits lane work.

**Lessons for the plans:** the master plan says reviewer notes go to `backlog_native/<phase>.md`, but the review
prompt and NE1's practice put them in `backlog.md`. I followed the prompt; pick one. NE1's review ran no full suite and
missed `p01…c1a`. A plan that adds tables should name `p01_storage_identity` in its Files list and its test run.

**Mutation probes:** none (flow §4). Files this review wrote:
- the NE2 plan (Tracker line and Review log)
- `docs/implementation/backlog.md`
- `docs/implementation/narratives/NE2_engine_ports_and_lane.md`
- this handoff

No production code was touched.
