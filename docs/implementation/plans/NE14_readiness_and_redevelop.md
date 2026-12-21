---
phase: NE14_readiness_and_redevelop
title: Readiness and Re-develop — timings recorded per render, the report of what has passed, Re-develop per session or selection, and the framing rule of a decoder change
difficulty: normal
projection: no
implementer: default
depends_on: [NE13_native_outputs]
---
# NE14 — Readiness and Re-develop (book `10K` ND12, M-ND1…M-ND4, M-ND6; `10M` MC-ND9 §2 (Re-develop), MC-ND11 §2, MC-ND13 §7)

**Tracker:** APPROVED (2026-12-21, opus; re-review r2: F1–F4 resolved, APPROVED_WITH_NOTES)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE13_native_outputs.md` reads APPROVED.)

## Goal
"The app reports when M-ND1…M-ND4 pass" (ND12): every native render's time and every failure is recorded, and a
readiness report sums them (master plan PC-9). And Re-develop: the one action that moves photos to the current engine
on purpose.
**Not here:** the card and buttons (NE15); flipping the setting (the owner does; the report never does); M-ND3's
comparison itself (the owner's judgement: only their mark is stored).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3 (day-1 measurements), §4.3, §4.4, §4.8, **§5 PC-9** ·
book `10K` ND12, §Measurement ledger entries, §Migration "Exit" · book `10M` MC-ND9 §2 (row Re-develop), §4, MC-ND11 §2,
MC-ND13 §7 (row "Re-develop with a different `raw_decoder`"), MC-ND15 §1 (`background`) · book `14` §Native development ·
`crates/core/src/services/develop.rs`, `crates/integrations/src/develop/mod.rs`, `crates/core/src/ports/clock.rs`.

## Files expected to change
`crates/core/src/services/readiness.rs` (new), `crates/core/src/services/mod.rs`, `crates/core/src/services/develop.rs`
(`redevelop`), `crates/core/src/domain/develop.rs` (`Readiness`), `crates/core/src/events.rs` (append
`ReadinessChanged`), `crates/core/src/ports/develop.rs`, `crates/infra/src/sqlite/{ensure.rs, develop.rs}`
(`develop_measures`), `crates/integrations/src/develop/{mod.rs, jobs.rs}` (timing around each render; the batch job),
`apps/desktop/src-tauri/src/commands/develop.rs` (`redevelop`, `readiness_get`, `readiness_mark_look_approved`),
`apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/services/{bindings.ts, develop.ts}`,
`apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts, readGuard.ts}`,
`crates/testkit/tests/suite/native/{mod.rs, ne14_readiness.rs}`, `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`services::readiness::p95(values)` (nearest-rank) and `summarise(measures, baseline, mark, now) -> Readiness`.

## Tasks (in order)
1. `develop_measures` (ensure step). The runtime records, with the app's clock: `arrival_preview` (ms from the photo
   row's creation to its first native preview committed), `interactive` (ms of an interactive render), `output` (ms of
   one output render), `develop_failed` (one row per failed native develop job after its retries). Shadow renders count
   as `arrival_preview` too (they are how M-ND1 fills before the flip).
2. `ReadinessService::get()` per PC-9: M-ND1 `{developed, failed, days_covered, passed}` (passes at ≥ 500 developed
   over ≥ 14 days with 0 failed); M-ND2 `{camera_key, delta_e_mean, delta_e_max, passed}` from the newest baseline of
   the most recent photo's camera (`passed = false`, "not calibrated yet", without one); M-ND3 `{approved, approved_at}`
   = the owner's mark; M-ND4 `{arrival_p95_ms, interactive_p95_ms, output_p95_ms, samples, passed}` over the last 200 of
   each (needs ≥ 20 of each to pass). `ready` = all four passed. The setting is never changed by it.
3. `readiness_mark_look_approved(on)` stores the mark with its time; `ReadinessChanged` on any change of `ready` or of
   a `passed`.
4. `redevelop(session_id | photo_ids)`: for each native photo, MC-ND9 §2's Re-develop row (its service method is
   NE6's), as a person's action (retouch and dirty when the hash or render key changes: §4); renders are queued at
   `background`; one undo step for the action. When the photo's stored `raw_decoder` differs from the current one, its
   framing follows MC-ND13 §7's last row.
