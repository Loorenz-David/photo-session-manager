---
plan: SC6_cleaning_rules_and_check
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---

# SC6 review r1: cleaning rules and Check clean-up

Gate: the Tracker line read `IMPLEMENTED`; checkpoint `31866f2f134a8198d7edafb3bab4176ec0ef0d34` is in `git log`. Passed.

## Verified correct
**Perimeter.** `git show --stat 31866f2f` lists 35 paths. They equal the handoff's declared files changed (production,
tests, guide, plan Tracker/Review log). `services/review.rs` and `bridge.ts` are unchanged, as declared. The added
paths (`template_placement.rs`, `integrations/{develop,studio}/mod.rs`, `ports/{store,studio}.rs`,
`infra/sqlite/{store,develop}.rs`, `domain/{develop,publish}.rs`) are the ones Amendment L1 allows. There are no extra
or missing paths.

**Checks (run once, in order, one cargo command at a time):**
| Command | Result |
|---|---|
| `cargo test -p psm-testkit --test suite -- native::sc6_rules:: native::sc2_registration:: cr32_query_plans:: p01_storage_identity::` | 73 passed |
| `cargo test -p psm-core --lib` (C1, C6, C6(g) units) | 439 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `npm run typecheck` | ok |
| `npx vitest run src/lib/query/__tests__/cr30_read_guard.test.ts` | 15 passed |
The implementer's full-suite stamp stands. Its 77 failures in one run were the camera-process load flake already in
the backlog; each module passed when run on its own.

**Rows, production code then test:**
- **C1:** `applies_to` = native ∧ main/unreviewed ∧ enabled, with each part gated by the preset. There are 32
  enumerated unit rows, and in each one `set_extension = ¬rollers` (L15).
- **C2(a)–(e), (i):** Every resolve reads `applies_to` (`effective_cleanup_in`; pinned photos go through `rekey_pinned`),
  so reclassification moves the render key. The arrival queues the photo's job after `place_arrival`, and only for an
  applicable photo. One seam, `History::record_held` / `HistoryService::reverse` → `classification_changed`, covers the
  classify writers and undo/redo. The tests compare byte for byte against the L17 reference (the spec with `"off"`):
  preview, output and the stored render key. C2(b) also checks the decision file's bytes and mtime and the analysis
  call count.
- **C2(f)–(h):** The trace lines are captured with the thread-scoped subscriber. The tests check `cause=arrival`, an
  accepted candidate, `status=applied`, that no paths appear, `why=condition` with no `done`, and a rejected candidate
  with `why=location`.
- **C3(a), C3(b), C4(a):** Registration and decisions read the stamped set (`set_of`). `queue_following` selects the
  stamped set's rows with `pinned = 0`, plus rows that have no set while that set is active. The evening switch queues
  only rows without an override. The tests include the L4 `look_pinned` photo and a published photo, and the published
  photo's output name and bytes do not change.
- **C5(a)–(d):** In `skip_reason`, only a person's cause (`manual`, `reclassified`) reaches a pinned row. `decide_photo`
  keeps a pinned row's `wide_plate_id` and `pinned_evening`. `cleanup_commit_in` commits as a person's action and moves
  `retouch_gen` and `change_seq` in the action's own transaction. Where clean-up does not apply, the action is stored as
  one step and nothing moves (L24). The C5(b) test checks the `-r1` replacement of exactly that photo, and after undo
  `retouch_gen` = published + 2 and the `-r2` upload equals the first upload's bytes. The C5(d) test checks that the
  pinned plate and evening are kept, the new band no longer finds the violet rollers, and the mark is found.
- **C6, C6(g), C6(h), C6(i):** `status_of` has a unit row per enumerated case, including `mask_untrusted`.
  `similar_colour` follows L12 (circular means, ≥ 0.2, ≤ 15°, near = 1 % of the long edge, dilated by Chebyshev
  distance). Its four unit cases and the job case record `similar_colour`. The job tests record `no_method` and
  `set_region_unknown` alone and together, never `camera_moved`. The untrusted close-up gets `surround@1`, no shift,
  and [mask_untrusted].
- **C7(a):** `cleanup_check` lists the frozen main and condition photos that clean-up applies to with status `check`,
  in stored order. `publish_summary` appends the line last. The test checks the preview item, that the line comes
  last, that `confirm` succeeds, the frozen `confirmed_summary`, and each upload's SHA against its current output. The
  reasons are injected by SQL onto a row a job really decided. The boundary under test is the publish, so this is
  acceptable.
- **C8(a), C8(b):** `pinned_derived` now excludes every row's current decision key (L10). Plates are never candidates
  (L11). Before SC6 the decision files were not protected, so the test can fail. `cleanup_p95_ms` comes from the
  `studio_cleanup` measures, and the job records a measure only when a decision ran (L21).

**Hard constraints.** H1: publishing is still behind its confirmation. H2: no RAW is written. H4: the `ensure` step is
idempotent and the job is durable, de-duplicated against a waiting row. H7: grep finds no `objc2_core_image`,
`objc2_vision`, `CIRAW` or `VNGenerate` in the diff, and no platform terms in core. H8: `cleanup_set_enabled` is a thin
command over `StudioService::set_enabled`, and the Mac's commands use `service_of_app` (which has the develop
service). H3, H5, H6: untouched.

**Assumptions.** None contradicts the book. Assumption 1 (`none_found` → render key `"off"`) is a reading of MC-ND10
§1's "effective" clean-up. SC4's PC-3 says such a decision renders byte-identical to off, so no observable output
differs. The narrative tells the owner about it and about the others in plain words.

## Findings
None blocking.

## Notes written to backlog
Under "SC6 review r1" in `docs/implementation/backlog.md`:
1. The Tauri publish DTO and `ReadinessDto` do not carry `cleanup_check` / `cleanup_p95_ms` yet (SC8–SC10).
2. C2(b)'s test drives `ReviewService::classify`, not `template_placement::classify`. Both reach the one seam.
3. Creating a roller kind (not only saving one) queues every following photo of the set.

## Write perimeter (this session)
- `docs/implementation/plans/SC6_cleaning_rules_and_check.md`: the Tracker line and a Review log entry.
- `docs/implementation/backlog.md`: three notes appended.
- `docs/implementation/narratives/SC6_cleaning_rules_and_check.md`: new.
- This handoff.

No production code was edited and no probes were applied. No commits were made.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
