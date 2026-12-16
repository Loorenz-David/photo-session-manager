# Usage corrections 2026-12-16, lane R — master plan (v1, 2026-12-16)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, environment §7),
`master_plan_tape.md` (the measuring track's names §4, environment §7, process §3), `master_plan_writer.md` (the writer's
names and WC contracts), `master_plan_research.md` (§5 seams, §6 registry) and `master_plan_corrections.md` (§3
Perimeter rule, §5 IA/QC instant and kept-data rules). It wins over them on a name listed here. Process:
`docs/process/flow.md` §10 (milestones of units) with the deltas of §3. Planner: Claude Opus 5.5 (`pipeline-planner`),
planning prompt in the orchestrator's task message (2026-12-16). Branch `feature/uc-review`, worktree
`~/Desktop/Developer/Photo-Session-Manager-uc-review`, from `origin/main` at `bbd5adc9` (the commit that adds the book
amendments E39–E43 and `corrections_2026-12-16.md`). Running log: `docs/implementation/STATUS_uc_review.md`.

## 1. Goal
Build lane R of `docs/implementation/corrections_2026-12-16.md`: rows UC18–UC19 (measuring opens on Dimensions when the
set fields are filled; the item's own drawing per view, refreshed within a run; run ids that never repeat), UC20 (the
tape attends while a measuring run is open; the Mac stays awake), UC15–UC17 (the writer: lengths from one source, plain
buyer words, never-ask rules, the owner's "Notes for the publisher"), UC12–UC13 (trusted research fields and writer
texts: one "waits for review" predicate, the per-field record, publishing at any confidence) and their screens. The
semantics live in the book (`10I` §Corrections after a work day 11–16; `08C` §7A; `08A` §7B; `08B` MC-A10 as amended;
changelog E41–E43); plans implement them **verbatim and cite them**; this file only names things and orders the work.
**Where the book and this file differ, the book wins and this file is amended** (charter fold-back rule).

**Not in this lane:** lane I's rows UC1–UC11, UC14 (illustrator; `feature/uc-illustrator`). In particular the framing of
drawings (08D §28.5, UC11) is lane I's: `10I` §12's "framed drawings are served framed" is **structurally held** here and
becomes true when lane I's UCe serves framed drawing layers through `IllustratorApi::points_get` (the read this lane uses,
§4.1); lane I's plan owns that row.

## 2. Sources of truth
| Content | Where |
|---|---|
| What lane R must do (rows, book sections, where it lands) | `docs/implementation/corrections_2026-12-16.md` §Lane R and §Shared files between lanes |
| Measuring: the corrections 11–16 and the contracts they amend (MC-MT5, MC-MT6, MC-MT12, MC-MT13, D46) | book `10I_measuring_tape.md` |
| Writer: plain words, never-ask rules, the notes field, trusted texts | book `08C_publication_writer.md` §7A (and §7, §8, §9 it amends) |
| Trust: the switch, the record, the predicate, the exception for conflicts | book `08A_research_agent.md` §7B; `08B_research_contracts.md` MC-A10 (amended paragraph), MC-A1 (conflict) |
| Why (owner words, numbers) | changelog `16_changelog.md` E41, E42, E43; evidence `docs/intention/evidence/usage_2026-12-15.md` (numbers and code lines verified by this planner against `bbd5adc9`, §5 below) |
| The precedent of approving at the publish confirmation | book `08D` §25 (E25) |
| Tape device facts | `docs/intention/evidence/reekon_t1m.md` (S1–S33, probes P1–P9) |
| Names (types, fields, commands, events, settings keys, texts, test stems) | §4 of this file |
| Phase-local tasks, criteria, Review log | `plans/UCf_measuring_opens_and_drawings.md`, `plans/UCg_tape_attends.md`, `plans/UCh_writer_plain_words.md`, `plans/UCi_trusted_fields.md`, `plans/UCj_trusted_fields_screens.md` |
| Run order | `docs/implementation/phases_uc_review.txt` |
| Owner narratives (drafts; the reviewer rewrites each at approval) | `docs/implementation/narratives/UC{f,g,h,i,j}_*.md` |

Fold-back rule: a semantic change amends the book (the orchestrator, with the owner); a name or contract change amends
this file; a phase plan is never patched into divergence.

## 3. Process deltas (flow §10 applies; these add to it)
- **Milestones of units** (flow §10): each milestone is one runner phase; its plan holds units of at most 8 criteria; one
  implementer session works the units in order with a `CHECKPOINT (not approved):` commit after each unit; one review,
  one fix budget (flow §5), one narrative per milestone. **Strictly sequential**: each milestone's `depends_on` names the
  one before; the gate is the **Tracker** line of that plan file. Recorded reason for milestones above 8 criteria
  (charter): the owner asked for milestones; a phase cycle per unit costs more than the work.
- **Implementers** (flow log v1.9): `implementer: opus` on `UCj_trusted_fields_screens` (mostly screens). UCf, UCg, UCh,
  UCi carry no implementer line (runner default). UCf and UCh contain a small screen unit beside their backend; they
  stay on the default because the backend is the bulk and the risk. Never `implementer: fable`.
- **Difficulty** `high`: `UCg_tape_attends` (the BLE adapter's policy, timeouts and the system's Bluetooth). Others
  `normal`.
- **Projection** only on `UCg_tape_attends` (`projection: yes`): its criteria rest on btleplug 0.13.5 shapes
  (`retrieve_peripherals`, `clear_peripherals`, `adapter_state`, §7.3) — charter rule 17's class.
- **No Bluetooth in any session.** No test, probe or command of an implementer, fix or review session starts a Bluetooth
  scan or creates a btleplug `Manager` (`master_plan_tape.md` §3). The suite binds `FakeTape` and `ScriptedLink`. The
  hardware check (`10I` §16) is the owner's Manual try-out of UCg, never a criterion.
- **No live services.** No test calls OpenAI, SerpApi, Shopify or Manager; the research and writer rows use the research
  crate's fakes and the fake shop.
- **Tests** (flow §4, §4A, §10). One behaviour test per criterion row at its boundary. Row ids `UC<x>·C<k>(<row>)`
  (`x` ∈ f, g, h, i, j), numbered once per milestone across its units; tests named after their row (`ucf_c2a_<slug>`).
  Unit tests only for each plan's **Core mechanisms**. UI rows: vitest + Testing Library with services mocked
  (`vi.mock('@/services/<module>')`; the phone: `vi.mock('../api')`). Reviewer notes:
  `docs/implementation/backlog_uc_review/<id>.md` (new folder, created by the first reviewer that writes one).
- **Read guard.** Every new export of `apps/desktop/src/services/*.ts` goes into exactly one class of
  `apps/desktop/src/lib/query/readGuard.ts` `CLASSES` in the same unit (§4 names the class); `cr30_read_guard.test.ts`
  stays green unchanged.
