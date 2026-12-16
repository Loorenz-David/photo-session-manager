---
plan: UCe_drawing_framing
role: projection
round: 0
verdict: AMENDMENTS_REQUIRED
date: 2026-12-16
actor: claude-opus-5.5 (pipeline-projectionist)
---
# Projection of UCe_drawing_framing (round 0)

The framing plan can be built, but it needs amendments first. As written, an implementer would have to choose how
points move between the drawing as delivered and the framed drawing, and that choice decides whether lines land in the
right place. The plan does not settle it. Several test rows also cannot tell a framed drawing from an unframed one
under the shipped square export shape, and the photo tool's turn, flip and shape controls live in a file the plan
neither names nor allows to change. Nothing needs the owner: every gap has an answer in the book or a clear
smallest option. One precondition is also unmet: the other lane (R) has not been merged into this branch yet. The
coordinator folds the amendments below into the plan and the master plan, then merges lane R. After that the
implementer prompt can be compiled.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner. Every row below goes to the coordinator: a plan or master-plan amendment, or a delegation
recorded in the plan.

## Gate check
- Intention: `docs/intention/intention.md` **RATIFIED**; `08D` RATIFIED, §28.5 (E40) present; `10D` MC-27/MC-28 present. Pass.
- `depends_on`: `plans/UCd_drawings_in_review.md` Tracker **APPROVED** (2026-12-16). Pass. No upstream handoff pending.
- **Plan precondition not met (P0, see L14).** The plan says "This plan's projection runs on the merged tree", and
  master plan §3 Join says lane R is merged first. In fact `origin/main` is still `bbd5adc9`, `feature/uc-review` is
  **not** an ancestor of `HEAD` (`3eb17f67`), and lane R is still building (`UCi` IMPLEMENTED, `UCj` NOT_STARTED in
  `../Photo-Session-Manager-uc-review`). I did not stop for this. Every row except L13 is independent of lane R. I
  projected L13 from lane R's approved `UCf` code, read-only in its worktree.

