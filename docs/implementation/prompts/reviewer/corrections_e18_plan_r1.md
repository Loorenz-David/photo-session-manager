---
plan: corrections_e18
role: plan
round: 1
date: 2026-12-09
---
# Plan CR35: the exported drawing's shape is a setting, square by default (changelog E18)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager` (branch `feature/corrections-e13`; CR34
is approved and its shop-read follow-up fix is committed (aaaafef6); nothing is being built in this tree). The build
runs unattended after you.

## Authority
Book `docs/intention/book/08D_dimension_illustrator.md` **§20 rules 1–5** (with §5.2 settings read live, §6 value
redraws keep approval, §8 reference drawings, §18 published sessions); `16_changelog.md` E18.

## What the orchestrator found (verify, do not trust)
- **Composition:** `crates/illustrate/src/compose.rs` `ComposeOptions { max_edge, … }` (default 1600) and `compose`:
  canvas = drawing + `canvas_margin` (`crates/illustrate/src/layer.rs` ~88) on every side, then resized so the long
  edge is `max_edge` (Lanczos3), `snap_house`, the line SVG rendered at the same scale, label positions scaled
  (`scale_x`, `scale_y`). The frame (rule 2) belongs here: fit the composed canvas inside `shape` at `max_edge`,
  centred, transparent remainder; lines and labels move with it. The engine has no PSM dependency (HD7): the shape is
  an engine option, not a settings read.
- **Caller:** `crates/research/src/illustrator/place.rs` ~752 builds `ComposeOptions` with `max_edge: 1600`; every
  composition path (first delivery, `redraw_lines`, `redraw_values`, Place points, corrections) must pass the shape.
- **Settings:** `crates/research/src/illustrator/config.rs` `IllustratorSettings` (defaults ~144, validation ~250 with
  error texts), Settings UI `apps/desktop/src/features/settings/IllustratorSection.tsx`; the settings file slot is
  `illustrator`; bindings regenerate with `cargo test -p psm-desktop export_bindings`.
- **Recompose on change (rule 4):** the no-call recompose exists (`illustrator/actions.rs` `redraw_values` ~289,
  `redraw_lines`); find how a settings change is noticed today (settings are read live: is there a change hook or a
  turn of the illustrator service that could compare the composed shape with the setting?). Record in each
  illustration what shape it was composed with (stored, or derived from the WebP's size) so "needs recompose" is
  decidable and idempotent. Published sessions (`sessions.published_at IS NOT NULL`, CR33) are never recomposed by
  this path; their next recompose for another reason uses the current shape. A recompose of an unpublished session
  writes no `session_changes` row (CR33 writes those only for published sessions: verify).
- **Card / large view:** they show the stored WebP (check `apps/desktop/src/features/` illustration card and large
  view CSS: an `object-fit` or fixed aspect there could hide the new shape).
- **Reference drawings (§8):** find where Keep as guide stores its picture; it must not go through the reshaping.

## What the plan must settle (delegated choices, record them in §8)
- **One milestone `CR35_export_shape`**, `depends_on: [CR34_lengths_in_cm]`, difficulty medium, one or two units,
  ≤ 8 criteria each: (U1) the engine frame + the setting + every compose path passes it; (U2) recompose on change for
  unpublished sessions, the card/large view, the guide notes. Exact setting values and labels: `1:1` (default), `4:5`,
  `2:3`, `3:4`, `4:3`, `3:2`, `as_drawn`; UI labels "Square (1:1)", "Portrait (4:5)", "Portrait (2:3)", "Portrait
  (3:4)", "Landscape (4:3)", "Landscape (3:2)", "As drawn" (or better ones: record).
- **Tests:** engine: each shape gives exact output dimensions (1600×1600, 1280×1600, 1067×1600, 1200×1600, 1600×1200,
  1600×1067; As drawn unchanged from today) and the transparent remainder; a label's position stays on its line after
  the fit (no drift); settings validation of an unknown shape; a setting change recomposes an unpublished session's
  drawing with no model call and keeps approval, leaves a published one untouched and writes no `session_changes`;
  the next value redraw of the published one uses the new shape. Existing illustrator suites stay green (fixtures that
  assert today's dimensions follow `as_drawn` or are re-derived and named in the handoff).
- **Guide:** `docs/guide/04_change_impact.md` (the shape setting ↔ every compose path) if it fits.
- **Narrative try-out** (work Mac): Settings → Illustrator shows Exported shape = Square; an unpublished table's
  drawing becomes 1600×1600 with no cost; a published one keeps its shape; changing to 4:5 and back.

## Write
- `docs/implementation/plans/CR35_export_shape.md` (Tracker NOT_STARTED, empty Review log, layout of
  `plans/CR33_published_not_drawn.md`).
- `master_plan_corrections.md` → **v21** (header line citing E18; a §5 family **ES**; §4 names; §6 texts; §8 points;
  §10 sequencing and totals). Build on v20.
- `docs/implementation/phases_corrections.txt`: an E18 comment line in the style of the E17 line and the line
  `CR35_export_shape` after `CR34_lengths_in_cm`.
- `docs/implementation/narratives/CR35_export_shape.md` in the style of `narratives/CR34_lengths_in_cm.md`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_e18_plan_r1.md`: files written, CR35 in five plain
  lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_corrections_e18_plan_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
