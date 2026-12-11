---
plan: corrections_e19
role: plan
round: 1
state: DONE
date: 2026-12-09
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan CR36: lines across what they measure, extension lines that stop at the piece, sum lines (changelog E19)

**Summary.**
- **Gate.** The gate passed: `intention.md` reads **RATIFIED** (2026-10-24). Book `08D` §21 (rules 1–4) and changelog
  E19 are in the book (commit 234225db on `feature/corrections-e13`; HEAD is now fb762c12, which adds only evidence and
  spike files). `CR35_export_shape`'s Tracker line reads APPROVED.
- **Contracts.** `master_plan_corrections.md` §5 stands in for the mechanism inventory on this track. v22 adds the
  contracts before any row uses them (§5 **LA1–LA6**).
- **The milestone.** One milestone, `CR36_lines_across_and_sums`:
  - `depends_on: [CR35_export_shape]` (APPROVED);
  - `difficulty: high`, projection off;
  - the runner's default implementer (no `implementer:` key);
  - 5 units, 21 criteria, 63 rows (U1 5 criteria / 15 rows, U2 4 / 11, U3 4 / 14, U4 4 / 11, U5 4 / 12).
- **Track totals**, counted with `grep` in the plan files: 36 milestones, 119 units, 474 criteria, 1,433 rows.
- **What I did not do.** I changed no code, committed nothing, and did not edit the book or the guide. The guide notes
  the prompt asks for (`04_change_impact.md`: placement and sum lines ↔ engine, editor, redraws; plus `03`, `02`, `05`,
  `01`) are named in the plan's "Guide files" for the implementer to write with the code, as for every milestone.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every choice the prompt delegated is recorded in `master_plan_corrections.md` §8 (v22) and stated in the
narrative's "Choices made for you". The ones the owner is most likely to notice:
- the converted total is an Outer edges line across the whole piece (as the book says), not only over the extensions;
- a published session that had a total keeps its old drawing until it is redrawn for another reason, and until then a
  guide line change does not redraw that drawing;
- the first start of this version redoes every unpublished drawing once, at no cost.

## Files written (full write perimeter)
- **New:** `docs/implementation/plans/CR36_lines_across_and_sums.md` (Tracker NOT_STARTED, empty Review log, the CR35
  layout).
- **Edited:** `docs/implementation/master_plan_corrections.md` → v22:
  - the header paragraph (v22, citing E19);
  - §1 v22;
  - §2: the E19 row, the §5 list and the plan list;
  - §3: the CR36 bullet, with the rule-17 paragraph;
  - §4.31;
  - §5 **LA** (LA1–LA6) and the v22 notes;
  - §6 v22 texts;
  - §7 v22 line;
  - §8 v22 points;
  - §10: the row, totals, per-unit list, sequencing and try-out paragraph.
- **Edited:** `docs/implementation/phases_corrections.txt` (the E19 comment line, then `CR36_lines_across_and_sums`
  after `CR35_export_shape`).
- **New:** `docs/implementation/narratives/CR36_lines_across_and_sums.md`.
- **New:** this handoff.
- **Not touched:** code, the book, the guide, other tracks' documents and archgraph state (none in this repo). No commit.

## CR36 in five plain lines
1. Extension lines start a quarter tick past the last piece pixel on their way out (or past the end when it is already
   outside), so they never cross the piece; the measured ends, the line and its number do not move.
2. Each line is Outside (today) or Across; a gap line is Across by default, drawn between the opening's inner edges at a
   height chosen in the editor (`across_height`, 0.5 = halfway between the floor and the underside above the gap), with
   no extension lines and no row taken.
3. "Sum of…" adds a line in its own slot (so "one dimension per view" is kept) that draws the sum in cm of two or more
   dimensions, named "A + B"; with a member missing it is not drawn and the card says "A + B: A has no value"; any
   member's change redraws it with no call.
4. "Show the total" is gone: at the first start every total that was on becomes a sum line of that list alone (sets keep
   their look), every gap line reads Across with no data written.
5. A layout version stored beside CR35's export shape makes CR35's recompose redo every unpublished settled drawing
   once, with no call and approval kept; published drawings are left until a composition for another reason.

## Size
| Unit | Builds | Criteria | Rows |
|---|---|---|---|
| U1 | the engine: extension starts, Across, rows | 5 | 15 |
| U2 | stored placement and height; service place rule; research → engine; no-call redraw | 4 | 11 |
| U3 | sum lines (slot, commands, value, name, caption, redraws); the total retired | 4 | 14 |
| U4 | the line editor | 4 | 11 |
| U5 | the once-only switch (Original and sets), the layout version and the one recompose; the guide | 4 | 12 |

