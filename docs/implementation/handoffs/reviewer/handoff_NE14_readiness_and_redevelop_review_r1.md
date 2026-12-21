---
plan: NE14_readiness_and_redevelop
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-21
actor: opus
---

# Review NE14_readiness_and_redevelop, round 1

**Gate.** Checkpoint `e4757529` exists. The plan's Tracker line still reads `IMPLEMENTING`, because the implementer's
sandbox could not start Core Image. The orchestrator ran the full gate outside the sandbox (handoff note, commit
`e3617072`), set the state to DONE and asked for this review, with the gate failures it found to be treated as this
phase's findings. I reviewed on that basis and did not stop at the literal tracker word (lesson L1).

**Perimeter.** `git show --stat e4757529` lists 23 paths. They match the handoff's "Files changed" exactly. Against
the plan's list: `integrations/src/lib.rs` and `integrations/src/develop/render.rs` were added. Both are declared,
and both are needed (wiring the App, timing the output render). `integrations/src/develop/jobs.rs` was listed but
not needed. No other paths. No production or test code has changed since the checkpoint (`git diff e4757529 HEAD --
crates apps` is empty).

**Checks run (tree `e4757529`).**
- `cargo test -p psm-testkit --test suite native::ne14_readiness::`: 11/11 ok.
- `cargo test -p psm-testkit --test suite p01_storage_identity::`: **1 failed** (`c1a_open_creates_all_domain_columns`).
- `cargo test -p psm-testkit --test suite cr32_query_plans::`: **8 failed** (c1a, c1c, c2a–c2f).
- Clippy, fmt, typecheck, `npm test` and the four `psm-core` readiness unit tests: the implementer's stamp stands,
  and nothing contradicts it. The Apple engine tests pass outside the sandbox (orchestrator note).

## Verified correct

- **C1(a)** `DevelopService` records `arrival_preview` once, when a photo's first native preview is committed
  (`old_preview.is_none()`), as `now − photos.created_at`. The test steps the clock 1300 ms and gets exactly 1300 and
  exactly one row. A second resolve adds none.
- **C1(b)** Interactive time is measured around the engine call on the lane, only for `LanePurpose::Interactive`.
  Output time covers RAW render through file commit, and a cache hit adds no sample. The test holds the fake engine,
  steps the clock 90 ms and 2100 ms, and checks the exact values and one row of each.
- **C1(c)** A `develop_native` job that is still failing after its 8th attempt ends `failed` (a `hash_pending` wait
  is exempt). It records one `develop_failed` measure and sets a Health item that names the RAW path; that item is
  cleared on a later success. The test checks the job status, one measure, and Health showing `broken.arw`.
- **C2(a), C2(b), C2(d)** `summarise` and `p95` follow PC-9 and the ledger thresholds (≥ 500 files, ≥ 14 days, 0
  failures; ΔE mean ≤ 2.0 and max ≤ 4.0; p95 ≤ 2000, ≤ 150 and ≤ 3000 ms over the newest 200 of each kind, with at
  least 20 each). Nearest rank gives 95 for 1…100. The boundary values are tested on both sides. With no baseline the
  report says "not calibrated yet".
- **C2(c)** The 2000 and 2001 cases are exact: 11 values of 2001 put sorted[189] at 2001. The 19-value case does not
  isolate the floor (finding F4).
- **C3(a)** `announce` compares `ready` and the four pass flags before and after each change and emits one
  `ReadinessChanged`. The test walks ND1, ND2 (through `put_baseline`, which reads the report before its own write),
  ND4 and then the mark. Event counts are exact: +1, +2, +3, +4. `ready` turns true only at the mark. The settings
  file stays byte-identical and the source stays native. The service has no path that writes `development.source`.
- **C4(a)** `redevelop` filters to native rows and runs the existing person's-action transaction with
  `PinEvent::Redevelop`, whose table rows (mechanisms/develop.rs 576–578) set every pin and the engine to current
  and keep the pin state. The test changes `os_build`, the look, the baseline and the session layer, then checks:
  engine has `new-os` on all three photos, look_rev 2, baseline and session rev 1, and `pinned` stays pinned.
