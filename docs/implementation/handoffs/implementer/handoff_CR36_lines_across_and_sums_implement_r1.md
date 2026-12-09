---
plan: CR36_lines_across_and_sums
role: implement
round: 1
state: DONE
date: 2026-12-09
actor: codex (U1–U3, gpt-6-sol) + claude-opus (U4–U5 and the closing gate; the runner fell back when Codex ran out of usage)
---
# Handoff — CR36 lines across what they measure, extension lines at the piece, sum lines (implement r1)

**Gate.** Intention RATIFIED; `CR35_export_shape` APPROVED (2026-12-09); CR36 was NOT_STARTED. Passed.

**How this run went.** Codex (gpt-6-sol) built units 1–3 and committed a checkpoint for each, then stopped at its usage
limit without writing a handoff. The runner restarted the session on Claude Opus, which built units 4–5, ran the closing
gate once, and wrote this handoff. Codex's own notes on U1–U3 were lost. The U1–U3 entries below come from the commits,
their tests and the plan's review-mode greps.

## What was built
- **Drawings (U1, engine).** Extension lines now start a small gap outside the piece: from the last opaque pixel between the
  measured end and the dimension line, plus 0.25 tick. Measured ends, the line and its label do not move, and without a
  mask the start is the same as before. An **Across** line is drawn on what it measures, with no extension lines and no
  row taken. A gap found by its rule sits between the opening's inner edges at its height (the middle by default), and
  falls back to its ends when the opening is not clear. A spots line, or a gap placed by hand, is drawn between its ends.
- **Stored placement (U2).** A guide line may store `placement` (`outside` / `across`) and `across_height`. When absent,
  a gap reads Across and every other rule reads Outside, so no stored line was rewritten. Default values are trimmed on
  write. Validation: extent and parts lines are always Outside, and the height must be in (0, 1). Across lines leave their
  row free; switching back to Outside on a taken row moves the line to the next free row. Research hands the resolved
  placement to the engine, and changing a placement or height redraws with no call.
- **Sum lines (U3).** "A + B" lines have their own slot (`SUM_SLOT_BASE + k`), a `sum_of` list and the commands
  `dimension_guide_line_sum_add` / `dimension_guide_set_line_sum_add` (bindings regenerated). The effective guide keeps a
  sum only while all its members exist, and removing a member removes the sum. The value is the sum in cm: a list counts
  as the sum of its entries, and a Dimension member is converted. A sum is not drawn while a member has no value, and the
  card then says which one. Any member's change redraws it with no call, and LC4 re-keys sum views. The parts total is
  refused (`the total is now a sum line`) and never drawn.
- **Line editor (U4).** Gap and named-spot lines get the **Placement** switch (Outside / Across). An Across gap gets a
  **Height in the opening** slider (5–95 %, arrow keys ±5), and its Side and Row are hidden. The example picture draws an
  Across gap across the opening at its height (`guide-across-line`), and Outside lines get extension strokes
  (`guide-extension`). **Add line → Sum of…** opens a checklist with **Add sum line**, enabled at two ticks. In a set it
  uses the set's command. A sum line is listed and titled "A + B". Its form has a **Sum of** group, where the last member
  cannot be unticked, and Placed-by offers no Repeated parts. "Show the total" is gone, and changing the rule drops the
  placement.
- **The update (U5).** `ensure_lines_across_and_sums` runs once at store open (flag `guide_lines_e19`, one transaction):
  - Every parts total becomes `total:false`, with a sum line of that list alone beside it: extent, same side, the first
    free Outside row past it.
  - Sets keep what they showed. A set that hid the total leaves the new sum out. A set that turned the total on gets its
    own sum line. A set's own parts total gets a set sum line.
  - The touched views have `lines_snapshot` blanked, and nothing else of `illustrations` is written. It logs
    `guide.lines_switched sums=<n> views=<v>`.

  `illustrations.layout_version` (`LAYOUT_VERSION` = 1) is written with every composed WebP (run result and
  `store_redrawn`). CR35's `redraw_shape` also recomposes a settled drawing of an unpublished session whose layout is
  older, once, with no call, keeping approval, reason `layout`. Lines without stored geometry are placed by their rule
  through `place::settled_placements`, which Place points and the value redraw also use (so a published converted view
  draws its sum at its next value change).
