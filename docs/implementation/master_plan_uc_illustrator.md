# Usage corrections 2026-12-16, lane I — the illustrator — master plan (v1, 2026-12-16)

Lane I of `docs/implementation/corrections_2026-12-16.md`: rows **UC1–UC11 and UC14**, nothing else (lane R, UC12–UC13
and UC15–UC20, is planned in `../Photo-Session-Manager-uc-review` and is not touched here). Branch
`feature/uc-illustrator`, worktree `~/Desktop/Developer/Photo-Session-Manager-uc-illustrator`, from `origin/main`
`bbd5adc9` (the commit that adds the book amendments and the corrections list).

## 1. Goal
The illustrator after the owner's work day of 2026-12-15: no local drawing unless asked for, a status everyone sees
and taps that answer, a view that follows its current photo, lines placed by themselves more often, a centred drawing,
drawings in the form's AI review, and framing for drawings. Semantics live in book `08D_dimension_illustrator.md`
§27 (E39), §28 (E40), §29 (E41), which amend §6 step 2, §20.2, M-DI2, M-DI6. This file never restates them; it fixes
names, contracts where the book leaves a mechanism open, sequencing and the test rules.

## 2. Sources of truth
| Content | Where |
|---|---|
| What the illustrator must do | book `08D` §27–§29 (and §6, §7, §18, §20, §25, §26 they amend or rely on); changelog `16_changelog.md` E39–E41 |
| Numbers and code lines behind each row | `docs/intention/evidence/usage_2026-12-15.md` (verified by this planner against `bbd5adc9`, §5 "What planning found") |
| The rows of this lane | `docs/implementation/corrections_2026-12-16.md` lane I |
| Earlier names and contracts (reused, never renamed) | `master_plan_illustrator.md` §4 (registry), §5 (CL, IMG, DI1–DI5, IS, KG, PB, HL, LS, SL, MIG, GS, PC, TP, DS, PP) |
| Process | `docs/process/flow.md` (§4 tests, §4A runs, §5 verdicts and fix budget, §7A guide, §9, §10 milestones of units, log v1.9) |
| Fast data, instant actions | `docs/guide/03_rules_and_principles.md` §Instant actions, §Fast data; `docs/guide/05_working.md` "How to make an action instant" |
| This lane's names, contracts, choices, order | this file |
| One milestone's units, criteria, files, try-out | `plans/UC?_*.md` |
**Fold-back rule.** A semantic change amends the book (the orchestrator, from an owner answer), a name or contract
change amends this file, never a plan patched into divergence.

## 3. Process (flow §10 applies; these add to it)
- **No mechanism-inventory session**, as for the illustrator track (master plan illustrator §3): §6 below stands in.
- **Milestones of units.** One runner phase per milestone; units of ≤ 8 criteria; a `CHECKPOINT (not approved):`
  commit after each unit; one review, one fix budget, one narrative per milestone. Reason for more than 8 criteria in a
  milestone (charter: a recorded reason): the owner fixed five milestones for one unattended run; each unit stays ≤ 8.
- **Strictly sequential**, in this order (`phases_uc_illustrator.txt`): UCa → UCb → UCc → UCd → UCe. Each needs the
  previous plan's Tracker line APPROVED.
- **Implementers** (flow log v1.9): UCb, UCd, UCe carry `implementer: opus`; UCa and UCc carry none (runner default).
  Never `fable`. **Difficulty** `high`: UCc, UCe. **Projection** `yes`: UCe only.
- **Row ids** `UC<x>·C<n>(<row>)` (e.g. `UCa·C3(b)`), numbered once per milestone across its units; tests named after
  their row (`uca_c3b_<slug>`, `ucb_c2a_<slug>`). Reviewer notes: `docs/implementation/backlog_uc_illustrator/<id>.md`
  (new folder, created by the first reviewer).
- **Tests** (flow §4): one behaviour test per row at the boundary the row names; unit tests only for the **Core
  mechanisms** a plan lists. No test calls OpenAI, Shopify, Capture One or Bluetooth (research engine:
  `psm_research::fakes`; app: `psm_testkit::TestApp`; window: mocked services). Apple Vision is never needed (every row
  uses `FakeCutout`).
- **Test runs** (flow §4A, §10): a unit that changes only `crates/illustrate` and `crates/research` runs those crates'
  tests, their clippy and `cargo check --workspace`; a unit that changes app files runs its stems and touched UI files;
  the full gate (`cargo test --workspace`, clippy `-D warnings`, fmt, `npm run typecheck`, `npm test`) runs **once** at
  the end of each milestone (every milestone here changes app files).
- **Schema:** additive only, by the idempotent `ensure` steps in `crates/infra/src/sqlite/ensure.rs` (as `export_shape`
  was added), never a numbered migration (master plan illustrator §3 "Data"). The corrections list's "(migration)" for
  UC11 resolves to that `ensure` column (§4.5).
- **Guide** (flow §7A): each plan names its guide files (`docs/guide/01_product.md`, `02_architecture.md`,
  `04_change_impact.md`, and `05_working.md` for log lines); `04_change_impact.md` is append-only (shared with lane R).
