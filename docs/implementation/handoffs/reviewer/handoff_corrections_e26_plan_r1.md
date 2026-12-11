---
plan: corrections_e26
role: plan
round: 1
state: DONE
date: 2026-12-11
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan corrections_e26: CR43, Place points with parts, and the crossing note's names (book 08D §26, changelog E26, defects)

**Summary.**
- **Gate.** Passed.
  - The intention header reads RATIFIED (2026-10-24).
  - Book `08D` is RATIFIED, with §26 rules 1–4 and changelog E26 present (chapter and `16_changelog.md`).
  - CR42 is APPROVED per its Tracker line, and so is CR41.
  - Branch `feature/settings-kit`, HEAD `7a11c573` at planning.
- **Contract first.** `master_plan_corrections.md` gets a **v28** section, written before any criterion row uses it.
  The prefix `PX` was checked free in every `master_plan_*.md`. It adds:
  - the header entry, the §1 entry, the §2 row ("What E26 decides"), the contract list and the plans list;
  - the §3 CR43 bullet and §4.38's names;
  - §5 **PX** (PX1–PX5, Invariant PX1) and the v28 notes;
  - the §6 v28 texts, the §7 line and the §8 (v28) points;
  - in §10: the CR43 row, the totals, the per-unit list, and the dependency and try-out paragraphs.
- **CR43_place_points_parts** (`difficulty: medium`; `depends_on: [CR42_publish_approves_drawings]`; projection off;
  no `implementer:` key, so the runner default):
  - 2 units, 4 criteria (2/2), 19 rows (7/12).
  - **U1 (research only):**
    - PX2: `illustration_points_get` lists a part's stored human points while the parts line is `Unplaced`.
    - PX4: `place::line_name` (moved from `actions.rs`) plus `ResearchService::field_labels` name every `ExampleLine`
      and `TryLine`.
  - **U2 (window only):**
    - PX1: `shownRect`; one `.place-frame` at the drawing's shown rect, holding the img, the svg and the handles;
      measured again on `ResizeObserver`.
    - PX3: Done that stored something re-reads `points(id)` with `fetchQuery`. If something is still missing, it stays
      open once with "Saved. <name> still needs its points."; the next Done stores and closes; Cancel closes.
- **Totals**, recounted from the plan files with `grep`: 43 milestones, 132 units, 527 criteria, 1,633 rows. v27 had
  42, 130, 523 and 1,614. Every unit has at most 8 criteria.
- **The brief's four findings, verified in code** (the plan's "What planning found"):
  - **1 — confirmed, with a refinement.** The surface is taller than the drawing when the stage is narrow (`max-width`
    caps the width of an `aspect-ratio` box with `height: 100%`). The drawn points are therefore scaled about the
    surface's centre, not shifted only "toward the top": the owner's tabletop is in the upper half. A wider-than-drawing
    surface does not arise from today's CSS, but PX1 holds for it (row C3(b)).
  - **2 — confirmed.** `place_parts` returns `Placed` from human points only when every part has them, so the stored
    part was dropped from the list. `Reset points` (enabled only for origin `human`) could not be reached either.
  - **3 — confirmed.** Done invalidated with `refetchType: 'none'` and closed, and nothing was read.
  - **4 — confirmed for the example drawing only.** `lines_on_example` names with an empty labels map. **Try on was
    already right**: it builds the fields' labels, and `cr40_c7a` pins "Leg gap" and "Width". `cr40_c7b` compared
    `example_crossings` with `lines_on_example`'s own names, which is circular, so the defect passed. The same wrong
    name also reached As published's fallback label (SV.2), `published_labels` and the setup call's name for a sum
    line. PX4 (c) fixes them through the one helper.
- **What I did not do.**
  - I changed no code and made no commit.
  - I did not edit the book, `master_plan_illustrator.md`, `master_plan_settings.md`, the guide files, STATUS, another
    role's files, or other phases' tracker rows.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Book §26 settles all four corrections. Every detail left open is recorded in §8 (v28) and stated in the
narrative's "Choices made for you". The ones the owner is most likely to notice:
- A second Done always closes, even with something still missing.
- Done with nothing changed closes as before, with no message.
- The message names the first missing line and counts the rest.
- The example drawing's label for a line with no sample value becomes its name, and the setup assistant is told a sum
  line's name in words.