- **C4(b)** A pinned photo whose hash changes: `retouch_gen` + 1 and the session's `change_seq` + 1. A following photo
  whose hash is unchanged: no counter moves (unchanged states are skipped before `commit_in`).
- **C4(c)** Capture One rows are dropped before the action. The test checks that the result is empty and the row is
  unchanged.
- **C4(d)** The only develop enqueue site in `services/develop.rs` (line 1704) uses `LanePurpose::Background`. The
  test checks that the visible preview starts first and that the three re-develops run after it.
- **C5(a)** `redevelop_frame` acts only on a native-fingerprint composition whose stored `raw_decoder` differs. A
  default framing is recomputed with `default_rect` and set to `ok`; a user framing becomes `needs_review`
  (`geometry`). Both get the new decoder. The test checks the exact rect, state, reason and decoder.
- **C5(b)** Nothing reads `raw_decoder` except Re-develop. The test restarts, swaps the decoder and ticks; the
  compositions and develop rows are equal to before (develop rows include the preview paths).
- **C6(a)** Undo of one batch step `Re-develop` restores the hash, engine and pins of both photos (selection path,
  `DevelopBatch`).
- **H1–H8.** No Tauri dependency in core (the commands are thin wrappers over `on_service` and `ReadinessService`). No
  file deletion, no live service, no secrets. The settings file is never written by the report. The bindings were
  regenerated, and the read and action classes are registered in `readGuard.ts`. The guide (`02_architecture.md`)
  was updated for measures, the report and Re-develop.

## Findings

### F1 (B4): `p01_storage_identity::c1a_open_creates_all_domain_columns` is red
- **route:** production
- **What is wrong:** the new table `develop_measures` is missing from the test's expected table and column lists, so
  the storage identity row fails.
- **Authority:** flow.md §5 B4. Master plan native §4.4 (the table is part of the schema).
- **Correction:** add `develop_measures` (`id, kind, ms, at`) to the expected lists. This is a list entry, not a
  schema change.
- **Files:** `crates/testkit/tests/suite/p01_storage_identity.rs`.

### F2 (B4): `cr32_query_plans` is red, with 8 tests failing
- **route:** production
- **What is wrong:** (a) `develop_measures` is classified neither GROWING nor SETTLED (`c1c`). (b) `newest_native_camera`
  plans `SCAN d` on `photo_develop`, then sorts the join by `p.created_at`
  (`SELECT d.raw_info FROM photo_develop d JOIN photos p … ORDER BY p.created_at DESC,p.id DESC LIMIT 1`). This is the
  one finding that turns `c1a` and the `c2*` tests red. The query runs inside `ReadinessService::get`, which `record`
  calls twice for every measure, including every interactive render on the lane thread before the picture is
  delivered. A full scan there grows with the library.
- **Authority:** flow.md §5 B4. CR32 (query plans; every statement explained, allowed or listed).
- **Correction:** classify `develop_measures` as GROWING (it is bounded, but it grows with use). Rewrite
  `newest_native_camera` so the plan is index-backed, for example by walking `photos` newest first through an
  existing index and probing `photo_develop` by `photo_id`. Use an allowed-list entry with a reason only if no
  index-backed form exists.
- **Files:** `crates/infra/src/sqlite/develop.rs`, `crates/testkit/tests/suite/cr32_query_plans.rs` (classification
  only).

### F3 (B1): one shared 5,000-row cap lets interactive renders push failures and arrivals out of M-ND1
- **route:** production
- **What is wrong:** `record_develop_measure` keeps the newest 5,000 rows across all kinds
  (`DELETE … WHERE id NOT IN (SELECT id … ORDER BY id DESC LIMIT 5000)`). Every successful interactive render (each
  slider step in the editor) adds a row. After a few thousand edits, older `develop_failed` and `arrival_preview` rows
  are deleted. M-ND1 then reports `failed = 0` after a real failure, and it undercounts developed files and days
  covered. Either a failed photo is forgotten and the report says "passed", or the count can never reach 500 over
  14 days.
