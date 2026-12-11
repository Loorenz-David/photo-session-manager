---
plan: CR40_cut_at_crossings
role: implement
round: 1
state: DONE
date: 2026-12-10
actor: claude-opus-5.5 (implementer session; the prompt names the codex role)
---
# Handoff — CR40_cut_at_crossings, implement r1

## What was built
**For the owner.** Where a guide line (extension line) crosses another line's guide line, dimension line, tick or
number, it is now drawn with a small gap there (2.5 line weights each side of the crossed stroke's middle) and nothing
else: no circle, no mark. Of two crossing guide lines the longer one is cut (the later line on a tie); a guide line
always gives way to a dimension line, its ticks and its number, which are never cut. Tiny leftover dashes are dropped,
but never the piece that meets the guide's own line. A drawing with no crossing is drawn exactly as before. On the
first start, every settled drawing of an unpublished session is redrawn once at no cost (approval kept); published
drawings are not touched. In Settings → Dimensions → a view, under the example drawing, a note says which lines cross
("Width and Shelf height cross on the example drawing. Put Width on top?"); Try on recent pieces says how many of the
tried pieces have the crossing ("… cross on 4 of 5 pieces. Put Width on top?"). Nothing is moved for a crossing and
nothing is shown while shooting.

**In code.**
- U1 (`f9da6e43`): `crates/illustrate/src/cross.rs` (XG1–XG4: `strokes`, constants and types of §4.35);
  `layer::line_svg` draws each extension's `pieces` (XG5); `place::LAYOUT_VERSION` = 3,
  `layout_outdated(version, _) = version < 3` (XG6).
- U2 (`ebce8957`): `cross::pairs` + `LinePair` (XG7); `Composed.crossings`; `setup::Crossing`, `TryResult.crossings`,
  `ResearchService::example_crossings`, `IllustratorApi::example_crossings` (XG8); `CrossingDto`,
  `TryResultDto.crossings`, command `view_example_crossings` (both lists), `BlockingFinish`, regenerated bindings;
  window: `viewExampleCrossings`, `type Crossing`, READ in `readGuard.ts`, `qk.viewCrossings` / `reads.viewCrossings`,
  `words.ts` `crossingSide` / `exampleCrossingNote` / `tryCrossingNote`, the Views page's note, `crossingRows` and the
  Try on note (XG9, §6 v26); guide 02/03/04.

## Tests → criterion rows
| Row | Test | Assertion shape |
|---|---|---|
| CR40·C1(a) | engine `cr40_crossings::cr40_c1a_the_owners_coffee_table` | exact crossings (kind, lines, cut, at) and pieces, as the row |
| CR40·C1(b) | `cr40_c1b_equal_lengths_the_later_line_yields` | both orders, exact pieces |
| CR40·C1(c) | `cr40_c1c_an_extension_yields_to_a_dimension_line` | exact crossings and pieces |
| CR40·C1(d) | `cr40_c1d_an_extension_yields_to_a_number` | one `ExtensionNumber`, D's pieces, W's dimension segments (+ number box) |
| CR40·C1(e) | `cr40_c1e_two_dimension_lines_nothing_cut` | one `DimensionDimension`, cut `None`, dimensions whole, no extensions |
| CR40·C2(a) | `cr40_c2a_one_line_never_crosses_itself` | same id: none, every extension whole; p/q: two crossings (XG2 (f) order) |
| CR40·C2(b) | `cr40_c2b_near_parallel_strokes_do_not_cross` | 4.6°: none; 11.3°: one at (359,120), pieces ±19.121 |
| CR40·C2(c) | `cr40_c2c_a_shared_guide_is_not_a_crossing` | shared: none, sum's guides whole; from x=20: one, cut Some(2), pieces |
| CR40·C3(a) | `cr40_c3a_the_gaps_exact_size` | exact three pieces and `whole` |
| CR40·C3(b) | `cr40_c3b_a_stub_at_the_start_is_dropped` | exact two pieces |
| CR40·C3(c) | `cr40_c3c_two_close_gaps_merge` | exact two pieces |
| CR40·C3(d) | `cr40_c3d_the_piece_at_the_line_is_kept` | exact two pieces (last 5.85 px kept) |
| CR40·C4(a) | `cr40_c4a_no_crossing_todays_strokes` | masked and unmasked: `pieces == [whole]`, exact wholes |
| CR40·C4(b) | `cr40_c4b_the_svg_draws_the_pieces` | exactly three LINE paths at x=423 with the row's y; S's guides one path each |
| CR40·C4(c) | `cr40_c4c_the_picture_has_the_gap_and_no_mark` | 528×428 canvas; the three pixels as the row |
| CR40·C5(a) | research `cr40_cut_at_crossings::cr40_c5a_unpublished_drawings_recomposed_once` | no call/run; log line exactly once; version 3; sha equals the one before; approved |
| CR40·C5(b) | `cr40_c5b_published_drawings_untouched` | sha `'old'`, version 2, no call, no `session_changes` past `published_seq` |
| CR40·C5(c) | `cr40_c5c_once_only` | no `reason=layout`; sha unchanged |
| CR40·C6(a) | engine `cr40_c6a_the_owners_pair_a_side` | `[LinePair{width, shelf, Some(Top)}]` |
| CR40·C6(b) | `cr40_c6b_no_shorter_side_no_side` | `[LinePair{b, a, None}]` |
| CR40·C6(c) | `cr40_c6c_dimension_lines_only` | `[LinePair{p, q, None}]` |
| CR40·C7(a) | research `cr40_c7a_try_on_names_the_pair_with_no_call` | exact `Crossing` (ids, TryLine names, Some(Top)); no call/run |
| CR40·C7(b) | `cr40_c7b_the_example_drawing_names_the_pair` | exact `Crossing`, names from `lines_on_example`; no call/run |
| CR40·C7(c) | `cr40_c7c_no_crossing_nothing_named` | Leg gap on top: `example_crossings == []`, `result[0].crossings == []` |
| CR40·C7(d) | `cr40_c7d_no_ready_example` | `Ok([])`; no call/run |
| CR40·C8(a) | window `cr40_crossings.test.tsx` `cr40_c8a_the_note_on_the_example` | the note's paragraphs exactly |
| CR40·C8(b) | `cr40_c8b_the_words_for_each_side_and_none` | one render per side/none, exact paragraph |
| CR40·C8(c) | `cr40_c8c_no_note_without_a_crossing_or_an_example` | no `note` named "Lines that cross" in either world |
| CR40·C8(d) | `cr40_c8d_several_pairs_in_order` | two paragraphs in order |
| CR40·C8(e) | `cr40_c8e_the_note_follows_the_lines` | Width put on Top in its card → note gone |
| CR40·C9(a) | `cr40_c9a_try_on_counts_the_pieces` | "… on 4 of 5 pieces. Put Width on top?" |
| CR40·C9(b) | `cr40_c9b_a_side_only_when_every_piece_agrees` | "… 3 of 3 pieces. Try Width on another side or row?" |
| CR40·C9(c) | `cr40_c9c_the_same_pair_either_way_round` | one paragraph, Width first, no side |
| CR40·C9(d) | `cr40_c9d_one_piece` | "… 1 of 1 piece. Put Width on top?" |
| CR40·C9(e) | `cr40_c9e_none_and_the_order_of_several` | none: no note; then two paragraphs in order |

Every test in the three CR40 test files maps to one row above (35 rows, 35 tests). The core-mechanism unit tests are the
engine rows C1–C4 and C6 on the real `cross::strokes` / `cross::pairs`. The red baseline was **not** captured
(production code came before the tests); stated plainly rather than reconstructed.

## Assumptions
1. **Research fixture notch.** `clear_white` fills closed white into the silhouette, so the plan's `table_rgb()` (top,
   legs and shelf enclose the space between the legs) leaves the gap line no opening and the backstop refuses the
   drawing (IoU 0.37, "The drawing's shape differs from the photo"). The research table has a one-pixel notch in the
   shelf at `x = 200`, which opens that space to the background as on a real drawing; the plan's check answer
   (`check:1` → `sideboard_front`) then passes. No row's geometry passes through it; every outcome is the plan's. The
   example drawing (C7(b), (c)) is `table()` exactly.
