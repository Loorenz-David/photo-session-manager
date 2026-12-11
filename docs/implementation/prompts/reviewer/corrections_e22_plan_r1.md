---
plan: corrections_e22
role: plan
round: 1
date: 2026-12-10
---
# Plan CR37: a line with nothing to draw never blocks a drawing (changelog E22)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager`, branch `feature/settings-kit` (the
Settings track VA1–VA5b is approved on it; nothing is being built in this tree). The build runs unattended after you.

## Authority
Book `docs/intention/book/08D_dimension_illustrator.md` **§22 rules 1–3** (RATIFIED by the owner's decision, E22 in
`16_changelog.md`), read with §6 (no-call redraws keep approval; hand points kept until the guide line changes), §19
(Required switch; decimal/list values), §21 rule 3 (a sum line with a member without value is not drawn), and the
settings track's `master_plan_settings.md` §5 XC (example lines, one call per drawing; XC.4 re-ask only when that
line's spec changed) and GS.7. The owner's screenshots: Settings › Dimensions › Side Tables › "side flat" with lines
Shelf height (not required) and Depth; a stool's drawing from that view showing only 46.5 cm with "Needs points",
"Show where "Shelf height" goes", buttons Place points and Remove.

## What the orchestrator found (verify, do not trust)
- **The state:** `crates/research/src/illustrator/place.rs` `view_outcome` (~985, DI3.7): any `placed` entry not
  placed → `NeedsPoints` with `first_unplaced_reason` (~715). `compose_view` (~1048) builds `placed` for every guide
  line of the view; `shown_values` (~1027) already filters the values a view shows; `drawn_lines` / `label_for`
  (~920) decide what is drawn. A line without a value appears never to be drawn but still counts as unplaced.
- **Placement and calls:** `place.rs` `place_lines` (~432), `needed_spots`, `parts_questions`; `actions.rs` ~287–520
  (`human_points` from the row's `human_points`, `may_queue`, the place run). VA5a added the example call
  (`crates/research/src/illustrator/example*.rs` or nearby; find it) — §22 rule 1 says no spots/example call for a
  line without value, and one place run for that piece when its value comes.
- **Required:** `crates/core/src/domain/dimension_guide.rs` `GuideDimension.required` (~12); sets may change it (IC2
  GS) — use the effective guide.
- **Hand points (the model for "Not on this piece"):** stored per illustration in `human_points` (JSON), commands
  `illustration_points_set` / `illustration_points_reset` (`apps/desktop/src-tauri/src/commands/…`, bindings), reset
  when the guide line changes (GS.7 / §6). A "left out" mark should live beside them (same storage and lifetime),
  e.g. a per-line `left_out` entry, read with a default so existing rows need no migration (check `ensure.rs`).
- **The card:** `apps/desktop/src/features/workspace/DimensionCard.tsx` (`needs_points` → actions `['place',
  'remove']` ~64; labels ~25; reason ~47; buttons ~128) and the large view (the "SIDE FLAT · 2 of 2" overlay with
  Needs points / Drawing / Photo — find its component). The left-out state shows "<name> is left out · Show it again".
- **Values:** the piece's values snapshot (`ValuesSnapshot`); "no value" = absent or empty (a list with no entries;
  decide and name it).

## Deliver
1. `docs/implementation/master_plan_corrections.md`: a **v23** section (contract first: name the rules, e.g. §5
   **NV** NV1–NVn, with exact behaviour for: no value → not placed/drawn/unplaced, no call; value arrives → rule line
   placed in the recompose, spots/example line one place run; sum lines per §21.3; "Not on this piece" only for
   not-required, stored like hand points, kept through Redraw/recompose/value change, reset when the guide line
   changes, undone by "Show it again"; publish unchanged; the texts exact). Add the CR37 rows wherever the master
   plan lists milestones.
2. `docs/implementation/plans/CR37_nothing_to_draw.md` (the corrections plan format; enumerated criteria rows with
   boundary tests; `implementer:` the runner default (Codex; Opus when Codex is out) — or `fable` if the UI part
   dominates; your call, say why), and `docs/implementation/narratives/CR37_nothing_to_draw.md` (planning draft).
3. Append `CR37_nothing_to_draw` to `docs/implementation/phases_corrections.txt` with its comment line, like CR36's.
4. Keep the guide files in the plan's Guide section (`docs/guide/02_architecture.md`, `03_rules_and_principles.md`,
   `04_change_impact.md`) as the flow requires.
5. Your handoff: `docs/implementation/handoffs/reviewer/handoff_corrections_e22_plan_r1.md` with STATE.

Constraints: no live/paid call in tests (fakes only); no change to publishing; existing drawings: recompose only what
the rules require (an unpublished drawing now blocked only by value-less lines may be recomposed without a call;
published ones untouched, as §20 rule 4). Small phase: aim for 2 units.