5. Guide: readiness; Re-develop.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE14·C1(a) | `TestApp` with a stepped clock: arrival, then the preview commit 1 300 ms later | one native arrival | one `arrival_preview` measure of 1300 | M-ND4, PC-9 |
| NE14·C1(b) | same | an interactive render of 90 ms; an output render of 2 100 ms | measures `interactive` 90 and `output` 2100 | M-ND4, PC-9 |
| NE14·C1(c) | same | the fake engine fails a develop job through all its retries | one `develop_failed` measure; Health names the photo's file | M-ND1, PC-9 |
| NE14·C2(a) | `summarise` (unit) | 499 developed over 14 days, 0 failed; 500 over 13 days; 500 over 14 days with 1 failed; 500 over 14 days, 0 failed | M-ND1 `passed`: false, false, false, true | M-ND1, PC-9 |
| NE14·C2(b) | same | baseline mean 2.0 / max 4.0; mean 2.1 / max 3.0; mean 1.0 / max 4.1; no baseline | M-ND2 `passed`: true, false, false, false | M-ND2, PC-9 |
| NE14·C2(c) | same | 200 `arrival_preview` values with p95 exactly 2000; with p95 2001; 19 values | true; false; false (too few samples) | M-ND4, PC-9 |
| NE14·C2(d) | `p95` | the values 1…100 | 95 | PC-9 |
| NE14·C3(a) | `ReadinessService::get` + events | all four turned to passed one after the other, the mark last | `ready` is false until the mark, then true; one `ReadinessChanged` per change; `development.source` in the settings file is unchanged throughout | 10K ND12, PC-9 |
| NE14·C4(a) | `redevelop` on a session | photos `following`, `look_pinned` (older `look_rev`), `pinned` (older pins), and the engine identity's `os_build` changed since | each row of MC-ND9 §2's Re-develop line: all three now store the current engine; `look_pinned` has `look_rev` = current; `pinned` has all pins = current and stays `pinned` | MC-ND9 §2, MC-ND11 §2 |
| NE14·C4(b) | same | the pinned photo's hash changed by it; a `following` photo whose hash did not change | the first: `retouch_gen` + 1 and its session dirty; the second: no counter moves | MC-ND9 §4, M-ND9 |
| NE14·C4(c) | same | a Capture One-sourced photo in the selection | untouched | MC-ND9 §2 |
| NE14·C4(d) | the lane | a Re-develop of 3 photos while a `visible_preview` request is queued | the visible preview is served first; the three renders ran at `background` | MC-ND15 §1 |
| NE14·C5(a) | `redevelop` after the fake engine's `raw_decoder` changed | a photo with a default-origin framing; one with a user-origin framing | default re-made; `needs_review` (`geometry`) | MC-ND13 §7, M-ND13 |
| NE14·C5(b) | app restart after the fake's `raw_decoder` changed, no Re-develop | the same two photos | nothing changes: compositions, hashes, counters and files as before | MC-ND11 §2, M-ND11 |
| NE14·C6(a) | `History` | Re-develop of a selection, then undo | one step; every photo's pins, engine and counters' effect on the recipe are restored (hash as before) | MC-ND9 §2, 05A MC-30 |

## Delegated choices (decide the smallest option; record under Assumptions)
- How long `develop_measures` rows are kept (the newest 5 000 are enough for every figure).
- "Days covered" = distinct local calendar days with at least one native develop, counted back from today.
- Whether a retried-then-successful develop counts as a failure (no: only a job that ends failed).

## Manual try-out (owner; about 3 minutes; the card comes with NE15)
1. `cargo test -p psm-testkit --test suite -- native::ne14_readiness::` — every line ends `ok`.
2. Use the app for a few native photos; the numbers they produce are shown in the next phase's card.

## Guide files
`docs/guide/02_architecture.md` (§Native development: measures, the readiness report, Re-develop).

## Notes
- M-ND4's "a 9-item publish no slower than today" and M-ND6's burst stay the owner's observations on the work Mac
  (master plan §9); `tools/spikes/native_develop/time_work_mac.sh` remains the quick timing check there.
- M-ND1 counts shadow renders, so two weeks of ordinary Capture One work with shadow previews on already fills it.

## Review log

