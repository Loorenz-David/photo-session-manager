---
plan: ID3_screens
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-07
actor: opus (pipeline-reviewer)
---
# Review — ID3_screens, round 1

**Gate.** Tracker showed `IMPLEMENTED`; checkpoints `333aa7c1`, `800fbf6f`, `77088ed4`, `fabb61be`, `21ef4a95`,
`0e876998`, `cb6ab64b`, `728771f3` exist in `git log`. Gate passed.

**Verdict: CHANGES_REQUESTED** with one blocking finding (B1). Everything else holds.

## Verified correct

**Perimeter.** `git diff --stat 333aa7c1^ 728771f3`: 35 paths, equal to the handoff's "Files changed" (frontend new
and edited, backend edited, guide files, plan, handoff). No extra or missing path. `src/test/select.ts` predates the
phase (`18e1f7d3`), as the handoff implies.

**Checks (plan Review mode, run once, on the host).**
| Command | Result |
|---|---|
| `cd apps/desktop && npx vitest run src/features/settings src/features/workspace` | 47 files, 333 tests passed |
| `npm run typecheck` | clean |
| `cargo fmt --all -- --check` | clean (the implementer's stamp had fmt failing before its fix commit) |
| `cargo test -p psm-testkit --test suite illustrator::` (backend commands were added) | 24 passed |
| `cargo test -p psm-research --test engine id2_after::` (where the new engine tests live) | 26 passed |
| `cargo test -p psm-desktop --lib id2_c29c` (the five new commands answer `research_unavailable`) | 1 passed |
The implementer's full-suite stamp (workspace 2955 passed, clippy clean, `npm test` 1333 passed) stands; the only
later change was whitespace (rustfmt), confirmed clean above.

**Rows, by reading the production code and its test.**
- **U1 (C1–C6).** Nav order puts Dimensions right after Shooting templates; no template → "Make a shooting template
  first" with a link that switches the section; each mutation renders the returned guide and shows "Saved"; the add
  list offers only eligible fields not yet added; label/hint/required go to `dimension_guide_dimension_update`;
  reorder via dnd-kit `onDragEnd` → `dimensions_reorder([2,1])`; removal of a used dimension asks first naming the
  views (from `dimension_guide_dimension_usage`), cancel makes no call; `field_missing` says so on the row; segment
  labels "Front · details · shot 1" in guide order; ＋ offers "New view" / "Detail view of <root>"; detail view shares
  the root's container; view remove asks with the sessions wording; reference block "Kept 4 Dec" / remove / none.
- **U2 (C7–C11).** `lineSummary` gives "Outer edges · bottom · row 1" (1-based); selection outlines list row and
  example line; Placed-by Gap sends DI2.1 defaults `{at 0.10, pick outermost}`; 25 % → 0.25, widest, `{nth: 2}`;
  two named spots default to aligned, a floor end forces straight and disables Aligned; `invalid_value` shown next to
  its field with the list unchanged; side/row sent 0-based; flip; direction follows the segment; ＋ Line adds an
  extent-bottom-row-0 line and offers only dimensions not in the view; remove line; example photo / placeholder /
  reference render with highlight.
- **U3 (C12–C16).** Illustrator after Writer, hidden with Research; toggles save `{auto}` / `{needs_approval}`;
  corrections 3 saved, 25 shows the server's refusal; instruction saved on blur; Reset saves the style without an
  instruction and the engine answers the shipped text (`StyleSettings` is `#[serde(default)]` with
  `STYLE_INSTRUCTION`, verified in `illustrator/config.rs`); examples add via the new `illustrator_example_add`
  (PNG/JPEG sniffed, stored in the research file store), disabled at 3, remove; Numbers row has no control; models and
  prices editor; blank model refused with nothing else changed; "Dimension drawings key" travels on the integration
  patch, its refusal is recognised by the real engine message (`InvalidValue("dimension_illustrations_key")`,
  `crates/integrations/src/lib.rs:308`) and shown on the field; empty key saved empty; engine missing shows the
  engine's "Research is not available"; loading state; refused save reverts the field with a toast.
- **U4 (C17–C22), except R1-1.** Card pills, words and action lists match 08D §7.1 row by row; Approve stays on a
  needs-check drawing even with approval off (HD2) and is hidden on to-check when approval is off (design page:
  "hidden when approval is off in Settings"); the first drawing of a view is cancelled by session + source photo
  (`illustration_cancel_source`); removed card → Draw → `illustration_draw(session, view)`; Remove asks first; Use
  other attempt → `illustration_use_other`, which now clears approval on every view of that drawing (engine test
  `id3_c19c_use_other_attempt_clears_approval`); large view with Drawing/Photo switch on the source photo, the style
  note under the stage, Approve the only primary (Place points on needs-points); Esc/Close leave the strip as it was;
  guide order; no cards → no section; `illustrations_changed` updates cards without closing the open view; keyboard
  reachable buttons; pills carry their state as text.
- **U5 (C23–C28).** Place points loads the drawing layer alone (`illustration_points_get`, points normalised to its
  frame) and shows names only; click order end 1 → end 2; `toNormalised` handles letterboxing and clamps (the one unit
  test, pure); drag on a 500 px view moves `a.x` by 0.1; a straight right-side line stays drawn vertical; Reset points
  → `illustration_points_reset`; Cancel sends nothing; two unplaced lines stepped "1 of 2 · Seat height" … Done sends
  both; Photo is reference only; Send back texts, "2 of 5 today", empty note disabled, limit disabled and
  `correction_limit` said, other failure keeps the note; Keep as guide toast "Kept as the Front guide for Dining
  tables", replace dialog, Replace → `keep_as_guide(id, true)`, Keep current → no second call; not offered on
  needs-check or removed.

**Review-mode reads.** No screen writes a number into a drawing or into a note (Place points shows names; Send back
adds nothing to the photographer's text). Every action button maps to the §4.6 command 08D §7.1 names. Texts
spot-checked against the design page (19 strings, all present except "None kept yet", where the page is silent).

**Hard constraints H1–H8.** No external write (H1); no RAW or capture-folder file touched (H2); no new pixel work
outside the illustrator's own drawing layer, which 08D owns (H3); Tauri commands are one-line delegations to
`IllustratorApi` (H8); the drawings key lives in the integration settings, not core (H7). No secrets, no live
services in tests.

**Assumptions (handoff 1–17).** None contradicts 08D or the plan. They go to the owner in plain words when the phase
is approved. Assumption 9's second half ("the words are built from the first unplaced name: `Show where "Seat top"
is`") rests on a misreading of the DTO and is R1-1.

## Findings

### R1-1 · B1 · route: production — the needs-points words name the dimension, not the spot
- **What is wrong.** `wordsOf` in `apps/desktop/src/features/workspace/DimensionCard.tsx` (line 44) builds
  `Show where "${card.unplaced[0]}" is`. The card's `unplaced` is the list of the view's **line names**, which are
  dimension labels (`line_name` in `crates/research/src/illustrator/actions.rs:888`; api doc "The names of the
  view's lines that could not be placed"). The spot name reaches the screen only in `card.reason`, which the engine
  sets to exactly `Show where "<spot>" is` (`place::show_where(first_missing_spot(..))`, asserted by
  `id2_c19b_spot_not_found_needs_points`: `Show where "top of the seat at its front edge" is`). So a chair's Side card,
  and its large view, say `Show where "Seat height" is` instead of naming the spot the photographer must find.
- **Authority.** Plan rows ID3·C17(c) ("text Show where "Seat top" is", the unplaced spot) and C20(c); the plan's
  "Carried from ID2" U4 bullet 2 ("uses the unplaced **spot's** name … not the dimension's … fix ID2's strip text if
  it differs"); 08D §7.1 ("Show where …").
- **Why the test passes.** `id3_c17c_needs_points_card` and `id3_c20c_…` put `unplaced: ['Seat top']`, a spot name in
  a field that carries dimension names, so the test cannot tell the two apart.
- **Correction.** For `needs_points`, show `card.reason` (it is the engine's `Show where "<spot>" is`); keep the
  present generic text as the fallback when `reason` is null. Give the two row tests the DTO's real shape
  (`unplaced: ['Seat height']`, `reason: 'Show where "Seat top" is'`) and assert `Show where "Seat top" is`.
- **Files the fix may touch.** `apps/desktop/src/features/workspace/DimensionCard.tsx`,
  `apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx`, and
  `apps/desktop/src/features/workspace/__tests__/id3_place_send_keep.test.tsx` only if a fixture there depends on it.

## Notes written to backlog
Written to `docs/implementation/backlog_illustrator/ID3_screens.md` (the plan's Review mode names this file for the
milestone's notes, in place of the generic `docs/implementation/backlog.md`):
1. Strip actions (Approve, Redraw, Draw, Cancel, Remove) fail silently when the engine refuses.
2. Place points cannot correct a placed line while another line of the view is unplaced.
3. Line editor shows schematic lines and has no drag (08D §5.1); no row asked.
4. The needs-check band outline is not drawn; the list carries no band.
5. A missing example copy shows a broken thumbnail (`illustrator_examples` falls back to a `.jpg` path unchecked).
6. The large view is not modal (no focus trap / `aria-modal`).

## Lessons for the plans
- A carried item that depends on which DTO field holds a value ("the spot's name, not the dimension's") should name
  the field (`IllustrationCard.reason`, not `.unplaced`). The implementer read `unplaced` as spot names; the fixture
  repeated the misreading, so the row test could not catch it.

## Probe declaration
No production file was edited, not even temporarily. One throwaway test (a new file outside the repo's test folders)
was attempted and refused by the session's permissions before anything was written; no file was created. Files this
session wrote: this handoff, `docs/implementation/backlog_illustrator/ID3_screens.md` (new), and in
`docs/implementation/plans/ID3_screens.md` the Tracker line and one Review log entry. No database or state touched.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
