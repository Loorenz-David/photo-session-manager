---
plan: corrections
role: plan
round: 1
state: DONE
date: 2026-11-28
actor: opus (pipeline-planner)
---
# Handoff — planning of the corrections of 28 November (changelog A35)

Plan set written for A35 (1)–(9): one master plan (`master_plan_corrections.md`) with the contracts that stand in for
the inventory, three milestone plans of 11 units in total, 34 criteria and 149 rows (counted with `grep`, §Counts), and
the run order. Every cause named in the planning prompt was checked in the code before rows were written; two findings
change the work beyond the prompt's notes (cost records are deleted by retention; Shopify lists of links are not
writable today), both resolved inside A35's scope (§Findings). Tracker: all three `NOT_STARTED`.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. A35 and the book answer every semantic question; the gaps left are small and decided as the
smallest option, listed under §Delegated choices (they go into each milestone's narrative as "Choices made for you").

## Gate check
- Intention header: `docs/intention/intention.md` **Status: RATIFIED** (owner, 2026-10-24). A35 is a recorded owner
  amendment with the owner's answers of 28 Nov (`16_changelog.md`), pointed to from 08A §7–§9, 08B MC-A4, 07 §Publish,
  07A MC-10, 04 S-H; not marked as re-opening the gate.
- Mechanism inventory: **waived by the owner** for this track (planning prompt: "No inventory session"); flow.md (which
  wins over the global doctrine) allows it, as for the live, templates and writer tracks. `master_plan_corrections.md`
  §5 carries the contracts (HD, BP, SP, ZM, RL, SL, PN, PM, EK), each with an invariant.
- Repo: worktree `Photo-Session-Manager-corrections`, branch `feature/corrections` at `3f45bf68` (A35 commit on top of
  `3428c782`); tree clean before this session.

## Files written (full write perimeter)
| File | What |
|---|---|
| `docs/implementation/master_plan_corrections.md` | new: goal, sources, process deltas, names registry §4, contracts §5, texts §6, tracker §7, points §8, environment §9, sequencing and milestone index §10 |
| `docs/implementation/phases_corrections.txt` | new: CR1, CR2, CR3 in order, header comment as `phases_live.txt` |
| `docs/implementation/plans/CR1_quick_fixes.md` | new: 3 units, 9 criteria, 37 rows |
| `docs/implementation/plans/CR2_search_window.md` | new: 4 units, 11 criteria, 53 rows |
| `docs/implementation/plans/CR3_photos_while_checking.md` | new: 4 units, 14 criteria, 59 rows |
| `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r1.md` | this file |
No code, no book chapter, no guide file, no `STATUS*.md`, no other track's file, no tool-recorded state (no archgraph in
this repo). No commit. Commands run: read-only `grep`/`sed`/`ls`, `npm run typecheck` and one `npx vitest run` of three
folders (measurement for §9 Environment; they write nothing tracked).

## Counts (derived)
`grep -c "^| CR<n>·C[0-9]*([a-z])"` per plan and the distinct `CR<n>·C<k>`:
| Milestone | Units | Criteria per unit | Criteria | Rows |
|---|---|---|---|---|
| CR1_quick_fixes | 3 | 3 / 2 / 4 | 9 | 37 (12 / 6 / 19) |
| CR2_search_window | 4 | 1 / 2 / 3 / 5 | 11 | 53 (2 / 13 / 13 / 25) |
| CR3_photos_while_checking | 4 | 4 / 3 / 4 / 3 | 14 | 59 (11 / 11 / 21 / 16) |
| **Total** | **11** | every unit ≤ 8 | **34** | **149** |
Every row has a trace cell (A35 (n), a §5 contract, or a book contract). Every A35 item is served: (1) CR2·C7–C11,
(2) CR2·C4–C6, (3) CR2·C1–C3, (4) CR3·C1–C4, (5) CR3·C5–C7, C12–C13, (6) CR3·C8–C11, C14, (7) CR1·C6–C9, (8) CR1·C4–C5,
(9) CR1·C1–C3.

## The three milestones in plain words
- **CR1 — quick fixes.** The session header: its state is read for that one session (a new `session_row`), and the
  buttons right of Details sit in fixed places from the first frame, so a click meant for Details can no longer land on
  "Arranged — next". "Review & publish N" opens the confirmation for all N at once, each product named; Cancel keeps the
  selection; the form walk is removed. AI spending: every call's cost is copied into a small ledger that the record
  cleanup keeps; Settings → AI spending shows today / this month / total, by research, writer and search window, by
  stage, and the five costliest sessions; the research panel shows the run's cost. *Owner can try:* open a session and
  click Details at once; publish three ticked sessions; open Settings → AI spending.
- **CR2 — the search window.** Web pages zoom with the trackpad through WebKit's own magnification (no script, pages
  still cannot reach the app); every zoomable photo shares one zoom (pinch around the fingers, two fingers move the
  zoomed photo, only the photo under the pointer reacts). Research source links open as a new tab of the item's search
  window (⌘-click: the browser). Settings → Research names a "Source link field"; the window's Keep link stores the
  page's address (a list gains it once, a single field is replaced), and the first put-in from a page asks once.
  *Owner can try:* pinch on a Google page and on the side photo; click a source link in AI review; choose the field,
  put in a designer from a dealer's page and answer the question.
