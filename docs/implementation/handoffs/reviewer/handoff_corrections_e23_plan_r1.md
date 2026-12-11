---
plan: corrections_e23
role: plan
round: 1
state: DONE
date: 2026-12-10
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan corrections_e23: CR38, a set's own view gets its example drawing (defect); CR39, a line beside the part it measures (book 08D §23)

**Summary.**
- **Gate.** Passed. The intention header reads RATIFIED (2026-10-24). Changelog E23 and book `08D` §23 rules 1–5 are
  ratified (commit `5c2e3585`, HEAD at planning, on `feature/settings-kit`, clean tree). CR37 is APPROVED per its
  Tracker line, so CR38 can depend on it.
- **Contract first.** `master_plan_corrections.md` gets two sections, each written before any criterion row uses it:
  - **v24:** §5 **VS** (VS1–VS5) and the v24 notes on other contracts.
  - **v25:** §5 **BE** (BE1–BE10) and the v25 notes.
  - Also: §4.33 and §4.34 names, §6 v24 and v25 texts, the §7 tracker line, the §8 (v24) and (v25) points, the §10
    rows, totals, per-unit list, dependency and try-out paragraphs, and the v24/v25 header, §1, §2 and §3 entries.
  - The prompt's suggested prefixes SV and BP are already used in this master plan, so the sections are named **VS**
    and **BE**.
- **Two milestones, in order:**
  - `CR38_set_view_examples`: 1 unit, 6 criteria, 20 rows; `difficulty: medium`; `depends_on: [CR37_nothing_to_draw]`.
  - `CR39_beside_the_part`: 3 units, 12 criteria (5/4/3), 46 rows (20/13/13); `difficulty: high`; `depends_on:
    [CR38_set_view_examples]`.
  - Both use the runner's default implementer (Codex, or Claude Opus when Codex is out), not Fable. The risk is in
    Rust; the window part is one refusal's words (CR38) and one option, a hint and two patches in the existing line
    card (CR39).
  - Projection is off for both (rule 17): every observable is this repo's own (tables, spec JSON, geometry, our strict
    setup schema answered by the fake model).
- **Totals**, recounted from the plan files (rows = lines matching `^| CR<n>·C<k>(<row>)`): 39 milestones, 125 units,
  503 criteria, 1,535 rows. v23 had 37, 121, 485 and 1,469. Every unit has at most 8 criteria.
