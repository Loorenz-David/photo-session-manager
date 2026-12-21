---
plan: SC6_cleaning_rules_and_check
role: implement
round: 1
state: DONE
date: 2026-12-21
actor: claude-opus (pipeline-implementer; the prompt names actor codex)
---

# SC6 implement r1: cleaning rules and Check clean-up

Gate: intention RATIFIED; SC5's Tracker read APPROVED; SC6 read NOT_STARTED. Passed.

## What was built (product terms first)
- **Clean-up now runs by itself.** Every native photo that arrives as Main or Unreviewed gets its clean-up job. A
  photo placed as Condition gets none, and its preview and output are the plain native rendering. When a photo moves
  to Condition (or Deleted), its clean-up stops: the render key reads `"off"` and the preview re-renders. When it moves
  back, it is cleaned again from the saved decisions, with no new analysis. Undo and redo do the same.
- **Each photo keeps the set it was shot in.** The photo's `photo_cleanup` row is written in the arrival's
  transaction and stamped with the active set. Registration and decisions read that set, even after another set
  becomes active. A copy takes the original's inputs but not its pins. A photo that becomes native later gets a row.
- **Studio changes reach following photos only.** Saving a roller kind, the method order, the outline, the reference
  white or a new wide plate queues a new decision for the set's following photos (`photo_cleanup.pinned = 0`). The
  Even background switch queues only photos without their own override.
- **Published photos are pinned.** At publish confirmation the photo's decision key, decision file, plate ids and
  evening are pinned with its recipe. No automatic change reaches them. A person's own action on a pinned photo
  re-decides it on its pinned plate and pinned evening, with the current roller kinds (L8).
- **A person's clean-up action is a retouch.** Clean-up on or off (new command `cleanup_set_enabled`), Mark roller,
  unmark and the photo's evening override are each one undo step (`StepKind::Cleanup`). Each one dirties the session
  and moves `retouch_gen` and `change_seq` in the action's own transaction, so the next publish replaces exactly that
  photo. Automatic re-cleaning never counts as a retouch. Where clean-up does not apply, the action is stored as one
  step and no counter moves (L24).
- **Check clean-up.** The status follows `status_of` (any reason → check; something done → applied; else
  none_found). The reasons recorded are `similar_colour` (new: a roller next to a piece part of its colour),
  `outside_zone`, `no_method`, `set_region_unknown` and `mask_untrusted`; `camera_moved` is never recorded. Publishing
  is never blocked. The preview lists the Check photos (`cleanup_check`: id, RAW file name, reasons). The
  confirmation text ends with "Check clean-up: <file> (<reason>; <reason>)", and that line is frozen with the run.
- **Storage and timing.** The storage budget never clears the decision file of a pinned photo or of any photo's
  current key. Plates are never candidates. Each job that ran a decision records a `studio_cleanup` measure, and
  Readiness reports `cleanup_p95_ms` (not part of `ready`).
- **Trace lines** (`psm::studio`): `cleanup.started`, `cleanup.skipped why=`, up to 20 `cleanup.candidate`
  (`cleanup.candidates_truncated` after that), `cleanup.method`, `cleanup.done`, and the warnings
  `cleanup.audit_failed` and `cleanup.failed`. The lines carry ids and numbers only, no paths.

