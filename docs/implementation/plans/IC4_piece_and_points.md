---
phase: IC4_piece_and_points
title: The piece, the session's drawings and Place points — the cut-out keeps the object that lies most within the shot's framing (nearest its centre on a tie; never one outside it), or the object the photographer taps on the photo, which redraws as a correction and is kept for that photo until its framing changes; the run's trace says which object was kept and how many were seen; the drawings are asked for with the photos, shown at once for a session seen before and loaded ahead, with a log line of the list's time; Place points lists every line by its dimension's name and moves only the one picked
difficulty: high
projection: no
depends_on: [CR26_batch_and_compare]
blocked_on: none
---
# IC4 — The piece, the session's drawings and Place points (changelog E13 (2)–(4); book 08D §17 items 1–3)

**Tracker:** APPROVED (2026-12-08, opus review r1: APPROVED_WITH_NOTES; all 45 rows proved at their boundary; review-mode checks green; H1–H8 hold; 5 notes in `backlog_illustrator/IC4_piece_and_points.md`; narrative written)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is the
Tracker line of the plan named there.)

## Goal
Book `08D` §17 items 1–3 (changelog E13), by master plan illustrator §5 **PC** (the piece), **TP** (the tap), **DS**
(drawings with the session), **PP** (Place points picks the line) and the dated E13 amendments of DI5.4, IS, KG.3, §4.
(U1) the engine's choice of the piece and the port that carries a hint (`psm_illustrate::choose`, `Cutout::cut(photo,
hint)`, Vision returning every instance), and the framing rectangle in whole-photo fractions in core
(`mechanisms::composition::source_box`). (U2) the run's cut-out from the framing and the tap; the tap's storage, action and
lifetime; the trace step. (U3) the drawings with the session (read at open, remembered, preloaded, logged), Place points'
line list, and the tap on screen (large view and Send back).
**Not here:** pointing at parts of the piece (Place points is that, item 3); drawing from the framed photo (the style
input stays the whole photo cropped to the chosen object, IMG.2); a non-Mac cut-out; any change to approval, Keep as
guide, publishing, the judge or its retry; the guide's Named spot lines (08D §5.3, unchanged).

## How to work this plan (flow.md §10, master plan illustrator §3)
One runner phase of 3 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `IC4·C<n>(<row>)`; tests named after their row (`ic4_c1a_<slug>`).
- **Open details:** read 08D §17 and changelog E13, then master plan illustrator §5 **PC, TP, DS, PP**, the E13 amendments
  (§4.10, DI5.4, IS9, KG.3, §4.8) and §6; then the smallest option, recorded under **Assumptions**.
- **Reviewer notes:** `docs/implementation/backlog_illustrator/IC4_piece_and_points.md` (new file).
- **No test calls OpenAI, Shopify, Capture One, a camera or the phone**: fakes (`ResearchTestSeams`, `FakeImageEdit`,
  `FakeCutout`, fake commerce) and recorded fixtures only. **The Apple Vision row (`IC4·C4(c)`) may fail inside the
  Codex sandbox only** (environmental, not a block: record it and run it outside if you can); a git `index.lock` refusal
  is environmental too.
- **A session whose photos have no framing, a guide without views, an item type without sets behave as before**, with
  one sanctioned exception the book names (08D §17 item 1 "Without a framing, the whole photo is the frame"): with
  several objects and no framing, the one nearest the photo's centre is kept (before: the largest). Every existing
  `illustrator::`, `id2_*` and `ic*` test passes unchanged except the rows re-derived below.
- **Earlier rows this milestone re-derives (never deletes):** `crates/illustrate/tests/engine/id1_clearing.rs`
  `id1_c2a_fake_cutout` and `id1_c2b_vision_cutout` (the port's new signature and `Cut`, U1);
  `apps/desktop/src/features/workspace/__tests__/id3_place_send_keep.test.tsx` rows on Place points' arrows and "only the
  unplaced lines" (U3, PP); any `id2_*`/`ic2_*` test that builds a `FakeCutout` and sets a framing that does not overlap
  its mask (U2; none known at planning: list it under Deviations if one exists).
- **Perimeter:** every implementor of `Cutout` changes with the trait (`crates/illustrate/src/{cutout.rs, vision.rs,
  cli.rs}`, `crates/testkit/src/test_app.rs` `TestCutout`, `crates/research/tests/engine/harness.rs` `SwitchCutout`); list
  them under Deviations only if outside the unit's Files.

The fixture throughout (the owner's case T1-051226): item type **Sideboards**, the IC2 guide Original (Front on shot 1,
Side on shot 2). Shot 1's photo is a wide shot framed on the table: framing rect `(0.30, 0.25, 0.40, 0.40)` (Normal, shape
`original` — so the rect's width and height fractions are equal and the save is valid —, no turns, no straighten). Its cut-out sees two instances, 100 × 100 masks built by the test at run time (never a hand-edited fixture file): a
**stool** x 0..39, y 40..99 (large, lower left, a share of 0.104 inside the framing) and the **table** x 40..60, y 35..55
(smaller, wholly inside the framing near its centre) — the shapes of row `IC4·C1(a)`.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The choice of the piece (`choose`), the port with a hint, Vision's instances, `source_box` | 4 | 18 | yes (illustrate, core) |
| U2 | The run's cut-out from the framing and the tap; tap storage, action, lifetime; trace | 4 | 13 | yes (research, infra, core, desktop commands, bindings; suite) |
| U3 | Drawings with the session; Place points' line list; the tap on screen | 4 | 14 | yes (research log, frontend; suite, vitest) |
| **Total** | | **12** | **45** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_illustrator.md` (§3, §4.1, §4.3, §4.4, §4.6, §4.8,
**§4.10**, **§5 PC, TP, DS, PP**, IMG, DI5.4, DI5.8, IS, KG; **names and contracts are exact**) · book `08D` §6.2–§6.3,
§7.1–§7.3, **§17** · `10D` MC-27 (the framing's geometry) · `docs/guide/02_architecture.md` §Dimension illustrator,
§Compose and render · the IC2 plan (`ic2_sets.rs` fixture, `ResearchTestSeams`, `App::research_tick`).

## What planning found (verified in code on df9b7e0d, 2026-12-08)
- **Why the stool was drawn.** `crates/illustrate/src/vision.rs::cutout` (:53–115) counts each instance's area on
  Vision's low-resolution label map and keeps the **largest** (`max_by_key`, :84–90); `Cutout::cut(photo)`
  (`cutout.rs`) takes no hint. The run's `cutout` unit (`crates/research/src/illustrator/run.rs` :190–227) cuts
  `render_whole(photo, run, 2048)` — the whole frame, the composition never applied (`research/src/images.rs`
  `render_kind`, `whole = true`, :293–307) — and `style_call` (:254–265) crops the style input to
  `style_rect(mask)`. So on T1's wide shot the model received the stool and a reflector only (owner's export, runs 329 and
  331; the style input `56e9acd1…`), and the Send back note ("the subject is a table") reached a model that could not see
  the table.
