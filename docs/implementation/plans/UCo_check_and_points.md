---
phase: UCo_check_and_points
title: Usage corrections 2026-12-17, check and points — a drawing with a missing line always offers Place points and names the line, whatever its check says (the publish window counts drawings sent with lines missing); the size check compares the piece in its own box, not the AI canvas, and lets thin open pieces through
difficulty: normal
projection: no
depends_on: UCm_use_another_shot
blocked_on: none
---
# UCo — Check and points (book `08D` §31, amending §28.4, §25, §29, DI3.7; changelog E46; corrections UC27–UC28)

**Tracker:** APPROVED — 2026-12-17, opus: review r1 APPROVED_WITH_NOTES; perimeter = the 25 declared files (`7a4a1627^..3b2e3c29`) + close commit (plan, handoff); illustrate `mask::` 4 + engine 169, research `uco_check`/`ucc_accuracy`/`id2_runs`/`cr34_parts` 67, suite `uco_publish`/`id4_publish`/`cr42_publish_approves` 30, 7 window files 66, clippy/fmt/typecheck green (reviewer run); all 10 rows have a boundary test that fails on a wrong outcome; re-derivations exactly §8's; H1–H8 hold; 3 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on`:
`plans/UCm_use_another_shot.md`'s Tracker line reads APPROVED.)

## Goal
The size check (`placement_differs`) measures each silhouette's fill inside its own box brought to the photo box's
shape, with the open spaces enclosed in the piece counted on both sides, and a tolerance that lets thin open pieces
through; position and the IoU-by-box stay (the IoU now compares with the cut-out filled the same way). A drawing whose
check flagged it and that has a line without a place says both and offers **Place points**; approving it stays
possible; the publish window counts the drawings it sends with lines missing (CP).
**Not here:** which views get drawn or from which shot (UCl, UCm); the check call itself (MC-DI3, unchanged);
`view_outcome`'s precedence (unchanged: the card already carries `unplaced`); "Not on this piece" (stays on needs-points
cards, D21); the phone (Mac only); drawings already flagged are **not** re-checked or redrawn by themselves (book §31.2).

## How to work this plan (flow.md §10; master_plan_uc_1217.md §3)
One runner phase of 2 units, **in order**. After each unit run its **Unit test commands**, then a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** `UCo·C<n>(<row>)`; tests named after their row (`uco_c1a_<slug>`).
- **Open details:** book `08D` §31, §28.4, §25, §29, §7.1–§7.2; `master_plan_uc_1217.md` §4.6 (names), §5A, §6 CP, §7
  D15–D21; `master_plan_uc_illustrator.md` §6 CS (CS.2's position clause and the order stand; its fill clause is
  replaced by CP.2), RT, RV; then the smallest option. Record each under **Assumptions**.
- **On top of UCl and UCm:** `DimensionCard.tsx` `wordsOf`/`actionsOf` and `drawingWords.ts` already carry UCl's
  `preparing`/`ready` words (`SHOT_WORDS`, new in UCl) and UCm's `use_another_shot`/`back_to_shot` actions and "Shot
  chosen by you" (new in UCm). UCo changes only the `needs_check` branch of `wordsOf`, `actionsOf` and `primaryOf`;
  every UCl/UCm word and action stays where those milestones put it.
