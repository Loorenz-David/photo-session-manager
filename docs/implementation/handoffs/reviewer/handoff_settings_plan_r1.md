---
plan: settings
role: plan
round: 1
state: DONE
date: 2026-12-09
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan settings: the Settings kit and the view assistant (book 08E)

**Summary.**
- **Gate.** Passed: `docs/intention/book/08E_view_assistant_and_settings_kit.md` reads "ratified 2026-12-09,
  changelog E20–E21" (cards 1 = yes, 2 = yes, 3 = a; `⚠ OWNER DECISIONS REQUIRED (0)`).
- **No inventory session** (prompt): `master_plan_settings.md` §5 deepens MC-VA1…MC-VA6 to contract grade (EX, SC, XC,
  SN, AS, UD) and adds KT, SH, LY, SR, AV, LX, OE, RC, SV, DR, TO, before any row uses them.
- **Eight milestones**, the 08E §5 ladder split into backend and screen milestones where they mix (VA3, VA4, VA5),
  strictly sequential. VA1 depends on `CR36_lines_across_and_sums`.
- **Totals**, counted with `grep` in the plan files: 8 milestones, 22 units, 102 criteria, 242 rows (table below).
- **What I did not do.** I changed no code, made no commit, and did not edit the book, another role's files, or other
  phases' tracker rows. One commit outside my control: see "Write perimeter".

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice the prompt delegated is recorded in `master_plan_settings.md` §6 and stated in the narratives'
"Choices made for you". The ones the owner is most likely to notice:
- the example drawing is checked once like a piece's drawing and never retried by itself; what the check noticed is
  shown beside "Redraw example" (EX.4);
- Settings' AI costs count in the totals and the day limit but are not listed under a session (SR.2);
- changing a view's shot makes that shot's example (about 3¢) unless one is kept for it (EX.1, EX.6);
- the Measurements page is one column, as the design draws it (VA2).

## Files written (full write perimeter)
- **New:** `docs/implementation/master_plan_settings.md` (v1); `docs/implementation/phases_settings.txt`;
  `docs/implementation/plans/{VA1_kit_and_shell, VA2_measurements, VA3a_views_backend, VA3b_views_by_hand,
  VA4a_setup_agent, VA4b_assistant_on_views, VA5a_drawing_by_example, VA5b_try_on_pieces}.md` (each Tracker
  NOT_STARTED, empty Review log); `docs/implementation/narratives/{same eight ids}.md` (drafts, marked as such: the
  reviewer replaces each at approval); this handoff.
- **No** code, book, guide, STATUS, tracker of another phase, archgraph or tool state.
- **Committed by someone else:** the CR36 runner's commit `c320b657` ("pipeline: CR36_lines_across_and_sums implement
  handoff", 2026-12-09 18:58) swept in early versions of six of my files while I was writing them
  (`master_plan_settings.md`, `phases_settings.txt`, plans VA1, VA2, VA3a, VA3b). The working tree holds the final
  versions: `master_plan_settings.md` and `VA3a_views_backend.md` are modified since that commit; VA4a, VA4b, VA5a,
  VA5b, the eight narratives and this handoff are untracked. The orchestrator commits them (or folds them into the
  settings branch) as it sees fit. The same tree also has CR36's untracked `backlog_corrections/CR36_…md` and a modified
  `plans/CR36_lines_across_and_sums.md`, which are not mine.

## Phase map (five plain lines per milestone)
**VA1_kit_and_shell** (Fable, normal; after CR36)
- Builds the design's shared Settings parts once, in `components/settings-kit/`.
- Settings opens in the new two-level frame, with every page unchanged inside it.
- The round Assistant is mounted once for the window and hidden until a page uses it.
- Undo (40 steps, ⌘Z) and "Saving… / Saved / Undone / Not saved" are ready for the pages.
- 3 units, 17 criteria, 42 rows; UI tests only.

**VA2_measurements** (Fable, high)
- Dimensions slides to its own menu: item type, Measurements n, the Views.
- The Measurements page: add from the shop, rename, hint, required, order, field, remove.
- Always saved; ⌘Z undoes each change, including a removal without lines.
- Sets on the same page; the old dimensions list is removed.
- 3 units, 12 criteria, 27 rows.

**VA3a_views_backend** (default, high)
- Line specs gain the drawn ends, distance, number side and the rule `example`; the engine draws them.
- The example drawing: one style call and one check in a Settings run, reused for free, never by itself.
- Outline, lines on the example, the rule choice, sample values and As published are read with no call.
- Drawn lines not yet confirmed are drafts, kept apart from the guide.
- 4 units, 21 criteria, 56 rows; no change on screen.

**VA3b_views_by_hand** (Fable, high)
- The Views page: New view with shot photos, the example drawing and its states, Drawing / Shot.
- Drag lines on the example with snapping; pick what they measure in the Assistant's card.
- Across / Outside, side, distance, number side, drawn-at height, delete, ⌘Z.
- As published, sets, and the old Dimensions section and line editor removed (tests named).
- 5 units, 20 criteria, 46 rows.

**VA4a_setup_agent** (default, high)
- One call per line turn (points model, medium) in a Settings run.
- The answer is a proposal, a question, an add-field offer or "can't tell"; it is checked and snapped before use.
- Answers, "by hand", "add the field" and "landed wrong" turns; availability with its reason.
- Logs the line that M-VA1 is read from.
- 2 units, 11 criteria, 25 rows; no change on screen.

