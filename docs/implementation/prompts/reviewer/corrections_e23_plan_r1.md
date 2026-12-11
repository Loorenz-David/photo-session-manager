---
plan: corrections_e23
role: plan
round: 1
date: 2026-12-10
---
# Plan CR38 (a set's own views get their example drawing) and CR39 (a line beside the part it measures, E23)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager`, branch `feature/settings-kit` (the
Settings track VA1–VA5b and CR37 are approved on it; nothing is being built in this tree). The build runs unattended
after you. Two phases, in this order: **CR38** (a defect, small) then **CR39** (E23, new behaviour). CR39 needs CR38
approved.

## CR38 — the defect (no book change; a defect against 08E VA-D9 / EX and the sets rules GS)

**Owner's report (work Mac, 2026-12-10):** Bedside Tables, shooting template Original plus one set "Quantity is 1"
(rule Quantity any of 1). With the set open in Settings › Dimensions, the owner created the view "flat front" on Shot 3
(the set's view: Original's Views list is empty). The view shows the shot's photo with "Make the example drawing
(about 3¢)", lines Width and Height "Confirmed · Added in this set", banner "Editing set "Quantity is 1" … 2 added".
No example drawing can be made. The owner's log has **no** `view_setup.example` line for it: the command fails before
any call (nothing paid).

**What the orchestrator found (verify, do not trust):**
- A view a set adds is stored in `dimension_guide_set_views` (ids from `GUIDE_SET_ID_BASE` = 2^40,
  `crates/core/src/mechanisms/dimension_guide.rs:6`, seeded in `crates/infra/src/sqlite/ensure.rs` ~189), not in
  `dimension_guide_views`.
- `crates/research/src/illustrator/setup.rs` `example_photo` (~1017) finds the shot photo with
  `dimension_guide_views v JOIN shooting_templates t ON t.item_type=v.item_type JOIN template_containers c …` → for a
  set's view: no row → `example_begin` (~1039) returns `InvalidValue("the shot has no example photo")`; same in
  `example_finish` (~1157).
- The shot may also be **a shot the set added** (`template_rule_shots`, own `example_file`, ids ≥ 2^40,
  `ensure.rs` ~594, path built like `TemplateRulesService::present`, `crates/core/src/services/template_rules.rs`
  ~279) — `template_containers` does not hold it either. `shot_groups` (`crates/core/src/services/dimension_guide.rs`
  ~1547) is what the page shows (a set's group lists Original containers not left out + its added shots).
- `example_use` (~1287: `SELECT item_type FROM dimension_guide_views WHERE id=?1`) and `example_sources` (~1250: the
  kept-reference join and the recent-pieces query `FROM dimension_guide_views v CROSS JOIN illustrations i ON
  i.view_id=v.id … v.container_id=?2`) ignore set views too: "Use a drawing from a recent piece" cannot work in a set
  and pieces drawn from set views are never offered.
- Look for any other `dimension_guide_views`-only lookup keyed by a view id on the Settings/setup paths (setup.rs,
  `apps/desktop/src-tauri/src/commands/view_setup.rs`, try-on candidates ~1743) and treat it the same way.
- UI: `apps/desktop/src/features/settings/dimensions/ViewsPage.tsx` `makeExample` (~352) / `create` (~368): an error
  goes to `setError` and the page alert (~864); confirm the owner sees a plain sentence when a shot truly has no photo
  (`exampleReason` / `refusalWords` in `words.ts`), not a raw message, and that it is not cleared by the view move.

**Deliver for CR38:** one resolver "the view (Original or a set's) → its item type, template, and the shot's photo
file", where a set's view on an Original container uses that container's photo and one on a shot the set added uses
the set's shot photo; used by example make/finish/use/sources (and any other lookup found). Tests at the boundary
(service level, fakes only, no paid call): example made for (a) a set's view on an Original shot, (b) a set's view on
a shot the set added, (c) an Original view unchanged; Use a drawing offered/used in a set; a shot with no photo gives
the plain sentence. Small: 1 unit.

## CR39 — E23 (book `docs/intention/book/08D_dimension_illustrator.md` §23 rules 1–5, RATIFIED with the owner's decision; `16_changelog.md` E23; 08E changelog E23)

**Owner's report:** seating benches: the Height line was set on the right; in a published drawing the cabinet (the
tall part) stood on the left; on some benches it is on the right. Wanted: a general fix, "not only tuned for seating
benches", the line (and the AI) put it on the correct side.