## Tests → criterion rows
| Row | Test(s) |
|---|---|
| SC6·C1 | `studio_cleanup::tests::sc6_c1_*` (32 unit tests, one per row; `set_extension` is the opposite of `rollers` per L15) |
| C2(a) | `native::sc6_rules::sc6_c2a_a_main_shot_is_cleaned_a_condition_shot_is_not` |
| C2(b) | `sc6_c2b_condition_and_back_reuses_the_cached_decisions` |
| C2(c) | `sc6_c2c_a_condition_arrival_reclassified_to_main_is_cleaned` |
| C2(d) (+ L7 look_pinned by hand) | `sc6_c2d_switching_clean_up_off_renders_the_10k_bytes` |
| C2(e) | `sc6_c2e_an_unreviewed_photo_is_published_cleaned` |
| C2(f) / (g) / (h) (C-LOG) | `sc6_c2f_an_arrival_is_traced_in_the_log`, `sc6_c2g_a_condition_photo_is_logged_as_skipped`, `sc6_c2h_a_rejected_candidate_is_logged_with_its_reason` |
| C2(i) | `sc6_c2i_undo_of_a_classify_to_condition_restores_the_cleaned_key` |
| C3(a) | `sc6_c3a_the_stamped_set_stays_when_the_active_set_changes` |
| C3(b) (+ L4 look_pinned photo) | `sc6_c3b_a_new_plate_reaches_following_photos_only` |
| C4(a) | `sc6_c4a_the_evening_switch_reaches_following_photos_without_override` |
| C5(a) (L9) | `sc6_c5a_studio_changes_never_reach_a_pinned_photo` |
| C5(b) (L7) | `sc6_c5b_a_mark_on_a_published_photo_is_a_retouch` |
| C5(c) | `sc6_c5c_an_automatic_reclean_is_never_a_retouch` |
| C5(d) (L8) | `sc6_c5d_a_person_redecides_a_pinned_photo_on_its_pinned_plate` |
| C6 (+ L13 row) | `studio_cleanup::tests::sc6_c6_*` (7 unit tests) |
| C6(g) | `studio_cleanup::tests::sc6_c6g_*` (4 unit cases) + `sc6_c6g_the_job_records_similar_colour` |
| C6(h) | `sc6_c6h_each_first_build_reason_is_recorded_alone_and_together` |
| C6(i) | `sc6_c6i_an_untrusted_mask_is_check_clean_up` |
| C7(a) | `sc6_c7a_the_publish_names_the_check_photo_and_never_blocks` |
| C8(a) (L10, L11) | `sc6_c8a_plates_and_pinned_decision_files_are_never_cleared` |
| C8(b) (L21) | `sc6_c8b_readiness_reports_the_clean_up_p95` |

## Assumptions
1. **`none_found` reads as `"off"` in the render key** (`PhotoCleanup::effective`; MC-ND10 §1 says "the *effective*
   clean-up result hash"). Decisions that found nothing render byte-identical to clean-up off (SC4 PC-3). Without this,
   every native arrival would re-key and render twice, and every NE test expecting the `"off"` key would change. **The
   owner or reviewer may read MC-ND10 more literally**; if so, this is a one-line change, and NE expectations move.
2. Studio changes are detected **when they are saved**, not by a sweep (delegated choice).
3. Renaming a set queues nothing (L25 is a note only; the backlog already records it).
4. Candidate log: `hue_share` and `shape` are the merged candidate's confidence when that finder found it, else `-`.
   `height_px` is the box height at analysis size. `why` is `mark`, `mask_untrusted` or `location` when accepted, and
   `location` or `threshold` when rejected. The finder port is unchanged (no version bump).
5. A job whose decision file already exists for the key reuses it, logs `started`/`done` and records no measure (L21).
6. A waiting job takes a person's cause (`manual`, `reclassified`) over an automatic one, so a person's action is never
   absorbed into a job that would skip a pinned photo.
7. `pinned_evening` = the override, else the stamped set's switch (else the active set's, else off).
8. The Tauri publish DTO and `ReadinessDto` are unchanged (out of perimeter). The confirmation text carries the Check
   line; SC8–SC10's screens can add the fields to the DTOs.
9. The reclassification seam (L2) is `History::record_held` and `HistoryService::reverse` calling
   `DevelopHook::classification_changed` after the commit, for photos whose classification the step changed. An
   arrival's placement returns the photos it reclassified (`place_arrival` → `Vec<i64>`).

## Deviations
- The arrival-time `studio_cleanup` job was removed from `queue_native_develop` (`infra/sqlite/develop.rs`). It is now
  queued after the placement (L3) or by the copy with its cause (L19).
- Outside the file list (needed by the amendments): `services/template_placement.rs` (L1 lists it),
  `integrations/develop/mod.rs` and `integrations/studio/mod.rs` (L1), `infra/sqlite/{store.rs,develop.rs}` (L1),
  `domain/{develop.rs,publish.rs}` (L1).