- **The prompt's findings were verified in code** (each plan's "What planning found"):
  - **CR38.** `example_photo` joins only `dimension_guide_views` with `template_containers`. `example_guide` and
    `view_draft_confirm` read the view's owner from `dimension_guide_views` alone. So a set's view (ids from 2^40) fails
    everywhere on the Views page, and a shot a set added, or a set's own photo, is never found.
  - **CR39.** A side is fixed in `lines::place` (an extent line's ends) and in `layout`. `drawn_view` rebuilds specs
    from the guide, so a decided side must be stored with the ends. XC.4's `changed_examples` compares the whole spec,
    so today a side change re-asks the example call. `redraw_lines` runs for published sessions too (PD1 (e)).
- **What I did not do.** I changed no code and made no commit. I did not edit the book, `master_plan_illustrator.md`,
  `master_plan_settings.md`, the guide files, another role's files or other phases' tracker rows.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice the prompt and the book left open is recorded in §8 (v24, v25) and stated in each narrative's
"Choices made for you". The ones the owner is most likely to notice:
- **The dead zone.** It is the middle fifth of the piece. A part must sit at least a tenth of the piece away from its
  middle to move the line. It is a constant, so it can be tuned after the try-out.
- **No re-ask for any side change.** XC.4 now ignores where a line is drawn (`side`, `row`, `number_side`, `beside`).
  So a fixed side change on an example line (Left → Right) no longer costs a re-ask either. The example question asks
  for measured ends, which do not depend on the side.
- **Published sessions.** Only a pure switch to or from Beside is skipped. Any other change to the line redraws as
  before (PD1 (e)), and the switch then shows too.
- **A moved line's number** moves to the outside of its new side.

## For the orchestrator (not owner decisions)
- **Scope widened on purpose (CR38).** The prompt names make, finish, use and sources. The same lookup also breaks the
  example's lines, As published, Try on, Fix a rule, the assistant and a drawn line's confirmation
  (`view_draft_confirm`) on a set's view. VS3 covers all of them. `reference_render` (not used by the window) is left
  as is.
- **One reading of the prompt (CR39).** The prompt says "gap, parts and sum lines use their ends". A sum line whose
  rule is `extent` measures the whole piece, and its rule ends always sit on the fallback edge, so its ends could never
  move it. The plan lands it by reach like any extent line (BE2 (b), §8 v25). A sum line by any other rule uses its
  ends.
- **Other tracks' documents made stale** (listed in the v24 and v25 notes for you to fold):
  - `master_plan_settings.md`: EX.2 (b), EX.4, TO.1, DR.4–DR.5, SC (v24); EX, XC.4, TO, SC, DR (v25).
  - `master_plan_illustrator.md`: DI2, LS.7, GS.3, GS.7 (b).
  - Book `08D` §3 "Line" and §5.3 (a line's side can be Beside the part, with its fallback).
- **Guide files.** The plans name the exact `02`/`03`/`04` additions for the implementer to make (flow §7A), as earlier
  plan rounds did. Planning did not edit `docs/guide/`.
- **Declared test edits.** These are additions to existing tests, not re-derivations: every literal of `GuideLineSpec`,
  the engine `LineSpec`, the draft structs and DTOs gains the new field; `redraw_lines` callers gain `published`. No
  existing assertion on a line's side, row or geometry changes (BE1, BE5). `va3a_c8b`'s refusal text is kept (VS2 (f)).

## Files written (full write perimeter)
- **New:**
  - `docs/implementation/plans/CR38_set_view_examples.md` (Tracker NOT_STARTED, empty Review log).
  - `docs/implementation/plans/CR39_beside_the_part.md` (Tracker NOT_STARTED, empty Review log).
  - `docs/implementation/narratives/CR38_set_view_examples.md` and `docs/implementation/narratives/CR39_beside_the_part.md`
    (planning drafts, marked as such; the implementers rewrite them).
  - This handoff.
- **Modified:**
  - `docs/implementation/master_plan_corrections.md`:
    - the v24 and v25 header paragraphs;
    - the §1, §2 and §3 entries;
    - §4.33 and §4.34;
    - §5 VS with the v24 notes, and §5 BE with the v25 notes;
    - §6 v24 and v25;
    - the §7 line;
    - the §8 (v24) and (v25) points;
    - in §10, the two rows, the totals, the per-unit list, and the CR38/CR39 dependency and try-out paragraphs.
  - `docs/implementation/phases_corrections.txt`: a comment line plus `CR38_set_view_examples`, then a comment line plus
    `CR39_beside_the_part`, appended.
- **Not written:** no code, book, guide, STATUS, archgraph or tool state. Nothing is committed. The orchestrator commits
  these files, as with earlier plan rounds.

## Phase map
**CR38_set_view_examples** (default implementer, medium; after CR37)
- `DimensionGuideService::view_guide(view, set)`: a set's view resolves to its home set's effective guide.
  `Store::dimension_guide_set_of_view` is the one new read.
- `example_photo`: a set's view uses the set's effective shots (its own photo, else the Original's; an added shot's
  file). An Original view uses its containers, then the rules' added shots. An unknown view gets today's refusal.
- Every Views page reader goes through these two, including `view_draft_confirm`. Sources and Use a drawing work on a
  set's view.
- The window says "this shot has no photo yet; add it in Shooting templates", and the move to the new view does not
  clear it.
- 1 unit, 6 criteria, 20 rows. Fakes only.

**CR39_beside_the_part** (default implementer, high; after CR38)
- **U1.** `GuideLineSpec.beside` is serialized only when true, so old rows are byte-identical and nothing is recomposed
  at the update. Beside is refused for Across and Aligned lines. `landed_side` decides the side:
  - by reach for an extent line: the top 2 % band's mean x for a height, the widest rows' mean y for a width;
  - otherwise by the ends' midpoint;
  - inside the dead zone (integer-exact comparisons), the fallback.
  The geometry stores `"side"`. `stacked_rows` takes a second pass for moved lines (lowest free row). There is no
  layout version change.
- **U2.** `side_free` for XC.4 and for the published skip (`redraw_lines(…, published)`). Sets carry `beside`. The
  example's lines and `ExampleLine.side`, `published_drawn` (made `pub`) and Try on all show the landed side.
- **U3.** The setup schema's required `beside` and `SETUP_INSTRUCTION`. Drafts get `beside` (an ensure column, the
  patch, the proposal, confirmation and `line_move`). The DTOs and bindings follow. The line card gets
  `Left`/`Right`/`Beside the part` with the hint "Stands beside the part it measures on each piece; otherwise <side>.";
  Across clears Beside. Then the guide.
- 3 units, 12 criteria, 46 rows. Fakes only, no live or paid call.