2. **C2(a) order.** The row lists the two crossings without an order; the test asserts XG2 (f)'s (p's extension at
   (200, 283) cut `Some(0)` first, then q's at (150, 283) cut `Some(1)`).
3. **XG7 (b).** "Drawn Outside line" = placed, labelled and Outside (what `stacked_rows` stacks); all of `first`'s
   segments are laid out at `r'`; without a mask a rule `extent` line keeps its ends.
4. **XG8 (a).** `compose_view` reads the mask as `compose` draws it (`Mask::from_alpha` of the cleared drawing, its bbox).
5. **`example_crossings`.** A view not in the guide → `NotFound` (as `lines_on_example`); a ready example whose file is
   gone or mask empty → `Ok([])`; a pair whose id is not a view line is left out.
6. **`CrossingDto.side`** is the `Side`'s serde word (`"top"`, `"bottom"`, `"left"`, `"right"`).
7. **Notes' look.** Both notes reuse the existing `sk-views-banner` class (no new CSS).
8. **`crossingRows`.** A result listing the same unordered pair twice counts once; a side is kept only when every
   holding result names the chosen `first` with the same non-null side.
9. **Types.** `type Crossing = CrossingDto` verbatim (§4.35); the window test types its fixtures as the command's answer.

## Deviations
None from a criterion's outcome. Declared test changes (all named by the plan): `cr37_c7a` (`2` →
`place::LAYOUT_VERSION`); `cr37_c7c` (fixture `layout_version=1` → `place::LAYOUT_VERSION`, and its assertion
`layout(&s) == 1` → `place::LAYOUT_VERSION`, which the fixture change forces); `va5b_try_on.test.tsx` `result` +
`crossings: []`; `va3b_mocks.ts` `viewExampleCrossings` resolving `[]`; `BlockingFinish.example_crossings` →
`Ok(vec![])`; `cr39_beside_the_part.rs` `ready_example` → `pub(crate)` (reused). `cross::pairs` landed in U1's
`cross.rs`; its tests (C6) in U2.

