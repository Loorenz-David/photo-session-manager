---
plan: illustrator
role: plan
round: 2
date: 2026-12-07
---
# Plan the illustrator corrections after first use (08D §16, changelog E9) — two milestones

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-illustrator` (git worktree, branch
`feature/illustrator-corrections` from `origin/main` 9f27a4a1, where ID1–ID4 and the corrections track CR1–CR25 are
merged; never touch the `main` checkout, `STATUS.md` or other tracks' files). The build runs unattended right after
you: every plan must be executable without a question; anything the book leaves open is a **Delegated choice** or an
implementer **Assumption**, never a card, unless it is a material semantic change.

## Context
- Contract: `docs/intention/book/08D_dimension_illustrator.md` **§16** (six items), changelog **E9**; the rest of 08D as
  built (ID1–ID4 approved, plans in `docs/implementation/plans/ID*.md`, contracts in `master_plan_illustrator.md` §5).
  10G §11–§12 and §15 (template rules, sets as differences, a set's own photos) and the 10G note dated 2026-12-07.
- Process: `docs/process/flow.md` §10 (milestones of units), §4, §7A. Track memory `docs/implementation/STATUS_illustrator.md`.
- Evidence (read): `docs/intention/evidence/dimension_illustrator_spike.md` §"Cheaper style call";
  `docs/intention/evidence/local_illustrator/house_look_sample.jpg` (the owner-approved look, minus the ground shadow);
  `tools/spikes/dimension_illustrator/house_look.py` (the R&D mock: palette snap with ink blends, catalogue dimension
  lines — starting code, not production), `prompt_v3.txt` (the sample prompt; the shipped text drops its shadow
  sentence, 08D §16 item 1). Fixtures: `crates/illustrate/fixtures/drawings_full/` (README there): three full-colour
  answers of the old style (`*.v2.webp`) and three of the new (`*.v3.webp`); the old `drawings/` set is quantized and
  has lost its outlines — do not use it to test outline survival.

## Shaper's findings (verified, cite them in the plans)
1. **Outlines erased** — `crates/illustrate/src/compose.rs` `compose()` reduces the drawing with
   `encode::reduce_colours(.., MAX_COLOURS - line_colours)` before the line layer; on `drawings_full/sideboard_front.v2.webp`
   the palette goes to a dozen off-white fill shades and the outline (~#262626) maps to fill. Replace that reduction for
   the drawing by the **house palette snap** (08D §16 item 1); keep the line layer's own colours. The WebP stays ≤ 16
   colours and lossless.
2. **Old style text** — `crates/research/src/illustrator/config.rs` `StyleSettings` default instruction (the old prompt);
   `ImageModel::default` quality `medium`. Saved settings migrate per 08D §16 items 1 and 3 (old shipped text → new text;
   saved `medium` equal to the old default → `low`; edited values kept). Say how "equal to the old default" is detected.
3. **Starting lines by position** — `crates/core/src/services/dimension_guide.rs` view create (~:188: first dimension →
   `Bottom`, second → `Right`); `apps/desktop/src/features/settings/DimensionLineEditor.tsx` Add line (~:221: always
   `side: 'bottom', row: 0`). The owner's sideboard guide (Height, Width, Depth in that order) got Height at the bottom
   and Width on the right; the side view got Height and Depth both bottom/row 0, drawn on top of each other.
4. **Large view never closes on a photo pick** — `apps/desktop/src/features/workspace/DimensionsStrip.tsx` holds
   `openView` state; nothing clears it when the active photo changes; `DimensionStage.tsx` mounts over the stage
   (`Stage.tsx` `DIMENSION_STAGE_ROOT`); its action row is clipped at the window's bottom (owner screenshot).
5. **Shot picker** lists only the Original's containers (`dimension_guide.rs` ~:59 checks `template.containers`); set
   shots (`template_rule_shots`, ids from `RULE_SHOT_ID_BASE` 2^40, `crates/infra/src/sqlite/ensure.rs`) and set photo
   replacements (10G §15) are unknown to the guide.

## Milestones
1. **`IC1_look_and_defects`** (`depends_on: [ID4_publish]`): 08D §16 items 1–5. Engine (`crates/illustrate`: palette
   snap in place of the drawing's colour reduction; the catalogue line style in `layer.rs`/`label.rs`/`compose.rs` —
   ticks, gap label, extension lines, sizes, colours; stacking of lines sharing a side and row), research illustrator
   config defaults and migration, guide service starting lines and Add line row choice and the refusal of a shared side
   and row (error code through `Error::code_and_data`), the large view fixes. Re-derive the ID2·C0 rows (line
   luminance, label pixels, highlight only when highlighted) for the new colours rather than deleting them; the outline
   rows assert the **drawing's** outline survives on `drawings_full/*.v2.webp` and `*.v3.webp` (e.g. share of dark
   pixels kept, measured against the source), and that no colour outside the palette (plus line colours) appears.
2. **`IC2_guide_sets`** (`depends_on: [IC1_look_and_defects]`): 08D §16 item 6. Storage of a set's guide differences
   (additive tables in `ensure.rs`, keyed by the template set id; never a numbered migration), the resolution of the
   effective guide for an item (the template's own set choice — reuse the shared property-rules mechanism and the
   placement's set in use; do not re-implement "narrowest wins"), view sources on set shots through
   `template_placement::session_view` (a set's shot is a valid source), the illustrator's trigger and run reading the
   effective guide, redraw/out-of-date behaviour when the set in use changes (08D §16 item 6 last bullet), and the
   Settings → Dimensions screen: set switcher (Original first) like Shooting templates, Changed/Added markers, Leave out
   / Bring back, and the shot picker with example thumbnails grouped by set. Commands, `AppEvent` and bindings as needed.
   Keep the screen simple and in the existing style (the owner: "simple and easy system to use").

## Constraints
- Implementers: Codex by default (runner; Claude Opus if Codex runs out). Projection off. `difficulty: high` for IC2.
  Ordered units ≤ 8 criteria each, a `CHECKPOINT (not approved):` commit per unit, one review and one fix budget per
  milestone, one narrative each (flow §10).
- Tests at boundaries; no OpenAI, Shopify, Capture One, camera or phone in any test; fakes and fixtures only. Engine
  tests use `drawings_full/`. The Vision test may fail inside the Codex sandbox only (environmental, not a block); a git
  `index.lock` refusal is environmental too.
- Additive schema only; old guides keep working unchanged (an item type without sets behaves exactly as today).
- Guide (`docs/guide/`): 02 (engine look, guide sets), 04 (guide ↔ template sets coupling; palette ↔ style text), 03 if a
  hard rule is added. Amend `master_plan_illustrator.md` §5 contracts (dated, citing E9): house palette, line style,
  starting lines, guide sets resolution. Append both ids to `docs/implementation/phases_illustrator.txt`.
- Manual try-out per milestone in the owner's words, on the work Mac: re-draw a sideboard (Redraw on the card) and see
  the colours and the new lines on a white page; make a new view and see width at the bottom and height on the right;
  Add line for Height on the side view lands on the right; click a photo while a drawing is open; (IC2) a Sideboards set
  "Width greater than 180 cm" with its own side shot and an extra dimension, chosen in the picker by picture.

## Write
- `docs/implementation/plans/IC1_look_and_defects.md`, `docs/implementation/plans/IC2_guide_sets.md` (format as
  `plans/ID2_guide_runs_strip.md`, empty Review log, Tracker NOT_STARTED); amend `master_plan_illustrator.md`; append to
  `phases_illustrator.txt`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_illustrator_plan_r2.md` (as r1): files written, each milestone in
  five plain lines, size, `⚠ OWNER DECISIONS REQUIRED (n)` (expected 0).
Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_illustrator_plan_r2.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
