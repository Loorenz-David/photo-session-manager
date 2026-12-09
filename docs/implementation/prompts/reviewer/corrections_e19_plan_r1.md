---
plan: corrections_e19
role: plan
round: 1
date: 2026-12-09
---
# Plan CR36: lines across what they measure, extension lines that stop at the piece, sum lines (changelog E19)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (branch `feature/corrections-e13`;
CR35 is approved; nothing is being built in this tree). The build runs unattended after you.

## Authority
Book `docs/intention/book/08D_dimension_illustrator.md` **§21 rules 1–4** (with §5.3 line rules and halo, §5.4
numbers, §6 no-call redraws keep approval, §19 rules 1 and 4 (cm, parts lines), §20 rule 4 (recompose unpublished
only)); `16_changelog.md` E19. The owner's screenshots (work Mac): front view leg gap 109 cm drawn under the piece with
long extension lines; side view floor clearance 62.5 cm whose upper extension line starts at the apron's bottom in
the middle and crosses the leg; extended view total 95 cm = 47.5 + 47.5 where the owner wanted width + extensions.

## What the orchestrator found (verify, do not trust)
- **Extension lines:** `crates/illustrate/src/lines.rs` ~163 `extensions: [((f64,f64),(f64,f64)); 2]`, built ~362 as
  `[(ends.a, u), (ends.b, v)]` — they start at the measured ends; `layer.rs` ~159 draws them. Rule 1 needs the
  drawing's outline (the alpha mask the placement already uses, MC-DI2) at composition time.
- **Rules and specs:** `crates/core/src/domain/dimension_guide.rs` `LineRule { Extent, Gap {at, pick}, Spots {a, b},
  Parts {part, total} }` (~82), `GuideLineSpec { rule, side, row, … }`; placement in `crates/illustrate/src/lines.rs`
  and `crates/research/src/illustrator/place.rs` (`drawn_lines`, `label_for`, the parts placement of CR34 LC6);
  stacking `layer.rs` `stacked_rows`, `canvas_margin`. Guide storage `crates/infra/src/sqlite/guide.rs`; specs are
  stored as JSON (check whether a new field needs a migration or reads with a default). Sets (IC2 GS) store line
  changes by id.
- **Line editor:** `apps/desktop/src/features/settings/DimensionLineEditor.tsx` (rule choice, the parts "Show the
  total" switch of CR34 U4, preview on the example picture), Place points (IC4) lists lines by name.
- **Recompose:** CR35's reshape path (recompose unpublished sessions without a call, once, approval kept, not during a
  publish) is the model for the update-time switch of rules 2 and 4: reuse it rather than writing a second one.
- **Values:** sum lines need several fields' values: `ValuesSnapshot`, `values_snapshot` per illustration (keyed by
  field key; CR34 LC4 (e) re-keys it on a field change), `redraw_values` decides which value changes concern a drawing:
  a sum line's dimensions must all count.

## What the plan must settle (delegated choices, record them in §8)
- **One milestone `CR36_lines_across_and_sums`**, `depends_on: [CR35_export_shape]`, difficulty high, units ≤ 8
  criteria each, e.g. U1 extension lines stop at the outline (engine only); U2 placement Outside/Across in spec,
  engine and editor, gap default and height handle; U3 sum lines (spec, value, name, missing-value card text, redraw
  on any member change, editor "Sum of…"); U4 the update-time migration (existing gap lines → Across; parts totals →
  sum lines; recompose unpublished via the CR35 path) and the guide notes. Decide the exact gap (rule 1), the exact
  opening-height definition for an Across gap and how it is stored (share of the opening, 0–1, default 0.5), the
  JSON shape of `placement` and `sum_of` (dimension ids), how a sum line coexists with the "one dimension per view"
  rule, and the card text for a missing member (book: "Width + Extensions: Width has no value").
- **Tests:** engine: an end inside the outline gets an extension line starting at the outline + gap on its side (the
  side-view clearance case), an end outside starts at end + gap; an Across gap on a tapered-leg fixture sits at the
  opening's middle with ends on the inner edges at that height and no extension lines; a sum line Width 126.8 +
  Extensions [47.5, 47.5] reads `221.8 cm`; a missing member gives the card text and no line; a member change redraws
  with no call; the migration switches gap lines and converts a parts total (in the Original and in a set) and
  recomposes an unpublished drawing but not a published one, writing no `session_changes`. Existing illustrator
  suites stay green or are re-derived and named in the handoff.
- **Guide:** `docs/guide/04_change_impact.md` (placement and sum lines ↔ engine, editor, redraws).
- **Narrative try-out** (work Mac): the same table: the front gap drawn across the legs mid-height, the side
  clearance's extension lines outside the legs, the extended view with a Width + Extensions sum line reading the
  extended length.

## Write
- `docs/implementation/plans/CR36_lines_across_and_sums.md` (Tracker NOT_STARTED, empty Review log, layout of
  `plans/CR35_export_shape.md`).
- `master_plan_corrections.md` → **v22** (header line citing E19; a §5 family **LA**; §4 names; §6 texts; §8 points;
  §10 sequencing and totals). Build on v21.
- `docs/implementation/phases_corrections.txt`: an E19 comment line in the style of the E18 line and the line
  `CR36_lines_across_and_sums` after `CR35_export_shape`.
- `docs/implementation/narratives/CR36_lines_across_and_sums.md` in the style of `narratives/CR35_export_shape.md`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e19_plan_r1.md`: files written, CR36 in five
  plain lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e19_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