## Files changed
Declared write perimeter (both units):
- Engine: `crates/illustrate/src/cross.rs` (new), `crates/illustrate/src/lib.rs`, `crates/illustrate/src/layer.rs`,
  `crates/illustrate/tests/engine/cr40_crossings.rs` (new), `crates/illustrate/tests/engine/main.rs`.
- Research: `crates/research/src/illustrator/place.rs`, `crates/research/src/illustrator/setup.rs`,
  `crates/research/src/illustrator/api.rs`, `crates/research/src/api_impl.rs`,
  `crates/research/tests/engine/cr40_cut_at_crossings.rs` (new), `crates/research/tests/engine/main.rs`,
  `crates/research/tests/engine/cr37_nothing_to_draw.rs` (declared), `crates/research/tests/engine/cr39_beside_the_part.rs`
  (declared).
- Desktop: `apps/desktop/src-tauri/src/commands/view_setup.rs`, `apps/desktop/src-tauri/src/lib.rs` (declared),
  `apps/desktop/src/services/bindings.ts` (generated), `apps/desktop/src/services/viewSetup.ts`,
  `apps/desktop/src/lib/query/{keys.ts, reads.ts, readGuard.ts}`,
  `apps/desktop/src/features/settings/dimensions/{ViewsPage.tsx, TryOnPanel.tsx, words.ts}`,
  `apps/desktop/src/features/settings/__tests__/cr40_crossings.test.tsx` (new),
  `apps/desktop/src/features/settings/__tests__/{va3b_mocks.ts, va5b_try_on.test.tsx}` (declared).
- Guide: `docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`, `docs/guide/04_change_impact.md`.
- Process: `docs/implementation/plans/CR40_cut_at_crossings.md` (Tracker line, Review log), this handoff.
- Mutation-probe files: none (no probes applied; flow §4).
- Not committed: `apps/desktop/dist/` (build output, ignored). No architecture graph in this repo's flow.

## Checkpoint SHA
- U1: `f9da6e43` — CHECKPOINT (not approved): CR40·U1 — where lines cross, the guide line is cut
- U2: `ebce8957` — CHECKPOINT (not approved): CR40·U2 — Settings says which lines cross
- Closing: the commit after `ebce8957` carrying the Tracker line, the Review log entry and this handoff.

## Stamp
Tree: `ebce8957` + the plan file's Tracker/Review log (no code change after it). One command after the other:
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ built |
| `cargo test --no-fail-fast -p psm-core -p psm-infra -p psm-integrations -p psm-illustrate -p psm-research-tool` | all ok (core 295, illustrate engine 136, …), 0 failed, 1:56 |
| `cargo test --no-fail-fast -p psm-research -p psm-desktop` | all ok (research engine 697, research lib 320, desktop 149), 0 failed, 4:09 |
| `cargo test --no-fail-fast -p psm-testkit` | ok, suite 2313 passed, 0 failed, 6:47 |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 292 files, 2107 tests passed |
The workspace suite was split per crate (plan: "per crate when one command exceeds 10 minutes"); together the three
runs are `cargo test --workspace --no-fail-fast`. Pre-existing failures: none on this Mac (the three Vision tests
`ic4_c4c`, `ic4_c4d`, `id1_c2b` passed).

## Manual try-out
On the work Mac, with its real data, on the coffee tables:
1. Open the app. A few seconds after the start, an unpublished coffee table's "front side" drawing shows Width's long
   guide line with a small gap where each Shelf height guide line crosses it; Shelf height's guide lines are whole; no
   circle or mark. Settings → AI spending shows no new illustrator cost.
2. Open a published coffee table session: its drawing is as it was.
3. Settings → Dimensions → Coffee Tables → "front side": under the example drawing, "Width and Shelf height cross on
   the example drawing. Put Width on top?". Turn on As published: the gaps show.
4. Try on recent pieces on five coffee tables: "Width and Shelf height cross on n of 5 pieces. Put Width on top?"; As
   published in Try on shows the gaps.
5. Put Width on top (its Side in the line card): the note goes; unpublished drawings are redrawn at no cost with Width
   on top and no gap. Put it back at the bottom: the note and the gaps come back.
6. In a session, nothing about crossings is shown or asked.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