- **A wrong choice would be reused.** The unit's identity is `{"photo": id}` (:195); `Ctx::unit` reuses a committed unit
  of an earlier run with the same fingerprint (`crates/research/src/stages.rs` :497–517). The identity must carry what
  decides the choice: the framing's revision, the tap, and a rule version (PC5).
- **No inverse framing map exists.** `crates/core/src/mechanisms/composition.rs` has `turned_frame`, `pixel_rect`,
  `split_halves`, `refit_rect`, `validate`; the renderer (`crates/infra/src/imaging/render.rs`) maps turned → source
  inline (`Turned::source` :91–101: flip in the turned frame, then the turns; straighten :216–225 samples `s = c + (cos·dx
  + sin·dy, −sin·dx + cos·dy)` about the turned frame's centre). PC4 adds the one function that maps a framing rect back
  to the unturned frame, with the renderer's exact conventions; nothing else re-derives it.
- **Vision's instances at the photo's size** are already grounded: `generateScaledMaskForImageForInstances` returns a
  mask at the image's size (`id1_c2b` asserts `(m.width, m.height) == (p.width(), p.height())`). PC1 builds one such mask
  per instance, so the choice never depends on the label map's own resolution.
- **The tap's picture.** The large view's Photo (`DimensionStage.tsx`) shows `photoUrl` = the source photo's adjusted
  (else original) preview, whole and unturned (`DimensionsStrip.tsx` :51, 63) — the same frame the cut-out cuts. A tap
  normalised on that picture (`PlacePoints.tsx` `toNormalised`) is in the cut-out's coordinates with no mapping.
- **Drawings pop in.** `useIllustrations.ts` sets the view to `null` on every session change and asks `illustrationsList`
  only when `DimensionsStrip` mounts inside `PhotoPanel` (:78); `DimensionCard.tsx` loads each WebP when it renders. The
  list (`illustrator/actions.rs::illustrations_list` :381) computes the session's template view twice: once inside
  `guide_of_session` → `DimensionGuideService::for_session` → `template_placement::session_view` (core
  `services/dimension_guide.rs` :493–508), then `session_view_at` (:409). No timing is logged.
- **Place points.** `PlacePoints.tsx` lists only the unplaced lines while any is unplaced (:72–74), steps with Previous /
  Next only when there are several (:168–174), and draws only the current line (:189).

## Points recorded by planning (each is one sentence in the narrative's "Choices made for you")
- **"Lies most within the framing" is the share of the object inside the framing**; objects within 5 points of the best
  share count as a tie, and the tie goes to the one nearest the framing's centre (PC3). A small object wholly inside and
  nearer the centre can win over the piece: tap the piece then.
- **Without a framing the whole photo is the frame**, so with several objects the one nearest the photo's centre is drawn
  (before: the largest).
- **A tap ignores the framing**: the object under the tap is kept even outside it (the photographer pointed at it).
- **The tap is shown on the whole photo** (the large view's Photo, unframed), the same picture the cut-out looks at.
- **A tap redraws as a correction** (it counts toward today's corrections, like Send back) with or without a note.
- **The last drawings of up to eight sessions are remembered while the app runs** (not across restarts), as the session
  views are.

## Unit 1 — The choice of the piece, the port with a hint, Vision's instances, `source_box`

**Unit id:** `IC4·U1` · **Rows:** IC4·C1–C4 · **Changes app files:** yes (illustrate, core)

### Goal
PC1–PC4: `psm_illustrate::choose` (pure), the port `Cutout::cut(photo, hint) -> Cut`, `FakeCutout` through the same rule,
`VisionCutout` returning every instance then choosing, `IllustrateError::NothingInFrame`; core
`mechanisms::composition::source_box`.

### Read first
Master plan illustrator §4.1, §4.10 (engine, core), §5 PC1–PC4 · `crates/illustrate/src/{cutout.rs, vision.rs, mask.rs,
refine.rs, error.rs, cli.rs}` · `crates/illustrate/tests/engine/id1_clearing.rs` (c2a, c2b) · `crates/core/src/
mechanisms/composition.rs` (`turned_frame`, `pixel_rect`) · `crates/infra/src/imaging/render.rs` :79–101, :205–230 (the
conventions PC4 inverts).

### Files
New: `crates/illustrate/src/choose.rs`, `crates/illustrate/tests/engine/ic4_piece.rs` (registered in `main.rs`). Edited:
`crates/illustrate/src/{lib.rs, cutout.rs, vision.rs, error.rs, cli.rs}`, `crates/illustrate/tests/engine/
id1_clearing.rs` (c2a, c2b re-derived), `crates/core/src/mechanisms/composition.rs` (+ its inline tests),
`crates/testkit/src/test_app.rs` (`TestCutout`), `crates/research/tests/engine/harness.rs` (`SwitchCutout`),
`crates/research/src/illustrator/run.rs` (the one caller compiles: `CutHint::default()` until U2).

### Core mechanisms (the only functions with unit tests)
`psm_illustrate::choose::choose` · `psm_core::mechanisms::composition::source_box`.

### Ordered tasks
1. `choose.rs` (PC1–PC3) with its unit tests; `Cut`, `CutHint`, the port's signature, `FakeCutout::{new, instances,
   failing}` (PC1 last paragraph), `NothingInFrame`.
2. `VisionCutout`: every instance's scaled mask (PC1), `choose`, `refine` on the chosen one; the CLI's `cutout` passes
   `CutHint::default()`.
3. `source_box` (PC4) with its unit tests.
4. The callers compile (`run.rs` passes `CutHint::default()`; U2 replaces it); the two test cut-outs forward the hint.

### Criteria (4 criteria, 18 rows)
Boundary: `choose` and `source_box` (unit, on the real functions with synthetic masks and values); the port through
`FakeCutout` and `VisionCutout` (engine tests). Masks are 100 × 100 unless a row says otherwise; a pixel `(x, y)` is
inside a box when its centre `((x + 0.5)/100, (y + 0.5)/100)` lies in it (PC3).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC4·C1(a) | `choose` | frame `(0.30, 0.25)–(0.70, 0.65)`; instance 0 = stool x 0..39, y 40..99 (share inside 0.104); instance 1 = table x 40..60, y 35..55 (wholly inside) | `Some(Choice {index: 1, by: Framing, seen: 2})` (the stool is larger) | PC3, 08D §17 item 1 |
| IC4·C1(b) | `choose` | frame as (a); two instances wholly inside: A x 31..44, y 27..40 (near the frame's corner), B x 46..54, y 44..52 (at its centre) | index of B, `Framing` | PC3 (tie → nearest the framing's centre) |
| IC4·C1(c) | `choose` | frame as (a); A wholly inside near a corner (share 1.00); B at the centre with share 0.96; then B with share 0.90 | B; then A (0.90 is outside the 0.05 tie band) | PC3 (`TIE_SHARE`) |
| IC4·C1(d) | `choose` | frame as (a); A the largest, wholly outside the frame; B small, partly inside | B; then with B removed: `None` | PC3 ("objects outside the framing are never the piece") |
| IC4·C1(e) | `choose` | no frame, no tap; A x 0..39, y 0..99 (large, left); B x 45..55, y 45..55 (centred); an empty mask C | B, `by: Photo`, `seen: 2` (C not counted) | PC1, PC3 ("without a framing, the whole photo is the frame") |
| IC4·C2(a) | `choose` | frame as (a), tap `(0.10, 0.80)` on the stool (outside the frame) | stool, `by: Tap` | PC2, 08D §17 item 1 (tap) |
| IC4·C2(b) | `choose` | tap on a background pixel 3 px from B's nearest pixel and 10 px from A's | B, `by: Tap` | PC2 (nearest when between objects) |
| IC4·C2(c) | `choose` | tap at equal distance from A (area 200) and B (area 120); then equal areas | A; then the lower index | PC2 (ties) |
| IC4·C2(d) | `choose` | tap `(1.0, 1.0)` with an instance covering the last pixel; no instance at all | that instance; `None` | PC2 (edge clamp), PC1 |
| IC4·C3(a) | `source_box` | frame 400 × 300, rect `(0, 0, 0.5, 0.25)`, Normal, no flip, straighten 0, turns 0 | `(0, 0, 0.5, 0.25)` | PC4 |
| IC4·C3(b) | `source_box` | as (a), turns 1, 2, 3 (one row each) | `(0, 0.5, 0.25, 0.5)`; `(0.5, 0.75, 0.5, 0.25)`; `(0.75, 0, 0.25, 0.5)` (each within 1e-9) | PC4, render.rs `Turned::source` |
| IC4·C3(c) | `source_box` | as (a), turns 0, flip horizontal | `(0.5, 0, 0.5, 0.25)` | PC4 |
| IC4·C3(d) | `source_box` | frame 400 × 300, rect `(0.5, 0.5, 0.25, 0.25)`, straighten 10°; then rect `(0, 0, 1, 1)`, straighten 10° | `(0.5, 0.442117, 0.278761, 0.304085)` within 1e-5; then `(0, 0, 1, 1)` (clamped) | PC4, render.rs :216–225 |
| IC4·C4(a) | `FakeCutout::new` (`id1_c2a` re-derived) | the 10 × 10 mask of `id1_c2a`, `CutHint::default()`; `FakeCutout::failing("no subject")` | `Cut {mask: that mask, by: Photo, seen: 1}`; `Err(Cutout("no subject"))` | PC1 |
| IC4·C4(b) | `FakeCutout::instances` | [stool, table] of C1(a) with frame hint as C1(a); then frame `(0.80, 0.0)–(1.0, 0.2)` (neither inside) | the table's mask, `by: Framing`, `seen: 2`; `Err(NothingInFrame {seen: 2})` | PC1, PC3 |
| IC4·C4(c) | `VisionCutout` (macOS; `id1_c2b` re-derived) | `fixtures/photos/sideboard_front.jpg`, `CutHint::default()` | `Ok(Cut)`: mask at the photo's size, `seen ≥ 1`, IoU by box ≥ 0.5 with the `sideboard_front` drawing's silhouette (as `id1_c2b`) | PC1, M-DI2 |
| IC4·C4(d) | `VisionCutout` (macOS) | the same photo with frame hint `(0.97, 0.97)–(1.0, 1.0)` (a corner with no object) | `Err(NothingInFrame {seen})` with `seen` = the instance count of (c) | PC1, PC3 |
| IC4·C4(e) | `IllustrateError` | `NothingInFrame {seen: 3}` to text | "no object inside the framing (3 seen)" | PC6 |

### Delegated choices
Whether `choose` downsamples large masks for speed (the outcome of every row must hold at full size) · the order of
Vision's instances (its own; PC2's "lower index" is that order) · internal helper names.

### Unit test commands
`cargo test -p psm-illustrate --lib choose` · `cargo test -p psm-illustrate --test engine ic4_piece:: id1_clearing::` ·
`cargo test -p psm-core --lib composition` · `cargo check --workspace` · `cargo clippy --workspace --all-targets -- -D
warnings`

## Unit 2 — The run's cut-out from the framing and the tap; tap storage, action, lifetime; trace

**Unit id:** `IC4·U2` · **Rows:** IC4·C5–C8 · **Changes app files:** yes (research, infra, core, desktop commands,
bindings; suite)

### Goal
PC4–PC6 in the run (the hint from the photo's composition and its valid tap; the unit's identity and output; the trace
step), TP1–TP3 (the `illustration_taps` table, `tap_piece`, lifetime and clearing), KG.3 amended, the card's
`piece_tap`, the command and binding.

### Read first
Master plan illustrator §4.3, §4.4, §4.6, §4.10, §5 PC4–PC6, TP1–TP3, DI5.4 (E13), DI5.8, IS9, KG.3 (E13) ·
`crates/research/src/illustrator/{run.rs (cutout, style_call), actions.rs (send_back, illustrations_list), api.rs,
api_impl.rs, mod.rs (IllustratorJob)}`, `crates/research/src/images.rs` (`values_of`, `tx.composition`) ·
`crates/infra/src/sqlite/ensure.rs` (`ensure_illustrator_tables`) · `crates/core/src/services/storage/session_delete.rs`
and `StorageService::clear_item` · `apps/desktop/src-tauri/src/commands/illustrations.rs` (`illustration_send_back`) ·
`crates/testkit/tests/suite/illustrator/{ic2_sets.rs, id2_commands.rs}` (the App with `ResearchTestSeams`,
`research_tick`, `FakeImageEdit` requests) · `crates/testkit/tests/suite/p01_storage_identity.rs`.

### Files
New: `crates/testkit/tests/suite/illustrator/ic4_piece.rs` (registered in `illustrator/mod.rs`). Edited:
`crates/research/src/illustrator/{run.rs, actions.rs, api.rs, api_impl.rs}` (+ the research store module holding the
illustration SQL), `crates/infra/src/sqlite/ensure.rs`, `crates/core/src/services/storage/session_delete.rs` and the
`clear_item` file, `apps/desktop/src-tauri/src/{commands/illustrations.rs, lib.rs}`, `apps/desktop/src/services/
{illustrations.ts, bindings.ts (generated)}`, `crates/testkit/tests/suite/p01_storage_identity.rs`.

### Core mechanisms (the only functions with unit tests)
None beyond U1.

### Ordered tasks
1. `illustration_taps` (TP1) in `ensure_illustrator_tables`; p01's list.
2. The cut-out unit (PC4–PC6): the hint from `tx.composition(photo_id)` (`source_box` over the whole copy's pixel size)
   and the valid tap (TP3); identity and output; the step's summary; a stale tap deleted in the unit's transaction.
3. `tap_piece` (TP2, IS9) and `IllustrationCard.piece_tap`; KG.3's deletion of taps.
4. Command `illustration_tap_piece`, DTO field, bindings, TS wrapper `illustrationTapPiece`.
5. Tests.

### Criteria (4 criteria, 13 rows)
Boundary: the App (testkit) with `ResearchTestSeams` (`FakeImageEdit` replaying `drawings/sideboard_front.png` with its
style usage, `FakeModel` replaying `checks.json` passes, `FakeCutout::instances([stool, table])` of the fixture),
`App::research_tick`; the illustrator API through `AppHandles::illustrator`; the stored `research_runs`, unit outputs
(`research_outputs` of stage `style`, unit `cutout`), steps, `illustration_taps`; the framing through the App's
`CompositionService`. Shot 1's photo has an adjusted preview (`photo_fixture("sideboard_front.jpg")`).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC4·C5(a) | a `draw` run | the fixture: shot 1 framed `(0.30, 0.25, 0.40, 0.40)`; ticks past the quiet time | the `cutout` unit's output `{mask: <sha>, by: "framing", seen: 2}`; the stored mask equals the **table** instance mask (as `mask_png` bytes); the unit's step summary "Cut out the piece: kept the object inside the framing (2 seen)"; the style request's photo has the aspect of the table's box + 8 % within 2 % (not the stool's) | PC4–PC6, 08D §17 item 1, IMG.2 |
| IC4·C5(b) | a `draw` run | the same photo with no framing (no composition rect) | the stored mask = the instance nearest the photo's centre (the table); output `by: "photo"`; summary "Cut out the piece: kept the object nearest the photo's centre (2 seen)" | PC3, PC6 |
| IC4·C5(c) | a `draw` run | framing `(0.80, 0.00, 0.20, 0.20)` (neither object inside) | output `{mask: null, by: null, seen: 2, error: "no object inside the framing (2 seen)"}`; summary "Cut out the piece: no object inside the framing (2 seen)"; the style call is made on the whole photo (IMG.2 "no cut-out → the whole frame"), the backstop skipped (DI3.3) | PC3, PC6, DI3.3 |
| IC4·C5(d) | reuse | after (a), the framing saved as `(0.00, 0.55, 0.40, 0.40)` (around the stool, share 0.667; the table wholly outside), then **Redraw** | the new run's `cutout` unit is cut again (not reused from the first run): its mask = the stool's, `by: "framing"` | PC5 |
| IC4·C6(a) | `tap_piece` | Front delivered from (a); `tap_piece(front, 0.10, 0.80, None)` (on the stool) | one `illustration_taps` row (photo = shot 1's photo, x 0.10, y 0.80, `composition_rev` = the photo's current revision); one `correct` run queued for that photo with note `None`; after the run: stored mask = the stool's, summary "Cut out the piece: kept the object you tapped (2 seen)"; the card's `piece_tap` = (0.10, 0.80) | TP1, TP2, PC2, 08D §17 item 1 |
| IC4·C6(b) | `tap_piece` | `tap_piece(front, 0.52, 0.47, Some("the subject is the table"))` | the run's snapshot note and the style request's prompt carry the note (`style_prompt(instruction, Some(note))`); the tap stored | TP2, DI5.8 |
| IC4·C6(c) | `tap_piece` refusals | at `max_corrections` corrections today; a `removed` illustration; x = −0.2, y = 1.4 | `CorrectionLimit` and nothing stored; `IllustrationActionRefused`; stored as (0.0, 1.0) (clamped) | TP2, DI5.8, IS2 |
| IC4·C7(a) | lifetime | after C6(a) finished, **Redraw** (kind `draw`) | the new run's cut-out keeps the stool (`by: "tap"`) | TP3 ("later redraws of the same photo use it") |
| IC4·C7(b) | lifetime | after C6(a), the photo's framing saved again (revision + 1), then the list and a Redraw | the card's `piece_tap` is `null`; the run keeps the table (`by: "framing"`); after that run no `illustration_taps` row for the photo | TP3 |
| IC4·C7(c) | lifetime | a tap stored for shot 1's photo; Side's run on shot 2's photo | Side's cut-out `by` ≠ `"tap"`; shot 1's tap row unchanged | TP1 (per photo) |
| IC4·C8(a) | storage | a fresh data dir; the same dir opened again; a data dir written by the IC3 build | `illustration_taps` exists with TP1's columns; a second open changes nothing; `p01_storage_identity`'s list contains it | TP1, master plan §3 (data) |
| IC4·C8(b) | deletion | a tap stored; the session deleted (`StorageService::delete_session`); in a second app, `clear_item` on the item | no `illustration_taps` row for the session's photos afterwards, each time | KG.3 (E13) |
| IC4·C8(c) | command, bindings | `cargo test -p psm-desktop export_bindings`; the command without the research engine | `bindings.ts` has `illustrationTapPiece(id, x, y, note)` and `IllustrationCardDto.piece_tap?: PointDto \| null`; `npm run typecheck` passes; the command answers `research_unavailable` | TP2, §4.6 (E13), HD5 |

### Delegated choices
The research store function names for taps · whether the stale tap is deleted inside the cut-out unit's transaction or
by the list (the row outcome is "no row after that run") · where in `actions.rs` `tap_piece` shares `send_back`'s
correction count.

### Unit test commands
`cargo test -p psm-testkit --test suite illustrator:: p01_storage_identity::` · `cargo test -p psm-research --lib
illustrator::` · `cargo test -p psm-research --test engine id2_runs:: id2_after::` · `cargo test -p psm-desktop
export_bindings` · `cd apps/desktop && npm run typecheck` · `cargo clippy --workspace --all-targets -- -D warnings`

## Unit 3 — Drawings with the session; Place points' line list; the tap on screen

**Unit id:** `IC4·U3` · **Rows:** IC4·C9–C12 · **Changes app files:** yes (research log, frontend; suite, vitest)

### Goal
DS1–DS5 (the list's log line, the read at open, the remembered cards, the preloaded images, the measurement), PP1–PP4
(Place points lists every line by name and moves only the one picked), TP4 (tap the piece in the large view and from
Send back).

### Read first
Master plan illustrator §5 DS, PP, TP4, §4.8 (E13) · `apps/desktop/src/features/workspace/{useIllustrations.ts,
DimensionsStrip.tsx, DimensionCard.tsx, DimensionStage.tsx, PlacePoints.tsx, SendBackPopover.tsx, PhotoPanel.tsx,
useWorkspaceState.ts (the session effect :171–240), WorkspacePage.tsx}` · `apps/desktop/src/lib/instant/changes.ts`
(`rememberView`, `forgetViews`: the pattern DS2 follows) · tests `features/workspace/__tests__/{id2_dimensions_strip,
id3_strip, id3_place_send_keep, ic1_large_view, p08_workspace_ui}.test.tsx` · `crates/research/src/illustrator/
actions.rs::illustrations_list` · log capture on the test's thread (`crates/testkit/tests/suite/lv2_current_shot.rs`
`logged`) · `docs/guide/05_working.md` §Where the logs are.

### Files
New: `apps/desktop/src/features/workspace/illustrationsCache.ts`, `features/workspace/__tests__/
{ic4_drawings_with_session.test.tsx, ic4_place_points.test.tsx, ic4_tap_piece.test.tsx}`. Edited: `crates/research/
src/illustrator/actions.rs` (the log line; the measured fix if any), `crates/testkit/tests/suite/illustrator/
ic4_piece.rs` (C9), `apps/desktop/src/features/workspace/{useIllustrations.ts, useWorkspaceState.ts or WorkspacePage.tsx
(the read at open), DimensionsStrip.tsx, DimensionCard.tsx, DimensionStage.tsx, PlacePoints.tsx, SendBackPopover.tsx,
workspace.css}`, `features/workspace/__tests__/id3_place_send_keep.test.tsx` (re-derived rows), `docs/guide/
05_working.md`.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
0. **Measure first (DS5).** With the log line in place, time `illustrations_list` on the IC2 fixture (two views, sets)
   and on a session with three delivered drawings, 20 times each in a scratch test you do not ship; note the median and
   the slowest in the Review log with the share spent in `guide_of_session` and in `session_view_at`. If the median is
   above 30 ms, compute the session's template view once (pass it to the effective guide) and measure again. Record both.
1. The log line (DS4) and C9.
2. `illustrationsCache.ts` (DS1–DS3): the read started by the session's open, the remembered views, the preload;
   `useIllustrations` on it.
3. Place points' list (PP1–PP4); re-derive the `id3` rows.
4. The tap on screen (TP4): large view Photo → "Tap the piece", the marker, "Redraw from this piece"; Send back's "Tap the
   piece on the photo"; the stored tap's marker.
5. Tests; the guide row.

### Criteria (4 criteria, 14 rows)
Boundary: the illustrator API on the App (testkit) with the log captured on the test's thread for C9; Vitest and Testing
Library for C10–C12 with `services/illustrations.ts`, `services/sessions.ts` (`getSessionView`), `services/templates.ts`
and the events mocked as `id3_strip.test.tsx` and `p08_workspace_ui.test.tsx` mock them; the global `Image` constructor
stubbed to record each `src`; `getBoundingClientRect` and `naturalWidth`/`naturalHeight` stubbed as
`cr7_frame_position.test.tsx` and `id3_place_send_keep.test.tsx` do (jsdom computes no layout).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| IC4·C9(a) | `illustrations_list` (App) | the IC2 fixture session with two cards | one line `illustrator.listed session=<id> cards=2 ms=<integer>` (target `psm::illustrator`) per call | DS4, 08D §17 item 2 |
| IC4·C9(b) | `illustrations_list` (App) | a session whose item type has no guide | `illustrator.listed session=<id> cards=0 ms=<integer>` | DS4 |
| IC4·C10(a) | opening a session | `WorkspacePage` for session 7 with `getSessionView(7)` never answering | `illustrationsList(7)` has been called (once) | DS1, 08D §17 item 2 |
| IC4·C10(b) | a session seen before | session 7 opened and its list answered (cards Front, Side with WebPs); then session 8; then 7 again with `illustrationsList(7)` never answering | the strip shows Front and Side with their images at once; when a later answer arrives (Front only) it replaces them | DS2 |
| IC4·C10(c) | preload | a list answer with two cards with WebP paths p1, p2 and one without | an `Image` is created with `src` = `illustrationUrl(p1)` and `illustrationUrl(p2)`, each once, by the answer (before any card image is rendered); a second answer with the same paths creates none | DS3 |
| IC4·C10(d) | no leak | session 7 answered; session 8 (never seen) opened with its list pending | the strip shows no card of session 7 | DS2 |
| IC4·C11(a) | Place points list | a view with lines Width (placed, `rule`), Height (unplaced), Depth (placed, `human`) | a list of three buttons in view order: "Width", "Height · not placed", "Depth"; Height is picked (`aria-pressed="true"`); no "Previous line" / "Next line" buttons | PP1, PP2, 08D §17 item 3 |
| IC4·C11(b) | pick and move | pick "Width"; click the drawing twice | Width is drawn highlighted (`data-testid="place-line"` with `data-picked`), Depth drawn plain (`data-testid="place-line-other"`); only Width's ends move; Done → `illustrationPointsSet` called once, with Width's line id | PP2, PP3 |
| IC4·C11(c) | all placed (an `id3` row re-derived) | every line placed | all three listed, the first picked | PP1, PP2 |
| IC4·C11(d) | several lines changed | move Width, then pick Height and place both its ends, then Done | `illustrationPointsSet` called for Width and for Height (each once); Depth not called | PP4 (Done as today) |
| IC4·C12(a) | tap in the large view | the large view of Front, "Photo", then "Tap the piece", a click on the photo (natural 400 × 300 in a 400 × 300 box) at (40, 240), then "Redraw from this piece" | a marker "The piece you tapped" at 10 % / 80 %; `illustrationTapPiece(id, 0.1, 0.8, null)` called once; the view goes back to Drawing and the strip reloads | TP4, 08D §17 item 1 |
| IC4·C12(b) | from Send back | Send back, type "the subject is the table", press "Tap the piece on the photo", click the photo, "Redraw from this piece" | the large view opens on Photo in tap mode; `illustrationTapPiece(id, x, y, "the subject is the table")` called once; `illustrationSendBack` not called | TP4 ("from Send back"; "a note is still sent with it") |
| IC4·C12(c) | the day's limit | `corrections_today` = `max_corrections`; then a `correction_limit` refusal from `illustrationTapPiece` | "Redraw from this piece" disabled with "No corrections left today for this drawing."; the refusal shows the same text | TP4, DI5.8 |
| IC4·C12(d) | the stored tap | a card with `piece_tap` = {x: 0.5, y: 0.6}, Photo shown | the marker "The piece you tapped" at 50 % / 60 % without entering tap mode | TP4 |

### Delegated choices
Where the read at open starts (`useWorkspaceState`'s session effect or `WorkspacePage`), as long as C10(a) holds · the
cache module's internal shape (DS2's eight sessions and "this run only" are fixed) · the marker's look · whether the
list of lines sits left of the drawing or above it (the existing `place-bar` style) · the measured speed fix (task 0).

### Unit test commands
`cargo test -p psm-testkit --test suite illustrator::ic4_piece::` · `cd apps/desktop && npx vitest run
src/features/workspace` · `npm run typecheck` · `cargo clippy --workspace --all-targets -- -D warnings`

## Closing gate (once, after the last unit; replaces the template's closing gate)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`.

## Guide files (flow §7A)
`docs/guide/02_architecture.md` §Dimension illustrator: the piece's choice (PC: framing share, nearest the centre, the
tap; `source_box`), the tap table and its lifetime, the drawings' cache and preload · `docs/guide/04_change_impact.md`:
a row "the photo's composition revision ↔ the illustrator's tap (`illustration_taps.composition_rev`): any framing save
clears the tap; a change to `source_box` or to the renderer's turn/flip/straighten conventions changes which object is
drawn" and the persistence row (`illustration_taps`) · `docs/guide/05_working.md` §Where the logs are: the
`illustrator.listed` line (and, if missing, the `illustrator.stage … stage=cutout` line).

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-illustrate --lib choose` · `cargo test -p
psm-illustrate --test engine ic4_piece:: id1_clearing::` · `cargo test -p psm-core --lib composition` · `cargo test -p
psm-testkit --test suite illustrator:: p01_storage_identity::` · `cd apps/desktop && npx vitest run
src/features/workspace` · clippy, fmt. The implementer's full-suite stamp stands. Only B1–B4 block. Also check, by
reading: the turn/flip/straighten inverse lives only in `source_box` and matches `render.rs`; the cut-out unit's
identity carries the framing revision, the tap and the rule version; no path but `tap_piece` writes a tap; the style
input is still the whole photo cropped to the chosen object; a photo without a framing takes PC3's whole-photo path.
Notes go to `docs/implementation/backlog_illustrator/IC4_piece_and_points.md`.

## Manual try-out (the narrative is built from this)
On the work Mac, with the signed build. A drawing costs about $0.02 (low quality) plus $0.003 for the check.
1. Open T1-051226. Its drawings appear together with the photos (no wait of several seconds); open another session and
   come back: the drawings are there at once.
2. Open the wide shot's drawing (Front): press **Redraw**. The table is drawn, not the stool. In the run's trace (the
   research panel's run, step "Cut out the piece") it says it kept the object inside the framing and how many it saw.
3. If a drawing is still of the wrong object: in the large view press **Photo**, then **Tap the piece**, tap the table and
   press **Redraw from this piece** (or from **Send back**, type a note and press "Tap the piece on the photo"). It is
   redrawn from the table; the counter of today's corrections goes up by one. Redraw again later: it still draws the
   table. Change the photo's framing: the tap is forgotten and the framing decides again.
4. **Place points**: the list shows every dimension of the view by name ("Height · not placed" when it has no line yet).
   Pick "Height", click or drag its two ends; only Height moves. Done.

## Review log

### 2026-12-08 — implement r1 (codex gpt-6-sol for U1, then claude-opus)
**Built.** U1 (`05175bca`, Codex; corrections `ac978172`): `psm_illustrate::choose` (PC1–PC3), the port
`Cutout::cut(photo, hint) -> Cut`, `FakeCutout::{new, instances, failing}`, `VisionCutout` returning every instance's
scaled mask then choosing, `NothingInFrame`, core `source_box` (PC4). The corrections: Vision's instance loop ended
only at `usize::MAX` while `NSIndexSet` answers `NSNotFound` (= `NSIntegerMax`), so `IC4·C4(c)`/`(d)` aborted with an
Objective-C exception — now bounded by `isize::MAX`; `refine` gets the chosen hard mask again (Codex had passed the
soft mask, a change in the delivered cut-out); the inputs of C1(c) (share 0.90), C1(d) (B partly inside) and C2(b)
(10 px from A) now match the rows. U2 (`45668bee`): `illustration_taps` (TP1), the cut-out unit's hint, identity and
output with its step summary (PC4–PC6), the stale tap deleted when the unit reads it (TP3), `tap_piece` (TP2, IS9) in
one transaction with its `correct` run, `IllustrationCard.piece_tap`, KG.3's deletion of taps, command
`illustration_tap_piece`, DTO field, bindings, `illustrationTapPiece`. U3 (`425ea4a1`): `illustrator.listed` (DS4),
`illustrationsCache.ts` (DS1–DS3) read at open by `WorkspacePage`, Place points' line list (PP1–PP4), the tap in the
large view and from Send back (TP4), guide rows.
**Measured (DS5, task 0; scratch test not shipped; debug build on the dev Mac, 20 calls each).** IC2-shaped fixture,
two views, nothing drawn: list median 0.45 ms, slowest 1.19 ms; `for_session` (`guide_of_session`) median 0.17 ms
(38 %), `session_view_at` median 0.11 ms (24 %). Three delivered drawings (Front and Top on shot 1, Side on shot 2):
list median 1.18 ms, slowest 1.48 ms; `for_session` 0.24 ms (21 %), `session_view_at` 0.18 ms (15 %). Far below the
30 ms threshold: no speed fix made (the template view is still computed twice).
**Assumptions.** The tap is stored even when a run of that photo is already queued or running (the queue refuses a
second run, as Send back's does); Tap the piece is offered on Photo for a card with a drawing that is not removed and
not drawing; the cut-out identity's `framing` is the composition's revision as stored (0 for a photo never framed).
**Deviations.** The unit identity holds the tap in millionths (`[100000, 800000]`), not floats: the research
fingerprint refuses floats in an identity (MA rule), which left the tapped run stuck — found by `IC4·C6(a)`. Files
outside the units' lists: `crates/research/src/illustrator/trigger.rs` (`queue_illustrate_with`, so the tap and its
run are one transaction), `crates/infra/src/sqlite/session_delete.rs` (the KG.3 SQL lives there, not in
`core/services/storage/session_delete.rs`), `apps/desktop/src/test/setup.ts` (the drawings cache is forgotten between
tests as the view cache is). `IllustrationCardDto.piece_tap` is omitted when empty (`piece_tap?:`), so the existing
card fixtures compile unchanged. The test fixture also scripts `check:2` (a run that keeps the stool fails the
backstop and makes a second attempt).
**Stamp.** `npm run build` ok · `cargo test --workspace` 3663 passed, 0 failed · clippy ok · fmt ok · typecheck ok ·
`npm test` 1811/1812: `p33_split_grid.test.tsx` C4(d) failed (the known flake, backlog P33/P35/P41/P45), the file
alone 6/6 green.

### 2026-12-08 — review r1 (actor opus): **APPROVED_WITH_NOTES**
- **Gate:** Tracker `IMPLEMENTED`; checkpoints `05175bca`, `ac978172`, `45668bee`, `425ea4a1` and the record `7c6f1089`
  exist. Code tree reviewed = `425ea4a1` (later: the runner's record and review prompt only; tree clean).
- **Perimeter:** `git diff --stat 05175bca^ 425ea4a1` = the handoff's declared list exactly (44 IC4 paths, incl. the
  disclosed `trigger.rs`, `infra/sqlite/session_delete.rs`, `test/setup.ts`); the other 5 paths in that range are the
  orchestrator's E14 planning commit `984b80d1` (CR28/CR29), not IC4's.
- **Checks (review mode, run once, one at a time):** `cargo test -p psm-illustrate --lib choose` 9/9 ·
  `cargo test -p psm-illustrate --test engine -- ic4_piece:: id1_clearing::` 15/15 (real Vision: C4(c), C4(d), id1_c2b)
  · `cargo test -p psm-core --lib composition` 9/9 · `cargo test -p psm-testkit --test suite -- illustrator::
  p01_storage_identity::` 123/123 · `npx vitest run src/features/workspace` 29 files / 204 · clippy `-D warnings` ok ·
  fmt ok · typecheck ok. The implementer's full-suite stamp stands (not contradicted).
- **Verified correct (by reading):** `choose` = PC1–PC3 (share by pixel centres in F with edges, share-0 excluded,
  `TIE_SHARE` band then centroid distance in pixels, area, index; tap pixel `min(⌊x·W⌋, W−1)`, containing = distance 0,
  then area, index; `seen` = nonempty instances; `Framing`/`Photo` by `hint.frame`). `FakeCutout`/`VisionCutout` go
  through `choose`; `NothingInFrame` only with `seen > 0`; Vision loops every instance to `NSNotFound`, refines the
  chosen hard mask. `source_box` = straighten about the turned centre → flip `wt − u` → turns as `Turned::source`
  (continuous), box clamped; the only inverse of the renderer (no other caller re-derives it). The cut-out unit reads
  the composition and the valid tap (stale deleted) before the unit; identity `{photo, framing: revision, tap
  (millionths), rule: PIECE_RULE}`; hint frame = `source_box` over the whole copy's pixel size (`render_whole` =
  unturned, unflipped, full rect); no rect → no frame → PC3's whole-photo path; output and the four summaries exact;
  `style_call`/`style_rect` untouched (C5(a) proves the table's crop). `put_piece_tap` has one caller,
  `illustration_tap_piece`, which refuses as Send back (removed, no drawing, the day's limit), clamps (NaN → 0), and
  writes the tap and the `correct` run in one transaction. KG.3: `delete_illustration_rows` (session delete and
  `clear_item`) deletes the taps. Command thin (H8); `piece_tap?` binding. Frontend: the open step reads through
  `illustrationsCache` (shared in-flight read, 8 sessions, newest answer wins, preload once per path), the hook shows
  the remembered list only for its own session; Place points lists every line, picks the first unplaced, draws others
  plain, moves only the picked; tap mode, marker, limit and Send back's hand-over as TP4.
- **Rows:** all 45 rows have a test at the row's boundary that fails on a wrong outcome (e.g. C1(c) second case fails if
  the band widens; C5(d) fails if the identity drops the framing — the unit would be reused with the table; C7(b) fails
  if a stale tap is honoured; C7(c) fails if taps are read per session, not per photo; C10(d) fails if the hook shows the
  previous session's answer).
- **Assumptions:** none contradicts 08D §17 or the master plan (the tap stored while a run is open = Send back's no-op;
  Tap the piece wherever IS9 allows it; revision 0 without a framing = PC5; Cancel/Esc; the read in `WorkspacePage`).
  Deviation (identity in millionths) is a representation of PC5's tap, forced by the fingerprint's no-float rule.
- **H1–H8:** hold (no external write; no RAW touched; masks stay in the illustrator engine; the tap and its run in
  one transaction; no UI automation; no commerce dependency; `source_box` is generic geometry in core; the command is
  a thin wrapper). No secrets, no live services in tests.
- **Notes (5, `backlog_illustrator/IC4_piece_and_points.md`):** tap-mode Photo layout unverified in WebKit (portrait
  marker); a tap in the window before the strip shows `drawing` queues no correction; PC5/§4.10 should say millionths;
  invisible tap mode without a photo preview; the plan's cargo commands need `--` before several filters.
