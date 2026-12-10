---
plan: corrections_e24
role: plan
round: 1
state: DONE
date: 2026-12-10
actor: opus (Claude Opus 5.5, pipeline-planner)
---
# Handoff — plan corrections_e24: CR40, where lines cross, the guide line is cut (book 08D §24)

**Summary.**
- **Gate.** Passed. The intention header reads RATIFIED (2026-10-24). Changelog E24 and book `08D` §24 rules 1–4 are
  present. CR38 and CR39 are APPROVED per their Tracker lines, so CR40 can depend on CR39. Branch `feature/settings-kit`,
  HEAD `1fb348c3` at planning.
- **Contract first.** `master_plan_corrections.md` gets a **v26** section, written before any criterion row uses it:
  - §5 **XG** (XG1–XG9) and the v26 notes on other contracts. The prefix XG was checked free in this master plan.
  - Also: the §4.35 names, the §6 v26 texts, the §7 tracker line, the §8 (v26) points, and the v26 header, §1, §2 and
    §3 entries.
  - In §10: the CR40 row, the totals, the per-unit list, and the dependency and try-out paragraphs.
- **One milestone:** `CR40_cut_at_crossings`.
  - 2 units, 9 criteria (5/4), 35 rows (18/17). `difficulty: high`. `depends_on: [CR39_beside_the_part]`.
  - **U1, the engine's gaps and the recompose:**
    - `illustrate::cross::strokes` describes every composed drawing as strokes, finds crossings and cuts guide lines.
    - `line_svg` draws the pieces.
    - `LAYOUT_VERSION` becomes 3, so unpublished drawings are recomposed once with no call; published ones are untouched.
  - **U2, Settings' crossing note:**
    - `cross::pairs` names each crossing pair and suggests a side.
    - `Composed.crossings` and `TryResult.crossings` carry the pairs; `example_crossings` adds a new read command,
      `view_example_crossings`.
    - Two notes in the window: under the example drawing, and in Try on (n of m pieces).
  - Implementer: the runner default (Codex, or Claude Opus when Codex is out). The plan sets no `implementer:` key. The
    risk is in Rust geometry in the engine and in research; the window part is two short notes and one count.
  - Projection is off (rule 17). Every observable is this repo's own: engine strokes, SVG paths, pixels, tables, the
    harness's fakes. The one external fact relied on is SVG's default `stroke-linecap: butt`: a path ends exactly at its
    end point, so a gap is exactly as wide as computed. That is a public, stable contract of resvg/SVG.
- **Totals**, recounted from the plan files with `grep`: 40 milestones, 127 units, 512 criteria, 1,570 rows. v24/v25 had
  39, 125, 503 and 1,535. Every unit has at most 8 criteria.
- **The prompt's findings were verified in code** (the plan's "What planning found"):
  - `layer::line_svg` is the one place every guide line is drawn, for every WebP (pieces, Try on, As published, the
    setup picture, the example panels). So the cut lives in the engine, once.
  - Everything is in drawing pixels (`Metrics::for_drawing`), so a gap in line weights is the same share on every
    drawing.
  - A parts line's segments share `spec.id`, so "the same line" means "the same id".
  - The Settings editing canvas (`ViewCanvas.tsx`) draws no guide lines. The cuts show in As published and Try on,
    which are engine renders.
  - The window already refetches on every line change with the prefix `['view','lines',viewId]`. The new key sits under
    it, so the note follows line changes for free.
- **What I did not do.** I changed no code and made no commit. I did not edit the book, `master_plan_illustrator.md`,
  `master_plan_settings.md`, the guide files, another role's files or other phases' tracker rows.

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The book's §24 settles the behaviour. Every detail it leaves open is recorded in §8 (v26) and stated in the
narrative's "Choices made for you". The ones the owner is most likely to notice:
- **The gap's size.** It is 2.5 line weights on each side of the crossed stroke's middle (the book says "about twice the
  line's weight on each side", measured from the crossed stroke's edge). That is about 15 px across at the 1600 px
  export. It is one constant (`CROSSING_CLEARANCE`), so it can be tuned after the try-out.
- **Two dimension lines that cross** are both kept whole, because the book says dimension lines are never cut. The pair
  is still named in Settings.
- **Equal lengths.** When the two guide lines are within 1 px of each other, the later line in the view's order is cut.
- **The suggested side** is given only when the opposite side, on its lowest free row, would shorten the cut line's
  guide lines by more than one tick. Otherwise the note reads "Try <first> on another side or row?".
- **Every settled unpublished drawing is recomposed once** at the next start, crossing or not. It costs no call and does
  not change a drawing without a crossing.