**Read:** §23 (all of it), §3 Line, §5.3 rules, §16 (rows: no two lines share a side and row; next free row), §20 rule 4
(recompose unpublished without a call, published untouched), §21 (Outside/Across, extension lines stop at the piece,
sum lines), §22 (no value / left out), 08E VA-D11/VA-D12 (setup agent proposal, the view's setup state), the settings
master plan XC (example lines, one call per drawing; XC.4 re-ask only when that line's spec changed), GS (sets).

**What the orchestrator found (verify, do not trust):**
- The side: `LineSide {Top, Bottom, Left, Right}` and the spec's `side` in `crates/core/src/domain/dimension_guide.rs`
  (~40, ~188, `extent(side)` ~252); stored as JSON spec (read with defaults: a new value must read old rows unchanged).
- The engine: `crates/illustrate/src/lines.rs` (`Side`, extent ends ~340 at the bbox edge, Outside placement ~505),
  `crates/illustrate/src/layer.rs` `stacked_rows` (~57), `crates/illustrate/src/ports.rs` (~26). Rows in the guide:
  `next_free_row` (`crates/core/src/services/dimension_guide.rs` ~219, ~336, ~376, ~885).
- Placement per piece: `crates/research/src/illustrator/place.rs` (`place_lines`, the side word ~498, `compose_view`),
  the example call `crates/research/src/illustrator/example.rs` (`EXAMPLE_INSTRUCTION` already asks for the measured
  ends on the piece, not where the line is drawn — the ends tell where the part is).
- The setup agent: `crates/research/src/illustrator/setup.rs` (proposal `side` ~319, ~742, ~1682; its prompt/schema);
  the line card / editor `apps/desktop/src/features/settings/dimensions/LineCard.tsx`, `lineModel.ts`; the session's
  line editor `DimensionLineEditor.tsx` if it offers sides; the canvas (`ViewCanvas.tsx`) and Try on (`TryOnPanel`).

**Contract points to decide and name (you decide; write them as rules with exact numbers/words):**
- How "Beside the part" is stored (e.g. a `follow` flag beside the fallback `side`, or a new side value with the
  fallback kept), and how old rows read.
- "Nearer": measured from the midpoint of the ends to the outline's two edges along the line's cross axis; the
  dead zone around the middle where the fallback is used (a share of the outline's size; pick and justify).
- `extent` lines: "where the piece reaches furthest" — a height: the column(s) of the outline's top-most row; a width:
  the widest row. `gap` / `parts` / sum lines: from their ends (sum: the whole sum's ends).
- Rows on the side it lands: per piece, after sides are decided, rows re-stacked (fixed-side lines keep theirs first?
  decide), never two on one side and row; deterministic.
- The example drawing in Settings: the line drawn on the side its ends there give (fallback in the dead zone).
- The agent: when it proposes Beside the part (ends on one part away from the middle, or its words name a part);
  the editor's words ("Beside the part" with a one-line hint, the fallback shown as "otherwise right").
- A switch of side: no call; unpublished drawings of that view recomposed without a call; published untouched;
  sets change it like any line part; XC.4 must not treat a side change as a reason to re-ask the example call.
- The texts, exact.

**Deliver (both phases):**
1. `docs/implementation/master_plan_corrections.md`: a **v24** section (CR38 rules, e.g. §5 **SV** SV1–SVn) and a
   **v25** section (CR39 rules, e.g. §5 **BP** BP1–BPn), contract first. Add the rows wherever the master plan lists
   milestones.
2. `docs/implementation/plans/CR38_set_view_examples.md` and `docs/implementation/plans/CR39_beside_the_part.md` (the
   corrections plan format; enumerated criteria rows with boundary tests; `implementer:` the runner default (Codex;
   Opus when Codex is out) unless the UI part dominates — your call, say why), and the planning-draft narratives
   `docs/implementation/narratives/CR38_set_view_examples.md`, `docs/implementation/narratives/CR39_beside_the_part.md`.
3. Append `CR38_set_view_examples` then `CR39_beside_the_part` to `docs/implementation/phases_corrections.txt`, each
   with its comment line like CR37's.
4. The guide files in each plan's Guide section (`docs/guide/02_architecture.md`, `03_rules_and_principles.md`,
   `04_change_impact.md`) as the flow requires.
5. Your handoff: `docs/implementation/handoffs/reviewer/handoff_corrections_e23_plan_r1.md` with STATE.

Constraints: no live/paid call in tests (fakes only); publishing unchanged; existing lines keep their fixed side and
existing drawings are untouched unless a line is switched. CR38 aim 1 unit; CR39 aim 2–3 units.
