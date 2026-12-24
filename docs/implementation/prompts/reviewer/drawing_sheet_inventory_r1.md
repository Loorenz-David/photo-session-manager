---
plan: drawing_sheet
role: inventory
round: 1
date: 2026-12-24
---
# Mechanism inventory: E48 drawing sheet + E49 dimensions when the session is created

Repository root: this checkout, branch `feature/drawing-sheet`. Read `docs/process/flow.md` first (project rules),
then `docs/guide/README.md` and `docs/guide/03_rules_and_principles.md`, `04_change_impact.md`.

**Scope: only the amendment ratified 2026-12-24.** Read:
- `docs/intention/book/08D_dimension_illustrator.md` §32 (E48), plus the sections it amends or relies on (§5.4, §6,
  §10, §16, §18, §19, §20, §21, §23, §28.4–28.5, the E6 detail views) and MC-DI1…DI5;
- `docs/intention/book/10I_measuring_tape.md` §Dimensions when the session is created (rules 17–22, E49), plus
  MC-MT6, MC-MT7, MC-MT9, MC-MT12 and the E43 rules 11–13 it amends;
- `docs/intention/book/10G_shooting_templates.md` §11 and the E49 note; `04_workflow_and_scenarios.md` S-B;
- chapter 16 entries E48, E49; chapter 14's M-DI and M-MT rows.
Do not reopen product semantics; the owner decided them (views keep free-text names, no view type; no "needs
check" for sizing; the drawing is fitted exactly to its numbers).

**Ground every mechanism in the code as it is**, chiefly: `crates/illustrate/src/{compose,layer,lines,mask,frame,
framed,encode,measured,backstop}.rs`, `crates/research/src/illustrator/{actions,place,run,setup,config,files,
trigger}.rs`, `crates/core/src/domain/dimension_guide.rs`, the measuring run (tape service / MC-MT code), the
New session picker and phone New session flow (`apps/desktop/src/features/workspace/PickerDialogs.tsx` and the
phone app), the template rule resolution (10G §11), and the Shopify publish of the drawings field.

**Inventory** every load-bearing mechanism the amendment relies on and rank by silent-failure risk. At least:
- a view's size in cm from its lines (which lines qualify per axis, parts totals and sum lines, legacy Dimension
  fields, set differences, aligned/across lines excluded?) and the "cannot be sized" refusal;
- scale groups (`px_per_cm`, the extended-table group rule, detail views), the "seen from above" field rule and its
  edge cases (same field on both axes, a field shared by front and top);
- the exact fit (silhouette box → target box, independent x/y scale, rounding), how placed/model points and the
  owner's framing (§28.5) pass through it, interaction with the backstop;
- the sheet layout: fixed metrics in sheet pixels, row offsets per side, label placement for across lines, the
  safe-area search (0.01 px/cm), determinism (same inputs → byte-identical PNG), PNG sRGB encoding, file hashes and
  the existing `webp_sha` storage, recomposition triggers (value change, guide change, set change) and published
  sessions (§18, "Redo published drawings");
- E49: the measuring sequence started by New session (Mac and phone), the page-skip rule, which fields leave
  Properties, the measure-first order, live set re-resolution replacing the snapshot (run state, `drawings_rev`,
  current-step rule, hidden steps keep values), required values and the Open session gate, "Dimensions to take",
  the illustrator's "Waiting for measurements" state and its automatic start.

For each risky mechanism write a contract-grade definition **into the book as a lettered contracts section**:
add `MC-DI6…` to 08D (or a new lettered chapter if long; never renumber) and `MC-MT15…` to 10I; amend the existing
contracts they change in place with a dated note. Register invariants in chapter 14 (M-DI8…M-DI12 as proposed in
§32 point 13, plus any new `M-DI`/`M-MT` rows), update the rows in `intention.md`, and add a changelog entry E50 in
chapter 16 (and 08D's own changelog).

**Contradictions** you resolve yourself are listed for owner ratification in the handoff. Anything only the owner
can decide is a decision card (keep them few; recommend an answer for each).

Handoff at `docs/implementation/handoffs/reviewer/handoff_drawing_sheet_inventory_r1.md` (frontmatter
`plan: drawing_sheet`, `role: inventory`, `round: 1`, `state`, `date`, `actor`): inventory table (mechanism / risk /
contract status), what you added to the book, resolved contradictions, `⚠ OWNER DECISIONS REQUIRED (n)`.
Commit nothing; the orchestrator commits.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_drawing_sheet_inventory_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
