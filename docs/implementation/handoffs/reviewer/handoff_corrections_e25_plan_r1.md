---
plan: corrections_e25
role: plan
round: 1
state: DONE
date: 2026-12-11
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan corrections_e25: CR41, saved lines reach drawings without a restart (defect); CR42, confirming the publish approves the drawings (book 08D §25, changelog E25)

**Summary.**
- **Gate.** Passed.
  - The intention header reads RATIFIED (2026-10-24).
  - Book `08D` is RATIFIED, with §25 rules 1–5 and changelog E25 present.
  - CR40 is APPROVED per its Tracker line, so CR41 can depend on it.
  - Branch `feature/settings-kit`, HEAD `f519d706` at planning.
- **Contract first.** `master_plan_corrections.md` gets a **v27** section, written before any criterion row uses it:
  - §5 **LN** (LN1–LN5, Invariant LN): lines reach drawings.
  - §5 **PA** (PA1–PA8, Invariants PA3 and PA): the publish approves.
  - The "v27 notes on other contracts".
  - Prefixes checked free in this master plan. `SN` was taken, so LN is used.
  - Also: the v27 header, §1, §2 and §3 entries; §4.36/§4.37 names; §6 v27 texts; the §7 tracker line; the §8 (v27)
    points.
  - In §10: the CR41 and CR42 rows, the totals, the per-unit list, and the dependency and try-out paragraphs.
- **CR41_lines_reach_drawings** (defect; `difficulty: medium`; `depends_on: [CR40_cut_at_crossings]`):
  - 1 unit, 2 criteria, 10 rows.
  - LN1: after an Ok, each of the 23 Dimensions save commands (through one `guide_save` helper), plus
    `view_draft_confirm` and `view_line_move`, calls the new `IllustratorApi::guide_saved(item_type)`. The 5 read
    commands and refused saves call nothing.
  - LN2–LN4: research keeps a `guide_saved: BTreeSet<String>` in `IllustratorLive`. The next runner turn scans every
    session of those item types, joining on the new index `items_item_type ON items(item_type)`. It logs
    `illustrator.guide_saved item_type="<type>" sessions=<n>`. A burst of saves is handled once per turn.
  - LN5: `scan_session` is unchanged. The outcome is the start-up scan's: unpublished drawings are redrawn with no call
    and keep their approval; published sessions get what a restart gives.
  - The scope is by item type, not by exact sessions: each session's own set decides what changed.
- **CR42_publish_approves_drawings** (E25; `difficulty: high`; `depends_on: [CR41_lines_reach_drawings]`):
  - 2 units, 9 criteria (7/2), 34 rows (28/6).
  - **U1:**
    - PA1: `sendable(state, has_webp)` and `not_ready(state, has_webp)`. `PublishDrawings::needs_approval` is removed.
    - PA2: the preview counts `drawings_sent`, `drawings_approved_now`, `drawings_flagged_now` and
      `drawings_not_ready`. `drawings_not_checked` is retired.
    - PA3: `StoreTx::illustrations_approve_for_publish(&sent, at)` runs inside `confirm`'s transaction, in the same step
      that freezes. Its per-entry condition makes a drawing that changed in that instant neither approved nor sent.
    - PA4: `IllustrationsChanged` plus the log line `publish.drawings_approved session=<id> approved=<n> flagged=<m>`.
    - PA5: a resume reads the frozen list only.
    - PA8: details only and a missing drawings field behave as today.
    - PA7: the window line's words; Check is shown when something is approved now or not ready; the bridge's
      `illustrations_changed` also re-reads the publish preview.
  - **U2:**
    - PA6: `illustrations.approved_by` (`publish` or `hand`), the card's `approved_by_publish`, and the pill "Approved by
      publishing". Unapprove works on both.
  - The core reaches illustrations only through its own ports (`StoreTx`, `PublishDrawings`), never research. No provider
    call is made.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out) for both plans. No `implementer:` key. The
  risk is in Rust: the command layer and the runner turn for CR41; the partition, the confirming transaction and resume
  for CR42. The window part is one line's words, a pill and a bridge key.