## Decision ledger
| # | Decision point | Class | Proposed routing |
|---|---|---|---|
| L1 | **Which coordinate space each step works in, at the one loading point.** FR.6's `framed_drawing(png, framing) -> Result<Cleared>` returns only the framed layer. But the model's answers are normalised to the **raw** drawing the spots call saw. They are accepted against its silhouette: `run.rs` `result` ~938 (`accept`, `accept_parts`, `example::counted` on `c.silhouette`), and `actions.rs` `latest_spots`/`latest_example` (~210/~247, given `&cleared`) at every recompose site. Accepting them against the framed silhouette puts every model point in the wrong place. Separately, `accept_parts` sorts parts along the side's axis, so sorting after a flip or turn reverses the order of the leaves and the numbers land on the wrong leaf. Task 3 ("model and human ends go through `map_point`; rule lines placed on the framed silhouette") does not settle hybrid lines either: a spots line to the `floor` (`lines.rs` ~407 takes `bbox.y1`), parts (`place_parts` uses the mask size), or MV's scale, which comes from rule lines and is applied to model lines. | **plan gap** (silent-failure, high) | Amend FR.6 and task 3 so the loader returns **both** layers (unframed `Cleared`, framed `Cleared`, the `DrawingFrame`, both sizes). Then, in order: (1) accept spots, parts and example answers on the **unframed** silhouette, sorting parts there; (2) map every accepted spot (px), every model part end and every human point (normalised) into the framed space, keeping the parts' order; an input that maps outside the crop is dropped, so its line falls to its existing "missing" outcome (`SpotNotFound` / parts `NotFound`); (3) run `place_lines_measured` once on the **framed** silhouette, so rule, floor, parts and MV all work in one space; (4) store `geometry` by unmapping **every** placed end, rule lines included, and store the beside `side` as it landed on the framed drawing. Also add this rule: every site that draws or shows from **stored** geometry maps each end first, and an unmapped end makes the line unplaced. Those sites are `points_get` (`settled_placements` ~1532), `illustration_render` (`placements_from_geometry` ~1805), Keep as guide, and the redraw paths. |
| L2 | **Units and edges of `map_point`.** The registry (§4.3) has `map_point` take and return normalised points. But stored geometry and `SpotMap` are **pixels** of the cleared layer (`geometry_json` writes `ends.a.0` px; `place` multiplies human points by the mask size). Normalising the framed side by the rounded pixel rect (`framed_size`) gives a different answer from normalising by the fractional rect. And a rule line placed on column 0 of a framed silhouette that the crop cuts (exactly C3(a)'s case) comes back through unmap then map as −1e-16, so it returns `None`. The next stored-geometry read then makes it unplaced and the view `needs_points`. | **plan gap** | Amend §4.3: normalise the framed space by `framed_size` (pixel rule) and the unframed space by the layer's width × height. `map_point` returns `None` only when the point is outside the crop by more than 1e-9 (normalised); otherwise it clamps to [0, 1]. C1(c) states the tolerance. |
| L3 | **Use other attempt swaps the image under the same `drawing_id`.** `store::swap_attempts(conn, drawing.id)` (`actions.rs` ~1267) swaps `drawing_sha`/`other_sha` and keeps `drawing_id`, so FR.3's "cleared when `drawing_id` changes" never fires. The framing made on attempt A is then applied to attempt B, which can have a different size, so the framing may no longer validate or may crop the wrong area. | **plan gap** (book answers it: "cleared when a new drawing arrives") | Amend FR.3: framing is cleared whenever the view's drawing **image** changes (`drawing_id` **or** `drawing_sha`), Use other attempt included. Add a row C5(c): `illustration_use_other` on a framed `needs_check` drawing → `framing` NULL, and its WebP unframed (by L4's observable). |
| L4 | **Telling framed from unframed under the default export shape.** `ExportShape` defaults to `1:1` (`config.rs` ~13), so every card WebP is 1600 × 1600 whether framed or not. That makes C2(a)'s "its size is the framed layer's plus the lines' frame" false. C5(a) "the new WebP framed" and C5(b) "unframed" then have no outcome a test can check. | **plan gap** (decidability) | Amend C2(a), C5(a), C5(b) and L3's C5(c): the fixture sets `illustrator.export.shape = as_drawn` and uses a landscape layer. The outcome is the WebP's orientation: portrait after a 1-turn framing, landscape when unframed. Or (C5(a)) the bytes equal the WebP that `frame_set` produced with the same framing when nothing else changed. |
| L5 | **C4(b) names the wrong artefact.** `illustration_render` (`actions.rs` ~1783) returns a **WebP** composed at `Frame::AsDrawn`, with the canvas margin, scaled to a 1600 long edge. It is not a PNG at `points_get`'s size, framed or not. | **plan gap** (decidability) | Amend C4(b): the rendered WebP is portrait for a 1-turn framing of a landscape layer (landscape before the framing), and its lines are drawn from the mapped geometry. |
| L6 | **C3(b) "stored `geometry` unchanged".** Under L1 the rule lines' entries are re-placed on the framed silhouette and stored again (by design), and the spots entries come back through a float round trip. | **plan gap** (decidability) | Amend C3(b): the **spots and human lines'** stored ends are unchanged within 1e-6 px; `human_points` is byte-equal. |
| L7 | **C2(a) "the row's `framing` stored".** The implementer may re-serialise `CompositionValues` with serde, which changes key order and float text. | free choice → state it | C2(a) compares the stored value **parsed** with the input's values. |
| L8 | **The photo tool's controls are not where the plan says.** `EditorToolbar.tsx` has Revert, Loupe, Snapping, Copy and Paste only. Turn, flip, straighten, Shape and Normal/Split live in `features/compose/CompositionSection.tsx`, which needs a `photo: Photo` (for `OutputPreview`/`SplitPreviews`) and always offers Split. `useComposeGesture` also takes `photo: Photo` (`useComposeGesture.ts` ~14, ~161–173). U2's perimeter edits **no** compose file, so "the same controls, no second implementation" (task 2, C8) cannot be met without either a type cast or a copy of the controls. | **plan gap** | Amend U2: name `CompositionSection.tsx` (not `EditorToolbar.tsx`) as the controls' home. Add `CompositionSection.tsx` and `useComposeGesture.ts` to the perimeter with a narrowing change: the gesture takes `{ id, composition }`; the section's `photo` becomes optional, and without it the Normal/Split segment and the output preview are hidden (the drawing tool is kind `normal` only, L10). C8's wording becomes "the photo tool's controls (Shape, Rotate and flip, straighten)". The photo editor's own tests (`features/compose/__tests__/`) must stay green. That is the no-regression check. |
| L9 | **The editor's own behaviour.** (a) Which control is "the tool's reset" in C9(c): `EditorToolbar`'s **Revert** ("back to how it was when the editor opened") or `CompositionSection`'s **Reset** ("back to the default framing")? Does pressing it call `illustrationFrameClear` at once, and does the tool then close? (b) The machine emits `Save` effects on every commit (`machine.ts` `commit`); the drawing tool must hold them until **Done**. (c) **Done** with nothing changed: no call? (d) The values the editor opens with when no framing is stored. (e) The words for Cancel and Reset framing (only "Frame" is given). | **free choice** → delegate in writing | Delegate: (a) `CompositionSection`'s **Reset** clears: one `illustrationFrameClear` at once (only when a framing is stored), then the tool closes; Revert keeps its photo meaning (back to the opening values, no call). (b) `Save` effects are held and Done sends the last values once. (c) Done with values equal to the opening ones sends nothing. (d) Default `{kind: normal, shape: original, orientation: named, quarter_turns: 0, flip: none, straighten: 0, rect: (0,0,1,1)}` on the layer's width × height. (e) "Cancel" and "Reset framing" in `drawingWords.ts`. C9(c) states (a). |
| L10 | **A split framing.** FR.1 says "kind `normal`", but `validate` accepts a valid 2:1 split. | plan gap (small) | Amend FR.1 and C2(b): `kind: split` → `invalid_value`, nothing stored. |
| L11 | **The framed silhouette, and straighten resampling.** `Cleared.silhouette` comes from `clear_white` on RGB. After `frame_drawing` the layer is RGBA with interpolated edges. | free choice → delegate | Delegate: framed silhouette = `Mask::from_alpha(framed layer)` (the function `compose_view` already uses); bilinear resampling for straighten; transparent where straighten uncovers the canvas (already delegated). |
| L12 | **C1 fixtures.** C1(c) gives no layer size; C1(a) writes `flip: false` where §4.3 names the field `flip_horizontal`. | free choice / nit | C1(c) uses a 400 × 200 layer; its 20 points are framed points unmapped (so each lies inside the crop), plus one point at (0.02, 0.02) of the unframed layer, which gives `None`. C1(a) uses `flip_horizontal: false`. Checked: C1(a)'s expected (149, 300) is right (clockwise, (x, y) → (H−1−y, x)); so is C1(b)'s (200, 50) with 200 × 200 (pixel rule). |
| L13 | **The measuring page now reads the item's own drawing.** Lane R's approved `UCf` (UC19) makes `measuring_drawings` (`crates/integrations/src/lib.rs` ~447 in `feature/uc-review`) use `IllustratorApi::points_get` for a view's drawing. After the merge, framing therefore reaches the measuring page (Mac and phone) through `points_get`. That makes **D17** and FR.4's "reads the guide's examples, never a session's drawing row, so it needs no change" stale. Master plan §3 also mentions "UCe's phone row", and the plan has no such row. Separately, Keep as guide has **no caller** in the window (10I D46 removed it; only `readGuard.ts`/`bindings.ts` name it), so C4(c) tests an action the owner cannot reach. | **plan gap** (master-plan fold-back, after the merge) | After merging lane R, amend D17 and FR.4: the measuring page shows the framed drawing through `points_get`. Add a row C4(e): `measuring_drawings` for a session with a framed drawing returns the framed layer's size and framed points (testkit). Keep C4(c) as a cheap data row or cut it (coordinator's call). Either way the narrative must not say Keep as guide is how the measuring page shows framing. |
| L14 | **Lane R merge precondition** (see Gate check). | precondition | The coordinator merges `origin/main` with lane R and regenerates `bindings.ts` **before** compiling the implementer prompt (plan header, master plan §3 Join). Re-read L13 against the merged tree. No new projection is needed for the other rows. |
| L15 | **`frame_set` must emit `illustrations_changed`, and the editor must not open on a cached framing.** U2 task 3 relies on the bridge reloading the card. No backend row asserts the event. `qk.drawingFrame(id)` is not refreshed by the bridge (`bridge.ts` is not in the perimeter), so reopening Frame after a Done can show the old framing, and the next Done would then save stale values. | plan gap (small) / free choice | Add "one `illustrations_changed` for the session" to C2(a)'s outcome. Delegate: `illustrationFrameSet`/`Clear` invalidate `qk.drawingFrame(id)` on success, or the editor reads it fresh on open. |

## Reality checks (paths, symbols, cited lines; tree `3eb17f67`)
- All "New" paths are absent (correct). All "Edited" paths exist, including `crates/research/src/api_impl.rs` (trait impl at ~334).
- **A second `IllustratorApi` impl** is `BlockingFinish` in `apps/desktop/src-tauri/src/lib.rs` ~6840 (a test double). The three
  new trait methods must be added there too (the file is already in the perimeter; the plan should say so).
- Line drift since `bbd5adc9` (UCa–UCd added code; non-blocking, but the plan's "~" lines mislead): `place.rs`
  `stored_export_shape` ~372→**426**, `store_export_shape` ~390→**444**, `cleared_drawing` ~1176→**1419**, `webp`
  ~1286→**1529**, `compose_view` ~1369→**1612**. The `actions.rs` load sites ~417/658/802/1292/1373/1473/1710/1768 →
  **426/667/811/1329/1410/1510/1746/1804** (8 sites, the count matches: `redraw_lines`, `redraw_values`,
  `redraw_shape`, `change_not_on_piece`, `replace_points`, `illustration_points_get`, `illustration_keep_as_guide`,
  `illustration_render`). `points_set` ~1423→**1459**, `points_get` ~1464→**1501**. `run.rs` result load ~857→**938**.
  `store.rs` `DrawingChange` ~973 ✓, `put_illustration` ~994. `ensure.rs` 188/223/236 ✓. `p01_storage_identity.rs` ~377 ✓.
  `api.rs` trait ~126, `points_get` ~212, `render` ~233. `collect_commands!` ~3368 ✓.
- `put_illustration`'s upsert names its columns explicitly, so `framing` survives every `put_illustration` unless code sets
  it to NULL. That fits the delegated "who writes NULL" choice; L3 adds the swap path.
- `validate`'s frame for FR.1 = the stored PNG's size = `cleared.drawing` size (`clear_white` keeps the size) ✓.
- The straighten convention to copy: `inside_after_straighten` / `source_box` (`mechanisms/composition.rs` ~48–60,
  ~246–260), which maps an output point to the source as `sx = cx + cos·dx + sin·dy`, `sy = cy − sin·dx + cos·dy`. The
  turn, after the flip, is `(u, v) → (v, h0 − u)` for 1 turn. `frame.rs` must use the same signs (the window's
  `geometry.ts` shares them through `composition_cases.json`).

## Criteria decidability (can the test be written now, with one exact outcome? is the fixture producible?)
| Row | Writable now | Producible | Note |
|---|---|---|---|
| C1(a) | yes | yes | expected value verified (L12 naming nit) |
| C1(b) | yes | yes | verified |
| C1(c) | after L2, L12 | yes | needs the tolerance and the layer size |
| C2(a) | after L4, L7, L15 | yes | size clause false under 1:1 |
| C2(b) | yes (+L10) | yes | `rect_too_small` → `Error::InvalidValue` → `invalid_value` |
| C2(c) | yes | yes | existing `research_unavailable` pattern |
| C3(a) | after L1 | yes | depends on where acceptance and placement run |
| C3(b) | after L1, L6 | yes | "unchanged" scoped |
| C3(c) | after L1, L2 | yes | — |
| C4(a) | after L1, L2 | yes | — |
| C4(b) | after L5 | yes | wrong artefact today |
| C4(c) | yes | yes | reachability note in L13 |
| C4(d) | yes | yes | before/after must come from the same compose path; FR.3 promises equal bytes, so a difference is a real finding |
| C5(a), C5(b) | after L4 | yes | — |
| C6 | yes | yes | precedent `id4_publish.rs` ~444 (`drawing_redrawn` count), publish file |
| C7 | yes | yes | precedent: the `export_shape` ensure step |
| C8 | after L8 | yes | "toolbar" names the wrong component |
| C9(a) | after L8, L9(b) | yes | — |
| C9(b) | yes | yes | — |
| C9(c) | after L9(a) | yes | which control is ambiguous |
| C10 | yes | yes | likely green without a change (regression row) |
| C11 | yes | yes | `DimensionStage container` from UCd |

**Trace:** every row traces to FR.1–FR.6, 08D §18/§28.5/§29, D15/D17 or §4.4/§4.5, and every FR item is served
(FR.1 C2/C8/C9, FR.2 C1/C3/C4(a), FR.3 C4(d)/C5, FR.4 C4/C10, FR.5 C6, FR.6 C3–C5). The FR.4 measuring-page clause is
currently served by C4(c) through an unreachable action; after the merge it should be served by C4(e) (L13).

## Write perimeter of this session
One file written: this handoff. Nothing else was edited. Nothing was committed. No archgraph.
