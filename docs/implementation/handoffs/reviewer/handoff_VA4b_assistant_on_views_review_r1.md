---
plan: VA4b_assistant_on_views
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-10
actor: opus
---
# Review — VA4b_assistant_on_views, round 1

**Verdict: APPROVED_WITH_NOTES.**
- No finding blocks under B1–B4 (flow.md §5).
- 4 notes are in `docs/implementation/backlog_settings/VA4b_assistant_on_views.md`.

**Gate:**
- The plan's Tracker line read `IMPLEMENTED`.
- The checkpoints `1fe6c0e6` (U1), `a5077750` (U2), `f0f51642` (carried backend) and `3891a335` (close) are in `git log`.
- The tree was clean at `2919dfb5`.

## Verified correct
1. **Perimeter.** `git show --stat` of the four checkpoints equals the handoff's "Files changed" list exactly. There are
   no extra or missing paths. The files outside the units' lists (†) are disclosed as deviation 4.
2. **Checks (the plan's Review mode, run once).**
   - `cd apps/desktop && npx vitest run src/features/settings src/components/settings-kit src/lib/query`: 67 files,
     443 tests passed.
   - `npm run typecheck`: exit 0.
   - The implementer's full-gate stamp at `f0f51642` stands. The close commit changes only the plan and the handoff,
     so the production tree is the stamped one.
3. **C1(a)–(b): asking.**
   - `ViewsPage.draw` adds the draft, then, only when `assistantOn()`, calls `ask` → `viewSetupAsk(id)`.
   - It returns `'clear'`, so the paid turn clears the undo stack (UD.5).
   - An armed line's draft carries `dimension_id` and is asked, not confirmed.
   - Test C1(a) first creates an undo entry, so "UndoButton disabled" is a real observation. It also asserts the exact
     call order, the ids, the rows, the dot and the canvas `data-state`.
   - Deviation 2 (the dot is the kit's `data-dot`) is faithful to the row's intent.
4. **C2(a)–(c): proposal.**
   - `LineCard` renders the proposal sentence and one `PrimaryButton` Accept above VA3b's controls.
   - Accept goes to `viewDraftConfirm` with `line_confirmed` as its inverse.
   - `measure` and `setSide` on a proposal only update the draft. Drawn/Kind/Delete reuse the draft paths.
   - The tests assert the exact texts, the single primary button, `viewDraftConfirm(40)` once, and update-before-confirm
     order with the row still "Proposal to check".
5. **C3(a)–(c): question.**
   - The card shows the question from `questionOf`, one `QuietButton` per choice, and a free field (absent when
     `add_field`).
   - It also shows "Set it by hand instead" and Delete.
   - The tests assert the exact calls `{choice}`, `{text}` and `viewSetupByHand(41)`, and that there is no textbox on
     the offer.
   - The backend's add-field answer runs synchronously in `setup_answer_begin`, so `refreshGuide` after it reads the
     new measurement.
6. **C4(a)–(b).**
   - An `unplaced` draft whose last turn is the assistant's shows `CANT_TELL`.
   - Picking Depth updates, then confirms.
   - A second line is asked while the first stays `question`.
7. **C5(a)–(c): pending.**
   - `pending` = question, proposed, and unplaced-with-turn drafts, `at` = the last turn's time.
   - The test discriminates "newest" (Leg gap at 200 vs Width at 100), and the card stays folded.
   - The pill selects the list row and the canvas line (handles shown).
   - Accepting Width drops the badge to 1.
8. **C6(a)–(c): off.**
   - `off` comes from `reads.viewAssistant()`.
   - The hint, the card text and the button titles match §4.9 exactly for all four reasons.
   - Make and Redraw are disabled.
   - `viewSetupAsk` is not called while off.
9. **C7(a).** Changing the mocked drafts and invalidating `qk.viewDrafts(3, null)` (as the bridge does) shows the
   proposal in the open card with no click.
10. **Review-mode reads.**
    - `--ai*` appears only on proposed and question dots and lines, the "?" badge (`--ai-700`), and the kit's badge
      and pill.
    - `--danger` appears only on unplaced and the pre-existing failure styles.
    - AS.5 holds: the registration hands `pending` to the kit. The card opens only on a selection the owner makes
      (drawing, a row, the pill), never on an answer's arrival.
    - There is no ask while unavailable.
11. **Carried from VA3b (4).**
    - `ShotChoice` is in the kit and exported, and `NewViewDialog` uses it.
    - The C6(a) lines come back.
    - `NOT_MADE` in `useSaveStatus`: a dropped change is neither "Saved" nor "Not saved", tested on Measurements.
    - "↺" has `aria-label="Bring back <name>"`, tested by role and name.
12. **Carried from VA4a (6), read in `ensure.rs`, `setup.rs` and `lib.rs`.**
    - `thinking` → `unplaced` with the plan's reason at ensure.
    - `setup_by_hand` refuses `thinking`.
    - `turn_number` counts proposal and question replies.
    - `asked_line` logs the calls actually sent (`state != not_sent`).
    - C6(b) starts 4 px off the edge.
    - C11(c) asserts at least one event and waits for the event, not for the turn.
    - Each has a test that asserts its outcome.
13. **Assumptions 1–12.** None contradicts 08E (VA-D4, VA-D10, VA-D11, VA-D17) or §4.9.
    - Assumption 4 (Fine placement holds Side only on a proposal) does not contradict VA-D11's "every part of a proposal
      can be changed by hand". A draft stores no distance or number side, so those are not parts of the proposal.
    - All 12 assumptions are written for the owner in the narrative.
14. **H1–H8.**
    - "Add <field>" changes the local guide only; nothing reaches Shopify (H1).
    - Resetting `thinking` at start makes a crash converge (H4).
    - No pixel work and no UI automation were added (H3, H5).
    - The setup logic stays in `psm-research`, and the Tauri commands stay thin (H8).
    - No secrets were added, and the tests use no live service.
15. **Guide (flow §7A).** `02_architecture.md`, `01_product.md` and `05_working.md` (`calls=<0|1>`) are updated for the
    changed areas.

## Findings
None blocking (B1–B4).

## Notes written to backlog
In `docs/implementation/backlog_settings/VA4b_assistant_on_views.md`:
1. **A failed or interrupted turn never shows its `reason`.**
   - After a failed answer-turn, the card says "I can't tell…" and the pill "can't tell what it is", because
     `assistantTurn` treats the owner's `answer` turn as the assistant's.
   - Route: VA5a or VA5b.
2. **A `thinking` line can stay stuck until restart** when the spawned `setup_finish` returns `Err` without an event.
   Route: backend, next touch.
3. **Try-out step 4's order:** fold after drawing. Done in the narrative.
4. **Process:** name the three-command split of `cargo test --workspace` in plans. Route: orchestrator.

**Carry-forward dispositions:**

| Note | Destination |
|---|---|
| 1 | VA5a or VA5b (the next card change) |
| 2 | backend fix at the next touch of `commands/view_setup.rs` (VA5a) |
| 3 | resolved in the narrative |
| 4 | orchestrator, master_plan_settings §3 |

## Lessons for the plans
- A try-out step that folds the Assistant must come after the action that selects (drawing selects and opens the card).
- The plan's Goal says "Not here: a Rust change" while its carried section requires Rust fixes. Word carried backend
  items as an explicit exception in the Goal, and name the Rust closing commands, so the implementer need not record a
  deviation.

## Write perimeter of this review
- `docs/implementation/plans/VA4b_assistant_on_views.md`: the Tracker line and the Review log entry.
- `docs/implementation/backlog_settings/VA4b_assistant_on_views.md` (new).
- `docs/implementation/narratives/VA4b_assistant_on_views.md` (replaced the planning draft).
- This handoff.

No production or test file was edited. There were no probes, and no database or state side effects.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