## For the orchestrator (not owner decisions)
- **Two existing tests are re-derived, on purpose** (declared in the plan's "How to work this plan"):
  - `cr37_c7a`: its literal `2` becomes `place::LAYOUT_VERSION`.
  - `cr37_c7c`: its fixture's `layout_version=1` becomes `place::LAYOUT_VERSION`. Under XG6 a version-1 settled
    drawing is now recomposed, so the test keeps its meaning: "a settled drawing at the current version is not
    recomposed".
- **Declared additions (not re-derivations):**
  - the `TryResult` literal in `setup.rs`, and va5b's `result` fixture, gain `crossings: []`;
  - `va3b_mocks.ts` gains `viewExampleCrossings` resolving `[]`;
  - `BlockingFinish` gains `example_crossings`;
  - the command is registered in both lists in `lib.rs`.
  No existing assertion on a stroke, pixel or SVG path changes, because no existing engine fixture has crossing lines
  (XG5's invariant).
- **One reading of the book (§24 rule 1).** "Dimension lines … are never cut" is read as covering ticks and numbers too.
  A guide line always yields to them, whatever the lengths. Only two guide lines compare lengths.
- **One addition beyond the prompt.** A sum line's guide line that runs along the same edge where its parts' dimension
  lines end (Width + Extensions over the leaves, §21 rule 3) is not counted as crossing them (XG2 (e)). Without this,
  every sum line would be cut at its own parts.
- **Other documents made stale** (listed in the v26 notes for you to fold):
  - `master_plan_illustrator.md` §4.1 (the line layer);
  - `master_plan_settings.md` EX and TO (the crossing notes);
  - this master plan's LA6 (layout version 3) and NV6 (the cr37 tests);
  - book `08D` §16 rule 2 (guide lines are now sometimes drawn in pieces).
- **Guide files.** The plan names the exact `02`/`03`/`04` additions for the implementer to make (flow §7A), as earlier
  plan rounds did. Planning did not edit `docs/guide/`.
- **CR32's plan check** gets no new statement. **CR30's read guard** gets `viewExampleCrossings` under READ.

## Files written (full write perimeter)
- **New:**
  - `docs/implementation/plans/CR40_cut_at_crossings.md` (Tracker NOT_STARTED, empty Review log).
  - `docs/implementation/narratives/CR40_cut_at_crossings.md` (planning draft, marked as such; the implementer
    rewrites it).
  - This handoff.
- **Modified:**
  - `docs/implementation/master_plan_corrections.md`:
    - the v26 header paragraph;
    - the §1, §2 and §3 entries;
    - §4.35;
    - §5 XG with the v26 notes;
    - §6 v26;
    - the §7 line;
    - the §8 (v26) points;
    - in §10, the CR40 row, the totals, the per-unit list, and the CR40 dependency and try-out paragraphs.
  - `docs/implementation/phases_corrections.txt`: a comment line plus `CR40_cut_at_crossings`, appended.
- **Not written:** no code, book, guide, STATUS, archgraph or tool state. Nothing is committed. The orchestrator commits
  these files, as with earlier plan rounds.

## Phase map
**CR40_cut_at_crossings** (default implementer, high; after CR39)
- **U1** (5 criteria, 18 rows): XG1–XG6.
  - `cross::strokes` builds the strokes: each extension's whole stroke from LA1's start to 0.4·tick past the line; the
    dimension line in halves around the number; the ticks; the number's box.
  - Crossings: one line never crosses itself, near-parallel strokes do not count, a shared guide does not count, and
    there are four kinds.
  - Which stroke is cut: the longer guide line, or the later line on a tie. A guide line always yields to a dimension
    line, tick or number. Two dimension lines: nothing is cut.
  - The gap: `H = 2.5·lw / |sin θ|`, or the number's box grown by 2·lw. Gaps merge, stubs under 4·lw are dropped, and
    the piece at the line is always kept.
  - `line_svg` draws the pieces, one path each. A drawing with no crossing is byte-identical.
  - `LAYOUT_VERSION` 3: one recompose with no call, published drawings untouched, idempotent.
  - Fixture: the owner's coffee table, 400×300. Width at the bottom (row 0) and Shelf height on the right (row 0); exact
    piece coordinates are derived in the plan.
- **U2** (4 criteria, 17 rows): XG7–XG9.
  - `cross::pairs`: first = the line cut at more crossings; the side is the opposite side when it shortens the cut
    line's guide lines.
  - `Composed.crossings`, `TryResult.crossings`, `example_crossings` / `view_example_crossings` / `CrossingDto` and the
    bindings. No call, no write.
  - The Views page note under the example drawing; Try on's note counts n of m pieces, by majority order, with a side
    only when every piece agrees.
  - Then the guide.
  - Research fixture: va5a's table with the Leg gap at the bottom, row 1. Its guide lines cross Width's dimension line,
    and the suggestion is Top. Rule lines only, so no call.
- Fakes only, no live or paid call.
