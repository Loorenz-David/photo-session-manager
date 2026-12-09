---
plan: VA3a_views_backend
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-09
actor: opus
---
# VA3a — The Views backend — review r1

**Verdict: CHANGES_REQUESTED.** Four blocking findings, all route `production`: three behaviour defects at command
boundaries the Views page will use (F1 DR.4, F2 SV.2, F3 EX.4) and one row whose test cannot fail on half its outcome
(F4 C7(b)). Review-mode checks are green; the perimeter matches; H1–H8 hold. Twelve notes are in
`docs/implementation/backlog_settings/VA3a_views_backend.md` (the plan's and master plan §3's reviewer-notes file).

## ⚠ OWNER DECISIONS REQUIRED (0)
None. Every finding is answered by the book or the plan (F1 by 08E VA-D12: the owner's line has no row to pick).

## Gate
Tracker line read `IMPLEMENTED`; checkpoints `78c6f70f` (U1), `f68a985d` (U2), `0209cef8` (U3), `12588264` (U4),
`76fd644e` (close), `27615f70` (tests matched to rows) exist in `git log`. Gate passed.

## Verified correct
- **Perimeter.** `git diff --stat 78c6f70f^ 27615f70`: 56 paths = the handoff's Files changed list. Every path outside the
  units' Files lists is a declared addition (literals, `EditSource`, `p01` tables, `id2_c29c` list) or a declared
  deviation (`cr32_query_plans.rs`, clippy-only edits, `rules/cost.rs`, `adapters/openai/schema.rs`, `research/store.rs`).
- **Checks (Review mode), one at a time, tree `560425d6` (code = `27615f70`), clean:** `cargo test -p psm-illustrate
  --test engine va3a_` 7 passed · `cargo test -p psm-research --test engine -- va3a_ id2_ cr36_ browse cr1_spending` 140
  passed · `cargo test -p psm-testkit --test suite -- illustrator::` 128 passed · `cargo test -p psm-desktop --lib` 143
  passed · `npx vitest run src/lib/query` 3 files / 25 passed. Implementer's full-suite stamp stands (no tree change).
- **Reading checks of the Review mode.** Only `view_example_make` calls `example_begin`/`example_finish` (EX.6). The
  `setup` run is inserted `finished`, session 0, item 0, settings snapshot; its calls go through the gateway with stage
  `style` / `check`, cost rows source `research` (`Source::of` wildcard); research runs lists exclude `setup`. A piece's
  `run.rs` diff is the one `source: EditSource::Photo(photo)` line. `spot_names` reads only `Spots`; an `example` line on
  a piece is `Unplaced(SpotNotFound)`, worded `Show where "<name>" goes`, with no spots call. No reader of the guide
  reads `dimension_line_drafts` (grep: infra's draft SQL and the cascades only). `crates/illustrate/Cargo.toml` has no
  PSM crate.
- **LX / engine.** `Raw` reads `ends`/`distance`/`number_side`; `validate` refusals and texts = §4.9 in C1(b)'s order;
  `trimmed` drops `distance` 0 and rounds ends to 4 decimals; old specs serialize byte-equal (C1(c)), so GS.7's lines
  snapshot does not mark old illustrations stale. `layout` offset `base + step × (row + distance)`; label moved
  `NUMBER_GAP × font` toward the side in `layout` and `drawn_layout`; `line_svg` keeps the line unbroken when the number
  sits beside it; `canvas_margin` counts `distance`. `Rule::Example` placed from `example:<id>:a|b`, human ends first,
  `Origin::Model`. `across_height_of` is the inverse of `drawn_layout`'s Across formula (same underside scan, floor =
  `y1`), checked by reading against C4(a)'s hand formula. Research's `line_spec` maps the keys by serde (engine
  `LineSpec` ignores `ends`).
- **SR / EX.** The gateway records `{"file": {"image_sha256"}}` and no outbound row for `EditSource::File`; the OpenAI
  adapter and the fake read either source. `example_begin`: photo → key → day limit → offline, refusal = `failed` row,
  no run; else `generating`. `example_finish`: greyscale (`to_luma8`), ≤ 1536 Lanczos3, JPEG q 92 into
  `ResearchFiles`, one style call (`style_prompt(instruction, None)`, style examples and model), `clear_white`, PNG into
  `GuideFiles`, one check (`CHECK_INSTRUCTION`, drawings `[photo, drawing on white 1024 q 88]`, `images` empty),
  findings joined into `reason`, no retry; run set `finished`; log line §4.7. At open `generating` → `failed ·
  interrupted`. Sources: reference only for the view's own shot, then 3 newest pieces one per session through any view
  on the shot. `example_use`: allowed-source check, bytes copied, no run, `calls=0`.
- **Reads.** Outline scaled (nearest) to 512 with inclusive runs (C12). OE order stored → rule → reference → none;
  no ready example → all `none` (C13). RC: repeat → parts; horizontal Outside extent top/bottom keeping the line's side;
  gap at mean y with `outermost`, `widest`, `nth(1..k)` checked by the engine's own `place`; Across gap stores
  `across_height_of`; Across on an extent match → `example`; deterministic (C14). Sample values: newest session with a
  valid, not cleared value (C15).
- **DR.** One SQLite transaction writes the line (Original, set line, set change, sum slot) and deletes the draft;
  a refused write leaves the draft; revisions keep the id or replace the line with its set changes. Cascades on
  `dimension_remove` (incl. `sum_of` membership), `view_remove` (drafts + example rows), set delete.
- **Commands / window.** 13 commands registered and in `id2_c29c` (each `research_unavailable` without the engine);
  `view_example_make` answers `generating`, emits `GuideExampleChanged` after `finish` (C21(e)). Event names and
  payloads in `lib.rs` `emit` match `viewSetup.ts` listeners; keys, reads, read-guard classes, bridge invalidations as
  §4.6 (plus outline and lines on example changes, an assumption).
- **Guide** pages 02/03/04/05 updated for the new tables, rules, couplings and log line.
- **Hard constraints.** H1 (no external write), H2, H3 (greyscale/resize of the owner's example photo is 08E MC-VA1's
  input, in the illustrator), H4 (no stuck `generating`), H5, H6, H7 (no platform concept in core), H8 (commands thin;
  see note on `view_line_move`) hold. No network or real model in tests.
- **Assumptions.** None contradicts 08E. The `draft_confirm` assumption "refuses a taken Outside place" is the
  observable half of F1. The others go to the owner in plain words at approval.

## Findings

### F1 — B1 — route: production — a drawn line on a side that already has one cannot be confirmed
- **What is wrong.** `DimensionGuideService::draft_confirm` keeps the RC spec's `row` (always 0 from
  `GuideLineSpec::extent`) and refuses `LinePlaceTaken` when an Outside line already holds that side's row 0. Reviewer
  probe (a temporary test in `va3a_drafts.rs`, reverted byte-identical, sha1 `62855260…`): Width confirmed on the bottom;
  a sum draft Width + Height → `Err(LinePlaceTaken { side: "bottom", row: 0, line_id: 1 })`; a Depth draft on the
  bottom → the same; `line_sum_add(view, [Width, Height])` on the same guide → row 1.
