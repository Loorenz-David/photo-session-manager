---
plan: corrections_e24
role: plan
round: 1
date: 2026-12-10
---
# Plan CR40: where lines cross, the guide line is cut (changelog E24)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager`, branch `feature/settings-kit` (the
Settings track VA1–VA5b and CR37–CR39 are approved on it; nothing is being built in this tree). The build runs
unattended after you.

## Authority
Book `docs/intention/book/08D_dimension_illustrator.md` **§24 rules 1–4** (RATIFIED with the owner's decision, E24 in
`16_changelog.md`), read with §16 (catalogue lines: slash ticks, number in a gap, light lines; rows), §20 rule 4
(recompose unpublished without a call, published untouched), §21 (Outside/Across, extension lines stop a gap outside
the piece, sum lines), §23 (Beside the part: lands per piece), 08E VA-D14/VA-D15 (As published, Try on), and the
settings master plan (Views page, Try on). The owner saw a sample: no circle or mark at a crossing, just the gap.

## The owner's case
Coffee table "front side" view: Width at the bottom, Outside, its extension lines run from the top's edges (the top
is wider than the legs) down past the legs to the dimension line below the floor; Shelf height on the right, row 0,
its two extension lines run from the leg out to the dimension line. Width's right extension line crosses both Shelf
height extension lines. After CR40: Width's extension line has a gap at each crossing; Shelf height's stay whole
(shorter). In Settings, the example drawing / Try on say "Width and Shelf height cross on N of M pieces. Put Width on
top?" (exact words yours to fix, in this spirit).

## What the orchestrator found (verify, do not trust)
- Drawing of lines: `crates/illustrate/src/lines.rs` (Outside placement, extension lines, Across, the number in a gap)
  and `crates/illustrate/src/layer.rs` (`stacked_rows`, the line layer); `label.rs` may hold the number's box. The gap
  must be computed in the engine from all lines of one drawing (deterministic, pure geometry), after sides (§23 landing)
  and rows are known.
- Recompose: `crates/research/src/illustrator/place.rs` `LAYOUT_VERSION` (= 2, ~407) with `stored_layout_version` /
  `store_layout_version`: the CR36 pattern for "unpublished drawings recomposed once without a call; published
  untouched" — reuse it (bump to 3).
- Settings: `apps/desktop/src/features/settings/dimensions/ViewsPage.tsx`, `ViewCanvas.tsx` (example drawing),
  `TryOnPanel.tsx` (results grid), the Assistant card (`LineCard.tsx`); the example drawing's lines come from the
  backend (`lines_on_example`, `crates/research/src/illustrator/setup.rs`), Try on from `try_on` (~1771).
- Fixtures: `crates/illustrate/fixtures/` (table drawings; CLI `psm-illustrate draw … --values`) for golden-ish
  tests of the gap geometry (assert on the line segments, not pixels, where possible).

## Contract points to decide and name (write them as rules with exact numbers/words)
- What counts as a crossing: extension × extension, extension × dimension line, extension × number box (and the tick
  area); dimension × dimension (possible with Across lines or sums) — decide (e.g. the line nearer the piece stays
  whole) and say why.
- Which is cut: for two extension lines the longer; an extension line always yields to a dimension line or number.
- The gap: size relative to the stroke (§16 weights) at the export size (1600 px long edge, §20), the same on every
  drawing; a gap never leaves a stub shorter than some minimum (merge or drop tiny stubs — decide).
- The output: the line segments the engine returns/draws (a model the tests can assert), the version bump and the one
  recompose; no change to the values, publishing or calls.
- Settings: where the crossing note shows (the example drawing's crossings; Try on's count over the pieces tried),
  its words, when the suggestion names a side (which line to move, to which side: the side where its extension lines
  would be shortest — decide), and that it is never shown in sessions/shooting. Nothing is moved automatically.

## Deliver
1. `docs/implementation/master_plan_corrections.md`: a **v26** section, contract first (a new §5 prefix not used yet,
   e.g. **XG** XG1–XGn — check it is free), the rows wherever the master plan lists milestones.
2. `docs/implementation/plans/CR40_cut_at_crossings.md` (the corrections plan format; enumerated criteria rows with
   boundary tests; `implementer:` the runner default (Codex; Opus when Codex is out) — your call, say why) and the
   planning-draft narrative `docs/implementation/narratives/CR40_cut_at_crossings.md`.
3. Append `CR40_cut_at_crossings` to `docs/implementation/phases_corrections.txt` with its comment line, like CR39's.
4. The guide files in the plan's Guide section (`docs/guide/02_architecture.md`, `03_rules_and_principles.md`,
   `04_change_impact.md`) as the flow requires.
5. Your handoff: `docs/implementation/handoffs/reviewer/handoff_corrections_e24_plan_r1.md` with STATE.

Constraints: no live/paid call in tests (fakes only); publishing unchanged; sides and rows never changed by the app for
a crossing; no mark at a crossing. Aim 2 units (U1 the engine's gaps + recompose; U2 Settings' crossing note).