- **Join** (corrections list §Shared files): lane R merges to `main` first. **Before UCe's implementer starts**, the
  orchestrator merges `origin/main` into `feature/uc-illustrator` (regenerating `apps/desktop/src/services/bindings.ts`
  with `cargo test -p psm-desktop export_bindings`) and re-runs the full gate once; UCe's phone row relies on lane R's
  UC19 (`view_drawing` reading `IllustratorApi::points_get`). If lane R is not merged yet, UCe waits (the orchestrator's
  call, not the runner's).

## 4. Names (registry; exact; new unless marked)

### 4.1 Settings (UCa, UCb)
- `illustrator.local_fallback: bool` in the `illustrator` slot of `settings.json` — `IllustratorSettings.local_fallback`
  (`crates/research/src/illustrator/config.rs`), serde default **`false`** (missing = off, as E12 did for web search);
  `validate`: present and not a boolean → `"local_fallback must be true or false"`. `DEFAULTS_VERSION` unchanged
  (a missing field reads as off; no migration of stored settings).
- Settings › Illustrator row (UCb): title **"Use the local drawing when the AI drawing cannot be made"**, sub-text
  **"Off: the drawing waits for Redraw. The local drawing is a rough outline."**; the existing `Switch` of
  `features/settings/IllustratorSection.tsx`; TS `IllustratorSettings.local_fallback?: boolean`.

### 4.2 Errors, DTO fields, API (UCa)
- `psm_core::Error::IllustrationBusy { state: String }` — text `illustration_busy: <state>`, `code_and_data` code
  **`illustration_busy`**, data `state` = `"drawing"` (the run for that piece and photo is running) or `"waiting"`
  (queued). Returned by `illustration_draw`, `illustration_redraw`, `illustration_send_back`,
  `illustration_tap_piece`, `illustration_use_other` when `queue_illustrate` refuses (today it returns `Ok(None)` and
  the action answers `Ok`).
- `queue_illustrate` / `queue_illustrate_with` (`crates/research/src/illustrator/trigger.rs`) return
  `Result<Queued>` — `enum Queued { Queued(i64), Busy { running: bool } }` (crate-private); the automatic paths
  (trigger, `redraw_values`, the follow-up of §6 FU) keep ignoring `Busy`.
- `IllustrationCard.state` (`illustrator/api.rs`) gains **`"queued"`** (its source's run is queued); `"drawing"` now
  means running only. New field `IllustrationCard.queue_before: Option<u32>` — with `queued`: how many runs start
  before it (the running run counts as one); `None` otherwise.
- `SessionResearch.illustrator: Option<IllustratorOverview>` (`crates/research/src/api.rs`), new struct
  `IllustratorOverview { state: String, before: Option<u32>, needs: u32, failed: u32, sku: String }` — `state` ∈
  `drawing` · `waiting` · `needs_you` · `failed` · `done` (§6 QS.4). A session listed only for the illustrator has
  research state `"none"` (as the writer's A24 rows).
- `ResearchService::illustrate_line(&self) -> Result<HashMap<i64 /*run id*/, RunPlace>>` (`crates/research/src/runs.rs`,
  `pub(crate)`), `struct RunPlace { running: bool, before: u32 }` — the one place queue positions come from (QS.1).
- `store::latest_styled_drawing(conn, session_id, photo_id) -> Result<Option<IllustrationDrawing>>`
  (`crates/research/src/store.rs`, beside `latest_drawing`).
- `place::plain_failure(why: &str) -> String` and `place::NO_PIECE_REASON = "Could not find the piece in the photo"`
  (UCc), `place::PLACEMENT_REASON = "The drawing's position or size differs from the photo"` (UCc)
  (`crates/research/src/illustrator/place.rs`).

### 4.3 Engine `crates/illustrate` (UCa, UCc, UCe; no `psm-*` dependency, HD7)
- UCa: `mask.rs` `pub struct SilhouetteStats { pub bbox: PxBox, pub fill: f64, pub offset: (f64, f64) }`,
  `Mask::stats(&self) -> Option<SilhouetteStats>` (fill = set pixels ÷ (width × height); offset = (bbox centre −
  canvas centre) ÷ (width, height), signed); `Mask::cropped(&self, b: PxBox) -> Mask`.
- UCc: `spots.rs` `pub fn side_word(side: &str) -> String` (the first word of the answer's side, lower case, letters
  only), `PartsQuestion.count: usize`, `pub fn split_span(span: PartEnds, lengths: &[f64]) -> Vec<PartEnds>`;
  `ports.rs` `spots_input_text` adds the count (PM.2); new `measured.rs`: `MEASURED_TOLERANCE: f64 = 0.08`,
  `Scale { horizontal: Option<f64>, vertical: Option<f64> }` (pixels per cm), `ScaleSource { ends: Ends, cm: f64 }`,
  `scale_of(sources: &[ScaleSource]) -> Scale`, `correct(ends: &Ends, spec: &LineSpec, cm: f64, scale: &Scale, mask:
  &Mask) -> Option<Ends>`, `complete(spec: &LineSpec, found: SpotEnd, cm: f64, scale: &Scale, mask: &Mask) ->
  Option<Ends>` with `enum SpotEnd { A((f64, f64)), B((f64, f64)) }`; `clear.rs` `SILHOUETTE_BORDER_SHARE: f64 = 0.04`,
  `crop_to_silhouette(rgb: &RgbImage, border_share: f64) -> RgbImage`; `backstop.rs` `POSITION_MAX: f64 = 0.10`,
  `FILL_MAX: f64 = 0.25`, `enum PlacementDiff { Position, Fill }`, `placement_differs(drawing: &Mask, photo_crop:
  &Mask) -> Option<PlacementDiff>`.
- UCe: new `frame.rs`: `DrawingFrame { quarter_turns: u8, flip_horizontal: bool, straighten: f64, rect: (f64, f64, f64,
  f64) }` (rect = x, y, w, h fractions of the turned, flipped, unstraightened drawing, 10D MC-27's meaning),
  `frame_drawing(img: &RgbaImage, frame: &DrawingFrame) -> RgbaImage`, `map_point(frame: &DrawingFrame, size: (u32,
  u32), p: (f64, f64)) -> Option<(f64, f64)>` (normalised in, normalised out; the unframed space normalised by the
  layer's width × height, the framed space by `framed_size` (pixel rule); `None` only when the point is outside the crop
  by more than 1e-9 normalised, else clamped to [0, 1] — v2, UCe projection L2),
  `unmap_point(frame: &DrawingFrame, size: (u32, u32), p: (f64, f64)) -> (f64, f64)` (its inverse),
  `framed_size(frame, size) -> (u32, u32)`.

### 4.4 Commands, events, frontend
- Commands unchanged in name (UCa): `illustration_draw`, `_redraw`, `_send_back`, `_tap_piece`, `_use_other` answer
  `CommandError { code: "illustration_busy", data: { state } }` on a refusal (through `code_and_data`).
- UCe, `apps/desktop/src-tauri/src/commands/illustrations.rs`: `illustration_frame_get(id) -> DrawingFrameDto`
  (`{ framing: Option<String> /*JSON*/, width: u32, height: u32, drawing_path: String /*unframed layer*/ }`),
  `illustration_frame_set(id, framing: String /*JSON, CompositionValues shape*/) -> ()`, `illustration_frame_clear(id)
  -> ()`; each `research_unavailable` without the engine (HD5); `IllustratorApi::{frame_get, frame_set,
  frame_clear}`; TS `illustrationFrameGet` (READ, through a new `qk.drawingFrame(id)` key and `reads.drawingFrame`),
  `illustrationFrameSet`, `illustrationFrameClear` (ACTION) in `services/illustrations.ts`, filed in `readGuard.ts`.
- Events: `AppEvent::IllustrationsChanged {session_id}` is now also emitted when a run of the session is **queued**
  and when it **starts** (UCa); the window bridge (`lib/query/bridge.ts`) also offers the overview read
  (`qk.researchOverview(null)`) on `illustrations_changed` (UCb). No new event.
- UI (UCb): `features/sessions/ResearchPill.tsx` gains `IllustratorPill`, `illustratorLabel`, `drawingsToast`,
  `IllustratorToasts` (mounted in `App.tsx` beside `WriterToasts`); `SessionRow.tsx`, `shell/Header.tsx` (and
  `labels/LabelRow.tsx`, which shows the same pills) render `IllustratorPill`. Words (exact): drawing → **"Drawing…"**;
  waiting → **"Drawing waits · n before it"** (`n = before`; 0 → **"Drawing waits · next"**); needs_you →
  **"Drawings need you · n"**; failed → **"Drawing failed"** (n = 1) / **"n drawings failed"**; done → no pill. Toast:
  **"Drawings ready for <SKU>"**. Card words: queued → **"Waiting · n before it"** / **"Waiting · next"**; refusal →
  **"Already drawing"** / **"Already waiting"**; accepted, not yet in the list → **"Waiting…"**. Texts live in a new
  registry `apps/desktop/src/features/workspace/drawingWords.ts` (the card's) and in `ResearchPill.tsx` beside the
  writer's words (the pill's).
- UI (UCd): new `apps/desktop/src/features/form/ReviewDrawings.tsx` (`reviewDrawings(view, needsApproval) →
  IllustrationCard[]`, `useReviewDrawingsCount(sessionId)`, `ReviewDrawings` section, heading **"Drawings"**); new
  `apps/desktop/src/features/workspace/useDimensionStage.ts` (the strip's handlers and open-view state, shared by the
  strip and the section); `DimensionStage` gains `container?:
  HTMLElement | null` (portal target; default the strip's root as today).
- UI (UCe): new `apps/desktop/src/features/workspace/DrawingFrameEditor.tsx` (the framing tool on a drawing), the
  large view's **"Frame"** button (also offered in UCd's section's large view).

### 4.5 Storage (UCe)
`ensure_guide_set_tables` (`crates/infra/src/sqlite/ensure.rs` ~188, the function whose `has_column` steps added
`export_shape` ~223 and `not_on_piece` ~236) adds `illustrations.framing TEXT` (NULL = no framing) when missing.
`crates/testkit/tests/suite/p01_storage_identity.rs` lists the `illustrations` columns (~377, `"export_shape"`): it gains
`"framing"` (declared re-derivation, §8).

### 4.6 Log lines (target `psm::illustrator`; documented in `docs/guide/05_working.md` §Where the logs are)
- UCa: `illustrator.drawing run=<id> session=<id> drawing=<sha> size=<w>x<h> silhouette=<x0>,<y0>,<x1>,<y1>
  fill=<0.000> offset=<dx>,<dy> mask=<x0>,<y0>,<x1>,<y1>|none crop=<x>,<y>,<w>,<h>|none` — once per delivered drawing
  (§6 DL). `illustrator.queue_refused …` unchanged. `illustrator.follow_up run=<id> session=<id> photo=<id> lines=<n>`
  (§6 FU). `illustrator.failed run=<id> session=<id> reason=<plain words>` when a run ends with no drawing.
- UCc: `illustrator.measured run=<id> line=<id> kind=corrected|completed model_px=<n> measured_px=<n>`;
  `illustrator.stage … stage=backstop outcome=position|fill`.
- UCe: `illustrator.framed illustration=<id> calls=0`.

### 4.7 Test homes (stems)
Research engine (`crates/research/tests/engine/`, registered in `main.rs`): `uca_runtime.rs`, `uca_status.rs`,
`ucc_accuracy.rs`, `uce_framing.rs`. Engine crate (`crates/illustrate/tests/engine/`): `ucc_parts.rs`,
`ucc_measured.rs`, `ucc_centre.rs`, `uce_frame.rs`; inline unit tests in `mask.rs` (`stats`). App
(`crates/testkit/tests/suite/illustrator/`, in `mod.rs`): `uca_commands.rs`, `uce_frame.rs`. Research tool
(`crates/research-tool/tests/tool/`): `ucc_advice.rs`. Window (`apps/desktop/src/…/__tests__/`):
`features/settings/__tests__/ucb_local_drawing.test.tsx`, `features/workspace/__tests__/ucb_card_status.test.tsx`,
`features/sessions/__tests__/ucb_illustrator_pill.test.tsx`, `lib/query/__tests__/ucb_bridge.test.ts`,
`features/form/__tests__/ucd_review_drawings.test.tsx`, `features/workspace/__tests__/uce_frame.test.tsx`.

## 5. What planning found (verified on `bbd5adc9`, 2026-12-16)
- **UC1:** `run.rs` `draw` ~776–803: no PNG from `style:1` → `self.code(mask)` whenever a mask exists; `gate` ~90
  gives `no key` / `day limit` / `price missing`; `style_call` ~355–365 maps `cost limit` / `offline` and wraps the rest
  as `the style call failed: <text>`; `place::code_reason` ~37 makes "Drawn without style — …"; a run with no drawing
  ends `failed` with `NO_CUTOUT_REASON` (`result` ~1015, `view_outcome` ~1313). The provider's out-of-credit text is
  OpenAI's `error.message` passed through `errors.rs::status_failure` (`quota` is never set, R8 note 1); the evidence log
  shows it begins "You have no credits remaining".
- **UC2:** `latest_drawing` (any source) decides Draw → Place (`actions.rs` 1144–1151) and the trigger's `drawn`
  (`trigger.rs` 334); `run.rs` `go` ~645 reuses it for a `place` run (kept: a place run re-places whatever drawing the
  photo has, so a value change never turns into a paid draw).
- **UC3:** `queue_illustrate_with` returns `Ok(None)` on busy (~127) and logs `queue_refused`; every action ignores it;
  `DimensionsStrip.tsx` `run` swallows every error (`.catch(() => undefined)`).
- **UC4:** `illustrations_list_of` marks a card `drawing` when **any** open run of its photo exists (queued or running,
  `actions.rs` ~969); `overview` excludes `illustrate` runs (`runs.rs` ~865, ~889) and lists unpublished sessions only;
  `queue_illustrate` emits only `ResearchChanged` (via `changed`), `start_illustrate` likewise — the drawings key is not
  refreshed on queue or start (only at `result`). `line()` (`runs.rs` ~811) is the app-wide queue in start order.
- **UC5:** `illustration_redraw` uses `row.source_photo_id` (~1167); `mark_out_of_date` (~831) keeps the old
  `source_photo_id` and sets `changed_at`; the trigger never queues a photo that had any run (`had_run`, ~335).
- **UC6:** `go` reads `values` before the spots/example questions (~683) and `result` reads them again (~881) and stores
  the newer snapshot; `redraw_values` then sees no difference (~605–609).
- **UC7:** `illustrator.delivered` (~1041) carries no geometry.
- **UC8:** `model_parts_of` (`place.rs` ~773) keys by `(part, side_name)`; `accept_parts` (`spots.rs`) keys by the
  answer's literal `(name, side)` — "top, left to right" never matches; `spots_input_text` sends no count (comment
  "the count is never sent").
- **UC9:** no Original guide or line spec is shipped in code (no "seat"/"backrest" spec text in `crates/`); the owner's
  specs are his data. §28.3 therefore lands in the Views assistant's instruction (`setup.rs` `SETUP_INSTRUCTION` ~119)
  and an advice list (`guide-advice`, §6 MV.5) the narrative uses; stored guides are never rewritten.
- **UC10:** `compose.rs` keeps the whole generated canvas; a failed cut-out sends the whole photo (`style_rect(None)`);
  `iou_by_box` scales both boxes, so position and size are invisible to it.
- **UC11:** `export_shape` was added by `ensure.rs` ~223 (`ALTER TABLE illustrations ADD COLUMN …`); the picture
  framing values are `psm_core::domain::composition::CompositionValues` with `mechanisms::composition::{validate,
  pixel_rect, turned_frame}`; the window's tool is `features/compose/{machine.ts, geometry.ts, ComposeFrame.tsx,
  Handles.tsx, StraightenControl.tsx, EditorToolbar.tsx}`.
- **UC14:** `FormDialog.tsx` badge `toReview={reviewEntries.length}` (~456), landing `waitingSuggestions > 0` (~298),
  `allChecked` (~276); `AiReviewTab` returns early for "All checked" and "Nothing to confirm" (~252–285);
  `DimensionStage` portals into `#dimension-stage-root` (~157, `Stage.tsx` 53/115), which the form does not have.

## 6. Contracts (stand in for the mechanism inventory; plans implement them verbatim)

### LF — No local fallback (08D §27.1; UC1) — UCa
1. When `style:1` gives no PNG (a gate reason or a failed call): with `local_fallback` **on**, today's behaviour (the
   code drawing, DI3.5); **off**, no code unit runs, nothing is delivered, the run ends `failed` with `error` =
   `plain_failure(why)`, every view of the photo is `failed` with that reason (its previous WebP, if any, is cleared as
   a failed result clears it today), `illustrator.failed` is logged.
2. `plain_failure` (exact): `no key` → "No AI key is set"; `day limit` → "The day's AI limit is reached"; `cost limit`
   → "The run's AI cost limit is reached"; `price missing` → "The drawing model has no price"; `offline` → "Offline";
   any text containing `credit` or `quota` (ASCII case-insensitive) → "No AI credit left"; `the style call failed:
   <text>` otherwise → "The AI drawing failed: <text>".
3. Nothing retries by itself: a failed view is never queued again by the trigger (DI5.2's `had_run` stands; FP.2 does
   not apply to a photo whose latest run failed); Redraw queues a `draw`.
4. A `place` run with no stored drawing for its photo still falls through to `draw()` (today), so LF applies to it too.

### CD — Code drawings count as not drawn (08D §27.2–3; UC2) — UCa
1. "Has a drawing" for Draw and for the trigger = `latest_styled_drawing(session, photo)` is some.
2. `illustration_draw`: `place` iff the slot's current photo has a styled drawing, else `draw`. A `place` run's own
   drawing lookup (`go`) is unchanged.
3. Existing code drawings stay listed and shown until a new drawing replaces them; nothing is deleted.

### RT — A refused tap answers (08D §27.4; UC3) — UCa (data), UCb (screens)
1. Busy = an `illustrate` run for (item, photo) queued or running (DI5.1, unchanged). The action returns
   `IllustrationBusy { state }`, `"drawing"` when that run is running, else `"waiting"`; nothing is written except what
   the action already wrote before queueing (TP2's tap); `queue_refused` logged as today.
2. `illustration_use_other` checks busy **before** swapping attempts (refused → no swap, no approval change).
3. Screens: the refusal shows on that card (and its large view) as RT words (§4.4) until the next `illustrations_changed`
   for the session or 4 s, whichever is first; the card's state is untouched. Any other refusal keeps today's handling.
4. "Shows waiting the moment it is accepted": the card shows **"Waiting…"** from the tap (a shown result published for
   the drawings' lane, `publishShown`/`useShown`, guide 05 rule 7) until the kept list answers with `queued`/`drawing`
   or the action is refused; the Mac command is awaited off the render path (never blocks the strip). Illustrator
   actions stay out of `instant::act` (IA10: AI calls are never instant): no request id, no lane.

### QS — Queue state, one source (08D §27.5–6; UC4) — UCa (data), UCb (screens)
1. `illustrate_line()` maps every open run id to `RunPlace`: the running run → `{running: true, before: 0}`; the queued
   runs in `start_order` → `{running: false, before: index + running_count}` (app-wide, research and writer runs
   included). Both the card list and the overview read it; nothing else computes a position.
2. Card: a view whose source photo has an open run (and whose row is not `removed`) → `state` `"drawing"` if that run
   is running, `"queued"` with `queue_before` if queued; else as today.
3. Events: a queued `illustrate` run emits `IllustrationsChanged` and `ResearchChanged` for its session after the
   insert commits; a started one the same after `start_run` commits; a refused queue emits nothing.
4. Overview entry per session: listed when the session has an open `illustrate` run (published or not), or is
   unpublished and has at least one illustration row. `state` precedence: a running run → `drawing`; a queued run →
   `waiting` (`before` = the smallest `before` of its queued runs); `needs` > 0 → `needs_you`; `failed` > 0 →
   `failed`; else `done`. `needs` = rows `needs_points`, plus rows `needs_check` not approved, plus (only while
   `needs_approval`) rows `to_check` not approved; `failed` = rows `failed`; `removed` and `out_of_date` rows count in
   neither. `sku` = the item's SKU. One extra query per overview call (grouped by session), never per session.
5. Screens read the pill from `qk.researchOverview` and the card from `qk.drawings(s)`; both keys are refreshed by the
   bridge on `illustrations_changed` and `research_changed` (one read in flight per key, IA8). No component keeps a copy.
6. Toast: once, when a session the window saw `drawing` or `waiting` is next seen in another state or not listed, and
   that state is not `failed`: "Drawings ready for <SKU>". Never on the first read after load.

### FP — The view follows its current photo (08D §27.7; UC5) — UCa
1. `illustration_redraw(id)` queues `draw` for the photo **now** in the view's container (`container_sources`), not
   `row.source_photo_id`; no photo in the slot → `IllustrationActionRefused`. `illustration_draw` already reads the slot
   (CD.2). Send back and Tap the piece keep correcting the drawing they were opened on (its `source_photo_id`).
2. Automatic follow: on a scan (auto on, session not published), a photo P now in a view's container is a candidate
   when it is ready, has no styled drawing, has no open run, and **either** has never had a run for the item (today's
   rule) **or** some view of that container has its row `out_of_date` and no `illustrate` run for (item, P) was queued
   at or after that row's `changed_at`. Candidates go through the quiet timer as today; one `draw` is queued. The old
   drawing stays on the `out_of_date` card until P's result. A queued or finished run for P after the mark ends the
   follow (no second queue); a failed one is not retried (LF.3).

### FU — Follow-up placing run (08D §27.8; UC6) — UCa
1. `go` records the keys whose lines it counted with a value when it asked (spots, parts and example questions). After
   `result` commits, if some line of the run's views now has a value, is unplaced, has no human points, is not left out,
   and had **no** value when the questions were asked, and the run's drawing exists, one `place` run is queued for the
   photo (`queue_illustrate`; busy is ignored), logged `illustrator.follow_up`.
2. Only where an automatic placing run may be queued today (`redraw_values`' `may_queue` = `auto` on and the session not
   published); otherwise the line waits as today (`withheld`).
3. The follow-up run is an ordinary `place` run; it asks with the values of then, so it queues another only if yet
   another value arrived during it.

### DL — One log line per delivered drawing (08D §27.9; UC7) — UCa
`illustrator.drawing` (§4.6) after `result` commits, for every result with a drawing (draw, correct, place):
`size` = the stored drawing PNG's size; `silhouette`, `fill`, `offset` = `Mask::stats` of its cleared silhouette;
`mask` = the cut-out unit's mask bbox (`none` for a place run or no mask); `crop` = `style_rect(mask)` as fractions with
three decimals (`none` likewise). Numbers: integers for pixels, three decimals for fractions.

### PM — Parts matched (08D §28.1; UC8) — UCc
1. `accept_parts` keys each answer by `(name.trim().to_lowercase(), side_word(side))`; `model_parts_of` looks up
   `(part.trim().to_lowercase(), side_name(spec.side))`.
2. `PartsQuestion.count` = the line's entry count (`place::part_count`); the input line becomes
   `Parts: <name> — along the <side>, <order> — <count> expected`.
3. When exactly one part is accepted and `count ≥ 2`, `split_span` divides it along the side's axis into `count`
   segments in the proportions of the entries' values in cm, in entry order (left → right, top → bottom); the
   segments touch. When the accepted count differs otherwise, today's `Count` rule stands (nothing guessed).

### MV — Measured values check and complete model points (08D §28.2–3; UC9) — UCc
1. Scale per view: from the view's lines placed by **rule** (`Origin::Rule`, `extent` or `gap`) that have a value in
   cm: a straight top/bottom line gives `horizontal` = length px ÷ cm, a left/right one `vertical`; several → the first
   in the view's line order. Model and human lines never give a scale.
2. A model-placed `spots`/`example` line (no human points) with a value: its direction is horizontal when |dx| ≥ |dy|;
   with that scale, expected px = cm × scale. When |model px − expected| ÷ expected > `MEASURED_TOLERANCE`, keep the
   surer end — a `floor` end; else the end farther from the silhouette's bbox centre — and move the other along the
   model's direction to the expected length. Without that scale nothing changes. Origin stays `Model`.
3. Completion: a straight `spots` line with exactly one named end accepted and the other named end not found, with a
   value and the matching scale, gets the missing end at the expected length along the side's axis, toward the
   silhouette's centre. (Book "whose one end can be found on the outline (extent or gap rule)" is read as: one end is
   known; the other is derived. A line with no end known stays unplaced.)
4. Human points always win (HD3); corrected/completed points are stored as model points and logged
   `illustrator.measured`.
5. Words: `SETUP_INSTRUCTION` gains (exact): "For a chair's or a seat's overall width, propose the extent rule
   (outermost left to outermost right of the silhouette). For a seat depth, name both ends: \"front edge of the seat\"
   and \"where the seat meets the backrest\". For repeated parts, name the parts themselves (for an extending table
   \"leaf\"), never the field." The research tool's `guide-advice --data-dir <dir>` prints, per item type, view and
   line, the advice of `illustrator::advice::spec_advice` (new `crates/research/src/illustrator/advice.rs`): a width
   line (dimension label or key containing "width", not "seat"/"backrest") on `spots` → "use Extent (outermost left to
   outermost right of the silhouette)"; a seat-depth line (label/key containing "seat" and "depth") on `spots` whose
   named ends do not mention both "front" and "backrest" → "name both ends: \"front edge of the seat\" → \"where the
   seat meets the backrest\""; a `parts` line whose part word equals its field's key or label (case-insensitive, or
   ends with ".<word>") → "name the parts (e.g. \"leaf\"), not the field". Nothing is written.

### CS — A centred drawing (08D §28.4; UC10) — UCc
1. Cut-out first: no mask (any cut-out error, including `NothingInFrame`) → no style call; the run ends `failed`,
   views `failed` with `NO_PIECE_REASON`; this replaces DI3.5's "no cut-out and no style" and IMG's whole-frame style
   input.
2. Backstop (check unit, before the IoU): `placement_differs(raw drawing silhouette, cut-out mask cropped to the
   pixel box of style_rect(mask))` compares `Mask::stats`: |offset difference| > `POSITION_MAX` on either axis →
   `Position`; |fill_d − fill_p| ÷ fill_p > `FILL_MAX` → `Fill`. Either → outcome `backstop` with
   `PLACEMENT_REASON`, no check call, no retry (as DI3.3). Then the IoU backstop as today.
3. Delivery: each delivered attempt's PNG (styled, or code with LF on) is replaced by `crop_to_silhouette(png,
   SILHOUETTE_BORDER_SHARE)` — the silhouette's bbox plus a border of 4 % of the bbox's longer side on each side,
   white where the border passes the canvas edge — stored by `IllustrationFiles::put_png` and used as `drawing_sha`
   (and `other_sha`). Check and backstop use the raw answer. Drawings delivered before UCc are not changed.

### RV — Drawings in the AI review (08D §29; UC14) — UCd
1. Listed (from `qk.drawings(s)`, the strip's key): `needs_points`; `needs_check` not approved; `failed`; `to_check`
   not approved **only while** `needs_approval`. View order. Not listed: `queued`, `drawing`, `waiting`, `removed`,
   `out_of_date`, approved.
2. The section is the last thing of the AI review tab in every branch (list, "All checked", "Nothing to confirm"),
   heading "Drawings", one `DimensionCard` per drawing with the strip's handlers; absent when none is listed.
3. Badge = suggestions to review + listed drawings; landing (opened without a position) when either > 0. "All checked"
   and the writer's request read suggestions only (unchanged).
4. The large view and Place points open over the form's media column (`DimensionStage container`), above the form.

### FR — Framing a drawing (08D §28.5; UC11) — UCe
1. Values: `CompositionValues` (kind `normal`, any shape incl. `free`, `quarter_turns`, `flip` none/horizontal,
   `straighten`, `rect`) on the drawing's frame (the stored drawing PNG's width × height), validated by
   `mechanisms::composition::validate`; stored as JSON in `illustrations.framing`; invalid → `invalid_value`, nothing
   stored.
2. Applied before lines, at every composition: the cleared drawing layer is framed (`frame_drawing`, 10D MC-28's
   order: turns and flip, straighten about the centre, the pixel rect by MC-27's pixel rule); `extent`/`gap` lines are
   placed on the **framed** silhouette; model and human points stay **stored in the unframed drawing's coordinates**
   (the canonical geometry, so runs, spots and examples are unchanged) and are moved by `map_point` when composed (a
   point outside the crop → that line unplaced → `needs_points` by DI3.7). Place points shows and takes points on the
   framed layer; `points_set` stores them through `unmap_point` (new, the inverse). Setting a framing is one recompose,
   no call (`illustrator.framed … calls=0`); approval is kept unless the view becomes `needs_points` (as a value change,
   §6.5).
3. Cleared whenever the view's drawing **image** changes (`drawing_id` **or** `drawing_sha`, so Use other attempt clears
   it too — v2, L3); a `place` run on the same drawing keeps
   it; `frame_clear` sets it to NULL and recomposes, giving the unframed WebP again (same bytes as before the framing
   when nothing else changed).
4. Every output is framed: the card/large view WebP, `illustration_render`, `points_get` (framed layer and size, so
   Place points works on it as shown), the publish file (the composed WebP), and **Keep as guide** (the framed layer
   and the framed geometry, `actions.rs` ~1710). The measuring page (Mac and phone, `AppHandles::measuring_drawings`)
   reads the item's own drawing through `points_get` once lane R's UCf is merged (v2, L13), so it shows the framed
   drawing with no change of its own (D17).
6. One loading point: every site that loads a session drawing to compose, show or place it (`actions.rs` ~417, ~658,
   ~802, ~1292, ~1373, ~1473, ~1710, ~1768; `run.rs` `result` ~857) goes through one new
   `place::framed_drawing(png_path, framing: Option<&DrawingFrame>)`, which returns **both** layers (v2, L1): the
   unframed `Cleared`, the framed `Cleared` (silhouette = `Mask::from_alpha` of the framed layer), the `DrawingFrame` and
   both sizes. Order at every site: (1) spots, parts and example answers are accepted on the **unframed** silhouette
   (parts sorted there); (2) every accepted spot, model part end and human point is mapped into the framed space,
   keeping the parts' order; an input mapped outside the crop is dropped and its line takes its existing missing
   outcome (`SpotNotFound` / parts `NotFound`); (3) `place_lines_measured` runs once on the **framed** silhouette (rule,
   floor, parts, MV in one space); (4) `geometry` stores every placed end unmapped, rule lines included, and the
   beside `side` as it landed on the framed drawing. Every site that draws or shows from **stored** geometry
   (`points_get` `settled_placements`, `illustration_render` `placements_from_geometry`, Keep as guide, the redraw
   paths) maps each end first; an end that does not map makes the line unplaced. The
   run's own style, check and spots steps (`run.rs` ~377, ~510, ~567) and Settings' candidates (`setup.rs` ~1969) keep
   the raw drawing (a new drawing clears the framing anyway).
5. Changing the framing of a published session's drawing marks it changed after publishing as a redraw
   (`DrawingChange::Redrawn`, "Dimension drawing redrawn", §18).

## 7. Delegated choices decided once (each is one sentence in a narrative's "Choices made for you")
- D1 The local-drawing setting's sub-text and that a missing setting reads as off without rewriting `settings.json`.
- D2 Plain failure words (LF.2) and that a provider text mentioning credit or quota reads "No AI credit left".
- D3 Refusals are errors with a code (`illustration_busy`), not a second success shape.
- D4 The refusal words stay on the card up to 4 s or until the strip changes.
- D5 "Waiting…" between the tap and the list's answer; illustrator actions get no request id (AI calls are never instant).
- D6 A queued card says "Waiting · n before it", counting the running run; "next" for 0.
- D7 The overview lists a published session only while it has an open drawing run.
- D8 The ready toast is skipped when the drawings end failed (the pill shows it).
- D9 The follow-up placing run follows the automatic-run rule (auto on, session not published).
- D10 Send back and Tap the piece keep correcting the drawing they were opened on.
- D11 Scale from rule lines only; "surer end" = floor, else the end farther from the piece's centre (MV.2).
- D12 The 4 % border of the silhouette crop; white padding at the canvas edge.
- D13 Drawings made before UCc keep their canvas (no recompute of old drawings).
- D14 The advice list instead of rewriting the owner's guides; the narrative names what the evidence shows.
- D15 Framing is per drawing view (`illustrations` row), beside `export_shape`; a framing keeps approval.
- D16 Exact pixel sizes, the pill's tone and the section's spacing follow existing styles (no new colour).
- D17 (v2, L13) After lane R's merge the measuring page reads the item's own drawing through `points_get`, so "the
  measuring page shows the framed drawing" (08D §28.5) is met there; Keep as guide also keeps the framed drawing but has
  no caller in the window (10I D46), so no narrative names it as the route.

## 8. Declared re-derivations (old → new; each listed again in its plan's handoff)
UCa:
- `crates/research/tests/engine/id2_runs.rs` `id2_c14b_…`, `id2_c18a_no_key_code_drawing`,
  `id2_c18b_offline_and_day_limit_code_drawing`, `id2_c18c_style_failed_code_drawing` and
  `crates/research/tests/engine/id2_after.rs` `id3_c23_points_get_is_in_the_frame_points_set_takes` (its "Drawn without
  style — no key" half): old = code drawing by default; new = the same assertions with `local_fallback: true` set in the
  test's settings (LF.1 "on").
- `id2_runs.rs` `id2_c18d_nothing_delivered_the_run_fails`: unchanged outcome (no key and no cut-out → failed with
  `NO_CUTOUT_REASON`) in UCa; re-derived in UCc (below).
- `id2_after.rs` `id3_c17b_cancel_the_first_drawing_of_a_view` and `crates/testkit/tests/suite/illustrator/
  id2_commands.rs` `id2_c29b_queued_run_is_drawing_and_no_guide_no_cards`: a queued run's card state old `"drawing"` →
  new `"queued"` (with `queue_before`).
- Any other test that expects `Ok(())` from Draw/Redraw/Send back/Tap/Use other on a busy photo: old `Ok` → new
  `Err(illustration_busy)` (the implementer lists each found).
UCb:
- `apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx` and `id3_place_send_keep.test.tsx` rows that mock
  a queued card as `state: 'drawing'`: unchanged where they mean running; any that meant queued move to `'queued'`.
UCc:
- `id2_runs.rs` `id2_c17b_no_cutout_the_check_decides`: old = no cut-out, style and check run, `to_check`; new = no
  call, run `failed`, view `failed` with `NO_PIECE_REASON` (CS.1).
- `id2_runs.rs` `id2_c18d_nothing_delivered_the_run_fails`: reason old `NO_CUTOUT_REASON` → new `NO_PIECE_REASON`.
- Engine rows that assert the literal `spots_input_text` (`ic4`/`cr34` parts rows, e.g. `crates/research/tests/engine/
  cr34_parts.rs`): old text without a count → new text with "— <n> expected".
- Rows asserting a delivered drawing's pixel size or the uncropped canvas (`id2_c15b_webp_values_and_geometry` if it
  pins sizes): old canvas size → new cropped size; geometry rows within tolerance unchanged otherwise.
UCe: `crates/testkit/tests/suite/p01_storage_identity.rs` (the `illustrations` column list ~377): old list → the same
list plus `"framing"`. Nothing else expected (a drawing without framing composes as before).

## 9. Sequencing
`UCa_illustrator_runtime` (depends on none) → `UCb_illustrator_status_screens` → `UCc_illustrator_accuracy` →
`UCd_drawings_in_review` → [orchestrator merges `origin/main` with lane R] → `UCe_drawing_framing`.
**Shared-file rule** (corrections list): `features/form/FormDialog.tsx` and `AiReviewTab.tsx` are shared with lane R —
UCd adds only the section at the tab's end, the drawings' count to the badge and the landing; it never changes which
suggestions are listed or how "All checked" is decided. `docs/guide/04_change_impact.md` and `16_changelog.md` are
append-only. `bindings.ts` is regenerated on every merge.

## 10. Environment
- Commands: `docs/guide/05_working.md` §Tests (verified 2026-12-16). Research engine one file: `cargo test -p
  psm-research --test engine <stem>::`; engine crate: `cargo test -p psm-illustrate --test engine <stem>::`; app:
  `cargo test -p psm-testkit --test suite illustrator::<stem>::`; tool: `cargo test -p psm-research-tool --test tool
  <stem>::`; bindings: `cargo test -p psm-desktop export_bindings`; window: `cd apps/desktop && npx vitest run <file>`.
- One cargo command at a time, never backgrounded, never piped into `head` (flow §4A).
- Manual try-outs use the dev data folder `PSM_DATA_DIR=$HOME/psm-tape-dev` (it holds illustrated sessions) with
  `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev`; an OpenAI key is needed only for steps
  that make a real drawing (the narrative says so).

## 11. Tracker
| Milestone | State | Date | Actor | Note |
|---|---|---|---|---|
| `UCa_illustrator_runtime` | NOT_STARTED | — | — | — |
| `UCb_illustrator_status_screens` | NOT_STARTED | — | — | — |
| `UCc_illustrator_accuracy` | NOT_STARTED | — | — | — |
| `UCd_drawings_in_review` | NOT_STARTED | — | — | — |
| `UCe_drawing_framing` | NOT_STARTED | — | — | — |
The authoritative row is each plan file's Tracker line (sessions change only that line).

## 12. Log
- **v2 (2026-12-16, orchestrator).** UCe projection r0 L1–L15 folded in: FR.6 one loader returning both layers and the
  accept-unframed / place-framed / store-unmapped order; §4.3 `map_point` units and tolerance; FR.3 cleared on any image
  change; FR.4/D17 the measuring page shows framing through `points_get` after lane R's merge; lane R merged into this
  branch before UCe's implementer starts (L14).
- 2026-12-16 v1 (planner, Claude Opus 5.5): written from `prompts/reviewer/uc_illustrator_plan_r1.md`.