- 2026-12-21, implement r1 (codex): added durable render timings and terminal failure measures,
  the M-ND1…M-ND4 readiness report and owner mark, a changed-pass event, and a batch Re-develop
  action with the decoder-change framing rule; 11 boundary tests plus four core mechanism tests
  pass. Assumptions: retain the newest 5,000 measures; count distinct local develop days through
  today; count only terminal failures, with eight render attempts before failure (hash-pending
  waits are exempt). `integrations/src/lib.rs` was needed to bind the new service and
  `integrations/src/develop/render.rs` to time the complete output file render; these are
  necessary additions to the plan's expected-file list. The one full `cargo test --workspace`
  stopped at 19 pre-existing Apple engine tests because `+[CIContext contextWithOptions:]`
  returned NULL; this is outside the wrapper's enumerated sandbox exceptions, so the tracker
  stays IMPLEMENTING and the handoff is BLOCKED. Clippy, fmt, typecheck, UI suite and all 15
  NE14 tests passed.

- 2026-12-21, review r1 (opus): **CHANGES_REQUESTED.** Reviewed on the orchestrator's out-of-sandbox gate (Tracker
  still read IMPLEMENTING). Checkpoint `e4757529`: the paths equal the declared files (lib.rs and render.rs were
  added and are justified). `native::ne14_readiness::` passes 11/11. Verified correct: C1(a)–(c), C2(a)/(b)/(d),
  C3(a), C4(a)–(d), C5(a)/(b), C6(a) (detail in the review handoff). Findings: **F1 (B4)** `p01_storage_identity::c1a`
  is red: `develop_measures` is missing from the expected tables (`p01_storage_identity.rs`). **F2 (B4)**
  `cr32_query_plans` has 8 tests red: `develop_measures` is unclassified, and `newest_native_camera` scans
  `photo_develop` (it runs twice per recorded measure); make the query index-backed and classify the table GROWING
  (`sqlite/develop.rs`, `cr32_query_plans.rs`). **F3 (B1)** the 5,000-row cap is shared across kinds, so interactive
  renders push old `develop_failed`/`arrival_preview` rows out and M-ND1 forgets failures (PC-9 "since the first
  one"); cap per kind and add a boundary row (`sqlite/develop.rs`, `ne14_readiness.rs`). **F4 (B2)** C2(c)'s 19-value
  case also drops the interactive/output samples, so it cannot fail without the floor (`readiness.rs` tests).
  Five notes in backlog.md.

- 2026-12-21, fix r2 (opus): F1 `develop_measures` added to the storage identity list. F2 table classified
  GROWING; the per-kind cap delete is index-backed (`develop_measures_kind_at`); `newest_native_camera` now walks
  `photo_develop` by its primary key newest first and stops at the first row with RAW facts (no sort, no join);
  no existing index answers it without a walk, so it and the report's read of every kept measure are listed in
  CR32's ALLOWED with reasons (Report). F3 the 5 000 cap applies per kind (newest by `at, id`); new boundary row
  `c1c_a_failure_stays_counted_after_more_than_5000_interactive_renders`. F4 the floor case keeps 20 passing
  interactive/output values and shows 20 arrivals pass, 19 fail. Gate: psm-core, psm-infra, `native::`, p01, cr32,
  clippy, fmt, typecheck green.

- 2026-12-21, review r2 (opus): **APPROVED_WITH_NOTES.** Checkpoint `44e42c21`: the five finding files, plus two
  declared divergences (two CR32 ALLOWED entries, one guide phrase), plus the Tracker and log. Re-run on the fixed
  tree: `native::ne14_readiness::` 12/12, `p01_storage_identity::` 20/20, `cr32_query_plans::` 22/22, psm-core 354,
  psm-infra 21, clippy, fmt and typecheck clean. F1 resolved (list entry only). F2 resolved: GROWING; the cap delete
  is index-backed; `newest_native_camera` walks the `photo_develop` primary key and stops at the first row with RAW
  facts. Both ALLOWED entries are sound Report reads (no index holds `raw_info`; the totals read is bounded by the
  per-kind cap). F3 resolved: per-kind cap; the new row bites under the old shared cap (the failure is the oldest of
  5,002 rows). F4 resolved: 20 arrivals pass and 19 fail with every p95 passing, so only the floor can fail the
  second assert. No blocking items, so no triage. One note in backlog.md.