- **Authority.** `master_plan_settings.md` §5 DR.4 ("writes the line through the same validation as `line_set` /
  `line_sum_add` … `set_line_set` / `set_line_sum_add`"; `line_add`, `line_sum_add`, `set_line_sum_add` give a new line
  `next_free_row`); 08E VA-D10, VA-D12 (the line's state object has side and distance, no row — the owner cannot pick a
  free row); VA3b·C11(b) (Width row 0 and Depth row 1 on the bottom after drawing).
- **Correction.** A new Outside line (no `line_id`) takes `next_free_row` of its side among the view's effective lines
  (Original or set); a revision keeps its line's row, moving to the next free row on a side/placement change as
  `line_set` does. The place check stays as a guard. C18's test gains a line already on the side (a sum and a single).
- **Files.** `crates/core/src/services/dimension_guide.rs`; `crates/testkit/tests/suite/illustrator/va3a_drafts.rs`.

### F2 — B1 — route: production — As published numbers are not the piece's label code
- **What is wrong.** `crates/research/src/illustrator/setup.rs` `published` formats `format!("{} cm", f64)` and adds sums
  by re-parsing those strings. Width `30.7` + Extensions `[16.9]` → `47.599999999999994 cm` (a piece: `47.6 cm`; 10 537 of
  56 862 two-value one-decimal sums have such a tail); `126.85` → `126.85 cm` (piece `126.9 cm`); a list value on a
  non-parts line draws one number per entry at the same ends (piece: their sum, LC5(c)); units come from a hardcoded list
  instead of the field's `unit_lengths_dmm`.