- **Fast data and instant actions** (guide `03_rules_and_principles.md` §"Fast data, one understanding", §"Instant
  actions, one standard"; guide `05_working.md` §"How to make an action instant"). Window and phone state come from the
  kept views (`apps/desktop/src/lib/query/keys.ts`, `reads.ts`, `bridge.ts`; the phone's `phone/query.ts` and socket
  messages), never a per-component copy of server state. A new change message that updates a key is a new row of the
  `bridge.ts` table comment.
- **Perimeter** (`master_plan_corrections.md` §3 Perimeter rule): a unit's Files list is the expected perimeter;
  compiler-required construction edits (a new struct field in literals, a new enum variant in exhaustive matches, a new
  trait method in every implementation) and the declared re-derivations of §8 are allowed and listed under
  **Deviations** in the handoff.
- **Shared registries are append-only** (merging with lane I, which runs at the same time): the `AppEvent` enum, the
  `Error` enum, `collect_commands!`, `TauriEvents`, `crates/testkit/tests/suite/main.rs`, `readGuard.ts`, `keys.ts`,
  `reads.ts`, `bridge.ts`, `ALWAYS_PRESENT`, the banned-word lists — new entries at the end of the list.
- **Shared files with lane I** (`corrections_2026-12-16.md` §Shared files): `features/form/FormDialog.tsx` and
  `features/form/AiReviewTab.tsx` — lane R changes only **which suggestions are listed and counted** (UCj) and adds the
  writer hint (UCh, in `WriterBlock.tsx`, not in `AiReviewTab.tsx`); it adds no section at the end of the AI review tab
  and does not touch the tab's badge markup beyond its count input. `docs/guide/04_change_impact.md` and the changelog:
  append-only. `apps/desktop/src/services/bindings.ts`: regenerated, never hand-merged. **Lane R merges to main first**;
  lane I merges main in before its last milestone.
- **Guide** (flow §7A): each milestone updates `docs/guide/` (01 product rows, 02 architecture, 04 change impact; 03 when
  a rule changes) for what it changes, named in its plan's **Guide files**.
- **Narrative drafts** were written by planning in `docs/implementation/narratives/<id>.md`; the reviewer rewrites each at
  approval from the implemented result (flow §7). Manual try-outs are in plain steps (product words).
- **Closing gate**: every milestone of this lane changes Rust except UCj; Rust milestones run §7.2 once at the end; UCj
  runs `cd apps/desktop && npm run build` · `npm run typecheck` · `npm test` (and §7.2 in full if it must change a Rust
  file, a declared deviation).

## 4. Names (registry; exact)
"new" marks a name this lane creates; everything else exists at `bbd5adc9`.

### 4.1 UCf — measuring opens on Dimensions; the item's drawing; drawings refresh; run ids
- `psm_core::mechanisms::measuring::property_filled(value: Option<&psm_core::domain::attribute::Value>) -> bool` (new,
  pure; contract **PF** §5).
- `psm_core::services::measuring::MeasureCtx` field `has_properties` → renamed **`needs_properties: &'a dyn Fn(i64) ->
  bool`** (true = open on Properties); its closure in `crates/integrations/src/measuring/mod.rs` `with_ctx` calls
  `crates/integrations/src/measuring/properties.rs` **`needs_properties(h: &AppHandles, session_id: i64) -> bool`** (new).
- `psm_core::domain::measuring::RunView` field **`drawings_rev: u64`** (new, `#[serde(default)]`), appended after
  `rule_id`; the Tauri DTO `MeasuringRunDto` (`apps/desktop/src-tauri/src/commands/measuring.rs`) field
  **`drawings_rev: number`** (new, appended).
- `MeasuringService::drawings_changed(&mut self, ctx: &MeasureCtx<'_>, session_id: Option<i64>) -> Result<MeasuringSnapshot>`
  (new): `Some(s)` bumps the open run's `drawings_rev` by 1 when the run's session is `s`; `None` bumps it whatever the
  session (a guide or example change); no run → nothing, no snapshot.
- `MeasuringService::new(seed_ms)`: the first run id is **`max(1, seed_ms) × 1000`** (as `rev`, MC-MT11), +1 per run
  (`10I` §13 "seeded from the clock, like rev").
- `psm_core::events::AppEvent::GuideSaved { item_type: String }` (new, appended at the end of the enum), emitted by
  `ResearchService::illustrator_guide_saved` (`crates/research/src/illustrator/trigger.rs`) every time the guide of an
  item type is saved (it is called by `IllustratorApi::guide_saved` from every Settings › Dimensions/Views write:
  `commands/dimension_guide.rs` `guide_save`, `commands/view_setup.rs` `view_draft_confirm`, `view_line_move`). Not
  forwarded to the window or the phone (the `apps/desktop/src-tauri/src/lib.rs` event match gains an arm that sends
  nothing).
- The runtime's `Observer` (`crates/integrations/src/measuring/mod.rs`) also queues `IllustrationsChanged { session_id }`
  (→ `drawings_changed(Some(session_id))`), `GuideExampleChanged { .. }` and `GuideSaved { .. }` (→
  `drawings_changed(None)`).
- `AppHandles::measuring_drawings(session_id)` (`crates/integrations/src/lib.rs`) per view: the session's illustration of
  that view (found through `IllustratorApi::list(session_id)` cards with `illustration_id` and a `state` other than
  `removed`, `failed`) read with `IllustratorApi::points_get(id)` (the drawing layer without lines, `PlaceView`); when
  `points_get` refuses (no delivered drawing yet) or the card is removed/failed or absent: the view's example as today.
  Contract **ID** §5. `MeasuringDrawingFile { path, sha, width, height }` keeps its shape: for an item drawing `path` =
  `PlaceView::drawing_path`, `sha` = that file's stem (the content SHA-256, `actions.rs` `render_to_file`), `width`,
  `height` = `PlaceView`'s.
- Phone `GET /api/phone/v1/measuring/view_drawing?run_id&view_id&sha` (`crates/integrations/src/phone/measuring.rs`
  `view_drawing`) answers the file of the view whose current drawing in `measuring_drawings` has that `sha` (example or
  item drawing); any other sha → 404 `not_found`.
- Window key `qk.measuringDrawings(runId, ruleId, drawingsRev)` (`apps/desktop/src/lib/query/keys.ts`, gains the third
  part) and `reads.measuringDrawings(runId, ruleId, drawingsRev)`; phone `pk.measuringDrawings(runId, ruleId,
  drawingsRev)` and `useMeasuringDrawings(token, runId, ruleId, drawingsRev)` (`apps/desktop/src/phone/query.ts`).
- Test stems: `crates/testkit/tests/suite/tape/ucf_opens.rs`, `tape/ucf_drawings.rs` (new); UI:
  `apps/desktop/src/features/measuring/__tests__/ucf_drawings_rev.test.tsx`,
  `apps/desktop/src/phone/__tests__/ucf_drawings_rev.test.tsx` (new). Log line: `measuring.drawings_changed run=<id>
  rev=<n>`.

### 4.2 UCg — the tape attends; the Mac stays awake
- `psm_core::domain::tape::TapeStatus::Searching` (new variant, wire `"searching"`, appended after `NeedsAction`);
  `psm_core::mechanisms::tape::status_text(Searching)` = **"Searching — press the tape's button"**; Health is not set for
  it (only `needs_action`). Tauri `TapeStatusDto::Searching` (appended).
- `psm_core::ports::tape::TapePort::attend(&self, on: bool)` (new method): `ReekonTape` implements contract **AT** (§5);
  `DevTape` and `NoTape`: nothing; `psm_testkit::fake_tape::FakeTape` records **`TapeCall::Attend(bool)`** (new variant).
- `crates/integrations/src/measuring/reconnect.rs`: `ReconnectPolicy::set_attending(&mut self, on: bool, now: Instant)`
  (new), `PolicyAction::Retrieve` (new), `Phase::Attend` (new, private), constants **`ATTEND_RETRY_MS: [u64; 4] = [1_000,
  2_000, 4_000, 8_000]`** and **`ATTEND_RETRY_EVERY_MS: u64 = 8_000`** (new). Existing constants unchanged.
- `crates/integrations/src/measuring/reekon/link.rs` `BleLink` gains (new): `async fn retrieve_connected(&mut self,
  services: Vec<Uuid>) -> Result<Vec<PeerId>, LinkError>`, `async fn power(&mut self) -> Result<LinkState, LinkError>`,
  `async fn forget(&mut self) -> Result<(), LinkError>`; `BtleplugLink` implements them with btleplug's
  `Central::retrieve_peripherals(RetrievePeripheralsOptions { identifiers: None, services: Some(services) })`,
  `Central::adapter_state()` and `Central::clear_peripherals()` (§7.3). The retrieve uses `[uuids::SYNC]`.
- `crates/integrations/src/measuring/reekon/adapter.rs`: **`STEP_TIMEOUT_MS: u64 = 10_000`** (new): every link call of
  the connect sequence and every `disconnect` is bounded by it (`tokio::time::timeout`; elapsed → `LinkError::TimedOut`);
  test seam `ReekonTape::set_step_timeout_ms(&self, ms: u64)` (new).
- `crates/testkit/src/fake_ble.rs` `Script` gains (new): `retrieved: Vec<String>` (peers `retrieve_connected` answers),
  `power: Option<LinkState>` (what `power()` answers; `None` = `PoweredOn`), `hang: Option<String>` (a call whose
  recorded text starts with it never completes). Recorded call texts (new): `retrieve:<uuids>`, `power`, `forget`.
- `MeasuringRuntime` (`crates/integrations/src/measuring/mod.rs`): `set_sleep_inhibitor(&self, Arc<dyn SleepInhibitor>)`
  (new test seam, as `CameraRuntime::set_sleep_inhibitor`); `manual(…)` binds an inhibitor that holds nothing, `start(…)`
  binds `psm_infra::sleep::IokitSleepInhibitor`; hold reason text **"Measuring with the tape"**. Contract **AW** §5.
- `psm_testkit::tape::TestTape` field **`sleep: Arc<psm_testkit::fake_sleep::FakeSleepInhibitor>`** (new), bound by
  `TestTape::start` / `start_following`.
- CSS: the muted dot selectors in `apps/desktop/src/features/measuring/measuring.css` (`.mt-menu-dot`) and
  `apps/desktop/src/phone/components/measuring/measuring.css` (`.pm-dot`) gain `[data-status='searching']`.
- Log lines: `tape.attend on=<bool>`, `tape.retrieve found=<n>`, `tape.step_timeout step=<name>`, `measuring.sleep
  hold|release`.
- Test stems: unit tests in `reconnect.rs` (`ucg_c1*`) and `crates/core/src/mechanisms/tape.rs` (`ucg_c2*`);
  `crates/testkit/tests/suite/tape/ucg_attend.rs`, `tape/ucg_runtime.rs` (new); UI
  `apps/desktop/src/features/measuring/__tests__/ucg_searching.test.tsx`,
  `apps/desktop/src/phone/__tests__/ucg_searching.test.tsx` (new).

### 4.3 UCh — writer: lengths, plain words, never-ask rules, notes for the publisher
- `crates/research/src/writer/defaults.rs`: **`lengths_text(lengths: &Lengths, language: &str) -> String`** (new, pure;
  contract **WL** §5); `INSTRUCTION_EN` / `INSTRUCTION_SV` rewritten (no length numbers, plain-buyer rules, the owner's
  defaults, the notes paragraph); the texts shipped at `bbd5adc9` frozen as **`INSTRUCTION_EN_V1`** /
  **`INSTRUCTION_SV_V1`** (new); `EXAMPLES_EN` replaced by the owner's three shop texts, `EXAMPLES_SV` by their Swedish
  versions (D-R9).
- `crates/research/src/writer/config.rs`: **`WRITER_DEFAULTS_VERSION = 2`**; `WriterSettings::from_slot` upgrades a slot
  below 2 once (contract **WU** §5).
- `crates/research/src/writer/run.rs` `instructions_text`: the instruction, then **`lengths_text(&settings.lengths,
  language)`**, then the switch sentences as today.
- `crates/research/src/writer/postcheck.rs`: `BANNED_WORDS` gains (appended) `comprises`, `incorporating`, `provides`,
  `allowing`, `retains`, `longitudinal`, `transverse`, `fastener`, `fasteners`, `stretcher`, `stretchers` (11 → 44
  entries); `BANNED_PHRASES` gains `consistent with`, `traces of use`, `following the work`, `as part of the restoration`
  (4 → 22 entries). The `length` rule: a `description` below `description_min_words` is **not** a hit (D-R7); every other
  bound unchanged.
- `crates/research/src/writer/safeguard.rs` `FilterInput` gains (new) **`measurement_keys: &'a [String]`** (the field
  keys of the item type's Dimension guide dimensions, `DimensionGuideService::get(item_type)`) and
  **`condition_keys: &'a [String]`** (the layout keys of the Condition step); `filter` gains rules **N1–N4** (contract
  **NA** §5).
- `psm_core::services::attributes::LOCAL_WRITER_NOTE: &str = "local.writer_note"` (new); built-in definition label
  **"Notes for the publisher"**, core type `Textarea`, group `Details`, writable; `ALWAYS_PRESENT` gains
  `(AttributeGroup::Details, LOCAL_WRITER_NOTE)` appended (3 → 4 entries).
- `crates/research/src/rules/write_table.rs` `never_written`: also `LOCAL_WRITER_NOTE`.
- Writer input (`crates/research/src/writer/input.rs` `InputParts`, `assemble`): **`owner_note: Option<String>`** (new
  part) → input key **`"owner_note"`** (present only when the trimmed note is non-empty); `local.writer_note` is never in
  `fields` (`visible_keys` leaves it out, as it leaves out the writer's own texts). `check_context` (`run.rs`) adds the
  note's text to `CheckContext::facts`.
- `psm_research::writer::api::WriterStatus` field **`note_changed: bool`** (new; contract **NC** §5); the Tauri writer
  status DTO gains `note_changed: boolean`.
- Window texts (new file) `apps/desktop/src/features/form/writerWords.ts`: `NOTE_CHANGED = 'Notes changed since the texts
  were written'`, `WRITE_TEXTS = 'Write texts'`.
- Test stems: unit tests in `writer/defaults.rs`, `writer/config.rs`, `writer/postcheck.rs`, `writer/safeguard.rs`
  (`uch_c*`); `crates/research/tests/engine/uch_writer.rs` (new); `crates/testkit/tests/suite/research/uch_writer_note.rs`
  (new); UI `apps/desktop/src/features/form/__tests__/uch_note_hint.test.tsx` (new).

### 4.4 UCi — trusted fields, backend
- `psm_core::mechanisms::review` (new module, `crates/core/src/mechanisms/review.rs`): **`TrustedKeys { research:
  BTreeSet<String>, writer: BTreeSet<String> }`** (`Default` = both empty), **`is_trusted(row: &Value, trusted:
  &TrustedKeys) -> bool`**, **`waits_for_review(row: &Value, definition: Option<&Definition>, trusted: &TrustedKeys) ->
  bool`** — contract **WR** §5 (the one predicate).
- `psm_core::ports::trust::TrustSource` (new port, `crates/core/src/ports/trust.rs`): `fn trusted(&self) -> TrustedKeys`.
- `psm_core::mechanisms::publish_partition::partition(values, definitions, layout, trusted: &TrustedKeys)` (gains the
  fourth argument).
- `PublishService::set_trust(&self, Arc<dyn TrustSource>)` (new, `OnceLock` as `set_drawings`; unset = nothing trusted);
  wired in `crates/integrations/src/lib.rs` beside `set_drawings` with **`SettingsTrust { paths }`** (new, in
  `crates/integrations/src/lib.rs` or a new `crates/integrations/src/trust.rs`) reading `settings.json` at each call.
- `psm_core::domain::research::FeedbackAction::Trusted` (new, `"trusted"`, appended).
- `AttributesService::accept_all_with(&self, item_id: i64, trusted: &TrustedKeys) -> Result<usize>` (new; `accept_all`
  = `accept_all_with(item_id, &TrustedKeys::default())`, unchanged for its existing callers); the command
  `attribute_ai_accept_all` calls `accept_all_with` with the settings' trust.
- `psm_research::config::ResearchSettings` field **`trusted_keys: Vec<String>`** (new, default empty; settings key
  **`research.trusted_keys`**); `psm_research::writer::config::WriterSettings` field **`trusted_keys: Vec<String>`** (new,
  default empty; key **`writer.trusted_keys`**; carried by Export…/Import…).
- `psm_research::trust` (new module, `crates/research/src/trust.rs`): **`trusted_keys(research: &ResearchSettings,
  writer: &WriterSettings) -> TrustedKeys`** (research = `trusted_keys ∩ fill_keys`; writer = `trusted_keys ∩` the field
  keys of `writer::input::text_keys(writer)`), **`TrustRecord { key: String, accepted_unchanged: u32, checked: u32 }`**,
  **`TRUST_RECORD_WINDOW: u32 = 100`**; `ResearchService::trust_records(&self, keys: &[String]) ->
  Result<Vec<TrustRecord>>` (new; contract **TR** §5).
- Tauri: command **`research_trust_records(keys: Vec<String>) -> Vec<TrustRecordDto>`** (new, `commands/research.rs`,
  appended to `collect_commands!`); `AttributeValueDto` field **`waits_for_review: bool`** (new, set by
  `AttributeValueDto::of` from the predicate; `From<Value>` sets it to the plain "suggested" test so a value without its
  definition never hides a suggestion); `ResearchSettingsDto` and the writer settings DTO gain `trusted_keys`.
- Window service (UCi adds, UCj uses): `apps/desktop/src/services/research.ts` **`trustRecords(keys: string[])`** — read
  guard class `read`.
- Test stems: unit tests in `crates/core/src/mechanisms/review.rs` (`uci_c1*`) and `crates/research/src/trust.rs`;
  `crates/research/tests/engine/uci_trust.rs` (new); `crates/testkit/tests/suite/research/uci_trusted_publish.rs` (new).

### 4.5 UCj — trusted fields, screens
- Window texts (new file) `apps/desktop/src/features/settings/trustWords.ts`: `TRUST_SWITCH = "Doesn't need my approval"`,
  `trustRecord(a, n) = \`${a} of ${n} approved unchanged\``, `NO_RECORD = 'Not checked yet'`.
- Window texts (new file) `apps/desktop/src/features/form/reviewWords.ts`: `trustedNote(n)` = `n === 1 ? '1 AI value
  you trust is filled in without waiting for you.' : \`${n} AI values you trust are filled in without waiting for you.\``.
- Query key **`qk.trustRecords(keys: string[])`** and `reads.trustRecords(keys)` (new, appended).
- The window's review selectors read **`value.waits_for_review`** (UCi's DTO field) — `FormDialog.tsx` `toReview`,
  `reviewEntries`, `acceptable`, landing and `allChecked`; `ResearchPanel.tsx` `suggested`; `useReviewDecisions.ts`
  `acceptAllKeys`. No component computes trust itself.
- Test stems: `apps/desktop/src/features/settings/__tests__/ucj_trust_switches.test.tsx`,
  `apps/desktop/src/features/form/__tests__/ucj_review_lists.test.tsx` (new).

## 5. Contracts this lane fixes (the book's sentence → the exact rule)
- **PF — "filled" (`10I` §11).** `property_filled(v)` is true iff `v` is `Some`, live (`is_live()`), `valid`, its JSON
  parses and is not `null`, not a string that is empty after trimming, not an empty array; `false`, `0`, a non-empty
  object are values. Provenance never matters (an `ai` suggestion counts, at any confidence). D-R1: an invalid stored
  value counts as empty (the Properties page shows it empty, `session_actions::field_view` drops invalid values).
- **NP — which runs open on Properties (`10I` §11).** `needs_properties(h, s)` is true iff the session's item has a blank
  `item_type`, or some key of `session_actions::fields(h, s)` (the set fields: the type's rule condition keys the form
  has) has a form value that is not `property_filled`. The count fields MC-MT12 (2) adds never count. Only **arming**
  reads it (`MeasuringService::attach` with no run); joining keeps the run's page; Back to properties is unchanged.
- **ID — the item's drawing per view (`10I` §12).** For each guide view, in guide order: if the session's illustration
  of the view exists, is not `removed` or `failed`, and `points_get` returns its layer → that layer, and its lines with
  `a`/`b` = the placed ends `points_get` lists (fractions of the drawing); a parts line (several `PlaceLine` entries with
  `part`) is listed **once**, with `a` = part 1's `a` and `b` = the last part's `b` when both are placed, else unplaced
  (D-R3). Otherwise the view's example exactly as at `bbd5adc9`. Views mix sources. Any approval state counts.
- **DR — drawings refresh (`10I` §13).** `drawings_rev` starts at 0 when a run is armed; +1 for every
  `IllustrationsChanged` of the run's session and every `GuideExampleChanged` / `GuideSaved` while a run is open; each
  bump emits one snapshot (MC-MT11, a higher `rev`). Both screens key the run's drawings by `(run_id, rule_id,
  drawings_rev)`; a new key reads the drawings once; the previous drawing stays shown until the new one has loaded
  (MTC2/MTC3 behaviour, unchanged).
- **AT — the attending adapter (`10I` §14).** While attending (`attend(true)` received, no `attend(false)` since):
  1. `attend(true)` with a chosen tape, not connected, not stopped by `update_needed`/`protocol`: if the policy is idle,
     slow, or a fast phase that ended in `connect_failed`, the adapter first does what Retry does (`10I` §14 "exactly
     what Retry does"; AT.6: `power()`, and `PoweredOff` → `needs_action · bluetooth_off` and nothing else; then
     `forget()`), then the policy enters the **attend phase**: first `Retrieve` (the adapter calls `retrieve_connected([SYNC])`; a returned peer becomes the target and an attempt starts
     at once, status `connecting`/`reconnecting` as `phase_status` says); with none, status `searching` and a continuous
     scan (Battery filter, as today). A fast phase still searching becomes the attend phase without restarting its
     scan (v2, projection L1): it pushes `Retrieve` and `Status(Searching)`, no new `StartScan`, so a run opened in the
     first minute after launch or after a disconnect still takes a tape macOS holds connected. Any other fast phase
     (failed, or waiting to retry after a sighting) and the slow phase enter the attend phase as above. Entering the
     attend phase restarts its failure count k at 0 and clears a pending attempt. Connected → nothing but remembering.
     **Where `attending` lives (v2, projection L2):** the policy keeps an `attending` flag that `set_attending` sets
     and that `stop()` does **not** clear; `set_attending(true)` while the policy is `Idle` only records it (the adapter
     calls it on every `attend(on)`, a tape chosen or not). `on_reconnect` and `on_disconnect` while the flag is set
     enter the attend phase (`Retrieve`, `Status(Searching)`, `StartScan` unless scanning), not the fast phase, so
     `Use(Some)`, Retry, a `PoweredOn` after `PoweredOff` and a disconnect all attend while a run is open. `power()` and
     `forget()` run only on `attend(true)` (a tape chosen, not connected, not stopped, and the policy **not** in a fast
     phase still searching with no sighting — the book's "nothing when already searching", v3 P1), Retry and `PoweredOn`
     (AT.6), never on `Use` or a disconnect; when they run on `attend(true)` the adapter also clears `target`, as Retry
     does. How the adapter reads the policy's state (a `pub fn` query on `ReconnectPolicy` or a flag copied in `Engine`)
     is the implementer's choice (P2). While attending, the adapter's `Disconnected` branch shows no `Reconnecting`
     before the policy's `Searching` (L13).
  2. In the attend phase: the scan runs whenever no attempt runs; the first sighting of the chosen tape with no attempt
     due starts one at once; after the k-th failed attempt (k ≥ 1, reported at the attempt's start instant `t`) the next
     attempt is due at `t + ATTEND_RETRY_MS[min(k, 4) − 1]` for k ≤ 4 and `t + ATTEND_RETRY_EVERY_MS` after, to the
     latest target (sighting or retrieved peer); a sighting during the wait does not bring it forward. It never emits
     `disconnected · away`, `needs_action · not_found` or `needs_action · connect_failed`; between attempts the status is
     `searching`. A serial mismatch ignores that peer (as today). `keyboard_mode` shows as today while a keyboard-mode
     advertiser is seen.
  3. A disconnect while attending enters the attend phase (step 1), not the fast phase.
  4. `attend(false)` while not connected: the slow phase anchored at that instant (`anchor = now`, k = 1): the status is
     `disconnected · away` if the tape was seen since start, else `needs_action · not_found`; the scan stops; the next
     10 s scan starts at `now + SLOW_EVERY_MS`. While connected: nothing.
  5. Every link call of the connect sequence and every `disconnect` is bounded by `STEP_TIMEOUT_MS`; an elapsed bound is
     a failed attempt (`LinkError::TimedOut`); an elapsed `disconnect` drops the peer handle as disconnected. The
     implementer may bound the other link calls (`retrieve_connected`, `power`, `forget`, `start_scan`, `stop_scan`) too;
     no row (L9).
  6. On Retry (`Command::Reconnect`) and on a `PoweredOn` event after `PoweredOff`, the adapter calls `power()` and uses
     its answer instead of the last event (`PoweredOff` → `needs_action · bluetooth_off`, nothing else), then `forget()`
     (not while a peer is connected — tested **before** Retry drops the peer, L6), then proceeds as today (fast phase, or attend phase when attending). Retry while
     the last event said `PoweredOff` but `power()` answers `PoweredOn` reconnects (the latent no-op of the evidence).
  Not attending: every behaviour of MC-MT5 at `bbd5adc9` is unchanged.
- **AW — attending and awake follow the open runs (`10I` §14–15).** After every runtime action and `wake()`, the
  runtime compares "a run is open" (`MeasuringService::run_id().is_some()`) with what it last told the port: false →
  true calls `port.attend(true)` and `sleep.hold("Measuring with the tape")`; true → false calls `port.attend(false)` and
  `sleep.release()`. A rearm (another item) closes and opens in one action, so nothing is called. An App rebuild changes
  nothing (the runtime lives outside `App`).
- **WL — lengths from one source (`08C` §7A.1).** `lengths_text` states, from `Lengths`: the title at most `title_max`
  characters; the description `description_min_words` to `description_max_words` words as a target, with the sentence
  that with little to say the text is shorter and is never filled up with detail from the photo note; the condition
  report at most `condition_max_words` words; the search title at most `seo_title_max` characters; the search
  description `seo_description_min` to `seo_description_max` characters. English and Swedish. The shipped instructions
  hold none of these numbers. The post-check's `length` rule reads the same `Lengths`.
- **WU — the one-time upgrade (`08C` §7A.1; as WR3).** `from_slot` with `defaults_version < 2`: (1) the version-1 steps
  (WR3) when below 1; (2) `description_min_words == 60 && description_max_words == 120` → 40 and 100; (3)
  `condition_max_words == 45` → 35; (4) an instruction equal (trailing whitespace trimmed) to `INSTRUCTION_EN_V1` /
  `INSTRUCTION_SV_V1` → `None` (the shipped default); (5) `defaults_version = 2`. Anything else is kept as stored. A slot
  at 2 is read as stored.
- **NA — never-ask rules in the filter (`08C` §7A.3).** After WC6 rules 1–5a, before the cap: **N1** a plain question
  (`finding_type == None`) whose layout keys are empty and whose `text_field` is empty is dropped; **N2** a candidate in
  mode `Ask` (a plain question, or a finding whose mode is `ask`) naming a `measurement_keys` key is dropped; **N3** a
  candidate in mode `Ask` naming a key whose state decision is `Unchecked(_)` or `Accepted` (a research value) is
  dropped; **N4** a plain question naming a `condition_keys` key whose decision is `ShopDefault` is dropped. A dropped
  candidate is not stored and not counted against `max_questions`. The set-quantity question (a plain question naming
  the empty quantity field) passes all four.
- **NC — "Notes changed" (`08C` §7A.4).** `note_changed` is true iff the latest `write` run that ended with at least one
  text written exists and the trimmed `owner_note` of its stored input (absent = `""`) differs from the trimmed current
  `local.writer_note` value (absent or not live = `""`). Never-run, or a run that wrote nothing: false. Nothing writes by
  itself.
- **WR — waits for review (`08A` §7B, `08B` MC-A10 amended).** `is_trusted(row)` = `row.key ∈ trusted.research`, or
  `row.key ∈ trusted.writer` and `row.ai_confidence != Some(Low)` (`08C` §7A.5: a text still carrying a "Check:" note is
  low and always listed). `waits_for_review(row, def)` = `row.is_live()` ∧ provenance `ai` ∧ status `suggested` ∧
  (¬`is_trusted(row)` ∨ (`def` is `Some(d)` ∧ `is_conflict(d, row)`)). Every count and list uses it: the research
  status `to_review` (`ResearchService::derived_counts`, therefore `overview` and the sessions' pills), the form's lists,
  badge, landing and "All checked" (through `AttributeValueDto.waits_for_review`), Accept all (it leaves trusted rows
  alone), the Research panel's count. Turning a switch off makes the next read list the rows again (no stored state).
- **PT — publishing trusted values (`08B` MC-A10 amended).** `partition` with `trusted`: a live `ai` + `suggested` row
  with no prior that `is_trusted` is **frozen** at any confidence (origin class `frozen`), never withheld; a trusted
  conflict is still pending; everything else as at `bbd5adc9`. Trust is read once per confirmation through
  `TrustSource` and used for both the popover's `n_withheld` (preview) and the confirming recheck. A `product.title` row
  that is `ai` + `suggested`, `is_trusted`, and not a conflict is accepted **inside the confirmation transaction**:
  status `accepted`, prior dropped, one feedback row with action `trusted`, **no** history step, `items.title` set to it
  (the attribute service's title-follows rule), before the run's title is frozen.
- **TR — the record (`08A` §7B.2).** Per key: the latest `TRUST_RECORD_WINDOW` rows of `research_feedback` for that key
  (all items), ordered by `at` then `id` descending, counting only actions `accepted`, `edited`, `cleared`,
  `kept_previous` (a `trusted` row is not a person's check); `checked` = that count, `accepted_unchanged` = the number of
  `accepted` among them. No rows → `0 of 0` (the screen shows `NO_RECORD`).

## 6. Delegated choices decided once (each is one sentence in a narrative's "Choices made for you")
- **D-R1** An invalid stored value counts as empty for "filled" (it shows empty on the Properties page).
- **D-R2** The item's drawing is read through the illustrator's existing `list` and `points_get` (no new illustrator
  method); a code-made drawing that is delivered counts like a styled one (`10I` §12 names only removed and failed; lane
  I's UC2 governs the illustrator's own Draw button, not this page).
- **D-R3** A parts line on the item's drawing is shown as one line from its first part's start to its last part's end.
- **D-R4** Line set-ups changed on Settings › Views reach the run through a new internal event `GuideSaved`, raised where
  the illustrator is already told the guide was saved; any guide save bumps an open run's drawings (no type filter: a
  spare re-read is cheap and never wrong).
- **D-R5** "Searching" is a status of its own (`searching`), shown with the muted dot, so the screens show the book's
  words without changing how they read the status.
- **D-R6** While attending, a tape that stays unreachable is retried every 8 s for as long as the measuring screen is open;
  the 60 s fast-phase limit and its "connect failed" end apply only when no measuring screen is open.
- **D-R7** The description's minimum is sent as a target only; a description below it is no longer a post-check hit
  (so the retry never pads); above the maximum still is.
- **D-R8** The lengths paragraph is sent with every instruction, the shipped one and an owner-edited one alike (the
  lengths are their own setting); an edited instruction's text is never changed, and the narrative tells the owner to
  remove the numbers he typed into it and to add the new plain-word rules by hand.
- **D-R9** The Swedish style examples are the Swedish versions of the owner's three shop texts, adding no fact; the
  title, condition report and search texts of each example are written from the description's facts by the guide's own
  rules.
- **D-R10** The never-ask rules apply to everything that would be asked (questions, and findings in "ask" mode); a
  finding in "note" mode stays a note.
- **D-R11** "Measurement keys" are the fields of the item type's Dimension guide; "condition fields" are the fields of the
  form's Condition step.
- **D-R12** `writer.trusted_keys` stores field keys (the condition report's key follows `condition_report_key`); a stored
  key that is not one of the writer's five text keys is ignored.
- **D-R13** `research.trusted_keys` keeps a key the owner later unticks from "Fields research fills", but it has no
  effect until the key is filled again.
- **D-R14** The record counts the last 100 checks of the field over all items; Looks right counts as "approved
  unchanged", an edit, Clear or Keep previous as checked but not approved; a trusted acceptance at publish is not a check.
- **D-R15** Trust switches save at once (as the pages' other controls) and the form, research status and sessions' counts
  are read again where shown.

## 7. Environment (verified on this Mac, 2026-12-16, this worktree at `bbd5adc9`)
### 7.1 Tools and commands
| What | Command (repo root unless stated) | State |
|---|---|---|
| Node / Rust | `node --version` / `cargo --version` | v22.22.3 / cargo 1.99.1 |
| Frontend deps | `apps/desktop/node_modules` | present (341 entries); no `npm ci` needed |
| Build dir | `.cargo/config.toml` `target-dir = "apps/desktop/src-tauri/target"` | **absent in this worktree**: the first cargo command builds cold (expect tens of minutes; budget it once in UCf, flow §4A) |
| Behaviour tests, one stem | `cargo test -p psm-testkit --test suite -- tape::ucf_` | — |
| Research crate tests | `cargo test -p psm-research --lib writer::` · `cargo test -p psm-research --test engine uch_` | — |
| UI tests | `cd apps/desktop && npx vitest run <paths>` | — |
| Bindings | `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` | regenerates `apps/desktop/src/services/bindings.ts` |
| Dev app on scratch data | `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-uc-review-dev npm run tauri -- dev` (`PSM_DEV_TAPE=1` for the development tape) | — |
| Hardware check helper (owner) | `cargo run -p psm-integrations --bin psm-tape-check -- --seconds 120` | never run by a session |

### 7.2 Closing gate (Rust milestones UCf, UCg, UCh, UCi), once, one command after the other
`cd apps/desktop && npm run build` · `cargo test --workspace --no-fail-fast` · `cargo clippy --workspace --all-targets --
-D warnings` · `cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. One cargo command at a
time, never in the background, never piped into `head` (flow §4A). If reality disagrees with this table, the session
updates it.

### 7.3 External shapes grounded for this lane (charter rule 17)
- **btleplug 0.13.5** (`Cargo.lock` `btleplug 0.13.5`; `crates/integrations/Cargo.toml` `btleplug = "=0.13.5"`; source
  `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/btleplug-0.13.5`, read 2026-12-16):
  - `Central::retrieve_peripherals(&self, options: RetrievePeripheralsOptions) -> Result<Vec<Self::Peripheral>>`
    (`src/api/mod.rs` 546; options struct 230–235: `identifiers: Option<Vec<PeripheralId>>`, `services:
    Option<Vec<Uuid>>`). CoreBluetooth: both `None` → `Error::NotSupported("retrieve_peripherals")`; services given →
    `retrieveConnectedPeripheralsWithServices` (`src/corebluetooth/adapter.rs` 188–210, `internal.rs` 1688–1706); each
    returned peripheral is added to the manager and emits `CentralEvent::DeviceDiscovered` (`adapter.rs` 88–115), so its
    `PeripheralId` resolves through `adapter.peripheral(&id)` like a scanned one. A retrieved peripheral carries **no**
    advertisement data (no manufacturer data, no device id): the connect sequence's Serial Number check (MC-MT13) is
    what matches it to the chosen tape.
  - `Central::clear_peripherals(&self) -> Result<()>` (`src/api/mod.rs` 567; doc 563–566: on CoreBluetooth any
    still-connected peripheral is disconnected without a `DeviceDisconnected` event) — hence AT.6 "not while a peer is
    connected".
  - `Central::adapter_state(&self) -> Result<CentralState>` (`src/api/mod.rs` 598; `corebluetooth/adapter.rs` 255),
    already used by `BtleplugLink::new`.
  - `Peripheral::connect_with_timeout` (`src/api/mod.rs` 371), already used by `BtleplugLink::connect`.
- `ScriptedLink` fakes only these shapes: `retrieve:` answers a list of peer ids (possibly empty), `power` a
  `LinkState`, `forget` `Ok(())`; a hang is a future that never completes (what a CoreBluetooth call without its own
  timeout can do; the evidence's "Reconnecting… never ends").
- **IOKit idle-sleep assertion**: `crates/infra/src/sleep.rs` (`IokitSleepInhibitor`, one assertion per instance, used by
  the camera since P48); the measuring runtime holds its own instance.

## 8. Declared re-derivations (old → new outcome; listed again in each handoff that touches them)
- `crates/testkit/tests/suite/tape/mt1_run.rs` `mt1_c5a_…`, `mt1_c5b_…`: `run.run_id == 1` → `== max(1, seed_ms) × 1000`
  with `seed_ms` = the test clock's `now_ms()` when `TestTape` was created (UCf, run ids).
- `mt1_run.rs` `mt1_c5f_an_item_swapped_without_an_event_closes_then_rearms`: ids 1 and 2 → `seed` and `seed + 1`.
- `crates/testkit/tests/suite/tape/mt1_settings.rs` `mt1_c19d_header_uses_barcode_when_sku_is_empty`: `done(1)` →
  `done(<the opened run's id>)`; outcome unchanged.
- `mt1_settings.rs` `mt1_c18a_every_run_change_emits_one_whole_increasing_snapshot`: its fixture has only a count field
  as property (`counted`), so the run now opens on **Dimensions** (old: first snapshot `Properties`, 7 snapshots); the
  test's page and count assertions are re-derived from the new run (every emitted snapshot whole, `rev` strictly
  increasing — the row's point — unchanged). Any other tape test that fails **only** because a count field no longer
  forces Properties is re-derived the same way and listed with old/new outcome (UCf).
- Window/phone measuring fixtures (`features/measuring/__tests__/fixtures.ts`, `phone/__tests__/mt4_helpers.ts`) gain
  `drawings_rev: 0` (UCf; compile-required).
- `crates/testkit/tests/suite/tape/mt5_reekon.rs` `mt5_c6b_disconnect_starts_the_fast_phase_and_keeps_the_run`: its rig
  has a run open, so the adapter attends: status `Reconnecting` → `Searching`; calls after the disconnect
  `[start_scan:<BATTERY>]` → `[retrieve:<SYNC>, start_scan:<BATTERY>]`; the run unchanged (UCg).
- `mt5_reekon.rs` `mt5_c6c_bluetooth_off_on_and_denied`: calls after `PoweredOn` `[start_scan:<BATTERY>]` → `[power,
  forget, start_scan:<BATTERY>]` (UCg, AT.6).
- `crates/research/src/writer/config.rs` `cr17_c14a_missing_in_text_is_a_note_by_default`: `WRITER_DEFAULTS_VERSION == 1`
  → `== 2` (UCh).
- `crates/research/src/writer/postcheck.rs` `w2_c5b_description_length_in_words`: `at(39) == [Length]` → `at(39) == []`
  (D-R7); `at(101)` unchanged (UCh).
- Tests that pin the shipped instruction or examples (`crates/research/tests/engine/w2_writer_writes.rs` ~200
  `starts_with(INSTRUCTION_EN)` stays true; `postcheck.rs` tests over `EXAMPLES_EN`/`EXAMPLES_SV` ~1429/1443 run on the
  new examples; `writer/run.rs` ~1381 over both instructions): re-derived only where an assertion names a sentence or an
  example that the book replaced (UCh).
- `crates/core/src/mechanisms/publish_partition.rs` unit tests: `partition(…)` gains `&TrustedKeys::default()`;
  outcomes unchanged (UCi).

## 9. Contract resolution (book row → milestone · unit)
| Book | Rule | Milestone · unit |
|---|---|---|
| 10I §11 | PF, NP | UCf · U1 (C1, C2) |
| 10I §12 | ID | UCf · U1 (C3, C4) |
| 10I §13 | DR, run ids | UCf · U2 (C5–C8) |
| 10I §14 | AT, `searching` | UCg · U1 (C1, C2), U2 (C3–C6) |
| 10I §14–15 | AW | UCg · U3 (C7) |
| 10I §14 last bullet (status words on both screens) | `searching` text | UCg · U3 (C8) |
| 10I §16 | hardware check | UCg Manual try-out (owner; recorded in `evidence/reekon_t1m.md` §Probes) |
| 08C §7A.1 | WL, WU, D-R7 | UCh · U1 (C1–C4) |
| 08C §7A.2 | banned words, plain language, examples | UCh · U1 (C5, C6) |
| 08C §7A.3 | NA | UCh · U2 (C7, C8) |
| 08C §7A.4 | the notes field, writer input, NC, hint | UCh · U3 (C8–C11) |
| 08A §7B.1, §7B.6; 08C §7A.5 | settings keys, trust read | UCi · U1 (C2) |
| 08A §7B.2 | TR | UCi · U1 (C4, C5) |
| 08A §7B.3, .4, "one predicate" | WR | UCi · U1 (C1, C3, C5), U2 (C8); UCj · U2 |
| 08A §7B.5; 08B MC-A10 amended | PT | UCi · U2 (C6, C7, C9) |
| 08A §7B.3 "A later run may still improve it" | HA1 unchanged | UCi · U2 (C10) |
| 08A §7B.1–2 (screens), 08C §7A.5 (screens) | switches and records | UCj · U1 (C1–C3) |
| 08A §7B.3 (form, panel, Accept all), §7B "every count and list" | WR on screens | UCj · U2 (C4–C7) |

Ledger: the rows trace to the book sections above and, where they guard an existing ledger entry, to it: M-MT4 and
M-MT6 (`14_measurement_ledger.md` §Measuring tape) for UCf/UCg; MA17 (MC-A10's invariant) for UCi's publish rows; the
writer's HW rules (`08C` §2) for UCh. No ledger entry is added by this lane (the book amendments add none).
**Ledger wording to fold back (orchestrator, not a semantic choice):** M-MT4's "at most 5 connect attempts in a fast
phase of at most 60 s and then at most one 10 s scan per 60 s" (`10I` ledger table, `14_measurement_ledger.md`) is
superseded while a run is open by `10I` §14 ("amends MC-MT5"; continuous scan, retries every 8 s). This plan holds
M-MT4 exactly when no run is open (UCg·C1(h), the unchanged `mt5_c4*` traces) and §14 while attending (UCg·C1(b),
C1(c)). The book should say so in M-MT4 ("when no measuring run is open"); the planner does not edit the book.

## 10. Sequencing
`UCf_measuring_opens_and_drawings` → `UCg_tape_attends` → `UCh_writer_plain_words` → `UCi_trusted_fields` →
`UCj_trusted_fields_screens`, strictly, in the list's order. Reasons kept from the list: UCf and UCg touch the same
runtime (`measuring/mod.rs`), so UCf (smaller, no projection) lands first and UCg's projection reads the code after it;
UCh before UCi because both touch `writer/config.rs` and the writer status, and UCi's writer trust reads UCh's settings;
UCj needs UCi's DTO field and command. A run that stops: after UCf the measuring page opens straight on Dimensions and
shows the item's drawings; after UCg the tape connects by itself (hardware check by the owner); after UCh the writer is
plain and asks less, with the notes box; after UCi nothing new on screen except fewer items waiting for review where the
owner has set trust in `settings.json` (no switch yet); after UCj the switches.

## 11. Tracker
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). All `NOT_STARTED`
(2026-12-16). Counts derived from the plan files (rows: `grep -cE '^\| UC[f-j]·C[0-9]+\([a-z]\)'`; criteria: distinct
`UC<x>·C<k>`):
| Id | Units | Criteria | Rows | Implementer | Difficulty | Projection | depends_on |
|---|---|---|---|---|---|---|---|
| `UCf_measuring_opens_and_drawings` | 2 | 8 | 30 | default | normal | no | — |
| `UCg_tape_attends` | 3 | 8 | 29 | default | high | yes | UCf |
| `UCh_writer_plain_words` | 3 | 11 | 39 | default | normal | no | UCg |
| `UCi_trusted_fields` | 2 | 10 | 34 | default | normal | no | UCh |
| `UCj_trusted_fields_screens` | 2 | 7 | 21 | opus | normal | no | UCi |
| **Total** | **12** | **44** | **153** | | | | |

## 12. Log
- **v3 (2026-12-16, orchestrator).** UCg projection r0 (plan v2) P1–P4: `attend(true)` skips `power()`/`forget()` in a
  fast phase still searching and clears `target` when it runs them; P2 delegated; rig and counting wording in the plan.
- **v2 (2026-12-16, orchestrator).** UCg projection r0 amendments L1–L15 folded in: AT.1 retrieve on a still-searching
  fast phase; `attending` kept by the policy across `stop()`, entered from `on_reconnect`/`on_disconnect`; AT.5 other
  calls may be bounded; AT.6 forget test before Retry drops the peer. No book change (each point is 10I §14 as written).
- **v1 (2026-12-16, planner).** Created from the book amendments E41–E43 and lane R of `corrections_2026-12-16.md`.
  Planning findings beyond the list (verified at `bbd5adc9`): `points_get` renders the drawing layer to a
  content-addressed file (`render_to_file`), so the item's drawing has a stable sha without a new illustrator method;
  no app event fires when lines are set up on Views (only `GuideDraftsChanged` for drafts and the in-memory
  `guide_saved` notice), hence `GuideSaved`; btleplug 0.13.5 (the installed copy) has `retrieve_peripherals` and
  `clear_peripherals`, so "retrieve-connected" and "forget stale handles" need no native code; a retrieved peripheral has
  no advert, so the Serial Number check is the match; core cannot read research settings, hence the `TrustSource` port
  read at confirmation (the `SettingsStockDefaults` pattern); `local.writer_note` would enter the writer's fields by the
  default visible-keys rule (all Details fields) unless left out; `check_context`'s facts are what the Names/Models/Years
  rules accept, so the note joins them. `apps/desktop/src/features/sessions/reviewQueue.ts` (named by the corrections list) holds no
  review rule of its own: its queue reads the overview's `to_review` state, so it follows UCi's `derived_counts` once the
  overview is read again (UCj·C3(d)).