- **Authority:** PC-9 (M-ND1 = "native develops since the first one (count, failures, days covered)"). Book 14
  M-ND1 ("100 % … over two weeks … 0 failures"). The plan's delegated choice says "the newest 5 000 are enough for
  every figure", which is true only per kind.
- **Correction:** apply the cap per kind (newest 5,000 of each `kind`), so every figure keeps its window. Add one
  boundary row to `ne14_readiness.rs`: a failure, then more than 5,000 interactive measures, and the report still
  shows `failed = 1`.
- **Files:** `crates/infra/src/sqlite/develop.rs`, `crates/testkit/tests/suite/native/ne14_readiness.rs`.

### F4 (B2): C2(c)'s "19 values" case cannot fail on a missing sample floor
- **route:** production (test code in the core mechanism's unit module)
- **What is wrong:** in `c2c_p95_threshold_and_sample_floor`, `all.truncate(19)` also deletes every `interactive`
  and `output` measure. Their p95 becomes `None`, so `nd4.passed` is false whether or not the ≥ 20 floor exists.
  Without the floor the test still passes, so the row's outcome "false (too few samples)" is never shown.
- **Authority:** flow.md §5 B2. Plan row NE14·C2(c).
- **Correction:** keep 20 `interactive` and 20 `output` values that pass, and cut only `arrival_preview` to 19 values
  that would pass on their p95 (for example 19 × 1000). Assert false.
- **Files:** `crates/core/src/services/readiness.rs` (`#[cfg(test)]` module only).

## Assumptions (for the owner narrative after approval)
- The newest 5,000 measures are kept. This changes to per kind under F3.
- "Days covered" counts distinct local calendar days, up to today, with at least one first native preview.
- A develop that succeeds on a retry is not a failure. A native develop now gives up after 8 attempts; before this
  phase it retried forever. A photo whose RAW hash is still pending keeps waiting.
- Output time spans the RAW render, framing, encoding and file commit. A cached output adds no sample.

None of these contradicts the intention. F3 is the retention assumption measured against PC-9.

## Notes written to backlog
1. `arrival_preview` is "photo created → first native preview", as the plan says. A photo made native long after it
   arrived ("Develop natively" on an old session, shadow previews turned on for an existing library) records hours or
   days. Such samples drag M-ND4's p95 over 2 s for the next 200 arrivals (plan lesson L2).
2. `ReadinessService::record` runs `get()` twice per measure (all retained measures, the camera query and the
   baseline) synchronously on the lane thread before an interactive picture is delivered. The measured 90 ms excludes
   this cost, so the report cannot see it.
3. Re-develop's framing change (MC-ND13 §7) is written after, and outside, the undo step and its transaction. Undo
   restores the recipe but not the remade or flagged framing.
4. `readiness_changed` fires only when a pass flag or `ready` changes. NE15's card will show stale counts (developed,
   days, p95) while it is open, unless it re-reads.
5. Carried notes that NE14's plan did not take up and that remain open: NE13 note 2 (no derived-files figure in
   Storage), NE12 note 3 / NE6 note 5 (a copy without a `photo_develop` row gets no look), NE10/NE11 (`look_save`
   re-resolves synchronously; a kept `qk.look(id)` queues renders) → NE15/NE18.

## Lessons for the plans
- **L1** The review gate reads the Tracker word, but an orchestrator override (state DONE after an out-of-sandbox
  gate) leaves the Tracker at `IMPLEMENTING`. The orchestrator should also set the Tracker line to IMPLEMENTED when it
  overrides, so the gate stays literal.
- **L2** "Arrival" for M-ND4 should be defined as the first native preview of a photo whose arrival happened while
  native or shadow rendering was already on, or as a capped age. Book 14 means time after capture.
- **L3** A delegated retention choice should say "per kind" whenever several figures share one table.

## Probe declaration
No production or test file was edited. No probes were applied. The only commands were the three `cargo test` runs
listed above (they built only). Files written by this session: this handoff, the plan's Tracker line and Review log
entry, and the `backlog.md` entry.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