- **Projection is off** for both (rule 17). Every observable is this repo's own: tables, logs, frozen lists, the shop
  fake, the IPC fake and the window. No external fact is relied on.
- **Totals**, recounted from the plan files with `grep`: 42 milestones, 130 units, 523 criteria, 1,614 rows. v26 had
  40, 127, 512 and 1,570. Every unit has at most 8 criteria.
- **The prompt's findings were verified in code** (each plan's "What planning found"):
  - `illustrator_scan` scans every session only on its first turn or when the shape changes. No Dimensions save notes a
    session, so a saved line waits for the restart.
  - `redraw_lines` already does the right thing once a session is scanned: it compares `lines_snapshot`, makes no call
    and keeps the approval. A published session recomposes only as at start-up.
  - `drawing_partition` runs before `confirm`'s transaction. The frozen list is written inside it, and upload and update
    read only that list (H4). So the approval belongs in the same transaction, through the `StoreTx` port. `SqliteTx` is
    its only implementation.
  - `set_approved` approves only to check and needs check drawings with a WebP. PA3 applies the same condition.
- **What I did not do.** I changed no code and made no commit. I did not edit the book, `master_plan_illustrator.md`,
  `master_plan_settings.md`, the guide files, another role's files or other phases' tracker rows.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The book's §25 settles the publish behaviour, and the defect has one correct outcome: the start-up scan's. Every
