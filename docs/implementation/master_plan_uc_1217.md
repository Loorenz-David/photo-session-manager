# Usage corrections 2026-12-17 (lane `uc_1217`) — master plan (v3, 2026-12-17)

Rows **UC21–UC26** of `docs/implementation/corrections_2026-12-17.md`, nothing else. Branch `feature/uc-2026-12-17`,
worktree `~/Desktop/Developer/Photo-Session-Manager-uc2`, from `main` 638be4f4 plus `bcd88806` (book amendments, the
corrections list, the evidence, the planner prompt).
**r2 (2026-12-17):** plus rows **UC27–UC28** (book `08D` §31, changelog E46) as milestone `UCo_check_and_points`
(§4.6, §5A, §6 CP, §7 D15–D21, §8 UCo, §9, §10, §12).
**r3 (2026-12-17):** plus rows **UC29–UC30** (book `08C` §7B, `08A` §7B; changelog E47) as milestone `UCp_writer_voice`
(§4.7, §5B, §6 WV, §7 D22–D29, §8 UCp, §9, §10, §12).

## 1. Goal
After the owner's work day of 2026-12-17: Settings › Research trust switches that stay saved and an export that never
fails on a setup run (UC25–UC26); a second look on the framed area when the cut-out finds nothing inside the framing
(UC21); views that never stay "waiting" while their container holds a photo, and waiting words that say what they wait
for (UC22–UC23); the owner's "Use another shot" per view with "Back to shot N" (UC24). Semantics live in book
`08D_dimension_illustrator.md` §30 (E44; built on §27, §28.4, §29) and `08A_research_agent.md` §7B.7 and §10A (E45).
This file never restates them; it fixes names, the contracts where the book leaves a mechanism open, sequencing and
the test rules.

## 2. Sources of truth
| Content | Where |
|---|---|
| What must happen | book `08D` §30 (and §18, §27, §28.4, §29); `08A` §7B.7, §10A; changelog `16_changelog.md` E44, E45; r2: `08D` §31 (amending §28.4, §25, §29, DI3.7), E46; r3: `08C` §7B (on §7A, §6, §8), `08A` §7B, E47 |
| Numbers, causes, code lines | `docs/intention/evidence/usage_2026-12-17.md` (verified by this planner on `bcd88806`, §5 below) |
| The rows of this lane | `docs/implementation/corrections_2026-12-17.md` |
| Earlier names and contracts (reused, never renamed) | `master_plan_uc_illustrator.md` §4 (registry), §6 LF, CD, RT, QS, FP, CS, RV, FR; `master_plan_uc_review.md` §4.3–§4.5, §5 WL, WU, NC, WR, §6 D-R15 (UCh, UCi, UCj); `master_plan_writer.md` §5 WC2, WC5; `master_plan_illustrator.md` §5 DI5, IS, PC, TP |
| Process | `docs/process/flow.md` §4, §4A, §5, §7A, §9, §10, log v1.9 |
| Fast data, instant actions | `docs/guide/03_rules_and_principles.md` §Fast data, §Instant actions; `docs/guide/05_working.md` |
| This lane's names, contracts, choices, order | this file |
| One milestone's units, criteria, files, try-out | `plans/UCn_settings_and_export.md`, `plans/UCk_cutout_second_look.md`, `plans/UCl_views_never_wait.md`, `plans/UCm_use_another_shot.md`, `plans/UCo_check_and_points.md` (r2), `plans/UCp_writer_voice.md` (r3) |

**Fold-back rule.** A semantic change amends the book (the orchestrator, from an owner answer); a name or contract
change amends this file; never a plan patched into divergence.

## 3. Process (flow §10 applies; these add to it)
- **No mechanism-inventory session** (as for the two earlier usage-correction lanes): §6 stands in for it.
- **Milestones of units.** One runner phase per milestone; units of ≤ 8 criteria; a `CHECKPOINT (not approved):` commit
  after each unit; one review, one fix budget, one narrative per milestone. Recorded reason for milestones above 8
  criteria (charter): the owner fixed four milestones for one unattended run; every unit stays ≤ 8.
- **Strictly sequential** (`phases_uc_1217.txt`): `UCn_settings_and_export` → `UCk_cutout_second_look` →
  `UCl_views_never_wait` → `UCm_use_another_shot` → `UCo_check_and_points` (r2) → `UCp_writer_voice` (r3). Each needs
  the previous plan's Tracker line APPROVED.
- **Implementers** (flow log v1.9): `UCm_use_another_shot` carries `implementer: opus`; the others carry none (runner
  default), as the planner prompt fixes them. Never `fable`. **Difficulty** `high`: UCl. **Projection** `yes`: UCl only.
  UCo (r2): no implementer line, `difficulty: normal`, `projection: no` (the r2 prompt fixes them); 10 criteria in two
  units of 5, above 8 for the same recorded reason (one milestone per owner correction set).
  UCp (r3): no implementer line, `difficulty: normal`, `projection: no` (the r3 prompt fixes them); 9 criteria in two
  units (4 + 5), above 8 for the same recorded reason.
- **Row ids** `UC<x>·C<n>(<row>)` (e.g. `UCl·C3(b)`), numbered once per milestone across its units; tests named after
  their row (`ucl_c3b_<slug>`). Reviewer notes: `docs/implementation/backlog_uc_1217/<id>.md` (new folder, made by the
  first reviewer).
- **Tests** (flow §4): one behaviour test per row at the boundary the row names; unit tests only for a plan's **Core
  mechanisms**. Never OpenAI, Shopify, Capture One, Bluetooth or **Apple Vision** in a new test: the cut-out is always a
  `FakeCutout` (the second look with `FakeCutout::by_size`, §4.2); research engine rows use `psm_research::fakes`; app
  rows `psm_testkit::TestApp`; window rows mocked services.
- **Test runs** (flow §4A, §10): per unit its **Unit test commands**; the full gate (§11) **once** at the end of each
  milestone (every milestone here changes app files).
- **Schema:** additive only, by `CREATE TABLE IF NOT EXISTS` in `crates/infra/src/sqlite/ensure.rs`
  (`ensure_illustrator_tables` ~126), never a numbered migration. The corrections list's "(migration)" for UC24 resolves
  to that (§4.4).
- **Guide** (flow §7A): each plan names its guide files; `docs/guide/04_change_impact.md` is append-only.
- **Contract system:** the owner's `Application_contracts` are not applied in this repo (CLAUDE.md); the charter's
  standing rules and `docs/guide/03_rules_and_principles.md` are the baseline. Implementers re-emit nothing.

## 4. Names (registry; exact; new unless marked)

