---
plan: NE6_following_and_pinning
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-20
actor: opus
---
# NE6_following_and_pinning: review r1

**Gate.** The plan's Tracker line read IMPLEMENTED, and checkpoint `eb05b7bd` exists in `git log`. Passed.
**Mode.** First review. Process per `docs/process/flow.md`: no mutation probes and no production edits. Authority order: the plan's Amendments v2 (L1–L24) over its text.

## Verified correct
- **Perimeter.** `git show --stat eb05b7bd` lists exactly the 44 paths the handoff declares:
  - 22 production files, including the disclosed `settings.rs` and the compile-only `Presets {` sites;
  - 19 test files (`ne6_pinning.rs`, `native/mod.rs`, `p01_storage_identity.rs` and 16 literal sites);
  - 3 docs.

  HEAD differs from the checkpoint only by the implement handoff and the review prompt.
- **Checks.** Run one cargo command at a time:
  - `cargo test -p psm-testkit --test suite -- native:: t1_templates:: t2_template_placement:: t3_template_hand:: t4_template_retake_shift:: cr8_ p01_ p62_ cr32_ review`: 420/420;
  - `cargo test -p psm-core --lib`: 343/343, including `mc_nd9_next_pin_state_every_cell`, `mc_nd9_reaches_every_state_and_change` and `mc_nd9_counters_for_each_origin`;
  - `cargo clippy --workspace --all-targets -- -D warnings`: clean;
  - `cargo fmt --all -- --check`: exit 0.

  No TypeScript file changed. The implementer's full-suite stamp stands: its red lines were fixed and re-run, or are the known `ucn_settings_log` detached baseline.
- **MC-ND9 §2 (C2).** `mechanisms/develop.rs::next_pin_state` matches the book's table in all 12 cells, including:
  - L11: the look picker sets the look to current in every state;
  - L12: a person's write on a `pinned` photo sets `by_hand = true`.

  `person_state_in` applies the cell. A `Current` pin resolves on the newest revision, `Unchanged` on the stored pin, and the resolve always runs on the current engine. The boundary fixture makes every check able to fail: before the event, the look, baseline and session each have a newer revision and the `os_build` changes. So "current" and "unchanged" differ for every pin the state does not follow, and for the engine. Counters are asserted on a native photo.
- **§3 reach (C3).** `reaches` covers the book's cases:
  - a look revision reaches `following` only;
  - a baseline or session revision reaches `following` and `look_pinned`;
  - an engine change reaches nobody.

  `propagate_one` re-checks `reaches` inside its transaction, and `automatic_state_in` returns `None` for a pinned row with a stored recipe. So a pinned row's `resolved_json` cannot change by propagation. C3(b) asserts it is byte-identical.

  C3(c) compares hashes, keys, counters, `change_seq`, native-lane job rows and preview files across `set_os_build` + `restart_with_startup` + tick. The exclusion of Capture One's `render_master` is justified: it was checked without the identity change.
- **§4 counters (C4).**
  - `commit_in` bumps `adjusted_gen` when the render key changes.
  - It bumps `retouch_gen` and `touch_session` only when a person made the change on a native-sourced row, and only on `photo.session_id`.
  - A Capture One row never moves retouch, `change_seq` or `raw_state` (PC-2).
  - An action that changes nothing records no step (`after == before.state()`).
  - C4(a) runs P62's published flow: the session is clean before the write and dirty after it, with (1, 1, 1). C4(e) leaves the other session's row and `change_seq` untouched.
- **§1 stamping (C1).**
  - `place_arrival` → `stamp_arrival` stamps only the arrived, template-bound photo. It uses the effective template's presets look, so a rule's change wins; otherwise the main look; Condition gets the condition look.
  - Every other new row gets the main look in its creating transaction (`set_new_photo_look`, L6).
  - Reclassification never writes `look_id`.
  - Back to template re-stamps through `pick_look_in` inside its own transaction and step. C1(f) shows one undo restoring look A together with both places.
  - Preset edits keep the stored look (L7) for containers, rule changes and added shots.