detail left open is recorded in §8 (v27) and stated in the narratives' "Choices made for you". The ones the owner is
most likely to notice:
- **Unapprove does not keep a drawing out.** The next confirmation approves it again (§25 rule 2 reads "Unapprove
  still works", not "Unapprove excludes"). Remove keeps a drawing out.
- **Adding a view, or giving a view a shot, in Settings now draws within seconds.** This is a paid AI drawing, for
  unpublished sessions that already have a photo in that shot. Until now it happened at the next restart, so the cost
  is the same; only the timing changes.
- **"Not ready" counts only drawings that exist and cannot be sent:** drawing, needs points, out of date, failed. A
  never-shot view (waiting) and a removed drawing are not counted.
- **A missing shop drawings field still approves.** The drawings are not sent and the publish says so as today.
- **Not covered:** changing a set's conditions in Shooting templates, and a guide imported while the app runs. Both
  reach drawings at the next start, as today.

## For the orchestrator (not owner decisions)
- **Declared re-derivations in CR42**, each updated and never deleted. The implementer lists each one's old and new
  outcome:
  - `id4_c6a_partition_of_every_state` (core mechanisms) → C1.
  - In `id4_publish.rs`: `id4_c7a`, `id4_c7b`, `id4_c8a`, `id4_c9a`, `id4_c9b`, `id4_c9c`, `id4_c10a`, `id4_c10c`,
    `id4_c11b`, `id4_c12b` and `id4_c12c`. Each one that asserted "a needs-check drawing is never sent without Approve"
    now asserts it is sent **through an approval**, by hand or by the confirmation. This is M-DI2 as amended by §25.
  - `ic2_sets.rs` ~1430 and ~1490: `drawings_not_checked` → `drawings_not_ready`.
  - `id4_publish_line.test.tsx` → C7(a)–(e), and the `drawings_not_checked: 0` fixture in
    `cr30_conversations_labels_publish.test.tsx`.
  - Every `IllustrationCard` literal gains `approved_by_publish`. `IllustratorPublishDrawings` loses `needs_approval`.
- **CR41's test hooks:** `BlockingFinish` (the desktop IPC fake) records `guide_saved`, and every `IllustratorApi` fake
  gains the method.
- **CR32's plan check.** CR41's new turn query uses the new `items_item_type` index, so nothing is added to `ALLOWED`.
  CR42's statements go by primary key or by the `UNIQUE(session_id, view_id)` index.
- **Other documents made stale**, listed in the v27 notes for you to fold:
  - `master_plan_illustrator.md`: DI5.2 and GS.7 (the trigger and the scan a save asks for); PB.1, PB.3 and IS2
    (approval and partition); §4.1 (the new mechanism signatures);
  - book `14_measurement_ledger.md` M-DI2/M-DI5, if mirrored there ("an approval, by hand or by the publish
    confirmation");
  - this master plan's QC3 bridge row (`illustrations_changed` also re-reads the kept `publishPreview`).
- **Guide files.** Each plan's Guide section names the exact `02`/`03`/`04` additions for the implementer to make
  (flow §7A), as in CR40's round. Planning did not edit `docs/guide/`.

## Files written (full write perimeter)
- **New:**
  - `docs/implementation/plans/CR41_lines_reach_drawings.md` (Tracker NOT_STARTED, empty Review log).
  - `docs/implementation/plans/CR42_publish_approves_drawings.md` (Tracker NOT_STARTED, empty Review log).
  - `docs/implementation/narratives/CR41_lines_reach_drawings.md` (planning draft, marked as such).
  - `docs/implementation/narratives/CR42_publish_approves_drawings.md` (planning draft, marked as such).
  - This handoff.
- **Modified:**
  - `docs/implementation/master_plan_corrections.md`:
    - the v27 header entry; the §1, §2 and §3 entries;
    - §4.36 and §4.37;
    - §5 LN and PA, with the v27 notes;
    - §6 v27; the §7 line; the §8 (v27) points;
    - in §10, the CR41 and CR42 rows, the totals, the per-unit list, and the dependency and try-out paragraphs.
  - `docs/implementation/phases_corrections.txt`: two comment lines plus `CR41_lines_reach_drawings` and
    `CR42_publish_approves_drawings`, appended in that order.
- **Not written:** no code, book, guide, STATUS, archgraph or tool state. Nothing is committed. The orchestrator commits
  these files, as with earlier plan rounds.

## Phase map
**CR41_lines_reach_drawings** (default implementer, medium; after CR40)
- **U1** (2 criteria, 10 rows): LN1–LN5.
  - C1 (testkit `cr41_lines_reach_drawings.rs`, rows (a)–(f)):
    - a saved side change redraws the unpublished drawing at the next turn, with no call and the approval kept;
    - only the saved item type's sessions are scanned;
    - a published session ends the same as after `kill_and_restart` (two worlds compared);
    - a set's line reaches its set's sessions;
    - saves between two turns are one scan, with the last save's lines;
    - without `guide_saved`, nothing is scanned (the call is what reaches the drawing).
  - C2 (desktop IPC in `va3a_command_tests`): the 14 Original saves, the 9 set saves, `view_draft_confirm` and
    `view_line_move` call `guide_saved` with the item type. Reads and refused saves call nothing.

**CR42_publish_approves_drawings** (default implementer, high; after CR41)
- **U1** (7 criteria, 28 rows): PA1–PA5, PA7, PA8.
  - C1: the partition of every state.
  - C2: the preview's four counts, with approval on and off, not ready / removed / waiting, and no drawings key.
  - C3: the confirmation approves and freezes in one transaction; a refused confirmation approves nothing; details only.
  - C4: the per-entry condition at the store boundary, in the caller's transaction.
  - C5: resume sends without asking.
  - C6: the shop gets the drawings; Unapprove then publish re-approves; Remove stays out; no call.
  - C7: the window line's words, the Check button, and the bridge re-reading the preview on `illustrations_changed`.
- **U2** (2 criteria, 6 rows): PA6.
  - C8: the card's `approved_by_publish` after a confirmation, after a hand approval, and across a no-call redraw.
  - C9: the "Approved by publishing" pill, "Approved" for a hand approval, and Unapprove on it.
  - Then the guide.
- Fakes only, no live or paid call.