- Test fixtures outside SC6's own file: SC2·C7(a) now also sets `photo_cleanup.pinned = 1` on its pinned photo, since
  L4 redefines "following". P01's schema list gained `pinned` and `pinned_evening`. CR32's allowed list gained the
  storage read of every current decision key (Housekeeping; it runs only when the budget lists derived candidates).
- `bridge.ts` was not changed: `develop_changed`, which the action emits, already invalidates `cleanup(photo_id)`.
- C7(a): the check photo's two reasons are written by SQL onto a row a real job decided. The boundary under test is
  the publish, and a single scene giving both reasons would make the two clean photos unregistrable too.
- `review.rs` did not need a change: its classify/move/transfer steps reach the History seam.

## Files changed (write perimeter)
Production: `crates/core/src/{domain/develop.rs, domain/publish.rs, domain/studio.rs, mechanisms/publish.rs,
mechanisms/studio_cleanup.rs, ports/store.rs, ports/studio.rs, services/arrival.rs, services/develop.rs,
services/history.rs, services/publish.rs, services/readiness.rs, services/storage.rs, services/studio.rs,
services/template_placement.rs}`, `crates/infra/src/sqlite/{develop.rs, ensure.rs, store.rs, studio.rs}`,
`crates/integrations/src/{develop/jobs.rs, develop/mod.rs, studio/mod.rs}`,
`apps/desktop/src-tauri/src/{commands/studio.rs, lib.rs}`, `apps/desktop/src/services/{bindings.ts, studio.ts}`,
`apps/desktop/src/lib/query/readGuard.ts`.
Tests: `crates/testkit/tests/suite/native/{sc6_rules.rs (new), mod.rs, sc2_registration.rs}`,
`crates/testkit/tests/suite/{cr32_query_plans.rs, p01_storage_identity.rs}`; unit tests in `studio_cleanup.rs`.
Docs: `docs/guide/02_architecture.md` (§Studio clean-up: the SC6 paragraph, "Tracing clean-up"),
`docs/guide/04_change_impact.md` (3 rows), `docs/implementation/plans/SC6_cleaning_rules_and_check.md` (Tracker line
and Review log only), this handoff.
Data: `photo_cleanup.pinned`, `pinned_evening` and index `photo_cleanup_following` (idempotent `ensure` step).
No mutation probes; no archgraph.

## Checkpoint SHA
`31866f2f134a8198d7edafb3bab4176ec0ef0d34`: `CHECKPOINT (not approved): SC6 cleaning rules and Check clean-up`
(explicit paths only; this handoff is written after it and is not in that commit).

## Stamp (the closing gate, run once, in order)
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace --no-fail-fast` | 5 310 passed, 77 failed, all in the camera / isolated-process modules (p45, p46, p48, p49, p50, p51b, p53, p54, p55, p57, p60, p63), plus `ucn_settings_log` (3) and `native::ne4_shadow::ne4_c4a` (1). Re-run alone, one module at a time: every one green (p48 32/32, p50 22/22, p46 25/25, p49 21/21, p45 15/15, p57 8/8, p60 8/8, p53 7/7, p54 6/6, p51b 4/4, p63 4/4, p55 3/3, ucn 3/3, ne4 13/13). This is the load flake the backlog already records (SC2 note 5). |
| `cargo clippy --workspace --all-targets -- -D warnings` | ok |
| `cargo fmt --all -- --check` | ok |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | 371 files, 2 544 tests passed |
Earlier, while working: `native::sc6_rules::` 22/22; `cargo test -p psm-core --lib sc6_` 43/43; `native::sc` (SC1–SC5)
64/64 after the SC2 fixture; `native::ne` 162/162; `cr32_query_plans` 22/22; `p01_storage_identity` 20/20; vitest
`cr30_read_guard` 15/15.

## Manual try-out
1. `cargo test -p psm-testkit --test suite -- native::sc6_rules::`: every line ends `ok` (22 tests, about a minute).
2. In a native session with a roller kind, a photo of a piece on coloured rollers arrives cleaned by itself. Sort it
   to Condition: the rollers come back in the preview. Sort it back: it is clean again at once.
3. Search the log for `psm::studio` and a photo id to see each step of that photo's clean-up.
4. The controls (switch, marks) arrive with SC8–SC9. Until a roller kind exists, nothing is found and nothing changes.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