### 4.1 UCn — trust switches stay, export with setup runs
- Window (`apps/desktop/src/features/settings/ResearchSection.tsx`): every research-block save (the Save button `save`,
  a trust switch `saveTrust`, a site command's answer `changeSites`, `reset`) ends by writing the kept settings answer
  through one new helper `keepResearch(saved: ResearchSettings)` = `windowClient().setQueryData(qk.settings(), s => s ?
  { ...s, research: saved } : s)` (after `cancelQueries` of that key, as `writeAnswer` does) — new export of
  `apps/desktop/src/lib/query/reads.ts` named `researchSaved(saved)`.
- Saves of the research block are **serialised**: one promise chain per section (`saveQueue`), each save built from the
  section's state at send time, after the previous save answered.
- The trust refusal line: a new `<p role="alert" data-trust-error>` rendered **directly after** the `TrustList` of
  Settings › Research; the section's bottom error line no longer shows trust refusals.
- Log line (target `psm::settings`, new): `settings.saved blocks=<k1,k2,…> outcome=saved` or `settings.saved
  blocks=<…> outcome=refused code=<code>` — `blocks` = the patch's top-level keys, sorted, comma-joined; `code` = the
  error's `code_and_data` code. Never a value. Emitted once per settings save from the shared save path both callers run
  (`SettingsSetContext::prepare` / `App::apply_settings` in `crates/integrations/src/lib.rs`, used by
  `App::settings_set` ~1723 and by `apps/desktop/src-tauri/src/state.rs` `AppState::settings_set` ~22), never from a
  command.
- Export (`crates/research/src/export.rs`): `pub const SETUP_FOLDER: &str = "setup"`; a run's folder is
  `setup/run-<id>/` when `run.item_id == 0`, `<item id>-<folder key>/run-<id>/` when the item exists (today),
  `<item id>/run-<id>/` when the item row is gone. `store::folder_key` (`crates/research/src/store.rs` ~885) becomes
  `-> Result<Option<String>>` (`.optional()`); its one production caller is `export_run`.
- `research_export` (`apps/desktop/src-tauri/src/commands/research.rs` ~490) runs the export inside
  `tauri::async_runtime::spawn_blocking` (as `settings_get`).
- `ExportResearch.run` (`ResearchSection.tsx` ~81): `pickFolder` inside the `try`; its failure text in the existing
  `data-export-error` line.

### 4.2 UCk — second look on the framed area (`crates/illustrate`, no `psm-*` dependency, HD7)
- `crates/illustrate/src/cutout.rs`: `pub const NO_FOREGROUND: &str = "no foreground found"` (used by `FakeCutout` and
  `vision.rs` in place of the literal); `FakeCutout::by_size(answers: Vec<((u32, u32), Vec<Mask>)>) -> FakeCutout` —
  answers, for an input image of size (w, h) read with `image::image_dimensions`, the instances registered for that
  size (an unregistered size or an unreadable file → `IllustrateError::Cutout(NO_FOREGROUND)`), then `choose` as today;
  `FakeCutout::received(&self) -> Vec<(u32, u32)>` — the input sizes in call order (`(0, 0)` for an unreadable input).
  The existing constructors `new`, `instances`, `failing` keep answering every input the same and record too.
- New `crates/illustrate/src/framed.rs`: `pub enum Look { Whole, Framed }`; `pub struct Looked { pub cut: Cut, pub
  look: Look }`; `pub struct NotFound { pub error: IllustrateError, pub framed_seen: Option<u32> }`;
  `pub fn framed_box(frame: NormBox, width: u32, height: u32) -> PxBox` (the pixel rule of `ResearchImage::crop_of`,
  `crates/research/src/images.rs` ~85: x0 = floor(x0·w), y0 = floor(y0·h), width = ceil((x1−x0)·w) clamped to ≥ 1 and
  ≤ w − x0, same for height); `pub fn cut_with_second_look(cutout: &dyn Cutout, photo: &Path, hint: &CutHint, scratch:
  &Path) -> Result<Looked, NotFound>`.
- `crates/illustrate/src/mask.rs`: `Mask::placed(&self, at: PxBox, width: u32, height: u32) -> Mask` — a `width ×
  height` mask, all off, with `self` copied at (`at.x0`, `at.y0`); `self` must be `at`'s size (else `None`-like
  refusal is the caller's: `cut_with_second_look` checks first).
- `crates/research/src/illustrator/run.rs`: `PIECE_RULE` 1 → **2** (the cut-out unit's identity; illustrate runs reuse
  no unit today, `earlier_run: None` ~649, so this only keeps identities honest); the cut-out unit output gains
  `"look": "whole" | "framed"` on success and `"framed_seen": <n> | null` on failure.
- Step words (the run's trace, `Stage::Style`, exact): first look found → unchanged ("Cut out the piece: kept the object
  inside the framing (n seen)" etc.); second look found → **"Cut out the piece: kept the object inside the framing, found
  on the framed area (n seen)"** (`n` = the second look's `seen`; a tap: "kept the object you tapped, found on the framed
  area (n seen)"); both looks nothing → **"Cut out the piece: no object inside the framing (n seen), nor on the framed
  area (m seen)"**. The run's failure stays `place::NO_PIECE_REASON` (CS.1).

### 4.3 UCl — views never wait; Preparing shot N
- `ResearchService::view_sources(&self, session_id: i64, guide: &DimensionGuide) -> Result<HashMap<i64 /*view*/,
  Option<i64> /*photo*/>>` (`crates/research/src/illustrator/trigger.rs`, `pub(crate)`) — in UCl: the photo in the
  view's container (`container_sources`); every per-view reader uses it: `views_of_photo` (`run.rs` ~65),
  `mark_out_of_date` (`actions.rs` ~870, now taking the view map), `scan_session` (`trigger.rs` ~290),
  `illustrations_list_of` (`actions.rs` ~930), `illustration_draw` (~1170), `illustration_redraw` (~1205). UCm makes it
  honour the stored choice (§4.4).
- `IllustratorLive.placed_views: BTreeSet<(i64 /*session*/, i64 /*view*/, i64 /*photo*/)>` (`trigger.rs` ~29) — VW.3's
  once-per-service-life guard.
- `IllustrationCard.state` (`illustrator/api.rs` ~30) gains **`"preparing"`** and **`"ready"`** (VW.4). No new field.
- Template writes note the item type (VW.5): `apps/desktop/src-tauri/src/commands/templates.rs` `announce` (~332) gains
  the written template's item type and calls `IllustratorApi::guide_saved(item_type)` (`illustrator/api.rs` ~253, the
  existing LN2 entry) when the write succeeded and the engine exists; the item type is resolved **before** the write
  from the id the command was given (template id, container id or rule id → `templates.item_type`) by a new
  `psm_core::services::templates::TemplatesService::item_type_of(&self, of: TemplateRef) -> Result<Option<String>>`
  with `pub enum TemplateRef { Template(i64), Container(i64), Rule(i64), Shot(i64) }` (new, `crates/core/src/services/templates.rs`;
  v2, projection P6: `Shot` = a rule shot → its rule → template; `template_create` notes its own trimmed `item_type`; the
  item type is `shooting_templates.item_type`).
- Card words (`apps/desktop/src/features/workspace/drawingWords.ts`, new entries in a `SHOT_WORDS` object, exact):
  waiting → **"Waiting for shot N"** (no shot: **"Waiting for its shot"**); preparing → **"Preparing shot N…"** (no
  shot: **"Preparing its shot…"**); ready → **"Shot N is ready"** (no shot: **"Its shot is ready"**). `wordsOf`
  (`DimensionCard.tsx` ~50) reads them; `actionsOf` (~66): `preparing` → `[]`, `ready` → `['draw']`.
- Log lines (`psm::illustrator`): `illustrator.view_placed session=<id> view=<id> photo=<id> run=<id>` (VW.2 place run
  queued for a view); `illustrator.view_failed session=<id> view=<id> photo=<id> run=<failed run id>` (VW.2 failed row
  written).

### 4.4 UCm — Use another shot
- Table (new, in `ensure_illustrator_tables`): `illustration_shot_choices (session_id INTEGER NOT NULL, view_id INTEGER
  NOT NULL, photo_id INTEGER NOT NULL, chosen_at INTEGER NOT NULL, PRIMARY KEY(session_id, view_id))`.
- Store (`crates/research/src/store.rs`): `shot_choice_set(conn, session_id, view_id, photo_id, at)`,
  `shot_choice_drop(conn, session_id, view_id) -> Result<bool>`, `shot_choices(conn, session_id) -> Result<HashMap<i64
  /*view*/, i64 /*photo*/>>`.
- Actions (`illustrator/actions.rs`): `pub fn illustration_shot_choose(&self, session_id: i64, view_id: i64, photo_id:
  i64) -> Result<()>`; `pub fn illustration_shot_follow(&self, session_id: i64, view_id: i64) -> Result<()>`.
  `IllustratorApi::{shot_choose, shot_follow}` (`illustrator/api.rs`, `api_impl.rs`).
- Commands (`apps/desktop/src-tauri/src/commands/illustrations.rs`): `illustration_shot_choose(session_id, view_id,
  photo_id) -> ()`, `illustration_shot_follow(session_id, view_id) -> ()`, each `research_unavailable` without the
  engine; registered where `illustration_draw` is; refusals through `code_and_data` (`illustration_busy`, RT.1;
  `illustration_action_refused`).
- DTO: `IllustrationCard.chosen_photo_id: Option<i64>` — the stored choice in force (§6 SC.2), else `None`.
- TS (`apps/desktop/src/services/illustrations.ts`): `illustrationShotChoose(sessionId, viewId, photoId)`,
  `illustrationShotFollow(sessionId, viewId)`, filed as ACTION in `lib/query/readGuard.ts`.
- UI: `DimensionAction` gains `'use_another_shot'` (label **"Use another shot"**) and `'back_to_shot'` (label
  **"Back to shot N"**, no shot: **"Back to its shot"**); new `apps/desktop/src/features/workspace/ShotPicker.tsx`
  (dialog titled **"Use another shot for <view name>"**, the in-use photo marked **"In use"**); card line **"Shot chosen
  by you"** (`data-shot-chosen`). Words in `drawingWords.ts` `SHOT_WORDS`.
- Log lines (`psm::illustrator`): `illustrator.shot_chosen session=<id> view=<id> photo=<id>`;
  `illustrator.shot_followed session=<id> view=<id>`; `illustrator.shot_dropped session=<id> view=<id> photo=<id>
  reason=deleted|moved`.

### 4.5 Test homes (stems; new files registered in their `main.rs` / `mod.rs`)
| Milestone | Rust | Window |
|---|---|---|
| UCn | `crates/research/tests/engine/ucn_export.rs`; `crates/research-tool/tests/tool/ucn_setup_export.rs`; `crates/testkit/tests/suite/ucn_settings_log.rs`; desktop test `ucn_c7_research_export_with_a_setup_run` in `apps/desktop/src-tauri/src/lib.rs` | `features/settings/__tests__/ucn_trust_saved.test.tsx`, `features/settings/__tests__/ucn_export_picker.test.tsx` |
| UCk | `crates/illustrate/tests/engine/uck_second_look.rs`; inline unit tests in `framed.rs` and `mask.rs`; `crates/testkit/tests/suite/illustrator/uck_second_look.rs` | — |
| UCl | `crates/testkit/tests/suite/illustrator/ucl_views.rs`, `ucl_cards.rs`; desktop test `ucl_c6_template_writes_note_the_item_type` in `apps/desktop/src-tauri/src/lib.rs` | `features/workspace/__tests__/ucl_card_words.test.tsx` |
| UCm | `crates/testkit/tests/suite/illustrator/ucm_shot_choice.rs`; desktop test `ucm_c6_shot_commands_reach_the_app` in `apps/desktop/src-tauri/src/lib.rs` | `features/workspace/__tests__/ucm_use_another_shot.test.tsx` |

### 4.6 UCo — check and points (r2; UC27–UC28)
- `crates/illustrate/src/mask.rs` (new methods): `Mask::filled(&self) -> Mask` — a copy with every 4-connected region
  of unset pixels that touches no edge of the mask set (the rule `clear_white` applies to a drawing's enclosed white,
  `clear.rs` ~49–52); `Mask::box_fill(&self, aspect: f64) -> Option<f64>` — with the bbox `w × h` and `n` set pixels:
  the box is `(h·aspect) × h` when `w / h < aspect`, else `w × (w / aspect)`; the answer is `n ÷` its area; `None` for an
  empty mask. `SilhouetteStats` and `Mask::stats` are unchanged (the DL line's `fill=` stays silhouette ÷ canvas).
- `crates/illustrate/src/backstop.rs`: `FILL_MAX` **removed**; new `pub const FILL_RATIO_MAX: f64 = 1.5;`
  `placement_differs(drawing: &Mask, photo_crop: &Mask) -> Option<PlacementDiff>` keeps its signature and its
  `PlacementDiff { Position, Fill }`; `POSITION_MAX`, `IOU_MIN`, `iou_by_box` unchanged.
- `crates/research/src/illustrator/run.rs` check unit: the IoU call becomes `iou_by_box(&cleared.silhouette,
  &mask.filled())`; outcomes, reasons (`place::PLACEMENT_REASON`, `place::BACKSTOP_REASON`) and the `illustrator.stage …
  stage=backstop outcome=position|fill|differs|ok` values unchanged.
- Core port (`crates/core/src/services/publish.rs`): `PublishDrawings::lines_missing(&self, session_id: i64) ->
  Result<HashSet<i64>>` (required; the illustration ids of the session whose card lists at least one line without a
  place). `PublishPreviewItem.drawings_lines_missing: usize` (`crates/core/src/domain/publish.rs`, after
  `drawings_not_ready`).
- Integrations (`crates/integrations/src/lib.rs`): `IllustratorPublishDrawings` gains the illustrator
  (`Option<Arc<dyn IllustratorApi>>`, reached once `build_research` ran); `lines_missing` = the ids of
  `IllustratorApi::list(session_id)?.cards` with a non-empty `unplaced` and an `illustration_id`.
- Desktop DTO (`apps/desktop/src-tauri/src/commands/publish.rs`): `drawings_lines_missing` beside
  `drawings_not_ready`, `#[serde(default, skip_serializing_if = "is_zero")]`, `#[specta(type =
  specta_typescript::Number)]`; `bindings.ts` regenerated.
- Window: `apps/desktop/src/features/workspace/drawingWords.ts` new `export const PLACE_WORDS` with `toPlace(names:
  string[]): string` = the names joined by ", " followed by " to place"; `DimensionCard.tsx` `wordsOf` (`needs_check` with `unplaced`:
  `<reason> · <toPlace>`, or `<toPlace>` alone without a reason), `actionsOf` (`needs_check`: `'place'` after
  `approve`/`unapprove` and `use_other`, before `send_back`, when `unplaced.length > 0`), `primaryOf` (`needs_check` with
  `unplaced` → `'place'`). Words exact: **"<names, comma-separated> to place"**, joined to the reason by **" · "**.
- Publish window (`apps/desktop/src/features/publish/PublishPopover.tsx` `drawingsLine`): a segment **" · <n> approved
  with lines missing"** after the "(… flagged by the check)" part and before " · <n> not ready, not sent", only when n > 0;
  the Check button also when n > 0.
- Test homes:
  | Milestone | Rust | Window |
  |---|---|---|
  | UCo | `crates/illustrate/tests/engine/uco_fill.rs`; inline tests in `mask.rs`; `crates/research/tests/engine/uco_check.rs`; `crates/testkit/tests/suite/illustrator/uco_publish.rs` | `features/workspace/__tests__/uco_place_points.test.tsx`, `features/publish/__tests__/uco_publish_line.test.tsx` |

### 4.7 UCp — the publisher's voice (r3; UC29–UC30)
- `crates/research/src/writer/input.rs`: `is_fact(decision: Decision, trusted: bool) -> bool` (the signature gains
  `trusted`; its only caller is `ResearchService::writer_input`, which passes `trusted.research.contains(key)` with
  `trusted = crate::trust::trusted_keys(&self.settings(), settings)`).
- `psm_research::writer::api::WriterStatus` field **`new_facts: bool`** (new; WV.2); the Tauri `WriterStatusDto` gains
  `new_facts: boolean` (`apps/desktop/src-tauri/src/commands/writer.rs`); `bindings.ts` regenerated.
- Window words (`apps/desktop/src/features/form/writerWords.ts`, appended): `NEW_FACTS = 'New facts since the texts were
  written'` (the button reuses `WRITE_TEXTS`). `WriterBlock.tsx` line `data-writer-new-facts`.
- `apps/desktop/src/lib/query/reads.ts` `trustChanged()`: its key list gains `['writer', 'status']`.
- `crates/research/src/writer/defaults.rs`: **`INSTRUCTION_EN_V2`** / **`INSTRUCTION_SV_V2`** (new; today's
  `INSTRUCTION_EN` / `INSTRUCTION_SV` frozen byte for byte); `INSTRUCTION_EN` / `INSTRUCTION_SV` = the texts written out in
  `plans/UCp_writer_voice.md` §The new instruction; `TITLE_FORMULA_EN` / `TITLE_FORMULA_SV` gain their detail line (same
  section). `EXAMPLES_EN` / `EXAMPLES_SV` unchanged.
- `crates/research/src/writer/config.rs`: **`WRITER_DEFAULTS_VERSION = 3`**; `Instruction` field **`newer_shipped:
  bool`** (new, `#[serde(default)]`); **`WriterSettings::keep_instruction(&mut self, language: &str)`** (new).
- `crates/research/src/writer/postcheck.rs`: `BANNED_WORDS` gains (appended, 18) `gorgeous`, `perfect`, `perfectly`,
  `amazing`, `breathtaking`, `spectacular`, `magnificent`, `superb`, `flawless`, `finest`, `masterpiece`, `underbar`,
  `underbart`, `magnifik`, `perfekt`, `perfekta`, `makalös`, `vackraste` (44 → 62 entries); `BANNED_PHRASES` loses
  `perfect for` and `perfekt för` (the words now cover them) and gains (appended) `most beautiful` (22 → 21 entries).
- Tauri: `WriterInstructionDto` field **`newer_shipped: bool`** (`#[serde(default)]`; read from the stored
  `Instruction`, ignored by `settings_of`); command **`writer_instruction_keep(language: String) -> WriterSettingsDto`**
  (new, `commands/writer.rs`, registered in `collect_commands!` and the desktop test handler list of
  `apps/desktop/src-tauri/src/lib.rs`).
- Window: `apps/desktop/src/services/writer.ts` **`writerInstructionKeep(language: string): Promise<WriterSettings>`**
  (filed ACTION in `lib/query/readGuard.ts` beside `writerInstructionReset`); `features/settings/WriterInstruction.tsx`
  exported words `NEW_SHIPPED = 'A new shipped instruction is available'`, `USE_IT = 'Use it'`, `KEEP_MINE = 'Keep
  mine'`; the line `data-instruction-offer`.
- Test homes:
  | Milestone | Rust | Window |
  |---|---|---|
  | UCp | inline tests in `writer/input.rs`, `writer/defaults.rs`, `writer/config.rs`, `writer/postcheck.rs` (`ucp_c*`); `crates/research/tests/engine/ucp_writer_voice.rs` (new, registered in `tests/engine/main.rs`); desktop test `ucp_c8c_keep_mine_hides_the_offer` in `apps/desktop/src-tauri/src/lib.rs` | `features/form/__tests__/ucp_new_facts_hint.test.tsx`, `features/settings/__tests__/ucp_instruction_offer.test.tsx` |

## 5. What planning found (verified on `bcd88806`, 2026-12-17)
- **UC25:** confirmed. `ResearchSection.save` (~222) and `saveTrust` (~242) call `saveResearchSettings`
  (`services/settings.ts` ~32) and never write `qk.settings()`; `LegacyPages` (~281) passes `saved.research` (the kept
  answer, `staleTime: Infinity`, `lib/query/client.ts`) and the section's `useEffect` (~167) only copies a changed prop.
  **Also found:** the site commands (`research_site_add/remove/reorder`, `commands/research.rs` ~463–488, saved by
  `save_research`) and `research_settings_reset` (~456) save the research block too and leave the kept answer stale the
  same way, so a later Save would send the old sites; they are in scope (§7B.7 "no later change … ever sends an older
  copy"). `PhoneSection` (~98) and `StorageSection` (~80) write the kept answer (the pattern). `WriterSection` only reads
  `research` (providers, prices): not affected. Nothing logs a settings save (`settings_set` ~246).
- **UC26:** confirmed. `setup_run` (`illustrator/setup.rs` ~1188) inserts `item_id 0, session_id 0`, trigger `Setup`;
  `selected_runs` (`export.rs` ~144) keeps them by date; `export_run` (~161) calls `store::folder_key` (~885,
  `query_row` without `.optional()`) → error → whole export dropped (`export` ~331 deletes the partial folder).
  `feedback_since(conn, 0, …)` returns nothing (harmless). The R9 tool's reader (`crates/research-tool/src/
  export_reader.rs` ~101) walks every `run-*` folder at any depth, so `setup/run-<id>/` reads with `item_dir` "setup".
- **UC21:** confirmed. `Runner::cutout` (`run.rs` ~211) renders the whole photo (`render_whole`, 2048), maps the
  composition to `NormBox` (`source_box`), calls `svc.cutout.cut`; `NothingInFrame` → no mask → CS.1 failure.
  `VisionCutout` (`vision.rs` ~110) returns masks at the input image's size (`generateScaledMaskForImage…`,
  `refine` on the same `rgb`); "no foreground found" is a `Cutout(String)` text. `ResearchImage::crop_of` (~85) already
  crops a research copy by a normalised box. **Illustrate runs reuse no unit** (`run.rs` ~649 `earlier_run: None`;
  `stages.rs` ~537 reuse needs an earlier run): the evidence's "no reused unit" holds; the corrections list's "unit
  identity: add the rule version" is already the case (`PIECE_RULE` in the identity) — bumped to 2 anyway (§4.2).
  `FakeCutout` (`cutout.rs`) ignores its input today; 22 call sites use `new`/`instances`/`failing` (kept as they are).
- **UC22:** confirmed. `scan_session` (`trigger.rs` ~290) decides per photo (`any_open && ready && !drawn && (!had_run
  || follow)`); rows are written only at delivery for `views_of_photo` at the run's `go` (`run.rs` ~709).
  `illustrations_list_of` (~930) gives `waiting` to a view with no row and no open run, whatever its container holds.
  Guide and set saves already note the item type's sessions (`commands/dimension_guide.rs` `guide_save` ~290 →
  `guide_saved`, LN2); template writes (`commands/templates.rs` `write` ~343, `editor_run` ~354, `rules_write` ~756,
  `rules_editor_run` ~766, all through `announce` ~332) only tell the kept views. A place run keeps the approval of a
  view whose drawing it re-places (`run.rs` `result`, `approved: kind == Place && previous.approved`). A failed row has
  no WebP, so `put_illustration` records no "changed after publishing" for it (`store.rs` ~989).
  `template_rules::settle` (~1041) changes a session's rule during a read with no event; a rule change follows a value
  change, which already notes the session (`HistoryChanged`/`SessionChanged`, `integrations/src/lib.rs` ~2330), and a
  new template for the item type is a template write (VW.5), so `settle` is left unchanged.
- **UC23:** confirmed. Readiness = `images::source` (an adjusted preview of the current generation, `images.rs` ~174),
  the trigger's `ready`. `DimensionCard.wordsOf` (~50) says "waiting for shot N" for every `waiting` card; `actionsOf`
  (~66) gives a waiting card no action.
- **UC24:** no stored per-view source exists; `illustrations` has `UNIQUE(session_id, view_id)` and its rows are
  deleted by set edits (`crates/infra/src/sqlite/guide.rs` `set_replace` ~797), and a view without a drawing has no row,
  so the choice gets its own table (§4.4). Photo classes are `unreviewed`, `main`, `condition`, `deleted`
  (`crates/core/src/domain/photo.rs` ~43); "classified out" = `deleted` (or moved to another session).

## 5A. What planning found for UC27–UC28 (r2, verified on `20382ec7`, 2026-12-17)
- **UC28 confirmed, with a second cause.** `placement_differs` (`backstop.rs` ~17) compares silhouette ÷ the AI's raw
  canvas with mask ÷ the style crop (`run.rs` ~386, `style_box` ~611); the style call asks `size: "auto"`
  (`adapters/openai/images.rs` ~90, ~99), so the answer comes on one of the provider's fixed canvases whatever the crop's
  shape. **Also found:** `clear_white` (`clear.rs` ~49–52) counts white enclosed by the drawing as silhouette (an X
  table's triangle between its top and the crossing), while the cut-out mask holds what the camera saw through that
  space; when the mask leaves it open, the IoU-by-box (which never ran on T7, the fill check returns first) would flag
  the same right drawing next ("The drawing's shape differs from the photo"). Planner simulation on the T7 shape (UCo·C4's
  fixture): old fill rel ≈ 1.64 (flagged); IoU against the open mask ≈ 0.42 (< `IOU_MIN`); with CP (both filled, own box
  at the photo box's shape) fill ratio ≈ 1.04 and IoU ≈ 0.95. CP therefore fills both sides for the fill **and** the IoU
  (CP.1–CP.3; D15). Whether Vision's mask itself fills such spaces is not known; with CP it does not matter (a filled
  mask is unchanged by `filled`).
- The 12-17 log (owner's `psm.2026-12-17.log`, runs 1494–1496 of session 332): delivered silhouettes 1798 × 593,
  1427 × 777, 1259 × 912 against cut-out boxes 1882 × 596, 1231 × 656, 1187 × 847 — box shapes agree within 4 %, so the
  photo box's shape is a sound common shape; each run logged `stage=backstop outcome=fill`.
- **A uniformly smaller piece cannot be flagged** by any rule that ignores the canvas's margins (it is the same piece with
  wider margins), and it does no harm: delivery crops every drawing to its silhouette (CS.3). "Half the size" in the r2
  prompt is read as a piece of another proportion (half as tall), which CP flags (UCo·C1(d)); the half-scale piece is a
  `None` row (UCo·C1(c); D16).
- **UC27 confirmed.** `view_outcome` (`place.rs` ~1963) gives `NeedsCheck` before `NeedsPoints`; the card already carries
  `unplaced` for every state (`actions.rs` ~1025) and `wordsOf`/`actionsOf` ignore it for `needs_check`
  (`DimensionCard.tsx`). `set_approved` (~1111) already approves `needs_check`; `replace_points` (~1394) already accepts
  points on any non-removed drawing and recomposes (the state stays `needs_check`). So UC27 is the card (window) plus
  the publish count; `view_outcome` stays as it is.
- The publish window's drawings line is computed in core (`drawing_partition` ~362, PA2) from the illustration rows,
  which hold no placement; the card's `unplaced` (research) is the one place lines are counted, so the count reaches core
  through the existing `PublishDrawings` port (CP.6). The port has one implementation (`integrations/src/lib.rs` ~2137).

## 5B. What planning found for UC29–UC30 (r3, verified on `b635e726`, 2026-12-17)
- **UC29 confirmed.** `writer/input.rs` `is_fact` (~129) withholds every `Unchecked(Some(Low))` and knows nothing of
  trust; `writer_input` (~227) sets each field's `fact` from it, and `run.rs` `check_context` (~623) builds the
  post-check's facts from those flags only, so one change in `writer_input` reaches the request **and** the post-check
  (names, years, models). The trust in force is `trust::trusted_keys` (`research.trusted_keys ∩ fill_keys`); the review
  predicate (`review::is_trusted`) is not reused for facts because its writer half concerns the writer's own texts, which
  are never writer input. The owner's 12-17 database (`~/Downloads/session_manager-20261217-140931.db`, read only): T1
  (item 330) and Sd2 (321) hold `custom.country` "Denmark", `custom.years` "1960-1970s" and `custom.wood_type` ["Teak"] as
  `ai`/`low`/`suggested`; Chd1 (322) has no country, years low and wood medium (already a fact). With the switches kept
  (UCn) and WV.1, T1's and Sd2's three values become facts.
- **The hint.** NC (`api.rs` `note_changed` ~359) already selects "the latest write run that wrote a text" and reads its
  stored input; WV.2 reuses that selection and compares each stored `fact: false` field with a value against the key's
  decision now. A trust switch emits no session event, so the writer status is re-read through UCj's `trustChanged()`
  (`reads.ts`), which marks the forms and research statuses changed today and gains the writer status (WV.3).
- **UC30 confirmed.** The owner's stored instruction is the shipped default (`text: None`; evidence §6: snapshot
  `writer.instruction` = `INSTRUCTION_EN`, not edited), so replacing the constants reaches him with no upgrade step; the
  version-3 step serves a stored copy equal to an earlier shipped text (any of `_V0`, `_V1`, `_V2`) and makes the offer
  for an edited one. `saved_over` already stores a text equal to the shipped one as `None` and keeps the stored versions;
  **Reset to default** (`writer_instruction_reset`, `reset_instruction`) already keeps the replaced text among the
  earlier versions, so "Use it" is that command (D25).
- **The examples are three, not four.** UCh shipped the owner's stool, bookshelf and Santos rosewood texts verbatim; the
  fourth (Børge Mogensen 6431) is shortened with "…" in the evidence and was never an example (UCh plan, D-R9). §7B.2
  keeps "the style examples of §7A.2"; UCp leaves them as they are (D29) and uses all four texts' facts in the try-out.
- **Existing guards that bind the new texts** (stay green unchanged, UCp·C5(d)): `defaults.rs`
  `cr17_c15a_the_shipped_instruction_holds_the_company_rules` (the company rules of changelog D28, sentence by sentence),
  `uch_c1d_the_shipped_instructions_hold_no_length_number`, `uch_c6d_…`, `uch_c6e_…` (plain words, never-ask, extension
  words, the quantity question; no English rule in the Swedish text). The plan's texts were checked against all four
  (planner script over the plan and `defaults.rs`, `/tmp/ucp_check/check.py`).
- **"Perfect" was already half-banned** (`perfect for`, `perfekt för` phrases): adding the words beside the phrases would
  give `w2_c6b_banned_phrases_in_both_languages_and_word_forms` two hits for one sentence, so the words replace the two
  phrases (WV.7).
- **Open owner card UCh-1 (2026-12-16) touches this milestone and is not re-raised:** example C's ", adding 52 cm" and
  ", bringing out the … grain" trip the post-check's `, <-ing>` pattern (WC5.5); the new voice invites such sentences,
  which cost one rewrite each. UCp builds the same whichever way the owner answers (the examples and the pattern list are
  unchanged here).

## 6. Contracts (stand in for the mechanism inventory; plans implement them verbatim)

### TS — Trust switches stay (08A §7B.7; UC25) — UCn
1. Every save of the research block from Settings › Research — Save, a trust switch, add/remove/reorder a site, Reset —
   writes its answer into the kept `qk.settings()` answer (`researchSaved`). Leaving Settings and opening it again
   shows the saved block with **no** settings read (the kept answer is current).
2. A trust switch keeps UCj's behaviour (D-R15: it saves the section as shown, at once). Saves are serialised: a save
   starts after the previous one answered and is built from the section's state then, so no save sends a block older
   than the last answer.
3. A refused save: the switch shows its previous state, the refusal's text shows in `data-trust-error` beside the trust
   list, the kept answer is unchanged. Other refusals (Save button, sites) keep their lines.
4. One `settings.saved` line per settings save (§4.1), for every block (research, phone, storage, export, the form's
   Save), saved or refused.

### EX — Export with setup runs (08A §10A; UC26) — UCn
1. Selection unchanged (a date range includes setup runs started in it; an item selection never does: their item id 0
   is never chosen).
2. Folder per run: §4.1. `run.json` etc. unchanged in content. One such run never fails the export.
3. `research_export` off the async runtime; the window shows a folder-picker failure's text and stays usable.

### SL — Second look (08D §30.1; UC21) — UCk
1. `cut_with_second_look`: first look = `cutout.cut(photo, hint)`. On `Ok` → `Looked { look: Whole }`.
2. A second look runs only when the first look's error is `NothingInFrame { .. }` or `Cutout(NO_FOREGROUND)` **and**
   `hint.frame` is `Some(b)` with `b` not the whole photo (any edge farther than 1e-9 from 0 or 1). Any other error, or
   no framing → `NotFound { error, framed_seen: None }` with the first error (no second call).
3. The second look: `framed_box(b, w, h)` on the photo's size; the photo cropped to that box written to `scratch` (PNG,
   no resize); `cutout.cut(scratch, CutHint { frame: Some(NormBox { 0, 0, 1, 1 }), tap })` where `tap` = the first
   hint's tap mapped into the box when it lies inside `b`, else `None`. The same `choose` rule decides (inside the
   framing, nearest its centre; a valid tap wins).
4. Found and the mask is the crop's size → `Looked { cut: Cut { mask: mask.placed(box, w, h), by, seen }, look: Framed
   }`. Found with a mask of another size, or nothing → `NotFound { error: <first error>, framed_seen: Some(m) }` (`m` =
   the second look's `seen`, 0 for a wrong-size mask or `NO_FOREGROUND`).
5. The run (`Runner::cutout`) calls it with a scratch path from `svc.files.temp_path()` (removed after); outputs and step
   words per §4.2; `illustrator.second_look run=<id> photo=<id> outcome=found|nothing seen=<n>` once per second look
   (`psm::illustrator`). No paid call is added; a first-look success is byte-for-byte today's unit (plus `look`).

### VW — Views never wait (08D §30.2; UC22) — UCl
1. Per view V of the session's effective guide, with P = `view_sources[V]` (UCm: the chosen shot first):
   | V | P | Card (no open run of P) | Scan does |
   |---|---|---|---|
   | has a row | any | the row's state (unchanged; FP, DI5.6) | unchanged |
   | no row | none | `waiting` | nothing |
   | no row | not ready (`images::source` none) | `preparing` | nothing |
   | no row | ready, a styled drawing of P in the session (`latest_styled_drawing`) | `ready` until queued | candidate `place` (VW.3) |
   | no row | ready, no styled drawing, P's latest illustrate run for the item (by `queued_at`, `id`) `failed` | `failed` once written | writes V's row (VW.2) |
   | no row | ready, P never had an illustrate run for the item | `ready` until queued | candidate `draw` (today's DI5.2) |
   | no row | ready, any other history (only cancelled or finished runs, a code drawing) | `ready` | nothing (Draw draws) |
   With an open run of P: `queued` / `drawing` (QS.2, unchanged). A `removed` row stays removed.
2. The failed row: `illustrations` row for (session, V) with `item_id`, `source_photo_id = P`, `drawing_id` none, state
   `failed`, `reason` = that run's `error`, `changed_at` now, no WebP; written on any scan (auto on or off, published or
   not: it is no drawing); `illustrator.view_failed` logged; `IllustrationsChanged` emitted. Nothing retries it (LF.3);
   Redraw and Draw work on it as on any failed view.
3. Candidates queue through the quiet timer per (session, P) exactly as today (auto on, session not published — else
   PD1's `illustrator.skipped`); one run per photo: `place` when any view of P is a `place` candidate, else `draw`. A
   `place` candidate (session, V, P) is queued at most once per service life (`placed_views`), logged
   `illustrator.view_placed`. The place run's delivery writes V's row (V is among `views_of_photo(P)`), with the
   photo's drawing and V's own lines; no style call.
4. Card states (`illustrations_list_of`): VW.1's column; `ready` and `preparing` carry `source_photo_id = P`.
5. Noting: guide and set saves (LN2, unchanged); every successful template write (`announce`) notes its item type's
   sessions through `guide_saved`; photo drops already note the session (`PhotoChanged`); the first scan after start
   scans every session (unchanged), which recovers the views left waiting on 12-17.
6. A scan of a session with at least one view in VW.1's `preparing` or `ready` rows emits one `IllustrationsChanged
   {session}` (after any queue), so a card leaves `preparing` when the preview arrives.

### SC — Use another shot (08D §30.4; UC24) — UCm
1. `shot_choose(session, view, photo)`: refused (`IllustrationActionRefused`) when the view is not in the session's
   guide, or the photo is not in the session or is `deleted`. Otherwise in one transaction the choice is stored
   (replacing any), then Draw's rule queues for P: `place` when `latest_styled_drawing(session, P)`, else `draw` —
   regardless of `auto` and of publishing (a person's action). Busy (a run for (item, P) open) → the choice stays stored
   and the action answers `illustration_busy` (RT.1); the scan places V after that run (VW.1). Logged `shot_chosen`;
   `IllustrationsChanged` emitted.
2. `view_sources[V]` = the stored choice when its photo is still in the session and not `deleted`, else the container's
   photo. The choice wins over the container (re-order, retake, set photo do not change it); other views of the same
   container follow the container.
3. `shot_follow(session, view)`: drops the choice; when the container holds a photo, queues by Draw's rule for it
   (busy → `illustration_busy`, the choice still dropped); no photo → nothing queued, the card `waiting`. Logged
   `shot_followed`. Refused when the view has no choice.
4. A choice whose photo is `deleted` or no longer in the session is deleted by the next scan of the session (logged
   `shot_dropped … reason=deleted|moved`, `IllustrationsChanged`), and is ignored by `view_sources` meanwhile. The view
   then follows its container (its row goes `out_of_date` by DI5.6; FP.2 as today).
5. Card: `chosen_photo_id` = the choice in force. Words and actions: every state but `drawing` offers **Use another
   shot**; with a choice in force the card shows "Shot chosen by you" and offers **Back to shot N** (in every state but
   `drawing`). Mac only (the phone reads the view's drawing as before; nothing changes there).
6. The picker lists the session's photos `main` (session order), then `condition` (session order), then `unreviewed`
   (session order); never `deleted`; the card's `source_photo_id` marked "In use". Picking calls `shot_choose` through
   the drawings lane (RT.4 "Waiting…", RT.3 refusals), then closes.

### CP — Check and points (08D §31; UC27–UC28) — UCo (r2)
Replaces the fill clause of `master_plan_uc_illustrator.md` §6 CS.2; CS.2's position clause, its order (before the IoU)
and its outcome (`backstop`, `PLACEMENT_REASON`, no check call, no retry) stand.
1. `Mask::filled` and `Mask::box_fill` as §4.6.
2. `placement_differs(drawing, photo_crop)`: `d = drawing.filled()`, `p = photo_crop.filled()`; either empty → `None`.
   Position: `Mask::stats` offsets of `d` and `p` (the same boxes as unfilled), either axis differing by more than
   `POSITION_MAX` → `Some(Position)`. Fill: `a = p`'s bbox width ÷ height; `fd = d.box_fill(a)`, `fp = p.box_fill(a)`;
   `max(fd / fp, fp / fd) > FILL_RATIO_MAX` → `Some(Fill)`. Else `None`.
3. The IoU backstop compares the drawing's silhouette with `mask.filled()` (the whole cut-out mask); `IOU_MIN`, the
   order (after CP.2) and its outcome (`backstop`, `BACKSTOP_REASON`) unchanged.
4. Nothing re-checks or redraws an existing drawing: a stored `backstop` stays as it is (state, reason, drawing) until
   that view's next check — a Redraw, a Send back, or any new run's check unit — which applies CP.2–CP.3.
5. Card (window): a `needs_check` card with a non-empty `unplaced` says its reason and the missing lines (§4.6 words),
   offers Place points (the dark button, D18) beside Approve/Unapprove, and keeps every other action; Place points opens
   the existing Place points view (`onPlace`); points placed there recompose the view (state stays `needs_check`, the
   check's reason stays, `unplaced` empties). Approving with lines missing is allowed (unchanged backend). The same card
   in the strip, the large view and the AI review's Drawings section (RV).
6. Publish count: at **preview only**, after `drawing_partition`, outside any store transaction,
   `drawings_lines_missing` = |sent drawings ∩ `PublishDrawings::lines_missing(session)`| (sent = the PA1 drawings this
   publish sends, approved by hand earlier or by this publish). No illustrator, or its list fails → an empty set, one
   `tracing::warn` (target `psm::publish`), the preview answers (D20). The confirmation never calls it. The window shows
   §4.6's segment and the Check button when the count is above 0.

### WV — The publisher's voice (08C §7B; 08A §7B; UC29–UC30) — UCp (r3)
1. **Facts.** `is_fact(d, trusted)` = false for `Empty` and `Dismissed`; `trusted` for `Unchecked(Some(Low))`; true for
   every other decision (WC2 otherwise unchanged). `trusted` = the field key ∈ `trust::trusted_keys(research, writer)
   .research` read from the live research slot when the input is built. The input's `decision` code is unchanged
   (`unchecked`); the post-check's facts follow the `fact` flags (`check_context`, unchanged). A trusted conflict is a fact
   too (D22).
2. **New facts.** `WriterStatus.new_facts` is true iff the latest `write` run that ended with at least one write
   `written` or `unchanged` (NC's run) exists and its stored input's `fields` hold an entry E with `E.fact == false` and
   `E.value` not null whose key K is now a fact: `is_fact(decision(row_K, feedback_K), K ∈ trusted.research)` with the
   current rows, feedback and trust. Otherwise false (never written; a run that wrote nothing; a value the texts never
   had, D23). Nothing writes by itself.
3. **The hint.** The writer block shows `NEW_FACTS · WRITE_TEXTS` (`data-writer-new-facts`) when `new_facts` and the
   latest run is not queued or writing, beside (after) the "Notes changed" line when both hold (D24); the button is the
   same request as Write texts (`writerRequest(sessionId, 'write_texts')`). `trustChanged()` marks `['writer', 'status']`
   changed with its other keys.
4. **The shipped texts.** `INSTRUCTION_EN` / `INSTRUCTION_SV` are the plan's texts, verbatim (`plans/UCp_writer_voice.md`
   §The new instruction); `INSTRUCTION_EN_V2` / `INSTRUCTION_SV_V2` are the texts they replace, byte for byte. The title
   formulas gain one detail line each (same section). The request is unchanged in shape: instruction, then
   `lengths_text`, then the switch sentences (`instructions_text`).
5. **The upgrade.** `WRITER_DEFAULTS_VERSION = 3`. `from_slot` with `defaults_version < 3`: (1) the version-1 and
   version-2 steps (WR3, WU) when below them, unchanged; (2) each language's stored text equal (trailing whitespace
   trimmed) to its `_V0`, `_V1` or `_V2` text → `None`; (3) each language whose stored text is still `Some` →
   `newer_shipped = true`; (4) `defaults_version = 3`. A slot at 3 is read as stored. The step runs in memory on every
   read until the next save stores it (as WR3, WU).
6. **The offer.** `newer_shipped` is kept by `saved_over` from the stored slot (never from the caller) and becomes false
   when the saved text of that language is `None`; `reset_instruction` (Reset to default, and the offer's **Use it**) sets
   it false and keeps the replaced text among the earlier versions (unchanged); `keep_instruction` (**Keep mine**) sets it
   false and changes nothing else; `export_value` and `import_value` clear it (as the versions). Settings › Writer shows
   `NEW_SHIPPED · USE_IT · KEEP_MINE` (`data-instruction-offer`) for the shown language while its `newer_shipped` is true;
   each button saves at once and the section shows the answer (`onReset`).
7. **Banned words.** §4.7's lists; the rule (`banned`) is unchanged: one hit per banned word or phrase found, case-
   insensitive, words on word boundaries.

## 7. Delegated choices decided once (each one sentence in a narrative's "Choices made for you")
- D1 (UCn) A trust switch still saves the Research page as shown (UCj, D-R15), now one save after the other.
- D2 (UCn) The refusal of a trust switch shows right under the switches; other refusals keep their places.
- D3 (UCn) The settings log line names only which parts were saved, never a value.
- D4 (UCn) A run whose item was deleted is exported under its item number alone.
- D5 (UCk) The second look also runs when the first look found no object at all, and never when the photo has no
  framing (the framed area would be the whole photo again).
- D6 (UCk) A tap outside the framing is not used in the second look (the framed area does not contain it).
- D7 (UCl) A view whose shot is in place but that will not be drawn by itself (automatic drawing off, a published
  session, or a photo already tried) says "Shot N is ready" and offers Draw.
- D8 (UCl) A view added to a photo whose drawing failed gets that failure at once, and is not retried by itself.
- D9 (UCl) The automatic placing run for a new view is tried once per app run.
- D10 (UCl) Every template change (not only shots, presets and order) makes the illustrator look at that item type's
  sessions; looking is free.
- D11 (UCm) Use another shot draws at once even when automatic drawing is off or the session is published (the owner
  asked for it).
- D12 (UCm) In the picker, photos keep the session's order inside each group (Main, condition, unreviewed).
- D13 (UCm) Back to shot N draws the container's photo at once by Draw's rule.
- D14 Exact sizes, spacing and the picker's grid follow the existing dialog and thumbnail styles (no new colour).
- D15 (UCo) The size and shape checks count the open spaces enclosed in the piece (between a table's top and its crossed
  legs) as part of the piece on the photo as they always did on the drawing, so a right drawing of an open piece is not
  flagged.
- D16 (UCo) A drawing of the right shape drawn smaller or larger on the AI's canvas is not flagged (the delivered drawing
  is cropped to the piece anyway); a piece of other proportions, such as half as tall, still is.
- D17 (UCo) The size check's tolerance: one piece may fill its box up to one and a half times as much as the other.
- D18 (UCo) On a flagged drawing with a missing line, Place points is the dark button; Approve stays offered.
- D19 (UCo) The publish window counts every drawing it sends with a missing line, whether you approved it earlier or the
  publish approves it, and offers Check then.
- D20 (UCo) If the illustrator cannot say which drawings miss lines, the publish window shows no such count and the
  publish goes on.
- D21 (UCo) "Not on this piece" stays on drawings that only need points.
- D22 (UCp) A research value you trust is a fact for the writer even while it is listed for review as a conflict with a
  shop value (the conflict still waits for you).
- D23 (UCp) "New facts since the texts were written" appears for a value the texts left out while it was there; a value
  typed later into an empty field does not show it (Write texts as usual).
- D24 (UCp) When both your notes changed and new facts arrived, both lines show, each with Write texts.
- D25 (UCp) The offer of the new shipped instruction has Keep mine beside Use it; Use it is Reset to default (your text
  kept among the earlier versions), Keep mine hides the line until the shipped instruction changes again.
- D26 (UCp) The writer may take the colours (such as the upholstery's) from the photo note, besides what the piece is and
  its main features; construction detail stays out.
- D27 (UCp) How much a table's leaves add may be said in the description; other measurements stay out unless they are
  what makes the piece distinctive.
- D28 (UCp) The superlatives the check bans: gorgeous, perfect, perfectly, amazing, breathtaking, spectacular,
  magnificent, superb, flawless, finest, masterpiece, "most beautiful", and in Swedish underbar, underbart, magnifik,
  perfekt, perfekta, makalös, vackraste (stunning, iconic, timeless, must-have and the rest were banned already).
- D29 (UCp) The three style examples stay exactly as shipped (your stool, bookshelf and rosewood table); your fourth text
  is shortened in the evidence, so it is used in the try-out only.

## 8. Declared re-derivations (old → new; each listed again in its plan's handoff)
UCn:
- `apps/desktop/src/features/settings/__tests__/ucj_trust_switches.test.tsx` `ucj_c3c_a_failed_save_puts_the_switch_back_
  and_says_why`: the refusal text old = the section's bottom alert; new = the `data-trust-error` alert beside the list
  (same text). Any `ucj_*` row that renders `ResearchSection` without a query client answer for `qk.settings()` keeps
  passing (the helper writes only over an existing answer).
UCk:
- `crates/testkit/tests/suite/illustrator/ic4_piece.rs` `ic4_c5c_framing_around_nothing_finds_no_piece`: old output
  `{"mask":null,"by":null,"seen":2,"error":"no object inside the framing (2 seen)"}` and step "Cut out the piece: no
  object inside the framing (2 seen)"; new output adds `"framed_seen":0` (its `FakeCutout::instances` masks are
  100 × 100, not the crop's size) and the step "Cut out the piece: no object inside the framing (2 seen), nor on the
  framed area (0 seen)"; still no style call, run `failed`, `NO_PIECE_REASON`.
- Any test comparing a whole successful cut-out unit output: gains `"look":"whole"` (the implementer lists each).
UCl:
- `apps/desktop/src/features/workspace/__tests__/id3_strip.test.tsx` `id3_c17a_waiting_card_names_its_shot_and_has_no_
  action`: old "waiting for shot 1" → new "Waiting for shot 1" (no action, unchanged).
- Rust rows where a view with no row has a **ready** photo in its container and the test expects `"waiting"`: new
  `"ready"` (or `"preparing"` when the photo has no adjusted preview) — e.g. none in `id2_commands.rs`
  `id2_c29a_two_cards_in_guide_order` (its Side container is empty: stays `waiting`). The implementer lists each found.
- Rust rows that add or replace a view after a photo was drawn and expect no new run: new = one `place` run (VW.3).
  The implementer lists each found.
UCm:
- `crates/testkit/tests/suite/p01_storage_identity.rs` `c1a_open_creates_all_domain_columns` (~963 compares the table
  set): old = no `illustration_shot_choices`; new = the table with `["session_id","view_id","photo_id","chosen_at"]`.
- Compile-only: every `impl IllustratorApi` in tests (`apps/desktop/src-tauri/src/lib.rs` `BlockingFinish` ~6830 and
  the others) gains `shot_choose`/`shot_follow` (`unimplemented!()`).
UCo (r2):
- `crates/illustrate/tests/engine/ucc_centre.rs` `ucc_c7b_a_larger_drawing_differs_in_fill`: old input (solid 300 × 400
  against solid 200 × 300, same centre, 1000 × 1000) old `Some(Fill)` → new `None` (the same solid shape; only the canvas
  share differed). Re-derived input to keep its intent ("a drawing whose fill differs is flagged"): photo = the drawing's
  block (350, 300, 300 × 400) with an opening x 400–599, y 400–699 open at its bottom edge → `Some(Fill)` (UCo·C2(b)).
  The old input becomes UCo·C2(c) (`None`). `ucc_c7a` (`Some(Position)`) and `ucc_c7c` (`None`) unchanged.
- `crates/research/tests/engine/ucc_accuracy.rs` `ucc_c12a_a_shifted_drawing_is_stopped_by_the_backstop`: old answer
  (the recorded crop shifted right 15 %, clipped at the canvas edge, which reached `fill`) → under CP it may pass both
  backstops (a clipped piece keeps its box fill). Re-derived answer: the crop's content scaled to 70 % on each axis on a
  white canvas of the crop's size, its left top at (0.27·W, 0.15·H) (12 % of the canvas right of centre, unclipped) →
  the backstop by `position`; assertions unchanged (one style call, `Backstop`, `PLACEMENT_REASON`, view `needs_check`).
- Must stay green unchanged: `id2_runs.rs` `id2_c17a_backstop_skips_the_check` (its turned mask is a `clear_white`
  silhouette, already filled), `ucc_c12b`, `place.rs` `view_outcome_precedence`, `id4_publish_line.test.tsx`,
  `cr42_publish_approves.rs`, every window test with a `needs_check` card (their fixtures have `unplaced: []`).
- Compile-only: every Rust literal of `PublishPreviewItem` gains `drawings_lines_missing: 0`.
- Any other test whose answer the old fill rule flagged and CP passes (old `backstop` → new check call), or the reverse:
  the implementer lists each with old and new outcome.

UCp (r3):
- `crates/research/src/writer/config.rs` tests: `cr17_c14a_missing_in_text_is_a_note_by_default`
  (`WRITER_DEFAULTS_VERSION == 2` → `== 3`); `cr17_c14b_an_unchanged_stored_copy_follows_the_new_defaults`,
  `uch_c3a_the_pre_a29_lengths_are_upgraded_once` (`read.defaults_version == 2` → `== 3`; every other assertion
  unchanged); `uch_c3e_a_slot_at_2_is_read_as_stored` (lengths 60/120/45 still kept; `defaults_version` 2 → 3: a slot at
  2 now takes the version-3 step, which leaves lengths alone); `w2_c1a_the_defaults_are_the_master_plans_list`
  (`"defaults_version": 2` → `3`).
- `crates/research/src/writer/postcheck.rs` `uch_c5c_the_lists_hold_44_words_and_22_phrases`: 44 / 22 → 62 / 21 (rename
  allowed: `…_62_words_and_21_phrases`). `w2_c6b_banned_phrases_in_both_languages_and_word_forms` stays green unchanged
  (one `banned` hit per sentence; the detail now names "perfect" / "perfekt").
- Compile-only (TypeScript): every window test fixture that builds a `WriterStatus` (`w5_carried.test.tsx`,
  `cr3_mentions_ui.test.tsx`, `cr29_details_kept.test.tsx`, `a24_writer_visibility.test.tsx`, `w3_writer_panel.test.tsx`
  and any other the typecheck names) gains `new_facts: false`; every `WriterInstruction` fixture gains `newer_shipped:
  false` where the type requires it.
- Must stay green unchanged: `defaults.rs` `cr17_c15a_…`, `uch_c1a_…`–`uch_c1d_…`, `uch_c6a_…`–`uch_c6e_…`;
  `postcheck.rs` `uch_c6c_every_shipped_example_passes_its_own_post_check` (example C's one pattern hit);
  `uch_writer.rs` `uch_c2a_…`–`uch_c2c_…` (`uch_c2b`/`c2c` store version 2: upgraded on read, same outcome);
  `w2_writer_writes.rs` (the request starts with `INSTRUCTION_EN`); `uch_writer_note.rs` (NC unchanged by the shared
  helper); `w4_writer_settings.test.tsx`; `w4_c3a_reset_returns_to_the_shipped_instruction_keeping_the_saved_text`.
- Any other test whose writer input holds an unchecked low value of a key it also trusts, or that compares a whole
  stored writer slot: the implementer lists each with old and new outcome.

## 9. Contract resolution (corrections row → milestone · unit · contract)
| Row | Book | Milestone · unit | Contract |
|---|---|---|---|
| UC25 | 08A §7B.7 | UCn · U1 | TS.1–TS.4 |
| UC26 | 08A §10A | UCn · U2 | EX.1–EX.3 |
| UC21 | 08D §30.1 | UCk · U1 | SL.1–SL.5 |
| UC22 | 08D §30.2 | UCl · U1 (scan, noting), U2 (card states, event) | VW.1–VW.6 |
| UC23 | 08D §30.3 | UCl · U2 | VW.1 (`preparing`, `waiting`), VW.4, VW.6, §4.3 words |
| UC24 | 08D §30.4 (and §30.3 "a waiting card offers Use another shot") | UCm · U1 (backend), U2 (screens) | SC.1–SC.6 |
| UC27 | 08D §31.1 (amends §25, §29, DI3.7) | UCo · U2 | CP.5–CP.6 |
| UC28 | 08D §31.2 (amends §28.4) | UCo · U1 | CP.1–CP.4 |
| UC29 | 08C §7B.1 (on WC2, §7A.4's hint); 08A §7B | UCp · U1 | WV.1–WV.3 |
| UC30 | 08C §7B.2–4 (on §7A.2–3, §8, A29) | UCp · U2 (C5–C9); §7B.4's check of the owner's texts: the plan's Manual try-out (prose cannot be asserted) | WV.4–WV.7 |
Every row of the corrections list is served; nothing outside it is planned.

## 10. Sequencing
`UCn_settings_and_export` (depends on none) → `UCk_cutout_second_look` → `UCl_views_never_wait` (projection round 0
before its implementer) → `UCm_use_another_shot`. UCm depends on UCl's `view_sources` seam and card states; UCl's
`failed`/`place` decisions run on UCk's second look (a 12-17 failure retried by Redraw now succeeds). `bindings.ts` is
regenerated by every milestone that changes a DTO or command (UCl: none new — state strings only; UCm: yes).
r2: `UCm_use_another_shot` → `UCo_check_and_points` (no projection). UCo changes the `needs_check` branch of the card
functions UCl and UCm extend (`DimensionCard.tsx`, `drawingWords.ts`) and regenerates `bindings.ts` (a preview field);
its U1 touches only the engine and research crates and could run beside UCm, but the lane stays strictly sequential.
r3: `UCo_check_and_points` → `UCp_writer_voice` (no projection). UCp touches only the writer (research crate's `writer/`,
the writer commands and screens) and `reads.ts` `trustChanged`; it needs UCn's kept trust switches (APPROVED on the lane
branch) for its try-out, not for its tests. It regenerates `bindings.ts` (a status field, an instruction field, a
command); it could run beside UCk–UCo, but the lane stays strictly sequential.

## 11. Environment (verified 2026-12-17 in this worktree)
| What | Command (repo root unless stated) | State |
|---|---|---|
| Build dir | `.cargo/config.toml` `target-dir = "apps/desktop/src-tauri/target"` | **absent**: the first cargo command builds cold (tens of minutes; budget it once in UCn) |
| Frontend deps | `apps/desktop/node_modules` | present (341 entries) |
| Research engine one stem | `cargo test -p psm-research --test engine <stem>::` | — |
| Engine crate | `cargo test -p psm-illustrate --test engine <stem>::` · `cargo test -p psm-illustrate --lib <module>::` | — |
| App suite one stem | `cargo test -p psm-testkit --test suite <stem>::` (illustrator: `illustrator::<stem>::`) | — |
| Research tool | `cargo test -p psm-research-tool --test tool <stem>::` | — |
| Desktop tests | `cargo test -p psm-desktop <name>` | — |
| Bindings | `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` | regenerates `apps/desktop/src/services/bindings.ts` |
| Window tests | `cd apps/desktop && npx vitest run <paths>` | — |
| Dev app | `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-tape-dev npm run tauri -- dev` | `~/psm-tape-dev` exists (illustrated sessions) |
**Closing gate** (once per milestone, one command after the other): `cd apps/desktop && npm run build` · `cargo test
--workspace --no-fail-fast` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`. One cargo command at a time, never in the background, never piped
into `head` (flow §4A). If reality disagrees, the session updates this table.
**External shapes (charter rule 17):** UCk's only dependency-owned shape is Apple Vision's mask size; it is grounded in
the installed code (`crates/illustrate/src/vision.rs` ~70–100: `generateScaledMaskForImageForInstances…` returns a
buffer of the input image's size, read into a `GrayImage` of that size; `refine` keeps `rgb`'s size), and `FakeCutout::
by_size` fakes exactly that (masks at the input's size). The window's `pickFolder` failure is a rejected promise from
`@tauri-apps/plugin-dialog` `open` (`services/settings.ts` ~37), faked as a rejection.

## 12. Tracker
| Milestone | State | Date | Actor | Note |
|---|---|---|---|---|
| `UCn_settings_and_export` | NOT_STARTED | — | — | — |
| `UCk_cutout_second_look` | NOT_STARTED | — | — | — |
| `UCl_views_never_wait` | NOT_STARTED | — | — | — |
| `UCm_use_another_shot` | NOT_STARTED | — | — | — |
| `UCo_check_and_points` | NOT_STARTED | — | — | r2 (UC27–UC28) |
| `UCp_writer_voice` | NOT_STARTED | — | — | r3 (UC29–UC30) |
The authoritative row is each plan file's Tracker line (sessions change only that line).

## 13. Log
- 2026-12-17 v1 (planner, Claude Opus 5.5): written from `prompts/reviewer/uc_1217_plan_r1.md`.
- 2026-12-17 r2 (planner, Claude Opus 5.5): UC27–UC28 (08D §31, E46) as `UCo_check_and_points`, from
  `prompts/reviewer/uc_1217_plan_r2.md`: §4.6, §5A, §6 CP, §7 D15–D21, §8 UCo, §9, §10, §12; header, §2, §3 lines.
  UCk–UCm plans unchanged.
- 2026-12-17 r3 (planner, Claude Opus 5.5): UC29–UC30 (08C §7B, 08A §7B, E47) as `UCp_writer_voice`, from
  `prompts/reviewer/uc_1217_plan_r3.md`: §4.7, §5B, §6 WV, §7 D22–D29, §8 UCp, §9, §10, §12; header, §2, §3 lines. The
  new shipped instruction's text lives in `plans/UCp_writer_voice.md` §The new instruction. UCn–UCo plans unchanged.
- v2 (2026-12-17, coordinator): UCl projection r0 P1–P14 folded into `plans/UCl_views_never_wait.md` §Amendments v2; §4.3 `TemplateRef::Shot`.
