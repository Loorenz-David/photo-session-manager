---
plan: corrections_e25
role: plan
round: 1
date: 2026-12-11
---
# Plan CR41 + CR42: saved lines reach drawings without a restart (defect); confirming the publish approves the drawings (changelog E25)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager`, branch `feature/settings-kit` (the
Settings track VA1–VA5b and CR37–CR40 are approved on it; nothing is being built in this tree). The build runs
unattended after you. Two phases, in this order: **CR41_lines_reach_drawings** (defect, small) then
**CR42_publish_approves_drawings** (E25).

## CR41 — defect: a view's lines saved in Settings reach existing drawings only after a restart
Authority: book `08D_dimension_illustrator.md` §6 rule 5 and GS.7 in the corrections master plan (a line change
redraws the line layer of delivered drawings with no call, approval kept), §20 rule 4 / §23 / §24 (recompose
unpublished without a call), 08E (the Views page saves every change immediately).

What the orchestrator found (verify, do not trust):
- `ResearchService::illustrator_scan` (`crates/research/src/illustrator/trigger.rs` ~164) scans the **noted**
  sessions, the sessions with a quiet timer and, **only on the first turn** (or when the export shape changes), every
  session. `scan_session` then runs `redraw_lines` (GS.7: lines differ from the stored snapshot → recompose, no call),
  `redraw_values` and `redraw_shape` (layout version / shape).
- Sessions are noted only from session events (`ResearchObserver::emit` in `crates/integrations/src/lib.rs` ~2093:
  PhotoAdded, PhotoChanged, SessionChanged, HistoryChanged, ResearchChanged) and `illustrator_noted`
  (`api_impl.rs` ~572, `runs.rs` ~288). **No Settings save of a view's lines (Original or a set's view, a line's side,
  row, rule, placement, Beside, Not drawn, adding/removing a line or a view) notes any session.** So after the owner
  fixes a line in Settings, unpublished drawings keep the old lines until the app restarts or that session changes.
  CR40's narrative ("Set Width's side to Top … unpublished drawings are redrawn") is only true after a restart.
- Settings saves live in `crates/research/src/illustrator/setup.rs` and the dimension-guide store code (find every
  command that changes a view's effective lines; the Tauri commands under `apps/desktop/src-tauri/src/commands/`).

The fix to plan: after any save that can change a view's effective lines, every session whose effective guide may use
that view (its item type's sessions; for a set's view, at least the sessions the set applies to) is noted, so the
runner's next turn does what the first-turn scan would do, within seconds, no call. Decide: note by item type (simple,
the scan already skips sessions whose lines did not change) vs exactly the sessions using the view — say why; and
whether a burst of saves (typing a row, dragging) is coalesced (the noted set already de-duplicates; the scan itself
must stay cheap for sessions whose lines did not change). Same outcome as the start-up scan, nothing more: published
sessions keep what `redraw_lines` / `redraw_shape` already do for them today (do not change that behaviour). Tests at
the boundary: save a line change in Settings with a fake clock and fake runner turn → an unpublished session's
drawing is recomposed with the new lines, approval kept, no provider call; an unrelated item type's session is not
recomposed; a published session behaves exactly as at start-up today. Aim 1 unit.

## CR42 — E25: confirming the publish approves the drawings
Authority: book `08D_dimension_illustrator.md` **§25 rules 1–5** (RATIFIED with the owner's decision 2026-12-11, E25
in `16_changelog.md`), which amends **HD2** and **M-DI2** (a needs-check drawing no longer waits for the
photographer's own Approve: confirming the publish is that approval). Read with §6, §7.1 (card states, Approve /
Unapprove), §10 (publishing: what is sent, "n drawings not checked, not sent"), 07/07A (the publish confirmation and
resumable steps, H4), 10H (details-only publish).

The owner's words: "i can approve it manually (as today) or if i forget, it will be approved when i approve the ai
publisher step". Asked: the step is the **Publish window** (not the writer's Accept); drawings the check flagged
(needs check) are **approved too**.

What the orchestrator found (verify, do not trust):
- Partition of drawings at publish: `crates/core/src/services/publish.rs` `drawing_partition` (~331) with `sendable`
  / `not_checked`, used at ~871 to fill `drawings_not_checked` (`crates/core/src/domain/publish.rs` ~194;
  DTO `apps/desktop/src-tauri/src/commands/publish.rs` ~54/122).
- Confirm: Tauri `publish_confirm` (`commands/publish.rs` ~179) → the publish service's `confirm`.
- Approve by hand: `crates/research/src/illustrator/api.rs` `approve` (~199), the `approved` column.
- Window: `apps/desktop/src/features/publish/PublishPopover.tsx` (`drawingsLine`, ~20–25, the Check button ~80) and
  its test `__tests__/id4_publish_line.test.tsx`.
- Core must not depend on the research crate: find how publish already reads drawings (`self.drawings` source port,
  `needs_approval()`), and add the approval through a port in the same way (the boundary rule in
  `docs/guide/03_rules_and_principles.md`).

Contract points to decide and name:
- When the approval is written: at confirmation (the owner's action), in the same step that freezes what is sent, so
  a publish that stops and resumes sends them without asking again (§25 rule 5) — the frozen list and the approvals
  must agree; a drawing that changes between the window opening and the confirmation (redraw, out of date) is handled
  how? (decide: approve and send exactly what the confirmation froze; a row no longer to check/needs check is not
  approved.)
- Which rows: to check and needs check with a WebP; never needs points, drawing, waiting, out of date, failed, removed
  (§25 rule 4). With `needs_approval` off the same rows are approved (so the state shown agrees) and sent.
- The window's words before confirming (§25 rule 3): how many are approved by this publish, how many of those the
  check flagged, how many are not ready; the Check button stays. Exact words yours, in the spirit of the book's example.
- Log / history: the approval is recorded as "approved by publishing" (where the app records approvals today), so
  the owner can tell a hand approval from a publish one; Unapprove works on both.
- M-DI2 / HD2 tests that assert "needs check never published without approval" must be updated to the amended rule,
  not deleted: needs check is sent only through an approval (by hand or by the confirmation).
- No provider call; condition photos, damage report, texts unchanged.

Aim 2 units for CR42 (U1 backend: partition + approval at confirm + resume; U2 the window's line and tests).

## Deliver
1. `docs/implementation/master_plan_corrections.md`: a **v27** section, contract first (a new §5 prefix not used yet —
   check it is free — for CR42; CR41 may cite GS.7 / DI5.2 with a short amendment), rows where the master plan lists
   milestones.
2. `docs/implementation/plans/CR41_lines_reach_drawings.md` and `docs/implementation/plans/CR42_publish_approves_drawings.md`
   (the corrections plan format; enumerated criteria rows with boundary tests; `implementer:` the runner default —
   your call, say why) and their planning-draft narratives under `docs/implementation/narratives/`.
3. Append both phase ids, in order, to `docs/implementation/phases_corrections.txt` with comment lines like CR40's.
4. The guide files in the plan's Guide section (`docs/guide/02_architecture.md`, `03_rules_and_principles.md`,
   `04_change_impact.md`) as the flow requires (publish now writes an illustration approval: a new coupling).
5. Your handoff: `docs/implementation/handoffs/reviewer/handoff_corrections_e25_plan_r1.md` with STATE.

Constraints: no live/paid call in tests (fakes only); approving by hand unchanged; needs-points drawings never
approved by publishing; published sessions' drawings not recomposed by CR41 beyond what start-up does today.