- **Confirmation (C5).**
  - `pin_for_confirmation` runs inside `PublishService::confirm`'s transaction for each item's main and condition lists, skipping details-only items.
  - It makes no engine call and pins the stored resolve's revisions (L2).
  - C5(a) uses the real `confirm_as_shown`: following and look-pinned photos become pinned, the look-pinned one keeps look rev 1 while current is 2, and the Deleted photo is untouched.
  - Export never pins (C5(b)).
  - C5(c) compares the bytes with `resolve` over the pinned revisions + the new layer + the current engine, and a later look save leaves the hash.
- **Undo (C6).**
  - `StepKind::Develop` holds the full state before and after.
  - `apply_step_in` restores it with no engine call when the person's fields are as the step left them, and counts the restore as a person's change.
  - C6(a) asserts state, hash, counters, `change_seq` and step counts after undo and after redo. C6(b) asserts look, pins and the pinned state.
- **Copy (C7).** `insert_photo_develop(copy_of)` writes:
  - `following`, or `look_pinned` with the original's `look_rev` when `by_hand`;
  - overrides, look and mark copied;
  - no baseline or session pins, and never `pinned`.

  All four sources of L18 are asserted.
- **Assumptions.** None contradicts the intention:
  - 1 is delegated by L23;
  - 2 is the literal reading of §1;
  - 3 to 5 and 7 are mechanics;
  - 6 is a gap in L2, written to the backlog as note 1.

  All are put in plain words in the narrative.
- **Hard constraints.** H1–H8 hold:
  - the H7 grep over core, infra, integrations and src-tauri is clean;
  - the src-tauri edits are `look: None` and settings wiring only (H8);
  - no RAW is written (H2);
  - the pinning is in the confirmation's transaction and propagation is per photo and re-entrant (H4).

  Naming: no bare `cleanup`.
- **Guide.** `02_architecture.md` §Following and pinning, and `04_change_impact.md` gains three rows.

## Findings
None blocking (B1–B4).

## Notes written to backlog
These six notes were appended to `docs/implementation/backlog.md` under "NE6_following_and_pinning reviewer r1":
1. **Baseline pin NULL at confirmation** for photos never resolved: with shadow previews off, that is nearly all of them. Harmless until baselines exist; carry to NE12/NE18.
2. **Synchronous, unbounded propagation.** `put_baseline` scans every row and makes one `raw_info` read per never-resolved photo. Carry to NE8/NE10/NE18, to be measured on the owner's library.
3. **Undo/redo restores a `following` photo's old recipe exactly**, which is stale until its next resolve. Nothing re-queues one for a native photo. Carry to NE12.
4. **A rule's "no look" places like the main look.** NE11 should not offer them as two different choices.
5. **A copy of a pre-NE4 photo without a develop row gets no look.** Carry to NE12.
6. **`copy_develop` has no row and no test.** Carry to NE8.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 | NE12 / NE18 |
| 2 | NE8 / NE10 / NE18 |
| 3 | NE12 |
| 4 | NE11 |
| 5 | NE12 |
| 6 | NE8 |

## Lessons for the plans
- A confirmation that pins without an engine call needs the camera from somewhere other than the engine. An arrival-time camera cache, or an explicit rule for a NULL baseline pin, belongs in the contract (L2).
- Propagation "synchronously, one photo per transaction" (L2) needs a size bound or a job once a save can reach the whole library.

## Write perimeter
- `docs/implementation/handoffs/reviewer/handoff_NE6_following_and_pinning_review_r1.md` (this file)
- `docs/implementation/narratives/NE6_following_and_pinning.md`
- `docs/implementation/plans/NE6_following_and_pinning.md` (Tracker line, Review log entry)
- `docs/implementation/backlog.md` (one appended entry)

No production or test file was touched. There were no probes and no database side effects; the test runs used temporary `TestApp` directories.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