## For the orchestrator (not owner decisions)
- **Where the plan departs from the brief, and why:**
  - *"A second Done with nothing changed closes."* The book's rule 3 reads "a second Done (or Cancel) closes it", and
    the book wins (planner precedence). PX3 (c): once told, the next Done stores whatever changed and closes. The
    brief's case is a subset of this.
  - *"Done with nothing changed while lines are missing"* is not covered by the brief. PX3 (a) closes it as today,
    with no read, because the book's rule speaks of "when Done stores the points" (row C4(e)).
  - *Rule 4's test*: the brief asked for a sum line and a parts line crossing on a ready example. On the example
    drawing a parts line has ends only from a stored spec or a reference, so building that crossing fixture is
    guesswork. The plan proves the same thing in two decidable rows:
    - C2(a): `example_crossings` names a real crossing by label, on CR40's table, "Leg gap" / "Width", not
      `ill.leg_gap` / `ill.width`;
    - C2(b): `lines_on_example` names the sum line "Width + Extensions" and the parts line "Extensions" (the note's
      only name source).

    The window's note prints what it is given (`words.ts`, unchanged), so a window row would be circular.
  - *The handles' test*: the brief suggested stubbing `getBoundingClientRect` with taller and wider boxes. Done as
    C3(a)–(c). C3(d) adds a resize through a stubbed `ResizeObserver`, which PX1 (c) names as the one re-measure
    trigger.
- **Declared re-derivations in CR43**, each listed by the implementer with its old and new outcome:
  - `cr38_c3b`: `name == W` becomes `"Width"`.
  - `id3_c23b`: the fake's later read carries the stored ends; the outcome is unchanged.
  - `cr40_cut_at_crossings.rs`: `ready_table_example` becomes `pub(crate)`.
  - Any other test that pinned a field key as a line's name, or whose Done-then-close needs the later answer.
- **Other documents made stale**, listed in the v28 notes for you to fold:
  - `master_plan_illustrator.md` PP and §4.1;
  - `master_plan_settings.md` EX / SV / TO (`ExampleLine.name` is the field-labelled name);
  - this master plan's QC7 reading for Place points (`fetchQuery` at Done) and LC7 (b).
- **Guide files.** The plan's Guide section names the exact `02`/`03`/`04` additions for the implementer to make (flow
  §7A). Planning did not edit `docs/guide/`.
- **CR32's plan check.** No new statement: the points view and the names read what they read today.

## Files written (full write perimeter)
- **New:**
  - `docs/implementation/plans/CR43_place_points_parts.md` (Tracker NOT_STARTED, empty Review log).
  - `docs/implementation/narratives/CR43_place_points_parts.md` (planning draft, marked as such).
  - This handoff.
- **Modified:**
  - `docs/implementation/master_plan_corrections.md`:
    - the v28 header entry; the §1 v28 entry;
    - §2: the "What E26 decides" row, the contract list (v28: PX) and the plans list;
    - the §3 CR43 bullet; §4.38;
    - §5 PX and the v28 notes; §6 v28; the §7 line; §8 (v28);
    - in §10, the CR43 row, the totals, the per-unit list, and the dependency and try-out paragraphs.
  - `docs/implementation/phases_corrections.txt`: one comment line plus `CR43_place_points_parts`, appended.
- **Not written:** no code, book, guide, STATUS, archgraph or tool state. Nothing is committed. The orchestrator commits
  these files, as with earlier plan rounds.

## Phase map
**CR43_place_points_parts** (default implementer, medium; after CR42)
- **U1** (2 criteria, 7 rows; `crates/research` only): PX2, PX4.
  - C1 (`cr43_place_points_parts.rs`), the points view:
    - (a) one part placed by hand while none were found: it is listed as human, the other has no ends, and the
      drawing still needs points;
    - (b) the same with a count mismatch;
    - (c) Reset returns the part to no ends;
    - (d) the last part placed makes the drawing to check.
  - C2, the names:
    - (a) `example_crossings` gives "Leg gap" / "Width" with no call;
    - (b) `lines_on_example` gives "Width", "Extensions" and "Width + Extensions";
    - (c) `published_labels` names never a key.
- **U2** (2 criteria, 12 rows; window): PX1, PX3, then the guide.
  - C3 (`cr43_place_points.test.tsx`), the frame:
    - (a) a taller box (the owner's case);
    - (b) a wider, offset box;
    - (c) a wide drawing;
    - (d) a resize re-measures.
  - C4, Done:
    - (a) the message after storing one part of two;
    - (b) a second Done closes;
    - (c) placing the missing part, then Done, stores and closes;
    - (d) nothing missing closes;
    - (e) nothing changed closes without a read;
    - (f) Cancel after the message;
    - (g) a half-placed part's draft is kept;
    - (h) the "and 1 more" text.
- Fakes only; no live or paid call.