**VA4b_assistant_on_views** (Fable, normal)
- A drawn line is read by the assistant ("Assistant is reading the line…").
- Proposal with Accept (changeable first), question with choices or free text, can't tell, add-field offer.
- The badge and pill call the owner back without opening by themselves.
- When the assistant is off, the page works by hand and says why.
- 2 units, 7 criteria, 17 rows.

**VA5a_drawing_by_example** (default, high; needs the §9 fixtures)
- New pieces' `example` lines are placed by one example call per drawing, after the spots call.
- Ends are accepted only on the outline; human points win; numbers are the piece's.
- An edited example line redraws once; a value change never calls.
- Try on's backend: places a view's lines on recent drawings and writes nothing.
- 2 units, 9 criteria, 20 rows.

**VA5b_try_on_pieces** (Fable, normal)
- "Try on recent pieces" from the Views header; pick, try (about ½¢ each), see the grid.
- Click a line that landed wrong to mark it; marks last while the page is open.
- "Fix on the example" returns to the drawing and tells the assistant where it landed wrong.
- Disabled with the reason when the assistant is off.
- 1 unit, 5 criteria, 9 rows.

## Estimated size
| Id | Units | Criteria | Rows | Implementer | Difficulty |
|---|---|---|---|---|---|
| VA1_kit_and_shell | 3 | 17 | 42 | fable | normal |
| VA2_measurements | 3 | 12 | 27 | fable | high |
| VA3a_views_backend | 4 | 21 | 56 | default | high |
| VA3b_views_by_hand | 5 | 20 | 46 | fable | high |
| VA4a_setup_agent | 2 | 11 | 25 | default | high |
| VA4b_assistant_on_views | 2 | 7 | 17 | fable | normal |
| VA5a_drawing_by_example | 2 | 9 | 20 | default | high |
| VA5b_try_on_pieces | 1 | 5 | 9 | fable | normal |
| **Total** | **22** | **102** | **242** | | |
VA3a and VA3b are the largest (4 and 5 units). Each unit has at most 8 criteria (the largest has 7).

## Process deltas (recorded in `master_plan_settings.md` §3)
- No mechanism-inventory session; §5 stands in for it.
- The ladder is split: VA3 → VA3a / VA3b, VA4 → VA4a / VA4b, VA5 → VA5a / VA5b. The reason is the owner's rule
  "split a milestone that mixes backend and screen"; VA3 and VA5 mix both, as VA4 does.
- Fable on VA1, VA2, VA3b, VA4b, VA5b (owner 2026-12-09, VA-D20); the runner's default on VA3a, VA4a, VA5a.
- Projection off for all eight. The external shapes are grounded instead: the existing OpenAI adapters' fixtures, our own
  strict schemas, and the recorded example-call answers.
- **Layout rows (924 × 640) are not criterion rows.** jsdom cannot lay out a page and no browser runner is installed.
  The reviewer checks the CSS against §5 LY by reading, and the owner checks it in each try-out (the smallest window).
- Closing gate for a milestone that changes no Rust file: `npm run build`, typecheck and `npm test` only. The three
  backend milestones run the full gate of §8.
- No numbered migration: new tables are made by an idempotent `ensure` step.
- Narrative drafts were written at planning (the prompt asked for them); the reviewer replaces each at approval.

## For the orchestrator
- **Baseline red, CR36's own:** `apps/desktop/src/lib/query/__tests__/cr30_read_guard.test.ts` `cr30_c14a–c` failed on
  2026-12-09 (16 files, 100 tests, 3 failed). The reason: CR36's new `dimensionGuideLineSumAdd` and
  `dimensionGuideSetLineSumAdd` were not yet in `readGuard.ts` `CLASSES`. VA1 must start on a green baseline (§9).
  `npx vitest run src/features/settings` was green (55 files, 329 tests).
- **Cargo was not run by planning.** CR36's runner was building in this tree (flow §4A, one cargo at a time). §8 keeps
  the measured Rust timings of `master_plan_illustrator.md` §8.
- **Before launching VA5a (paid ≈ $0.02):** record the example call's answers once with
  `tools/spikes/view_assistant/transfer.py`, for the three fixture pairs, into
  `crates/illustrate/fixtures/responses/example/` (exact steps in `master_plan_settings.md` §9). VA5a's
  `blocked_on` names this, and its plan stops if the files are missing. The 2026-12-09 live test's answers are not in
  the repository (only the scripts and the sheet).
- **The setup call has no live recording.** VA4a's rows use answers built to our strict schema. Its first live answers
  come in the VA4b try-out (about 5¢), and M-VA1 measures it (§9).
- **Branch:** `feature/settings-kit`, cut after CR36 is approved; push and PR after VA5b (§3 "Join").

## Planning findings beyond the book (each folded into a contract, none semantic)
- There is no guide restore that keeps ids, and removing a view deletes its illustrations. So MC-VA6's "snapshot" is
  implemented as the inverse command of each change, with keys resolved at undo time (UD.3–UD.4).
- `ImageEditRequest` accepts only a session photo. The owner's example photo needs `EditSource::File`, with no outbound
  row (SR.4).
- The gateway needs a run. Settings calls are finished `setup` runs of session 0, item 0 (SR.1–SR.2).
- `UNIQUE(view_id, dimension_id)` leaves no place for a line without a measurement, hence the drafts table (DR).
- The engine had no extra distance, no number beside the line and no rule fed by drawn ends (LX; `Rule::Example` reads
  the `SpotMap`).
- Kept references record no shot, and legacy `spots` lines have no ends on a new example (EX.2, OE (3)–(4)).
- MC-VA1 names a check. The piece's check sends the photo as a session image, so the example's check sends it as a
  derived image, and its findings never trigger a retry (EX.4).

## Review log