- **Declared re-derivations** (`master_plan_uc_1217.md` §8, UCo): list each found with old and new outcome.
- **Never in the suite:** OpenAI (fakes), Apple Vision (`FakeCutout`), Shopify (the testkit's fake commerce).
- **Reviewer notes** go to `docs/implementation/backlog_uc_1217/UCo_check_and_points.md`.

| Unit | What it builds | Criteria | Changes app files |
|---|---|---|---|
| U1 | `Mask::filled`, `Mask::box_fill`, the new fill rule and `FILL_RATIO_MAX`, the IoU on the filled cut-out, the T7 run, flagged drawings re-evaluated only at their next check, guide | 5 | no (engine and research crates, guide) |
| U2 | The needs-check card with lines missing (words, Place points, Approve), the publish window's count of drawings sent with lines missing (port, preview field, DTO, line), guide | 5 | yes |
| **Total** | | **10** | |

## Read first (whole milestone)
- Book `08D` §31 (all), §28.4, §25 (items 2–4), §29, §7.1–§7.2, §12 MC-DI3; evidence `usage_2026-12-17.md` §5.
- `master_plan_uc_1217.md` §4.6, §5A, §6 CP, §7 D15–D21, §8 (UCo).
- Code: `crates/illustrate/src/{mask.rs (stats ~69, cropped ~85, the inline `uca_tests`), backstop.rs, clear.rs
  (clear_white ~14: enclosed white counts as silhouette)}`; `crates/research/src/illustrator/{run.rs (check unit ~372–420,
  style_box ~611), images.rs (style_rect ~66), place.rs (view_outcome ~1963, compose_view ~2024, read only),
  actions.rs (set_approved ~1111, replace_points ~1394, illustrations_list_of ~930 with `unplaced` ~1025), api.rs
  (IllustrationCard.unplaced ~43, IllustratorApi::list ~213)}`; `crates/core/src/{services/publish.rs (PublishDrawings ~57,
  set_drawings ~314, drawing_partition ~362, preview ~842 / ~914), domain/publish.rs (PublishPreviewItem ~171)}`;
  `crates/integrations/src/lib.rs` (`IllustratorPublishDrawings` ~2134, `set_drawings` ~983, `build_research` ~1133,
  the `illustrator` field ~1605); `apps/desktop/src-tauri/src/commands/publish.rs` (the preview item DTO ~40–60 and its
  `From` ~120–131); `apps/desktop/src/features/workspace/{DimensionCard.tsx (wordsOf, actionsOf, primaryOf, cardWords,
  DimensionActions), DimensionStage.tsx, drawingWords.ts}`, `apps/desktop/src/features/form/ReviewDrawings.tsx`,
  `apps/desktop/src/features/publish/PublishPopover.tsx` (`drawingsLine` ~21, the Check button ~82); tests
  `crates/illustrate/tests/engine/{main.rs, ucc_centre.rs}`, `crates/research/tests/engine/{main.rs, id2_runs.rs
  (ill ~267, style_exact ~315, id2_c17a ~780, id2_c19b ~1074), ucc_accuracy.rs (shifted ~486, ucc_c12a ~498)}`,
  `crates/testkit/tests/suite/illustrator/{id4_publish.rs (Pub ~118, setup ~129, draw ~221, preview ~299),
  cr42_publish_approves.rs (state ~67, counts ~76), mod.rs}`, `apps/desktop/src/features/workspace/__tests__/
  cr37_not_on_this_piece.test.tsx` (card fixture shape), `apps/desktop/src/features/publish/__tests__/
  id4_publish_line.test.tsx`.

## Unit 1 — The size check compares the piece

**Unit id:** `UCo·U1` · **Rows:** UCo·C1–C5 · **Changes app files:** no

### Files
New: `crates/illustrate/tests/engine/uco_fill.rs`, `crates/research/tests/engine/uco_check.rs`. Edited:
`crates/illustrate/src/{mask.rs, backstop.rs}`, `crates/illustrate/tests/engine/{main.rs, ucc_centre.rs (§8)}`,
`crates/research/src/illustrator/run.rs` (the IoU input), `crates/research/tests/engine/{main.rs, ucc_accuracy.rs
(§8)}`, `docs/guide/{02_architecture.md, 04_change_impact.md, 05_working.md}`.

### Core mechanisms (the only place unit tests are allowed)
- `Mask::filled` — C3(a) (inline test in `mask.rs`).
- `Mask::box_fill` — C3(b) (inline test in `mask.rs`).

### Ordered tasks
1. `Mask::filled`, `Mask::box_fill` (CP.1).
2. `placement_differs` per CP.2; `FILL_MAX` removed, `FILL_RATIO_MAX = 1.5`; the doc comments say the new rule.
3. The check unit (`run.rs`): the IoU compares the drawing's silhouette with `mask.filled()` (CP.3); nothing else in the
   unit changes (order, outcomes, reasons, log values).
4. Re-derive `ucc_c7b` and `ucc_c12a` (§8, UCo); list every other test whose outcome moved.
5. Guide: `02` (the size check: own box, photo box shape, enclosed spaces on both sides, `FILL_RATIO_MAX`; the IoU on the
   filled cut-out), `04` (append: "`Mask::filled` / `box_fill` / `FILL_RATIO_MAX` ↔ the size and shape checks: a change
   moves which drawings need a check; tests `uco_fill.rs`, `uco_check.rs`"), `05` (the `illustrator.stage … stage=backstop
   outcome=position|fill` row: "its fill, in its own box at the photo box's shape, is more than 1.5 times the other's").

### Criteria (5 criteria)
Fixture `x_table(cw, ch, (x0, y0, w, h), top, leg) -> Mask` (a test helper in `uco_fill.rs`; `uco_check.rs` draws the
same shape into an RGB image): a `cw × ch` mask; a pixel (x, y) with x0 ≤ x < x0 + w and y0 ≤ y < y0 + h is set when
y < y0 + top (the top), or when its distance to the line through (x0, y0 + top) and (x0 + w − 1, y0 + h − 1), or to the
line through (x0 + w − 1, y0 + top) and (x0, y0 + h − 1), is ≤ leg ÷ 2 (distance = |dy·(x − ax) − dx·(y − ay)| ÷
√(dx² + dy²)). The shape encloses an open triangle between the top and the crossing (a hole of the mask). The photo
crop `P = x_table(357, 213, (24, 25, 308, 164), 10, 8)` reproduces run 1495 at a quarter (cut-out box 1231 × 656 on a
2048 render, style crop 0.697 × 0.624; evidence §5). Ratios below were computed by the planner with this definition
(the rows assert the outcome only).
| Row | Boundary | Input (drawing, photo crop) | Exact outcome | Trace |
|---|---|---|---|---|
| UCo·C1(a) | `placement_differs` | `x_table(384, 256, (10, 29, 364, 198), 11, 13)` (a 3 : 2 canvas, legs ≈ 1.5× thicker), `P` | `None` (fill ratio ≈ 1.04; the old rule gave `Some(Fill)`) | 08D §31.2 "ignores the canvas … legs drawn slightly thicker"; CP.2; evidence §5 |
| UCo·C1(b) | same | `x_table(256, 256, (28, 73, 200, 109), 7, 8)` (a square canvas), `P` | `None` (≈ 1.09; old `Some(Fill)`) | 08D §31.2 "the AI canvas's … shape do not count"; CP.2 |
| UCo·C1(c) | same | `x_table(384, 256, (107, 82, 170, 92), 6, 5)` (the same shape at half scale, centred: wide margins), `P` | `None` (≈ 1.02; old `Some(Fill)`) | 08D §31.2 "margins … do not count"; CP.2; D16 |
| UCo·C1(d) | same | `x_table(384, 256, (22, 81, 340, 92), 6, 5)` (the piece half as tall, same width), `P` | `Some(Fill)` (≈ 1.93) | CP.2; D16 |
| UCo·C1(e) | same | a solid block x 22–361, y 35–219 on 384 × 256 (the open spaces drawn filled in), `P` | `Some(Fill)` (≈ 2.61) | CP.2 |
| UCo·C1(f) | same | `x_table(384, 256, (110, 58, 260, 141), 8, 10)` (moved 12.5 % of the canvas right), `P` | `Some(Position)` | 08D §31.2 "position stays as §28.4"; CP.2 |
| UCo·C2(a) | `placement_differs` (`ucc_centre.rs`, unchanged) | `ucc_c7a`'s blocks (shift 150 px on 1000) | `Some(Position)` | CS.2 position (kept) |
| UCo·C2(b) | same (`ucc_c7b`, re-derived §8) | drawing: block 300 × 400 at (350, 300); photo: the same block with an opening x 400–599, y 400–699 (open at its bottom edge) on 1000 × 1000 | `Some(Fill)` (≈ 2.0) | CS.2's intent "a drawing whose fill differs is flagged"; CP.2 |
| UCo·C2(c) | same (`uco_fill.rs`) | `ucc_c7b`'s old input: block 300 × 400 at (350, 300) against 200 × 300 at (400, 350) | `None` (≈ 1.13: the same solid shape; old `Some(Fill)`) | 08D §31.2; CP.2; §8 |
| UCo·C2(d) | same (`ucc_c7c`, unchanged) | shift 50 px, blocks 300 × 400 and 250 × 400 | `None` (≈ 1.2) | CS.2 (kept) |
| UCo·C3(a) | `Mask::filled` (unit) | 7 × 7: the ring of the square (1,1)–(5,5) set (16 px); then the same ring with (3,5) unset; then an empty mask | 25 set (the 3 × 3 inside set); 15 set (the inside reaches the edge through (3,5), unchanged); empty | CP.1 |
| UCo·C3(b) | `Mask::box_fill` (unit) | 10 × 10 with a 4 × 2 block (8 px); aspects 2.0, 1.0, 4.0; an empty mask | 1.0; 0.5 (box 4 × 4); 0.5 (box 8 × 2); `None` | CP.1 |
| UCo·C4(a) | research engine run (`uco_check.rs`, `id2_runs::ill()`) | the T7 case: cut-out `FakeCutout::new(x_table(1600, 1000, (184, 172, 1232, 656), 40, 32))` (its triangle open, a hole); the style answers exactly (`style_exact`) a 768 × 512 RGB PNG, white with `x_table(768, 512, (20, 58, 728, 396), 22, 26)` in (60, 52, 48); the check answers passed | calls: `style:1` then `check:1` (no backstop); the stored drawing `check == Passed`, `iou == Some(v)` with v ≥ `IOU_MIN` (computed ≈ 0.95); the view is not `needs_check` | 08D §31.2; CP.2–CP.3; evidence §5 (old: `fill`, rel ≈ 1.64; its IoU against the open mask ≈ 0.42) |
| UCo·C4(b) | log (captured with `cr34_parts::logged`, `crates/research/tests/engine/cr34_parts.rs` ~238) | C4(a) | exactly one `illustrator.stage run=<id> stage=backstop outcome=ok`; no `outcome=fill`, `outcome=position`, `outcome=differs` | CP.3 "the IoU-by-box still runs" |
| UCo·C5(a) | research engine turns | a drawing stopped by the size check (the style answers C1(e)'s solid panel at C4's scale: block x 20–747, y 58–453 on 768 × 512): view `needs_check`, reason `PLACEMENT_REASON` — the state the 12-17 drawings are in; then 3 noted turns | no new run; the view's state, reason and `drawing_id` unchanged | 08D §31.2 "is not redrawn"; CP.4 |
| UCo·C5(b) | `illustration_redraw` | C5(a)'s view; the style answer switched to C4(a)'s drawing; Redraw; turns | one `draw` run; `style` then `check` calls; the view leaves `needs_check` (state `to_check` or `needs_points`), reason not `PLACEMENT_REASON` | 08D §31.2 "re-evaluated on the next check (Redraw …)"; CP.4 |
| UCo·C5(c) | `illustration_send_back` | C5(a)'s view; the corrected style answer is C4(a)'s drawing; Send back "the legs are thinner" | one `correct` run; its check unit runs both backstops and the check call; the view leaves `needs_check` as C5(b) | 08D §31.2 "(… Send back)"; CP.4 |

**Unit test commands:** `cargo test -p psm-illustrate --lib mask::` · `cargo test -p psm-illustrate --test engine
uco_fill::` · `cargo test -p psm-illustrate --test engine ucc_centre::` · `cargo test -p psm-research --test engine
uco_check::` · `cargo test -p psm-research --test engine ucc_accuracy::` · `cargo test -p psm-research --test engine
id2_runs::` · `cargo clippy -p psm-illustrate -p psm-research --all-targets -- -D warnings` · `cargo check --workspace`.

## Unit 2 — Place points with a check warning; the publish count

**Unit id:** `UCo·U2` · **Rows:** UCo·C6–C10 · **Changes app files:** yes

### Files
New: `crates/testkit/tests/suite/illustrator/uco_publish.rs`,
`apps/desktop/src/features/workspace/__tests__/uco_place_points.test.tsx`,
`apps/desktop/src/features/publish/__tests__/uco_publish_line.test.tsx`. Edited:
`crates/research/tests/engine/uco_check.rs` (C6), `crates/core/src/{services/publish.rs, domain/publish.rs}`,
`crates/integrations/src/lib.rs` (`IllustratorPublishDrawings` and its wiring), `apps/desktop/src-tauri/src/commands/
publish.rs` (DTO field), `apps/desktop/src/services/bindings.ts` (regenerated), `apps/desktop/src/features/workspace/
{DimensionCard.tsx, drawingWords.ts}`, `apps/desktop/src/features/publish/PublishPopover.tsx`,
`crates/testkit/tests/suite/illustrator/mod.rs`, every Rust literal of `PublishPreviewItem` (compile-only, §8),
`docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.

### Core mechanisms
None.

### Ordered tasks
1. `PublishDrawings::lines_missing`; `IllustratorPublishDrawings` answers it from the illustrator's card list (CP.6);
   the illustrator reaches it once research is built (§4.6).
2. `PublishPreviewItem.drawings_lines_missing` at the preview site only (CP.6); the desktop DTO field (left out when 0);
   bindings.
3. Window: `PLACE_WORDS`, `wordsOf` / `actionsOf` / `primaryOf` for a `needs_check` card with `unplaced` (CP.5);
   `drawingsLine` and the Check button (CP.6).
4. Guide: `01` (a flagged drawing with a missing line offers Place points; the publish window's "approved with lines
   missing"), `02` (`PublishDrawings::lines_missing`, read at preview only), `04` (append: "the card's `unplaced` ↔ the
   publish window's count of drawings sent with lines missing").

### Criteria (5 criteria)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| UCo·C6(a) | `illustrations_list` (research engine, `uco_check.rs`, `id2_runs::ill()`) | the Side shot (`dchairA_side`; Side's one line is the seat line, `spots` rule): the check answers findings on both attempts (`faithful: false`, one shape difference; the style answers both attempts) and the spots answer leaves out the seat spot (`seat_answer(false)`, as `id2_c19b`) | Side's card: `state == "needs_check"`, `reason` == the drawing's stored check reason (the findings), `unplaced == [<the seat line's name>]` | 08D §31.1 "lists both"; CP.5 (the data the window reads) |
| UCo·C6(b) | `illustration_approve` | C6(a)'s illustration, lines still missing | `Ok`; the card `approved == true`, `unplaced` unchanged | 08D §31.1 "Approving it is still possible"; CP.5 |
| UCo·C6(c) | `illustration_points_set` | C6(a)'s illustration, each listed line given two points | each `Ok`; the card then `state == "needs_check"`, the same reason, `unplaced == []` | 08D §31.1 "its actions include Place points"; CP.5 |
| UCo·C7(a) | `PublishService::preview` (testkit `uco_publish.rs`, `id4_publish::setup(&["Front", "Side"], true)`) | Front and Side drawn; Front set `needs_check` with one line without a place (its stored geometry emptied for a line with a value, as `cr42_publish_approves::state` sets states); Side `to_check` | the item: `drawings_sent 2`, `drawings_approved_now 2`, `drawings_flagged_now 1`, `drawings_lines_missing 1` | 08D §31.1 "the publish confirmation's count of drawings approved with lines missing"; CP.6 |
| UCo·C7(b) | same | C7(a) with Front approved by hand first | `drawings_approved_now 1`, `drawings_flagged_now 0`, `drawings_lines_missing 1` | CP.6; D19 |
| UCo·C7(c) | same | C7(a) after Front's line is given points (`illustration_points_set`) | `drawings_lines_missing 0` | CP.6 |
| UCo·C7(d) | same | Front `needs_points` instead (not sendable) | `drawings_not_ready 1`, `drawings_lines_missing 0` | 08D §25.4; CP.6 |
| UCo·C8(a) | window DOM (`DimensionCard`, card fixture as `cr37_not_on_this_piece.test.tsx`) | `needs_check`, reason "The drawing's position or size differs from the photo", `unplaced ['Floor clearance']`, not approved | the words "The drawing's position or size differs from the photo · Floor clearance to place"; the action row has "Approve", "Place points", "Send back" in that relative order | 08D §31.1 "(…differs from the photo · Floor clearance to place)"; CP.5 |
| UCo·C8(b) | same | `unplaced ['Floor clearance', 'Seat depth']`; then reason `null` | "The drawing's position or size differs from the photo · Floor clearance, Seat depth to place"; "Floor clearance to place" | CP.5 |
| UCo·C8(c) | same | `unplaced []` | the words are the reason alone; no "Place points" (today's needs-check card) | CP.5 |
| UCo·C8(d) | same | C8(a) approved by hand | pill "Approved"; the action row has "Unapprove" and "Place points" | 08D §31.1; CP.5 |
| UCo·C9(a) | window DOM | press "Place points" on C8(a)'s card in the strip | `onPlace` called once with that card (the Place points view opens) | 08D §7.2, §31.1; CP.5 |
| UCo·C9(b) | `DimensionStage` (the large view) | C8(a)'s card | "Place points" is the dark button (`data-primary`); "Approve" is offered | CP.5; D18 |
| UCo·C9(c) | `ReviewDrawings` (the AI review, as `ucd_review_drawings.test.tsx`) | C8(a)'s card listed | its action row has "Place points" | 08D §29, §31.1; CP.5 |
| UCo·C10(a) | window DOM (`PublishPopover`, `publishPreview` mocked as `id4_publish_line.test.tsx`) | item `drawings_sent 2, drawings_approved_now 2, drawings_flagged_now 1, drawings_lines_missing 1` | "Dimension drawings: 2 sent, 2 approved by this publish (1 flagged by the check) · 1 approved with lines missing"; the Check button | 08D §31.1, §25.3; CP.6 |
| UCo·C10(b) | same | `drawings_sent 1, drawings_approved_now 0, drawings_lines_missing 1, drawings_not_ready 1` | "Dimension drawings: 1 sent · 1 approved with lines missing · 1 not ready, not sent"; the Check button | CP.6; D19 |
| UCo·C10(c) | same | `drawings_lines_missing` absent | the line exactly as today (`id4_c7c_…` texts) | CP.6 |

**Unit test commands:** `cargo test -p psm-research --test engine uco_check::` · `cargo test -p psm-testkit --test suite
illustrator::uco_publish::` · `cargo test -p psm-testkit --test suite illustrator::id4_publish::` · `cargo test -p
psm-testkit --test suite illustrator::cr42_publish_approves::` · `cd apps/desktop && npm run build && cd ../.. && cargo
test -p psm-desktop export_bindings` · `cd apps/desktop && npx vitest run
src/features/workspace/__tests__/uco_place_points.test.tsx src/features/publish/__tests__/uco_publish_line.test.tsx
src/features/publish/__tests__/id4_publish_line.test.tsx src/features/workspace/__tests__/cr37_not_on_this_piece.test.tsx
src/features/workspace/__tests__/id3_strip.test.tsx src/features/workspace/__tests__/ucm_use_another_shot.test.tsx
src/features/form/__tests__/ucd_review_drawings.test.tsx` (`ucm_use_another_shot.test.tsx` is new in UCm) · `cd
apps/desktop && npm run typecheck`. Then the closing gate
(master plan §11) once.

## Files expected to change
As U1 and U2 **Files**.

## Delegated choices (implementer decides; record under Assumptions)
- How the illustrator reaches `IllustratorPublishDrawings` (move the `set_drawings` call after `build_research`, or a
  `OnceLock` set there): the observable is C7's.
- `Mask::filled`'s walk (a queue over unset pixels from the edges, 4-connected, as `clear_white`).
- Where the T7 shape helper lives in `uco_check.rs` (a local function drawing `x_table` into an `RgbImage`).
- The fallback of CP.6 (D20: no illustrator, or its list fails → an empty set, one `tracing::warn`, the preview answers)
  has no row (no test can make the card list fail without faking an internal collaborator); write it as the smallest
  `match`/`unwrap_or_default` and name it under Assumptions.

## Hazards
- `lines_missing` calls the illustrator, which reads the stores: call it **outside** any `store.transaction` (the
  preview already calls `drawing_partition` outside one, `publish.rs` ~914). The confirmation (`~984`) never calls it
  (`cr42_c6e_publish_makes_no_research_call` stays green). One `illustrator.listed` line per preview is expected.
- `placement_differs` fills its inputs itself (callers cannot forget); `iou_by_box` stays pure and the run passes
  `mask.filled()` (the drawing's silhouette is already filled by `clear_white`, so filling it again changes nothing).
- `FILL_MAX` has no other user (`grep` before removing); the DL line's `fill=` (silhouette ÷ canvas of the delivered
  drawing) is not this rule and does not change.

## Manual try-out (owner; this Mac, master plan §11; an OpenAI key is needed for step 4)
1. Start the app. Open a session whose drawing says "The drawing's position or size differs from the photo" and has a
   line missing (for example the X-legged table T7-101226 of 17 December).
2. The card says "…differs from the photo · Floor clearance to place" and offers **Place points** (the dark button)
   beside Approve.
3. Press Place points, put the two points of the floor clearance, and confirm: the card no longer names the line.
4. Press **Redraw** on that drawing: the new drawing of the same table is no longer flagged.
5. Leave a line missing on a flagged drawing and open the Publish window: its drawings line says "· 1 approved with lines
   missing" and offers Check.

## Guide files
`docs/guide/01_product.md` (U2), `02_architecture.md` (U1, U2), `04_change_impact.md` (append, U1 task 5, U2 task 4),
`05_working.md` (U1: the backstop log row's words).

## Review log

### 2026-12-17 — implement r1 (Claude Opus 5.5)
**Built.** U1 (`7a4a1627`): `Mask::filled` (unset regions touching no edge set; a queue from the edges, 4-connected) and
`Mask::box_fill(aspect)` (CP.1, inline tests `uco_c3a`/`uco_c3b`); `placement_differs` fills both masks, keeps the position
rule on the filled masks' offsets, and compares `box_fill` at the photo box's aspect with `FILL_RATIO_MAX = 1.5`
(`FILL_MAX` removed; no other user); the check unit's IoU compares with `mask.filled()` (CP.3; order, outcomes, reasons and
log values unchanged). Tests `uco_fill.rs` (C1, C2(c)), `uco_check.rs` (C4 the T7 table: `style:1`, `check:1`, Passed,
IoU ≥ 0.5, one `backstop outcome=ok` line; C5 a solid-panel drawing stays flagged over three noted turns, Redraw and Send
back re-evaluate it). Guide 02, 04 (appended), 05. U2 (`3b2e3c29`): `PublishDrawings::lines_missing` (required);
`IllustratorPublishDrawings` holds the illustrator in a `OnceLock` set right after `build_research` and answers the card
ids with a non-empty `unplaced`; `PublishPreviewItem.drawings_lines_missing` set at preview only, after
`drawing_partition`, outside any transaction (`lines_missing_of`); DTO field (left out when 0), bindings regenerated;
window `PLACE_WORDS.toPlace`, `wordsOf` / `actionsOf` / `primaryOf` for a `needs_check` card with `unplaced`;
`drawingsLine` "· n approved with lines missing" and the Check button when n > 0. Tests `uco_check.rs` C6,
`uco_publish.rs` C7, `uco_place_points.test.tsx` C8–C9, `uco_publish_line.test.tsx` C10. Guide 01, 02, 04 (appended).
**Assumptions.** A1 the publish preview asks the illustrator only when it sends at least one drawing (the count is 0
otherwise anyway). A2 D20 fallback: without the illustrator `lines_missing` answers an error; the preview turns any error
into an empty set with one `tracing::warn` (target `psm::publish`) and answers (no row, as the plan says). A3 a needs-check
card without a reason and with lines missing says the lines alone, in the reason style. A4 the strip's small card keeps no
dark button (as for needs points today); the dark Place points shows where a dark button exists (the large view).
A5 C6's check answer is an inline findings answer with one shape difference (the recorded `checks.json` has none with
exactly one). A6 C7 empties Front's geometry entry with the lowest line-id key (a line with a value) and sets states by SQL
as `cr42_publish_approves::state`. A7 C5(c) "both backstops ran" is asserted as the one `backstop outcome=ok` line (written
only after both pass) plus the check call. A8 the X-table fixture is written twice (`uco_fill.rs` as a `Mask`,
`uco_check.rs` as an RGB drawing and a mask): two crates' test programs.
**Re-derivations (§8).** `ucc_centre.rs` `ucc_c7b`: old input (solid 300 × 400 vs solid 200 × 300) old `Some(Fill)` → the
photo gets an opening x 400–599, y 400–699 open at its bottom edge → `Some(Fill)` (UCo·C2(b)); the old input is
`uco_c2c` → `None`. `ucc_accuracy.rs` `ucc_c12a`: the answer is the style crop's content scaled to 70 % at (0.27·W,
0.15·H) on a white canvas of the crop's size; assertions unchanged (stopped by `position`). No other test's outcome moved
in the full suite. **Deviations.** None: every changed file is in the plan's perimeter; no Rust literal of
`PublishPreviewItem` existed outside core.
**Gate.** `npm run build` ok; `cargo test --workspace --no-fail-fast` 4931 passed, 3 failed — `ucn_settings_log` ×3 "start
the isolated test process: Bad file descriptor" (spawn under the parallel suite, as in UCm's gate; stem alone 3/3 green);
clippy, fmt, typecheck green; `npm test` 2449/2450 — `p33_split_grid` C4(d) under load (file alone 7/7 green).

### 2026-12-17 — review r1 (Claude Opus 5.5): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: `git diff --stat 7a4a1627^ 3b2e3c29` = the 25 files of U1 + U2 Files, no extra, none
missing; the close commit holds only the plan and the handoff. CP.1: `Mask::filled` marks unset pixels reachable from the
four edges (4-connected queue) and sets the rest (ring 16 → 25, opened ring unchanged, empty unchanged); `box_fill`
implements §4.6's box formula exactly (`None` on empty). CP.2: `placement_differs` fills both sides itself, position on the
filled masks' offsets (same bboxes as unfilled), aspect from `p`'s bbox, ratio `max(fd/fp, fp/fd) > 1.5`; `FILL_MAX` gone.
CP.3: `run.rs` changes only the IoU input to `mask.filled()`; order, outcomes, reasons and log values unchanged. CP.4: no
code re-checks stored drawings (C5(a) three noted turns, no run; C5(b)/(c) Redraw and Send back re-evaluate). CP.5:
`wordsOf`/`stateActionsOf`/`primaryOf` change only the `needs_check` branch; UCl/UCm words and actions untouched; words exact
("<reason> · <names> to place", lines alone without a reason). CP.6: `lines_missing_of` runs at preview only, after
`drawing_partition`, outside any transaction, counts sent ∩ `lines_missing`; error/absent illustrator → 0 with one
`psm::publish` warn; the confirmation never calls it; `IllustratorPublishDrawings` reads `IllustratorApi::list` (read-only:
one research transaction + `illustrator.listed`) through a `OnceLock` set after `build_research`; DTO field skip-if-zero,
bindings match. Tests: every row asserts its exact outcome at its boundary (C1 rows' old rule gave `Some(Fill)` for (a)–(c),
so they discriminate; C7 runs through the real `App` wiring; C7(d) proves the intersection with sent drawings; C8(c) proves
no Place points without unplaced). Re-derivations `ucc_c7b`, `ucc_c12a` exactly as master plan §8. Assumptions A1–A11
consistent with 08D §31 and D15–D21. H1–H8: preview-only read, no shop write; mask ops are not pixel decoding (H3); the core
port is generic (H7); no Tauri in core (H8). Guide 01/02/04/05 updated. Checks (reviewer run, this tree): see Tracker line.
**Notes** (`backlog_uc_1217/UCo_check_and_points.md`): R1 `uco_c10d` has no row (traces to CP.6's Check button); R2 holes
open at a crop/canvas edge are not filled; R3 one card list per item in each preview.