`difficulty: high` (the prompt's). Four failures would be silent: a sum line not redrawn when one member changes (LA3
(g) / C12), an extension line still crossing the piece (LA1 / C1(a), C5(b)), a switch that runs twice or changes a set's
look (LA6 (a), (d) / C18(c), C19), and every drawing recomposed at every start or a published one touched (LA6 (g)–(h) /
C20(b)–(c)).

## What planning verified, and where it adds to the prompt
- **Confirmed: extension lines start at the measured ends** (`lines.rs` `layout` ~317–372 returns `[(ends.a, u),
  (ends.b, v)]`; `layer.rs` `line_svg` ~159 draws from `from + 0.25 tick`). `line_svg` has only the outline's box; the
  mask is built in `compose`, so LA1 passes it down (`line_svg(…, mask)`, `None` = today's start, which keeps the
  engine's own tests unchanged except one added argument).
- **Confirmed: a new spec key needs no data migration.** `GuideLineSpec` is read through a hand-written `Raw`; absent
  keys read as the rule's default, written only when not the default. So every stored gap line reads Across with no
  write, stored text and lines snapshots stay byte-equal, and no line redraw fires at the update for that.
- **New: "one dimension per view" is a database key.** `UNIQUE(view_id, dimension_id)` on the Original and set line
  tables, and every line command is addressed by (view, dimension). A sum line therefore gets a slot id (`1 << 50` + k),
  which keeps the key, the commands and the sets' change rows unchanged and lets a sum sit beside its members (LA3 (a)).
- **New: a line's value is one key today** (`place::line_key`). `place::line_keys` gives a sum all its members' keys at
  every caller (`shown_values`, `recomposed`, the run's result), or a member's change would not redraw it (LA3 (g)).
- **New: LC4 (e) finds views by `dimension_id`** (`guide.rs` `dimension_field`); sum views must be re-keyed too (LA3 (h),
  row C12(c)).
- **New: the card text is a caption.** Captions show in every state; the reason line only in three. The missing-member
  text goes with LC7 (e)'s parts captions (LA3 (f)).
- **New: the update must not redraw published drawings through GS.7.** Adding a sum line changes a view's lines, and GS.7
  redraws published sessions too. The switch blanks the touched views' lines snapshots (a stored `''` reads as equal),
  and the one recompose is CR35's `redraw_shape` driven by a new `illustrations.layout_version` (LA6 (c), (f)–(g)). The
  recompose places lines without stored geometry with no call, so a converted sum line is drawn (row C21(a)).
- **New: the research harness's `relaunch()` does not reopen the store;** migration rows use `restart()` (research) or
  `TestApp::kill_and_restart()` (suite) after deleting the flag (plan "How to work this plan").
- **Rule 17.** No row's observable is owned outside this repo (§3 CR36): the engine's masks are synthetic, and the
  outputs, stored JSON, runs, log lines and markup are ours.
- **Declared additions and re-derivations, named in the plan:** the engine `LineSpec` literals (place.rs fallback,
  layer.rs, ic1_look, id1_render, id1_lines, cr35_frame); the `GuideLineSpec` literals (services `new_line_spec`,
  ic2_sets); three `line_svg` calls (`None`); the two exact `illustrations` column lists (`layout_version`); re-derived
  `cr34_c15b_the_total` (a sum line of Extensions alone) and `cr34_c19a–c` (no "Show the total").

## Delegated choices (recorded in master plan §8 v22)
- **The gap:** 0.25 tick (today's start offset), measured along the extension's own path.
- **The opening height:** from the floor (outline bottom) up to the underside above the gap in the gap's middle column;
  stored `across_height` (share 0–1, default 0.5); slider 5–95 % in steps of 5; a blocked middle falls back to the
  measured ends.
- **JSON:** `"placement": "outside" | "across"`, `"across_height"`, `"sum_of": [dimension ids]`, each absent when default.
- **One dimension per view:** kept for single lines; a sum has its own slot; the same member set twice is refused.
- **Card text:** `Width + Extensions: Width has no value`; two or more: `… Width and Extensions have no value`.
- **Across takes no row;** back to Outside on a taken row moves to the next free row.
- **Converted totals:** an `extent` sum of the list alone, one free row further out on the same side; sets keep their look.

## For the orchestrator (not done by this round)
- **Other tracks' documents made stale:** `master_plan_illustrator.md` §4.1, DI2, DI5.7, GS. The v22 notes of
  `master_plan_corrections.md` §5 say what each gains.
- **A residual, recorded in §8 v22:** a published converted drawing ignores a later guide line edit until its next
  composition (value change, Place points, Redraw). Unpublished drawings are not affected (recomposed at once).
- **Line numbers:** the plan's code line numbers are from 234225db (code unchanged at HEAD fb762c12; `~` where
  approximate).