- **Guide (flow §7A).** `01_product` (new row), `02_architecture` (`line_svg`'s mask), `03_rules` (lines rule),
  `04_change_impact` (new row; `layout_version` named in the set-tables row), `05_working` (two log lines).

## Tests → criterion rows
| Rows | Test |
|---|---|
| C1(a)–C5(c) | `crates/illustrate/tests/engine/cr36_lines.rs` (U1, Codex) |
| C6(a)–(d) | inline tests in `crates/core/src/domain/dimension_guide.rs` (U2) |
| C7(a)–(c), C10(a)–(d) | `crates/testkit/tests/suite/illustrator/cr36_guide_lines.rs` `cr36_c7*`, `cr36_c10*` |
| C8(a)–(b), C9(a)–(b), C11(a)–C13(b) | `crates/research/tests/engine/cr36_lines.rs` `cr36_c8*` … `cr36_c13*` |
| C14(a)–C17(c) | `apps/desktop/src/features/settings/__tests__/cr36_line_editor.test.tsx` `cr36_c14a` … `cr36_c17c` |
| C18(a)–(c), C19(a)–(d) | `cr36_guide_lines.rs` `switch::cr36_c18a` … `switch::cr36_c19d` |
| C20(a)–(c), C21(a)–(b) | `crates/research/tests/engine/cr36_lines.rs` `recompose::cr36_c20a` … `recompose::cr36_c21b` |

## Assumptions
1. **U4 slider.** A native range input with explicit `aria-valuenow`. Arrow keys save at once, a drag saves on release, and
   a value equal to the saved one saves nothing.
2. **U4 "Sum of…" panel.** While the checklist is open it takes the place of the selected line's form (both are named
   "Sum of"). It has a Cancel button. Its ticks are sent in guide order.