- **CR3 — photos while checking.** The form's photos get numbers (1…n, C1…Cn); a click opens a photo large on the left
  of the fields with the shared zoom and arrows; Search this photo moves to the right-click menu. Research and the writer
  give photos these numbers in every model call and store every mention as the real photo; the screen shows each as a
  chip with its current number and a hover preview. Each research value records whether it came from the photos, a
  label in a photo, listings or a selected page; the popover and AI review lead with it ("From photos 2, 5", "also on 3
  listings") and the reason is written knowing it. *Owner can try:* open a researched form, click a photo, run research
  again and read a suggestion's popover, hover a photo number.

## Findings (what checking the code changed)
1. **(7) Nothing is unrecorded, but costs are not kept.** Writer runs (`write`) and Ask AI / visual search (`browse`)
   already go through the gateway and record per-call cost (`gateway.rs`, three `add_run_cost` sites). But MC-A11
   retention deletes `research_calls` after `record_days` (default 30), so month, total and by-stage figures cannot come
   from them. → SP1–SP2: a ledger table `research_call_costs` written beside every cost write, never deleted, backfilled
   at `ensure`; earlier runs whose calls are already gone count in totals and by source ("Earlier runs (not split by
   stage)"). Book row to fold: 08B MC-A8/MC-A11 (master plan §8).
2. **(1) Lists of links are not writable today.** `type_map.rs::to_core` sends `list.url` to `Reference` (never
   written). A35 requires "a list of either". Writes already send the definition's own `platform_type`, and Tags' JSON
   array is exactly a `list.url` value, so the smallest change is `list.url → Tags` (SL5). Book row to fold: 07A MC-13.
3. **(9) Three late items move Details, not one.** Besides "Arranged — next", the Export/Publish button (waits for
   `integrationKind`) and `PublishProgress` (waits for a second full-list read in `usePublish`) appear late to the right
   of Details. HD2 fixes all three (fixed slots; progress moved to the left end).
4. **(8) The popover cannot tell N items apart:** preview items carry no name. BP2 adds `name` and `sku`.
5. **(5) Internal ids leak in two step texts**, not one: also the Observe detail "photo {id}: <removed>". PM4 converts
   old stored steps at read time.
6. **(6) Photo reads name no photo** (`photo_read` = `{value, sure}`), so "which photos" needs a schema change (EK1) and
   `INSTRUCTIONS_VERSION` 3 → 4 (also needed by PM2), which stops reuse of units computed before the change (MC-A7).
7. **(4) A fixed child of the dialog is placed relative to the dialog** (shadcn centres by transform) and a click
   outside it closes the dialog: the large view is a portal with the dialog ignoring pointer-down inside it (CR3·C2(f)).

## Projection: off for all three (reason)
Every criterion fixture is this repo's own shape (commands, DTOs, our structured-output schema answered by the crate's
`FakeModel`). The external shapes at a test boundary are already grounded in this app: WebKit's pinch as `wheel`+`ctrlKey`
and `gesture*` events with `scale` (compose machine rules 7 and 11, proven on this Mac in P31/P32), radix HoverCard and
ContextMenu as existing tests drive them. The one native API (WKWebView magnification via Tauri's `with_webview`) has no
criterion row: CR2·U1 task 0 grounds it in the installed tauri 2.12.5 source (this planning session could not open
`~/.cargo/registry`: outside its allowed folders) and a probe proves it, with a fallback that adds nothing (§5 ZM2).

## Delegated choices (decided as the smallest option; each goes to its narrative)
- "Look again" costs count under Research, not Writer (SP3).
- A plain mouse wheel no longer zooms a photo; ⌘/ctrl + wheel and the click still do (ZM1; A35 gives two fingers to
  moving).
- Cancel in the batch confirmation keeps the selection (BP1).
- Keep link is off on Google's own pages and the question is not asked there (SL4).
- The arrange slot keeps its width (blank) for an archived session (HD2).
- Earlier runs' costs are in totals and by source, not by stage (SP4).
- A research link whose session has no photo opens in the browser instead (RL1 `no_photo`).
- The large view stops at the first and last photo (no wrap) and fills from the window's left edge to the fields' left
  edge over the dialog's height (CR3·U1).
- The ask-once memory lives as long as the search window (SL4).

## For the orchestrator
- Fold two book rows when the milestones land (master plan §8): 07A MC-13 `list.url` → Tags; 08B MC-A8/MC-A11 the
  cost ledger kept by retention. Each milestone adds its row to `docs/guide/01_product.md` §Book pending updates.
- `STATUS_corrections.md` "Milestones" table can be filled from master plan §10 (not edited here: outside the perimeter).
- CR2·U1's probe needs the GUI; if Codex cannot drive it, the handoff will say "probe not run" and the owner's try-out
  step 1 is the proof. If the API is absent (fallback), pages keep only the toolbar zoom: tell the owner in CR2's
  narrative.
- Runner: `tools/pipeline/run_phase.sh phase CR1_quick_fixes`, then CR2, then CR3 (`phases_corrections.txt`).