- **Authority.** §5 SV.2 ("numbers from (1) through the same label code as a piece (`cm_label`, parts one number per
  entry, a sum from its members' sample values, a sum with a member without a sample → the sum's name)"); 08E VA-D14.
- **Correction.** Labels from research's piece path: `place::label_for` for a single line, `place::cm_text` per entry for
  a parts line, `place::sum_value` + `cm_text` for a sum (Missing → the sum's name), lengths from `place::unit_lengths`;
  the measurement's name when there is no sample. C16 gains a sum whose float total has a tail.
- **Files.** `crates/research/src/illustrator/setup.rs`; `crates/research/tests/engine/va3a_setup_reads.rs`.

### F3 — B1 — route: production — a failed example's reason is a debug dump
- **What is wrong.** `example_finish` turns a non-image outcome into `Error::InvalidData(format!("the style call failed:
  {other:?}"))` and stores `error.to_string()`: `invalid_data: the style call failed: <Debug of GatewayOutcome>`. The page
  shows it after `The example drawing could not be made: ` (§4.9).
- **Authority.** §5 EX.4 ("A failed style call / refusal / no image → `failed` with the gateway's text"); §4.9.
- **Correction.** Map the outcome as `run.rs` `refused` maps a piece's (NotDetermined → its text; RunFailed → its text
  without `style failed: `; HoldOffline → `offline`; SkipToDecide/EndAtCap → `cost limit`), without `refused`'s run side
  effect, and store an error's message without the `invalid_*: ` code. C7(d) asserts `reason` = `rate limited`.
- **Files.** `crates/research/src/illustrator/setup.rs`; `crates/research/tests/engine/va3a_example.rs`.

### F4 — B2 — route: production — C7(b) cannot fail on the long-edge bound
- **What is wrong.** `va3a_c7b_style_input_is_greyscale_and_bounded` uses the 1024 × 1024 fixture
  `photos/sideboard_front.jpg` as the example photo, so `example_finish`'s downscale branch never runs; a `finish` that
  sent the photo at full size would pass. (The greyscale half discriminates.)
- **Authority.** VA3a·C7(b) ("a long edge ≤ 1536"); §5 EX.4; flow §5 B2.
- **Correction.** Derive the example photo at run time with a long edge above 1536 (e.g. the fixture scaled to 2048,
  as the plan allows derived test images) and assert the sent image's long edge is 1536.
- **Files.** `crates/research/tests/engine/va3a_example.rs`.

## Notes written to backlog
`docs/implementation/backlog_settings/VA3a_views_backend.md` (12): hand-drawn Across gaps lose their height
(`across_height_of` needs one pixel row) · legacy `parts` lines `none` on the example (OE) · `rule_for`/`line_move` use
the Original's shot in a set · As published draws every line `Origin::Human` (legacy Across gaps at the measured row,
parts numbers stacked) · `view_line_move` renames a parts line's part and drops direction/flip · a refused Redraw
replaces a ready drawing · drafts' `created_at` 0 · `rule_for` answers `NotFound` not §4.9's text · C10(c)/C5(c)/C4(a)
thinner than their rows · C3(a)'s row gives normalised SpotMap values · command-side logic in `view_line_move` · U1/U2
Files lists named edits not made.

## Lessons for the plans
- **DR.4 should say who picks the row.** "Same validation as `line_set`" reads as "refuse a taken place"; the book's state
  object has no row. Write "a new Outside line takes the next free row of its side" into DR.4 (and VA4a's accept path).
- **SV.2's "same label code" deserves a row with an awkward value** (a float sum with a tail, a two-decimal value): the
  rows' clean values (126.8, 50, 176.8) could not tell the two formatters apart.
- **A row with a size bound needs an input above the bound** (C7(b)'s input was the 1024 px fixture).
- **RC.4 should define tilted ends** (mean y), and **OE (2)** what "parts with its outline segment" places.

## Probe declaration
Files touched by probes: `crates/testkit/tests/suite/illustrator/va3a_drafts.rs` (one temporary test appended, run once,
restored with `git checkout`; sha1 before and after `62855260c32cf65a3b93ecc1fbdea9c28831383f`). No production file was
edited. No database or app state outside the test's temporary `TestApp`.

## Files written by this review
`docs/implementation/plans/VA3a_views_backend.md` (Tracker line, Review log entry);
`docs/implementation/backlog_settings/VA3a_views_backend.md` (new); this handoff. Nothing committed (the runner commits).