3. **U4 preview.** The schematic now draws two short extension strokes for every Outside non-parts line (the plan's "as
   today" had none to mark). An Across spots line is drawn at the middle without strokes.
4. **U4 C15(a).** "Set the guide's answer to 0.05" is read as: the first save answers a guide whose Height has
   `across_height` 0.05.
5. **U5 rows for set sum lines.** A set's sum line row is computed over the set's effective view of that view: the
   Original lines it keeps (with its changes applied) plus its own lines. The side and row are those of the set's
   version of the parts line.
6. **U5 C19(d).** The set's own parts line is at top **row 1**, because L already holds top row 0 in the set's effective
   Front and the service refuses row 0.
7. **U5 C20/C21 fixture.** The delivered drawing is composed by today's engine, so recomposing it gives identical bytes.
   "Composed before CR36" is therefore set up as `layout_version=0` plus a stand-in WebP file of other bytes as the
   row's `webp_sha`.
8. **U5 "no session_changes row".** Delivery of an unpublished session already writes two rows, so the assertion is
   that none is added and `change_seq` is unchanged (as CR35's c7a asserts).
9. **U5 log.** `guide.lines_switched` is written when the switch changed anything, including a set change with no new
   sum line.
10. **U5 slot.** `SUM_SLOT_BASE` first, then the largest slot + 1, over the Original and all sets: the same rule as the
    service.

## Deviations
- **Re-derived beyond the declared list.** `apps/desktop/src/features/settings/__tests__/id3_line_editor.test.tsx`:
  - c7a, c8a and c9c now expect a gap to read `Gap · across · 50 %` (§6 v22: gap lines are Across).
  - c11a now expects Add line to offer `Sum of…` last (LA5 (e)).
- **Outside the listed files.**
  - `apps/desktop/src/services/dimensionGuide.ts` gained `dimensionGuideLineSumAdd` and `dimensionGuideSetLineSumAdd`,
    because the window calls commands only through this file.
  - `apps/desktop/src/lib/query/readGuard.ts` classifies them as actions. CR30's guard test requires this.
  - `apps/desktop/src/features/workspace/workspace.css` is the settings CSS.
- **Closing-gate fixes.**
  - Clippy flagged `.last()` on a range in `lines.rs` (U1). It now searches backwards with `.rev().find(…)`, which gives
    the same result. Engine suite re-run green.
  - The read-guard test failed until the two wrappers were classified (re-run green).
- **No `AllowKind::Start` entry needed.** CR32's plan check accepts every switch statement. The `json_set` text is written
  inline in each statement, because the static check cannot read a `format!` placeholder.
- **Remaining `line_key(` callers in research**, both reading one line's own key: `place.rs` `part_count` (a parts line's
  entry count; a sum has no parts) and `drawn_lines` (a single line's value; sum lines are drawn from `sum_value`).
- **U1–U3 code** was written by Codex. This session did not re-review it beyond its tests passing and the review-mode
  greps (no drawn total; no PSM crate in `crates/illustrate/Cargo.toml`).

## Files changed
Units 1–3 (Codex), per their commits:
- `crates/illustrate/src/{lines.rs, layer.rs, compose.rs, mask.rs}` and `crates/illustrate/tests/engine/{cr36_lines.rs,
  main.rs, ic1_look.rs, id1_lines.rs, id1_render.rs, cr35_frame.rs}`.
- `crates/core/src/{domain,mechanisms,services}/dimension_guide.rs`, `crates/infra/src/sqlite/guide.rs`.
- `crates/research/src/illustrator/{place.rs, actions.rs, run.rs}`.
- `crates/research/tests/engine/{cr36_lines.rs, main.rs, cr34_parts.rs}`.
- `crates/testkit/tests/suite/illustrator/{cr36_guide_lines.rs, mod.rs, ic2_sets.rs}`.
- `apps/desktop/src-tauri/src/{commands/dimension_guide.rs, lib.rs}`, `apps/desktop/src/services/bindings.ts`.

Unit 4:
- `apps/desktop/src/features/settings/{DimensionLineEditor.tsx, DimensionsSection.tsx}`.
- `apps/desktop/src/features/settings/__tests__/{cr36_line_editor.test.tsx (new), cr34_parts_editor.test.tsx,
  id3_line_editor.test.tsx}`.
- `apps/desktop/src/services/dimensionGuide.ts`, `apps/desktop/src/features/workspace/workspace.css`.

Unit 5:
- `crates/infra/src/sqlite/{ensure.rs, store.rs}`.
- `crates/research/src/illustrator/{place.rs, actions.rs, run.rs}`, `crates/research/tests/engine/cr36_lines.rs`.
- `crates/testkit/tests/suite/illustrator/{cr36_guide_lines.rs, id2_guide.rs}`,
  `crates/testkit/tests/suite/p01_storage_identity.rs`.
- `docs/guide/{01_product.md, 02_architecture.md, 03_rules_and_principles.md, 04_change_impact.md, 05_working.md}`.

Close:
- `crates/illustrate/src/lines.rs` (clippy), `crates/research/src/illustrator/place.rs` (a stale doc comment),
  `apps/desktop/src/lib/query/readGuard.ts`.
- `docs/implementation/plans/CR36_lines_across_and_sums.md` (tracker line, Review log) and this handoff.

No tool-recorded state (no archgraph delta in this project).

## Checkpoint SHA
U1 `b5a2d235` · U2 `901a0a71` · U3 `61977936` · U4 `d2614daa` · U5 `0e502094` · close: the last `CHECKPOINT (not approved): CR36
close` commit (`git log -1 --grep "CR36 close"`).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok |
| `cargo test --workspace` | EXIT 0. Suite 2303 passed, engine (research) 540, illustrate engine 105, every other target green, 0 failed. |
| `cargo clippy --workspace --all-targets -- -D warnings` | First run: 1 error (`lines.rs` `.last()`). Fixed. Re-run: EXIT 0. |
| `cargo test -p psm-illustrate --test engine` / `--lib` (re-run after the clippy fix) | 105 / 11 passed |
| `cargo fmt --all -- --check` | ok (after `rustfmt` of `lines.rs`) |
| `cd apps/desktop && npm run typecheck` | ok |
| `npm test` | First run: 1973 passed, 3 failed (`cr30_read_guard.test.ts`, unclassified new wrappers). Fixed. Re-run of that file: 15 passed. |

Unit commands:
- U4: `npx vitest run src/features/settings` gave 329 passed.
- U5: `cargo test -p psm-testkit --test suite -- illustrator:: p01_storage_identity:: cr32_query_plans::` was green
  after inlining the SQL. `cargo test -p psm-research --test engine -- cr36_ cr35_ cr34_ cr33_ id2_` gave 144 passed.

## Manual try-out
1. Start the app with the work Mac's data and wait a few seconds. The log has `guide.lines_switched …` once, and an
   `illustrator.redrawn … reason=layout calls=0` line for each settled drawing of an unpublished session. AI spending
   shows nothing new, and an approved drawing stays approved.
2. On the table's front view, the leg gap is drawn across between the legs at mid-height, with its number on the line and
   no long extension lines under the piece.
3. On the side view, the floor clearance's extension lines stay outside the legs. The upper one starts just past the leg.
4. Settings → Dimensions → Tables, extended view: the old total of Extensions is now a sum line "Extensions". Add line →
   Sum of…, tick Width and Extensions, then Add sum line. The view then reads, for example,
   126.8 + 47.5 + 47.5 = 221.8 cm.
5. Open a gap line: Placement reads Across. Move "Height in the opening" and the example line moves. Switch to Outside and
   back.
6. Clear the table's width. The card says "Width + Extensions: Width has no value" and the sum is not drawn. Type the
   width again and the drawing redraws with no AI cost.
7. A published session from 9 December keeps its drawings, with no new "Changed after publishing" mark.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
