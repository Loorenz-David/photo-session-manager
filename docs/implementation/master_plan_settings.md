# Settings kit and view assistant — master plan (v1, 2026-12-09)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, environment §7),
`master_plan_illustrator.md` (the guide and illustrator registry §4, contracts §5) and `master_plan_corrections.md`
(CR34–CR36 contracts LC, ES, LA; §3 Perimeter rule), and wins over them on a name listed here. Process:
`docs/process/flow.md` §10 (milestones of units) with the deltas of §3. Planner: Claude Opus 5.5 (`pipeline-planner`),
from book `docs/intention/book/08E_view_assistant_and_settings_kit.md` (RATIFIED 2026-12-09, changelog E20–E21).
Branch `feature/settings-kit`, cut by the orchestrator from `feature/corrections-e13` after `CR36_lines_across_and_sums`
is APPROVED (main checkout). Running log: the orchestrator's `docs/implementation/STATUS.md` (this plan does not edit it).
Planning prompt: `docs/implementation/prompts/reviewer/settings_plan_r1.md`.

## 1. Goal
Build book `08E`: the shared **Settings kit** (VA-D1) and the new **Settings shell** with every category inside it
(VA-D2); the app-wide **Assistant** container (VA-D4, MC-VA5); **always saved** pages with ⌘Z (VA-D3, MC-VA6); the
**Measurements** page (VA-D5, VA-D6); the **Views** page with the example drawing (VA-D7–VA-D10, VA-D14, VA-D16–VA-D19,
MC-VA1, MC-VA4); the **setup agent** (VA-D11, VA-D12, MC-VA2); **drawing by example** on new pieces and **Try on recent
pieces** (VA-D13, VA-D15, MC-VA3). Semantics live in 08E and the chapters it amends (08D §5.1, §5.3, §6, §8). §5 is
what 08E leaves to planning: the exact rules of the mechanisms that fail silently. **Where 08E and this file differ,
08E wins and this file is amended** (charter fold-back rule; a phase plan is never patched into divergence).

**Not in this track:** the Measurements assistant ("suggest shop fields this type is missing", VA-D6: no registration
until it is); redesigning any other Settings category (VA-D2: they render unchanged in the page slot); joins of a parts
answer as snap features (MC-VA4's "when present": no setup answer carries joins, §5 SN.6); inches; the phone.

## 2. Sources of truth
| Content | Where |
|---|---|
| What the track must do (decisions VA-D1…VA-D20, contracts MC-VA1…MC-VA6, ladder §5, measurements M-VA1…M-VA3) | book `08E` |
| What is shown, where, the words, tokens, motion (authority for the screens; VA-D8's adaptations win over it) | `claude_design/settings_views/design_handoff_settings_dimensions_views/README.md`, `SETTINGS_KIT.md`, `View Setup.dc.html` + `support.js` (behaviour: `propose()`, `dimEl()`, `eff()`; read, never ported line for line), `reference/`; render `claude_design/settings_views/prototype_render_1320x771.png`; `claude_design/COMPONENTS.md`, `claude_design/NOTES.md`; tokens `apps/desktop/src/styles/tokens.css` (a superset of `claude_design/tokens/tokens.css`: it adds `--warn`). `claude_design/` is local (ignored by git): plans cite its paths, never copy it |
| The live test of drawing by example (request shape, schema, efforts, tokens) | `docs/intention/evidence/view_assistant_transfer_test.md`, sheet `docs/intention/evidence/design/08E_example_transfer_sheet.png`, scripts `tools/spikes/view_assistant/{transfer.py, style.py}`; functional brief `docs/intention/evidence/design/08E_view_assistant_functional_brief.md` |
| The guide, its sets, line rules, Across/Outside, sum lines, decimal lengths, the illustrator's runs and calls | book `08D` §4–§9, §16–§21; `master_plan_illustrator.md` §4, §5 (CL, IMG, DI1–DI5, IS, KG, GS, PC, PP); `master_plan_corrections.md` §5 LC (CR34), ES (CR35), LA (CR36) |
| Calls, cost caps, spending, the call record and secrets | book `08A` §9, `08B` MC-A8, MC-A9; `master_plan_corrections.md` §5 SP |
| Shots, example photos, sets | book `10G` (§3, §11–§12, §15) |
| One query client for the window | book `11` rule 7 (E14), E15; `master_plan_corrections.md` §5 QC, KS, DB; `apps/desktop/src/lib/query/readGuard.ts` (`CLASSES`) |
| Exact rules of this track's silent-failure mechanisms | §5 of this file |
| Names (files, components, commands, DTOs, tables, settings keys, events, log lines, test stems) | §4 of this file |
| Phase-local tasks, criteria, Review log | `plans/VA1_kit_and_shell.md`, `plans/VA2_measurements.md`, `plans/VA3a_views_backend.md`, `plans/VA3b_views_by_hand.md`, `plans/VA4a_setup_agent.md`, `plans/VA4b_assistant_on_views.md`, `plans/VA5a_drawing_by_example.md`, `plans/VA5b_try_on_pieces.md` |
| Run order | `docs/implementation/phases_settings.txt` |
| Owner narratives (drafts from planning; the reviewer rewrites each at approval) | `docs/implementation/narratives/VA*.md` |

Fold-back rule: a semantic change amends the book (the orchestrator, with the owner); a name or contract change amends
this file; a phase plan is never patched into divergence.

## 3. Process deltas (flow §10 applies; these add to it)
- **No mechanism-inventory session** (planning prompt). §5 stands in for it, as `master_plan_illustrator.md` §5 did for
  08D: it deepens MC-VA1…MC-VA6 to contract grade (EX, SC, XC, SN, AS, UD) and adds the contracts the planner found
  load-bearing: KT (the kit), SH (the shell), LY (the 924 × 640 budget), SR (Settings runs), AV (assistant
  availability), LX (line spec additions), OE (lines on the example), RC (the rule choice of VA-D12), SV (sample values
  and As published), DR (line drafts: the state object), TO (Try on). Trace cells cite `VA-D<n>`, `MC-VA<n>`,
  `M-VA<n>`, these contracts, and `[design]` only for a rendering row whose source is the design README.
- **Milestones of units** (flow §10): one implementer session per milestone works the units in order, a
  `CHECKPOINT (not approved):` commit after each unit; one review, one fix budget (flow §5), one narrative per
  milestone. Every unit has at most 8 criteria; a milestone has more (recorded reason, charter: the owner asked for
  milestones of 08E §5; a phase cycle per unit costs more than the work).
- **The ladder of 08E §5, split by implementer** (owner constraint: "If VA4 mixes both, split it into a backend
  milestone and a screen milestone"). The same split is applied to VA3 and VA5, which mix both too: VA3's example
  drawing is a paid style call through the gateway and VA5's Try on is a screen. Order kept:
  `VA1_kit_and_shell` → `VA2_measurements` → `VA3a_views_backend` → `VA3b_views_by_hand` → `VA4a_setup_agent` →
  `VA4b_assistant_on_views` → `VA5a_drawing_by_example` → `VA5b_try_on_pieces`, strictly sequential (each needs the one
  before APPROVED, its `depends_on`; gate = the **Tracker** line of that plan file). The autosave/undo helpers and the
  generic kit parts stay in VA1 as the book's ladder says; their first page caller is VA2.
- **Implementers** (owner 2026-12-09, VA-D20): `implementer: fable` on the screen milestones VA1, VA2, VA3b, VA4b, VA5b
  (this supersedes flow log v1.3's "no Fable for implementation" for these five, as ID3 did); the runner's default
  (Codex; Claude Opus when Codex is out, flow log v1.7) on VA3a, VA4a, VA5a. Reviewer Opus.
- **Projection off for all eight** (owner, planning prompt). The externally owned shapes are grounded here instead
  (charter rule 17): the OpenAI Responses envelope and the images-edit multipart are the existing adapters'
  (`crates/research/src/adapters/openai/{adapter.rs, images.rs}`), already tested with recorded fixtures; the setup and
  example calls use **our** strict schemas (a strict JSON schema answer is producible by construction, so a fake model
  returning a schema-valid object is a real shape); the example call's answer shape and values are **recorded** before
  VA5a by the capture of §9 (the live test's answers are not in the repository: `find` over the repo found only the
  scripts and the sheet). Radix primitives (`radix-ui` 1.8.1, installed: `Switch`, `ScrollArea`, `DropdownMenu`,
  `Collapsible`, `Slider`, `ToggleGroup` are exported by `node_modules/radix-ui/dist/index.d.ts`) are driven in jsdom as
  every existing settings test drives `components/ui/*` (no row asserts Radix behaviour itself).
- **Difficulty** `high`: VA2 and VA3b (autosave and undo over the guide store, UD), VA3a (several crates wired; the
  paid example call; the rule choice RC), VA4a (the setup call), VA5a (the example call in the illustrator's runs).
  VA1, VA4b, VA5b normal.
- **Tests** (flow §4, §4A, §10). One behaviour test per row at its boundary: vitest + Testing Library for screens
  (services mocked with `vi.mock('@/services/<module>')`, as `cr34_parts_editor.test.tsx` mocks
  `@/services/dimensionGuide`); Rust suites for calls, storage and the rules (`crates/testkit/tests/suite/` for core
  services on `TestApp`, `crates/research/tests/engine/` for the illustrator with its harness, `crates/illustrate/tests/
  engine/` for the engine). Unit tests only for each plan's **Core mechanisms**. Fakes replay recorded answers;
  **no test calls OpenAI or Shopify**. Row ids `VA<n>·C<k>(<row>)` (e.g. `VA3a·C4(b)`), numbered once per milestone
  across its units; tests named after their row (`va3a_c4b_<slug>`). Reviewer notes:
  `docs/implementation/backlog_settings/<milestone id>.md` (new folder).
- **Layout rows (924 × 640) are not criterion rows.** jsdom has no layout engine (`getBoundingClientRect` and
  `scrollWidth` read 0) and no browser runner is installed (`node_modules` holds `vitest`, `@vitest/{mocker,spy}`; no
  Playwright or Puppeteer); adding one is out of scope. The **reviewer checks them by reading** the kit's and page's CSS
  against the arithmetic of §5 LY (each plan's Review mode names the selectors), and the owner checks them in each
  milestone's Manual try-out (smallest window). Recorded as the charter's rule-1 exemption class (an environment check
  with a reading proxy).
- **Closing gate.** A milestone that changes **no Rust file** (VA1, VA2, VA3b, VA4b, VA5b by plan) closes with
  `cd apps/desktop && npm run build` · `npm run typecheck` · `npm test`; the Rust suite is not run (no Rust file
  changed, so no Rust test can change; flow §10's reasoning). If such a milestone has to change a Rust file anyway (a
  declared deviation), it runs the full gate of §8. VA3a, VA4a, VA5a run the full gate of §8 once, at the end.
- **Read guard.** Every new export of `apps/desktop/src/services/*.ts` is placed in exactly one class of
  `apps/desktop/src/lib/query/readGuard.ts` `CLASSES` in the same unit (§4.6 names each one's class); every READ goes
  through `apps/desktop/src/lib/query/reads.ts` and a key of `keys.ts` (11 E14 rule 7). `cr30_read_guard.test.ts` stays
  green unchanged.
- **Perimeter** (`master_plan_corrections.md` §3 Perimeter rule applies): a unit's Files list is the expected perimeter;
  compiler-required construction edits and tests that fail only because of a declared addition are allowed and listed
  under **Deviations**. Tests a milestone retires or re-derives are named in its plan (VA1, VA2, VA3b).
- **Data:** no numbered migration; every new table or column is created by an idempotent `ensure` step (§4.4), as
  `master_plan_illustrator.md` §3 did. Fixtures are recorded files, never hand-edited; derived test images are made by
  the test at run time.
- **Guide** (flow §7A): each milestone updates `docs/guide/` for what it changes, named in its plan's **Guide files**.
- **Narrative drafts.** Planning wrote one draft per milestone in `docs/implementation/narratives/<id>.md` (the planning
  prompt asked for them); the reviewer rewrites the file at approval from the implemented result (flow §7).
- **Join:** after `VA5b_try_on_pieces` is approved the orchestrator pushes `feature/settings-kit` and opens the PR.

## 4. Names (registry; exact)

### 4.1 The kit (`apps/desktop/src/components/settings-kit/`, new folder; one module per part, `index.ts` re-exports) — VA1
Component names are the design's, exactly (VA-D1): `SettingsShell`, `SettingsNav`, `PageHeader` (with
`PageHeader.Divider`), `UndoButton`, `SaveStatus`, `QuietButton`, `PrimaryButton`, `DangerTextButton`, `QuietSelect`,
`FieldSelect`, `Segmented`, `Switch`, `Menu`, `Disclosure`, `FormGrid`, `ItemList`, `CanvasStage`, `Dialog`,
`Assistant`. Helpers: `AssistantProvider`, `useAssistant`, `useAssistantRegistration`, `registerAssistant` (AS);
`useUndoStack`, `useSaveStatus` (UD). Styles: `apps/desktop/src/components/settings-kit/kit.css` (new), imported once
by `index.ts`. The app header's existing `apps/desktop/src/features/shell/PageHeader.tsx` (the 56 px app header) keeps
its name and module; the kit's `PageHeader` is imported from `@/components/settings-kit` (two modules, two names in
scope only where both are needed, aliased `AppHeader` at that import). `components/ui/*` (shadcn) stays; kit parts may
wrap it or Radix (`radix-ui`), never a page.

### 4.2 Settings (`apps/desktop/src/features/settings/`) — VA1–VA5b
| Name | File | Milestone |
|---|---|---|
| `SettingsPage` (the route component, now renders `SettingsShell`) | `SettingsPage.tsx` (edited) | VA1 |
| `LegacyPages` (the old sections' bodies, one per category, unchanged inside; the four form categories keep the shared form and its Save footer) | `LegacyPages.tsx` (new, from `SettingsPage.tsx`) | VA1 |
| `CATEGORIES` (Level 1 order and labels), `levelOne(showResearch)` (the Level 1 items), `levelTwo(category, ctx)` (Level 2 configs) | `categories.tsx` (new) | VA1 (Dimensions' config VA2, VA3b) |
| `openSettingsSection`, `SETTINGS_SECTION_EVENT`, `takeRequestedSection`, type `SettingsSection` (unchanged; the module's old `SettingsNav` component is deleted, the kit's replaces it; the module stays because 7 test files `vi.mock('@/features/settings/SettingsNav', …)` and 3 app files import its helpers) | `SettingsNav.tsx` (edited) | VA1 |
| `MeasurementsPage` | `dimensions/MeasurementsPage.tsx` (new) | VA2 |
| `useDimensionsNav(params, enabled)` (the Dimensions Level 2 config: scope picker of the item types with a template, Measurements with its count, the Views group) | `dimensions/useDimensionsNav.ts` (new) | VA2; Views rows VA3b |
| `inverseOf` (UD.3–UD.4: the inverse commands of one guide change, keys resolved at undo time) | `dimensions/guideUndo.ts` (new) | VA2 (dimensions); VA3b (views, lines, drafts) |
| `OldViewsPage` (the remaining views part of `DimensionsSection`, item type from the shell, until VA3b) | `DimensionsSection.tsx` (edited: the dimensions list and the item type picker removed, export renamed) | VA2; deleted VA3b |
| `ViewsPage`, `ViewCanvas`, `LineCard`, `NewViewDialog`, `ShotSelect` (a `QuietSelect`/`FieldSelect` whose options show the shot's photo, VA-D8 (a)) | `dimensions/{ViewsPage, ViewCanvas, LineCard, NewViewDialog, ShotSelect}.tsx` (new) | VA3b |
| `snapEnd(point, outline, radius, alt)` (SN) | `dimensions/snap.ts` (new) | VA3b |
| `lineSentence`, `stateWords` (the list's and the card's words, §4.9) | `dimensions/words.ts` (new) | VA3b |
| `TryOnPanel` | `dimensions/TryOnPanel.tsx` (new) | VA5b |
Deleted in VA3b (VA-D19): `DimensionsSection.tsx`, `DimensionLineEditor.tsx`, `GuideSetBar.tsx`, `ShotPicker.tsx`
(their only importers are each other and `SettingsPage.tsx`; `grep -rln` 2026-12-09).

### 4.3 Core (`crates/core/`) — VA3a
- `domain/dimension_guide.rs`: `LineRule::Example` (serde `{"rule":"example"}`); `GuideLineSpec` gains
  `ends: Option<SetupEnds>`, `distance: Option<f64>`, `number_side: Option<NumberSide>` (each
  `#[serde(skip_serializing_if = "Option::is_none")]`, read through `Raw`); `SetupEnds { a: SetupEnd, b: SetupEnd }`,
  `SetupEnd { x: f64, y: f64, #[serde(skip_serializing_if = "Option::is_none")] words: Option<String> }`;
  `NumberSide { Above, Below, Left, Right }` (serde snake_case); consts `DISTANCE_MIN = -0.5`, `DISTANCE_MAX = 3.0`;
  `LineDraft`, `DraftKind { Single, Repeat, Sum }`, `DraftState { Thinking, Proposed, Question, Unplaced }`,
  `DraftQuestion { text: String, choices: Vec<String> }`, `DraftTurn` (DR.6); `ViewExample`, `ExampleState { Generating,
  Ready, Failed }`, `ExampleSource { Style, Reference, Piece }` (EX). Validation texts §4.9.
- `services/dimension_guide.rs` (`DimensionGuideService`): `drafts(view_id, set_id)`, `draft_add(NewDraft)`,
  `draft_update(id, DraftPatch)`, `draft_remove(id)`, `draft_confirm(id, spec) -> Confirmed`, `line_move(view_id, set_id,
  dimension_id, spec) -> Confirmed`; `Confirmed { guide: DimensionGuide, set_view: Option<GuideSetView>, line_id: i64 }`
  (DR). `view_remove`, `dimension_remove`, `TemplateRulesService::rule_delete` extended by DR.8's cascades.
- `ports/store.rs`: the draft and example methods the service and research need (`guide_drafts`, `guide_draft_*`,
  `view_example_*`), implemented in infra.
- `events.rs`: `AppEvent::GuideExampleChanged { view_id: i64, container_id: i64 }`, `AppEvent::GuideDraftsChanged {
  view_id: i64 }` (VA3a; the second emitted from VA4a's calls too).

### 4.4 Storage (`crates/infra/src/sqlite/ensure.rs`, new fn `ensure_view_setup_tables`, called beside `ensure_guide_set_tables` in `store.rs` `open_with_default_shape`) — VA3a
```
CREATE TABLE IF NOT EXISTS dimension_view_examples (
  view_id INTEGER NOT NULL, container_id INTEGER NOT NULL, state TEXT NOT NULL, drawing_sha TEXT,
  source TEXT, reason TEXT, run_id INTEGER, updated_at INTEGER NOT NULL, PRIMARY KEY(view_id, container_id));
CREATE TABLE IF NOT EXISTS dimension_line_drafts (
  id INTEGER PRIMARY KEY, view_id INTEGER NOT NULL, set_id INTEGER, line_id INTEGER, dimension_id INTEGER,
  sum_of TEXT NOT NULL DEFAULT '[]', kind TEXT NOT NULL, placement TEXT NOT NULL, side TEXT NOT NULL,
  a_x REAL NOT NULL, a_y REAL NOT NULL, b_x REAL NOT NULL, b_y REAL NOT NULL, a_words TEXT, b_words TEXT,
  state TEXT NOT NULL, sentence TEXT, question TEXT, add_field TEXT, part TEXT, reason TEXT,
  history TEXT NOT NULL DEFAULT '[]', created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS dimension_line_drafts_view ON dimension_line_drafts(view_id);
```
SQL in `crates/infra/src/sqlite/guide.rs` (drafts, examples). Example drawings are files of `GuideFiles`
(`crates/research/src/illustrator/files.rs`, the reference drawings' folder), named by SHA-256 of the PNG.
`p01_storage_identity.rs`'s exact table list gains the two tables (declared addition, VA3a).

### 4.5 Research (`crates/research/src/`) — VA3a, VA4a, VA5a
- `domain.rs`: `RunTrigger::Setup` (stored `setup`); `Stage::Setup` (stored `setup`), `Stage::Example` (stored
  `example`). `spending.rs` `Source::of` unchanged (`Setup` → `Research`).
- `ports.rs`: `ImageEditRequest.photo` becomes `source: EditSource`; `EditSource::{Photo(ResearchImage), File(String)}`
  (`File` = a SHA-256 of `ResearchFiles`); the gateway's record writes `{"photo": {"image_sha256": …}}` for `Photo` and
  `{"file": {"image_sha256": …}}` for `File` (SR.4). Callers: `gateway.rs` (~122, ~150), `fakes.rs` (~678, ~696),
  `adapters/openai/images.rs` (~74–100), `illustrator/run.rs` `style_call`.
- `illustrator/setup.rs` (new): example drawings (EX), the outline (SN.1), lines on the example (OE), the rule choice
  (RC), the render and sample values (SV), the setup call (SC, VA4a), Try on (TO, VA5a). `illustrator/example.rs` (new,
  VA5a): the example call for pieces (XC).
- `illustrator/api.rs` `IllustratorApi` gains (VA3a) `example_get`, `example_sources`, `example_begin`,
  `example_finish`, `example_use`, `example_outline`, `lines_on_example`, `rule_for`, `example_render`,
  `sample_values`; (VA4a) `assistant_status`, `setup_begin`, `setup_finish`, `setup_answer`, `setup_by_hand`,
  `setup_fix`; (VA5a) `try_candidates`, `try_on`. Signatures in VA3a/VA4a/VA5a plans.
- `illustrator/config.rs` `IllustratorModels` gains `setup: TextModel` and `example: TextModel`, each default
  `{model: "gpt-6.1-terra", effort: "medium"}` (MC-VA2 "medium"; the live test: medium steadier than low).
- Engine `crates/illustrate/src/lines.rs`: `Rule::Example` (serde `{"rule":"example"}`; placed from the `SpotMap` keys
  `example:<line id>:a` and `example:<line id>:b`, `Origin::Model`; human ends win; else `Unplaced(SpotNotFound(<line
  id>))`; `spots::spot_names` never names it); `LineSpec` gains `#[serde(default)] distance: f64` and
  `#[serde(default)] number_side: Option<NumberSide>`; `lines::NUMBER_GAP` (0.75, in font sizes);
  `lines::across_height_of(mask, ends) -> Option<f64>` (RC.4) — VA3a.

### 4.6 Commands, DTOs, services, reads (`apps/desktop/src-tauri/src/commands/view_setup.rs` new; `apps/desktop/src/services/viewSetup.ts` new)
| Command (Rust) | Service export (TS) · read-guard class · query key | Milestone |
|---|---|---|
| `view_example_get(view_id, container_id) -> Option<ViewExampleDto>` | `viewExampleGet` · READ · `qk.viewExample(viewId, containerId)` | VA3a |
| `view_example_sources(item_type, view_id: Option, container_id) -> Vec<ExampleSourceDto>` | `viewExampleSources` · READ · `qk.viewExampleSources(itemType, viewId, containerId)` | VA3a |
| `view_example_make(view_id, container_id) -> ViewExampleDto` | `viewExampleMake` · ACTION | VA3a |
| `view_example_use(view_id, container_id, source: ExampleSourceDto) -> ViewExampleDto` | `viewExampleUse` · ACTION | VA3a |
| `view_example_outline(view_id, container_id) -> OutlineDto` | `viewExampleOutline` · READ · `qk.viewOutline(viewId, containerId)` | VA3a |
| `view_lines_on_example(view_id, set_id) -> Vec<ExampleLineDto>` | `viewLinesOnExample` · READ · `qk.viewLines(viewId, setId)` | VA3a |
| `view_example_render(view_id, set_id, highlight) -> String` | `viewExampleRender` · ON_DEMAND | VA3a |
| `view_drafts(view_id, set_id) -> Vec<LineDraftDto>` | `viewDrafts` · READ · `qk.viewDrafts(viewId, setId)` | VA3a |
| `view_draft_add(view_id, set_id, draft: NewDraftDto) -> LineDraftDto` | `viewDraftAdd` · ACTION | VA3a |
| `view_draft_update(id, patch: DraftPatchDto) -> LineDraftDto` | `viewDraftUpdate` · ACTION | VA3a |
| `view_draft_remove(id) -> ()` | `viewDraftRemove` · ACTION | VA3a |
| `view_draft_confirm(id) -> ConfirmedDto` | `viewDraftConfirm` · ACTION | VA3a |
| `view_line_move(view_id, set_id, dimension_id, a: EndDto, b: EndDto) -> ConfirmedDto` | `viewLineMove` · ACTION | VA3a |
| `view_assistant_status() -> AssistantStatusDto` | `viewAssistantStatus` · READ · `qk.viewAssistant()` | VA4a |
| `view_setup_ask(draft_id) -> LineDraftDto` | `viewSetupAsk` · ACTION | VA4a |
| `view_setup_answer(draft_id, answer: SetupAnswerDto) -> LineDraftDto` | `viewSetupAnswer` · ACTION | VA4a |
| `view_setup_by_hand(draft_id) -> LineDraftDto` | `viewSetupByHand` · ACTION | VA4a |
| `view_setup_fix(view_id, set_id, dimension_id, illustration_id, at: EndDto) -> LineDraftDto` | `viewSetupFix` · ACTION | VA4a |
| `view_try_candidates(view_id, set_id) -> Vec<TryCandidateDto>` | `viewTryCandidates` · READ · `qk.viewTryCandidates(viewId, setId)` | VA5a |
| `view_try_on(view_id, set_id, illustration_ids) -> Vec<TryResultDto>` | `viewTryOn` · ACTION (paid) | VA5a |
Every command except `assistant_status` (AV: it answers `{available: false, reason: 'no_research'}`, a status, never a refusal; v6) answers `research_unavailable` when the app has no illustrator (HD5, as the guide commands do: the
`id2_c29c_…` list in `apps/desktop/src-tauri/src/lib.rs` gains them). Commands are registered in `lib.rs`'s
`collect_commands!`; bindings regenerated (`cargo test -p psm-desktop export_bindings`). `viewSetup.ts` also exports
`onGuideExampleChanged` and `onGuideDraftsChanged` (class EVENT, as `onIllustrationsChanged`). The window's bridge
(`apps/desktop/src/lib/query/bridge.ts`) invalidates `qk.viewExample(view, container)` and every
`qk.viewExampleSources(*, *, container)` on
`guide_example_changed`, `qk.viewDrafts(view, *)` and `qk.viewLines(view, *)` on `guide_drafts_changed`.

### 4.7 Log lines (never a key)
`view_setup.example view=<id> shot=<container> source=<style|reference|piece> state=<ready|failed> calls=<n>` ·
`view_setup.asked draft=<id> state=<proposed|question|unplaced> calls=1` · `view_setup.confirmed view=<id> line=<id>
rule=<extent|gap|parts|example|spots> proposed=<true|false> changed=<true|false>` (M-VA1: `changed` = the confirmed
line differs from the assistant's last proposal; M-VA3 is read from a view's first `view_setup.example` and last
`view_setup.confirmed` timestamps) ·
`illustrator.example lines=<n> found=<k> illustration=<id>` (M-VA2) · `view_setup.tried view=<id> drawings=<n>
calls=<n>`.

### 4.8 Test stems
Rust: `crates/illustrate/tests/engine/va3a_lines.rs`; `crates/testkit/tests/suite/illustrator/{va3a_drafts.rs,
va3a_examples.rs}`; `crates/research/tests/engine/{va3a_example.rs, va3a_setup_reads.rs, va4a_setup_call.rs,
va5a_example_call.rs, va5a_try_on.rs}` (each with its `mod` line). UI: `apps/desktop/src/components/settings-kit/
__tests__/{va1_controls, va1_containers, va1_shell, va1_assistant}.test.tsx`; `apps/desktop/src/features/settings/
__tests__/{va2_measurements, va2_measurements_sets, va3b_new_view, va3b_views_page, va3b_drawing, va3b_line_card,
va3b_sets_and_preview, va4b_proposals, va4b_questions, va5b_try_on}.test.tsx`, `dimensions/__tests__/snap.test.ts`;
`apps/desktop/src/lib/query/__tests__/va3a_bridge.test.ts`; the desktop crate's command rows in `apps/desktop/src-tauri/
src/lib.rs`'s test module (as `id2_c29c`).

### 4.9 Texts (exact; UI and refusals)
- SaveStatus: `Saving…` · `Saved` · `Undone` · `Not saved` (with QuietButton `Retry`); UndoButton title
  `Undo the last change (⌘Z)`.
- Measurements: the `+ Add from the shop` menu with nothing to offer: `All shop fields are added.` (every eligible
  field is a measurement) · `No shop fields yet: set up Shopify first.` (the shop has no eligible field; VA3b, carried
  from the VA2 review).
- Views: canvas hint `Drag across the drawing where a measurement belongs. Rough is fine.`; armed add button
  `Drawing <name>… (Esc to cancel)`; menu footnote `Or just draw on the example; the assistant works out what it
  measures.`; New view note `A shot can feed several views.` (only when the shot feeds another view) and `Creating makes
  an example drawing in the house style: a few seconds, about 3¢.`; reuse offers `Use the kept drawing (free)` ·
  `Use the drawing of <sku> (free)`; canvas tools `Redraw example · about 3¢`, `As published`, `Drawing` / `Shot`;
  generating title `Making the example drawing…` with cost line `About 3¢`; failed `The example drawing could not be
  made: <reason>` + `Try again`; legacy view (VA-D19) `Make the example drawing (about 3¢)` · `Use a drawing from a
  recent piece`; line states `Confirmed` · `Proposal to check` · `Waiting for your answer` · `Could not be placed` ·
  `Assistant is reading the line…`; unplaced line label `Pick measurement`; card `Set it by hand instead`,
  `Or answer in your words, then ↵`, `Drag the dots on the drawing to move an end`, `Delete line` (in a set `Leave out
  of this set`); set banner `Editing set "<name>" · <rule>` / `Only differences from the Original are kept: <a> added ·
  <l> left out · <c> changed on this view` / `Sets are made in Shooting templates`; row marks `Added in this set` ·
  `Changed in this set` · `Left out of this set`.
- Assistant: header `✦ Assistant`; Views `emptyText` `Select a line to edit it. To add one, use + Add line, or just
  draw on the example.`; unavailable `Assistant is off · <reason>. Everything still works by hand.` with reasons
  `you're offline` · `no OpenAI key in Settings → Research` · `today's spending limit is reached` · `research is not
  set up`; canvas hint when off `Assistant is off · <reason>. Draw a line, then pick what it measures.`; a paid button's
  title when off `Assistant is off · <reason>`; pill states `needs your answer` · `has a proposal` · `can't tell what it
  is`; card sentences: unplaced by hand `Pick what this line measures, then drag the dots onto its two ends on the
  piece.`, can't tell `I can't tell what this line measures. Pick the measurement below, then drag the dots onto its two
  ends.`; check note `The check noted: <reason>`.
- Try on: `Try on recent pieces` ↔ `← Back to the drawing`; `Try on <n> drawings`; `Uses the assistant · about ½¢ per
  drawing`; `<line> landed wrong on <piece>`; `Fix on the example`; `No recent piece of this type has a drawing from
  this shot yet.`
- Refusals (Rust, `Error::InvalidValue` text): `an end must lie on the drawing` (a coordinate outside 0..1) ·
  `the distance must be between -0.5 and 3 rows` · `the number side does not fit the line's side` · `a line drawn by
  example needs its two ends` · `this line is not waiting for the assistant` · `the example drawing is not ready` ·
  `pick a measurement first`.

## 5. Contracts (stand in for the mechanism inventory; plans implement them verbatim)

### KT — The kit (VA-D1; design README "Read this first", `SETTINGS_KIT.md`)
1. One component per kit part (§4.1); every Settings page built in this track composes them; no page module defines a
   second button, select, list row, floating card, segmented control, switch or menu (the reviewer greps the page
   folders for `<button className=` and `role="switch"` outside the kit).
2. Values from `apps/desktop/src/styles/tokens.css` variables (`--ai`, `--ai-700`, `--ai-tint`, `--danger`,
   `--danger-700`, `--shadow-sm|md|lg`, `--ease-out`, `--dur-fast|med|slow`) or the design README's literal values
   where no token exists (hover `#eceae9`, selected `#e8e6e5`, hairlines `rgba(32,30,29,.08|.12|.14|.22)`).
3. Glyphs as the design (✦ › ‹ ↶ ↑ ↓ × ▸ ▾ –) or lucide outline icons of the same weight; a navigation row's `›` is a CSS
   `::after` so the row's accessible name and `textContent` stay the category's label (existing tests read them).
4. Accessibility at the boundary the tests use: `Segmented` = `role="group"` with `aria-label` and buttons with
   `aria-pressed`; `Switch` = Radix `Switch` (`role="switch"`, `aria-checked`) with its label; `Menu` = Radix
   `DropdownMenu` (`role="menu"`, items `role="menuitem"`); `Disclosure` = a button with `aria-expanded` controlling a
   region; selects = the app's `ChoiceSelect`/Radix `Select` (`role="combobox"`); `Dialog` = `components/ui/dialog`
   restyled (560 px, radius 14); `ItemList` rows are buttons with `aria-current="true"` when selected.
5. One primary per context: a page or card renders at most one `PrimaryButton` at a time (rows assert it where a
   context has a primary: New view dialog, the proposal card, Try on).

### SH — The Settings shell (VA-D2; design README §1–§2)
1. `SettingsShell` = the app header row (`features/shell/PageHeader.tsx`, title `Settings`, `Health` and the
   conversations button as today) + `SettingsNav` + page slot. As built (VA1): `SettingsShell({header, nav, children})`
   is a frame only; the state `{category, subPage, params}` (`params`: `itemType`, `viewId`, `setId` for Dimensions)
   lives in `features/settings/SettingsPage.tsx`, which builds the nav's `detail` and the page slot from it (v2 fold).
   The hash route stays `#/settings` (`lib/routes.ts`).
2. Level 1 = the 13 categories in today's order (`SettingsNav.tsx` `sections`, the design's list too): Capture One, Camera, Phone, Export and previews, Shopify, Pricing,
   Storage, Research, Writer, AI spending, Shooting templates, Dimensions, Illustrator; Research, Writer, AI spending
   and Illustrator are listed only when research is set up (today's rule, `SettingsNav.tsx` ~44). `<nav aria-label=
   "Settings sections">` with one button per category named by its label; the selected one has `aria-current="page"`.
   Start category: the requested one (`takeRequestedSection`), else Capture One.
3. A category **with** a Level 2 config slides to Level 2 (a 200 % track, `translateX(-50%)`, 420 ms `--ease-out`;
   the nav carries `data-level="1"|"2"`); `‹ Settings` slides back. Level 2 items: `link` (label, optional count),
   `group` (12 px label), `rich` (name + sub), `add` (`+ …`), optional `scopePicker` (a `QuietSelect`). Only Dimensions
   has one in this track (VA2, VA3b).
4. A category **without** Level 2 renders its old content in the page slot, full width, **unchanged**: the
   `LegacyPages` sections stay mounted together inside the one form as today (the active one shown by `data-active`),
   keep their `data-section` / `data-active` attributes, their saving behaviour and texts; the
   shared form's Save footer shows for Capture One, Camera, Export and previews, Shopify only (today's rule); the
   unsaved-changes leave guard (`setLeaveGuard`) unchanged.
5. `openSettingsSection(category)` keeps its contract (`features/settings/SettingsNav.tsx`): on Settings it switches
   category (Level 1); elsewhere it opens Settings on it.
6. The kit's `SettingsNav` props: `{items: NavItem[]; active: string; onSelect(id): void; detail: Level2 | null}`;
   `NavItem = {id, label}`; `Level2 = {title: string; onBack(): void; scope?: {label: string; value: string; options:
   {value, label}[]; onChange(value): void}; items: Level2Item[]}`; `Level2Item = {kind: 'link', id, label, count?,
   active?, onSelect()} | {kind: 'group', label} | {kind: 'rich', id, name, sub, active?, onSelect()} | {kind: 'add',
   label, onSelect()}`. Level 2 shows when `detail` is not null.

### LY — The 924 × 640 budget (VA-D7; design README "Screen layout")
At a 924 px wide window: nav `clamp(190px, 17vw, 230px)` = 190 px; side panel `clamp(290px, 26vw, 340px)` = 290 px;
the main column `flex: 1; min-width: 0` = 924 − 190 − 290 − 2 px hairlines = 442 px; the canvas `width: min(100%,
(100cqh − 36px) × 800/520, 960px)` (1080 px for a view whose drawing is wider than 1.8:1) inside a `container-type:
size` stage, so the drawing is always fully visible; the page header `flex-wrap: wrap`. At 640 px high the app header
(56) + page header (52, or two wrapped rows of 52) leave ≥ 480 px for the stage. Nothing has a fixed width above these
values; `overflow-x` is never set to `scroll` on a page column. The reviewer reads these declarations; the try-out
checks them at the smallest window.

### AS — The Assistant container (MC-VA5, VA-D4)
1. `AssistantProvider` wraps every route's tree in `App.tsx` (the `withConversations` wrapper), so `Assistant` is
   mounted once per window (`position: fixed; right: 16px; bottom: 16px`; z-index above page content and below
   dialogs and toasts).
2. `registerAssistant(page: string, r: Registration) -> () => void` and the hook `useAssistantRegistration(page, r)`
   (registers on mount, re-registers on change, unregisters on unmount). `Registration = { contextLabel: string;
   emptyText: string; unavailable: string | null; pending: AssistantItem[]; selection: string | null;
   select(itemId: string): void; renderSubject(itemId: string): ReactNode; renderBody(itemId: string | null):
   ReactNode }`; `AssistantItem = { id: string; name: string; state: 'question' | 'proposed' | 'unplaced'; at: number }`.
   MC-VA5's `renderSubject(selection)`/`renderBody(selection)` take the selection; `select` is how "opening on a pill
   selects its item on its page"; `unavailable` replaces `emptyText` (VA-D17).
3. No registration → nothing rendered (VA-D4 card 2). With registrations: folded = the 48 px circle (`aria-label=
   "Assistant"`), at 75 % opacity when the shown registration's `unavailable` is set; **badge** = the sum of `pending`
   lengths over all registrations (hidden at 0); **pill** = the item with the greatest `at` over all registrations
   (name + state words §4.9); clicking the pill opens the card, calls that registration's `select(id)`.
4. Open = the 340 px card: sticky header (`✦ Assistant`, the shown registration's `contextLabel`, `–` minimise), the
   subject row (`renderSubject(selection)` when a selection exists), then `renderBody(selection)`; with no selection the
   body shows `unavailable ?? emptyText` above `renderBody(null)`. The shown registration = the most recently registered.
5. Open/fold: the card opens when the shown registration's `selection` changes to a non-null value different from the
   previous one, or when the pill is clicked; it stays open until `–`; `pending` changes never open it (VA-D4 "never
   forces itself open"). Esc folds the card when it is the topmost layer (VA-D18).

### UD — Always saved, ⌘Z (MC-VA6, VA-D3)
1. `useSaveStatus()` → `{status: 'idle'|'saving'|'saved'|'undone'|'failed', track(promise, retry?, outcome?), retry}`
   (as built, VA1: `outcome` is `'saved'` by default, `'undone'` for an undo's commands; `retry` is the failed save's
   retry or null; `SaveStatus {save}` takes this handle, `UndoButton {stack}` the stack below, `PageHeader {title,
   onRename?, source?, children}`): `saving` while any
   tracked save is pending; `saved` when the last pending one answers; `undone` after an undo's commands answer;
   `failed` when a save is refused or fails: `SaveStatus` shows `Not saved` and `Retry` (calls the failed save's
   `retry`); the edited value stays on screen (the page does not roll back on failure).
2. `useUndoStack(save)` → `{push(entry), undo(), canUndo, clear()}` (as built: pass the page's `useSaveStatus()`
   handle so an undo shows `Undone` / `Not saved`; ⌘Z is skipped while a `[role="dialog"]` is open, VA2 task 6); `entry = {label: string, undo: () => Promise<void>}`;
   at most **40** entries (the 41st push drops the oldest; VA-D3 "≥ 40"). `undo()` pops the newest and runs it through
   `track`; a failed undo shows `failed` and the entry is **not** pushed back. ⌘Z (`metaKey && key === 'z'`, no shift) on
   the page runs `undo()` unless focus is in an `input`, `textarea`, `select` or `[contenteditable]` (the field's own
   undo); `UndoButton` runs it too and is disabled (opacity .4) when `canUndo` is false.
3. **An entry is the inverse command(s) of one change, computed from the state the page showed before it** (never a
   snapshot of the whole guide: the guide has no replace that keeps ids, and `view_remove` deletes illustrations). The
   inverse addresses dimensions by `attribute_key` and lines by `(view_id, attribute_key)` or the sum's member keys,
   resolved to ids from the page's current guide **when the undo runs** (an id changes when an undo re-adds a row).
4. The inverse of each change (enumerated; a change not listed pushes nothing):
   | Change | Inverse |
   |---|---|
   | dimension label / hint / required | `dimensionGuideDimensionUpdate` with the previous three values |
   | dimension field (LC4) | `dimensionGuideDimensionField` with the previous key |
   | dimensions order (↑/↓) | `dimensionGuideDimensionsReorder` with the previous order |
   | dimension added | `dimensionGuideDimensionRemove` of it (it has no line yet) |
   | dimension removed **without** lines (no dialog) | `dimensionGuideDimensionAdd(key)`, then `…DimensionUpdate` (label, hint, required), then `…DimensionsReorder` (previous order) |
   | view name / view shot | `dimensionGuideViewUpdate` (or the set's `…SetViewUpdate`) with the previous name and shot |
   | line spec (Measures kind, Drawn, Fine placement, ends moved, ↑/↓ rows: one entry for the pair) | `…LineSet` / `…SetLineSet` with the previous spec(s) |
   | line confirmed from a draft | remove the line (`…LineRemove`; in a set `…SetLeaveOut` of an added line deletes it) and `viewDraftAdd` of the previous draft's content |
   | line removed (⌫, ×) | `…LineSet` with the previous spec (or `…LineSumAdd` + `…LineSet` for a sum) — a new id; in a set: `…SetRestore` |
   | set: leave out of an Original measurement / restore / set's own dimension added | `…SetRestore` / `…SetLeaveOut` / `…SetLeaveOut` |
   | set: leave out of a measurement **the set added** (`set_leave_out` deletes it) | `…SetDimensionAdd(set, key)` when no line of the set draws it; drawn by the set's lines → nothing pushed, the stack is **cleared** (v3) |
   | draft edited / removed | `viewDraftUpdate` with the previous fields / `viewDraftAdd` of its content |
5. Not undoable (the stack is **cleared**, `UndoButton` disabled): a removal confirmed in a `Dialog` (a dimension used by
   lines, a view), a paid action (example drawing made, Redraw, Try on, a setup turn), and a change of scope (item type,
   set, view): the stack belongs to one page, one item type, one set and one view.
6. Text fields (title, name, hint) save on blur and on Enter, and 600 ms after the last keystroke; an unchanged value
   saves nothing; an empty view name reverts to the saved one; an empty measurement name or hint clears it (`null`:
   the field's label shows, as today's `DimensionRow`).

### SR — Settings runs (08A §9 pattern; 08B MC-A8, MC-A9)
1. Every call this track makes (example drawing, setup turn, example call in Try on) belongs to a **finished run of
   trigger `setup`** created for that call, as `browse.rs` `browse_run` creates one: `session_id` 0, `item_id` 0, state
   `finished`, `settings_snapshot` = the research config snapshot; the call goes through `CallGateway::call` (record
   before send, redaction, cost after). Example calls for **pieces** (XC) are units of the piece's `illustrate` run, not
   `setup` runs.
2. Cost: the call's cost row (`research_call_costs`) carries the run's `session_id` (0), source `research`
   (`Source::of`), stage `style` and `check` (example drawing), `setup` or `example`; it counts in today's, the month's and the total
   spending and in the day limit; session 0 is never listed among the costliest sessions (spending lists live sessions
   by id and deleted ones by number).
3. Before a call: no research engine → `research_unavailable`; no model key → AV `no_key`; `day_limit_reached` → AV
   `day_limit`; gateway `offline()` → AV `offline`; then no call is made and no run is created.
4. The example drawing's input is an owner file, not a session photo: `EditSource::File(sha)` (the shot's example file
   copied into `ResearchFiles`), recorded `{"file": {"image_sha256": …}}`, no `research_outbound` row and no eligibility
   check (IMG.4's rule for owner uploads; HD4 holds because nothing of a session leaves the Mac). Drawings sent to the
   setup and example calls are `ModelRequest.drawings` (IMG.4), `images` empty.

### AV — Assistant availability (VA-D17)
`assistant_status() -> {available: bool, reason: Option<'offline'|'no_key'|'day_limit'|'no_research'>}`, first match in
this order: no research engine → `no_research`; no model key → `no_key`; `day_limit_reached` → `day_limit`; gateway
`offline()` → `offline`; else available. Read on the Views page's open and after every setup turn and example drawing
(`qk.viewAssistant()` invalidated). Unavailable: drawn lines become drafts `unplaced` with no call; `Redraw example`,
`Make the example drawing` and `Try on` are disabled with the reason as their title; the canvas hint and the card show
§4.9's text.

### EX — The example drawing (MC-VA1, VA-D9, VA-D19)
1. **Key.** One row per `(view_id, container_id)` in `dimension_view_examples`: a view keeps the example of each shot it
   used (a set that changes the view's shot uses that shot's row); states `generating`, `ready`, `failed`.
2. **Sources** (`example_sources(view, container)`), in this order, each free: (a) the view's kept reference drawing
   (`dimension_guide_references`, 08D §8; the row records no shot, so it is offered only when `container` is the
   view's shot in the Original); (b) the drawings of the 3 most recent pieces of this item type (by `illustrations.changed_at` descending, one per
   session) that have an illustration of **any** view whose shot is `container` with a drawing (`illustrations.drawing_id`
   → `illustration_drawings.drawing_sha`; views on one shot share the drawing of its photo, so a new view can reuse
   one). `example_sources(item_type, view_id: Option, container)`: with no view (the New view dialog) only (b). Each
   source = `{kind: 'reference'|'piece', illustration_id: Option<i64>, sku: Option<String>, label}`.
3. **Use** (`example_use`): copies the source's PNG bytes into `GuideFiles` (sha of the bytes), writes `ready`,
   `source` = `reference` | `piece`, no run, no call; log `calls=0`.
4. **Make** (`example_begin` + `example_finish`): `begin` refuses `the shot has no example photo` when the container has
   no `example_path`; applies SR.3 (refused → row `failed` with AV's reason, no call); else writes `generating`
   (replacing any row for the key) and returns. `finish`: reads the shot's example file (`example_path` of the
   effective template's container), converts it to greyscale (`to_luma8`), long edge ≤ 1536, JPEG q 92, stores it in
   `ResearchFiles` (sha), creates the `setup` run, makes **one** style call exactly as a piece's first attempt
   (`run.rs` `style_call`: `style_prompt(instruction, None)`, the `illustrator.style` instruction and examples,
   `illustrator.models.style`; the palette and white clearing of CL / IC3 as a piece's), then **one** check call as a
   piece's (`run.rs` `check`: `CHECK_INSTRUCTION`, `CHECK_TEXT`, `illustrator.models.check`) with `images` empty and
   `drawings = [the greyscale photo's sha, the drawing on white (1024, q 88)]` (same order as a piece's photo-then-
   drawing; no IoU backstop: there is no cut-out). Kept: the cleared drawing as PNG in `GuideFiles`; state `ready`,
   `source` `style`; a check with findings keeps `ready` and stores the findings in `reason` (the page shows them beside
   `Redraw example`); `not_run` keeps `ready` with no reason. **No retry** of any kind (MC-VA1: "no automatic retry"; a
   piece's second style attempt on findings is not made). A failed style call / refusal / no image → `failed` with the
   gateway's text.
5. **Commands** return at once: `view_example_make` = `begin`, then `finish` on `tauri::async_runtime::spawn_blocking`,
   then `AppEvent::GuideExampleChanged`. At store open, every `generating` row is set `failed` with reason
   `interrupted` (no stuck state after a quit).
6. **Never by itself:** changing the shot's example photo, a set, or a guide edit never makes or remakes an example;
   only New view's Create, the header's shot change (VA-D9), `Redraw example`, `Make the example drawing` and `Try
   again` call `view_example_make`.
7. **Outline** = the silhouette (CL.3) of the ready example drawing; every read of geometry on the example (SN, OE, RC,
   SV) uses it, in example-drawing pixels; normalised coordinates are fractions of the drawing's width and height.

### LX — Line spec additions (VA-D12; 08D §9)
1. `{"rule":"example"}` requires `ends`; any rule may carry `ends` (the owner's drawn ends on the example, normalised,
   with the agent's `words` when given). `ends` coordinates in [0, 1] else `an end must lie on the drawing`.
2. `distance` ∈ [−0.5, 3.0] rows (absent = 0); the engine's offset = `base + step × (row + distance)`.
3. `number_side`: absent = the number on the line (today); `above`/`below` valid for `top`/`bottom` sides,
   `left`/`right` for `left`/`right`, else `the number side does not fit the line's side`; the engine moves the label's
   centre by `NUMBER_GAP × font` perpendicular to the line toward that side (screen up = above, left = left).
4. `trimmed()` drops `distance` 0 and keeps `ends` as given (rounded to 4 decimals).
5. Research hands `distance` and `number_side` to the engine spec (`place::line_spec`). Until VA5a an `example` line is
   **placed nowhere** on a piece: `Unplaced(SpotNotFound(<line id>))`, which research words `Show where "<line name>"
   goes` (the card's `needs_points` reason, `DimensionCard.tsx` ~47), and Place points places it; it is never named in the spots call (`spot_names` ignores it). From VA5a: XC.

### OE — Lines on the example (VA-D7, VA-D19)
`lines_on_example(view_id, set_id) -> [{line_id, dimension_id, name, rule, kind, ends: Option<{a, b}>, origin:
'stored'|'rule'|'reference'|'none'}]` over the effective guide's lines of the view (GS.2), in order: (1) the spec's
`ends` → `stored`; (2) else a rule line (`extent`, `gap`, `parts` with its outline segment) placed by the engine's
`place` on the example's silhouette → `rule`; (3) else the line's geometry in the view's reference drawing (KG) when
the example's `source` is `reference` → `reference`; (4) else `none` (the list shows it; the canvas does not draw it;
selecting it arms its re-placement, VA3b). No example `ready` → every line `none`. Never a call.

### RC — The rule choice (VA-D12)
Input: the example's silhouette with box `(x0, y0, x1, y1)`, the confirmed ends `a`, `b` (px), `kind`, `placement`,
`side`. `T = 0.02 × max(x1 − x0, y1 − y0)` px. "Ends match" = both ends within `T` (Euclidean) of the candidate's ends,
in either order.
1. `kind = repeat` → `parts` (part name = the draft's `part`, else the dimension's name), Outside, the line's side;
   no candidate search.
2. Horizontal (|bx − ax| ≥ |by − ay|) candidates, first match wins: (a) `extent` with side `top` (ends `(x0, y0)`,
   `(x1, y0)`), (b) `extent` with side `bottom` (`(x0, y1)`, `(x1, y1)`) — the stored side is the line's side, not the
   matched edge; (c) `gap` at `at = clamp((y1 − ȳ)/(y1 − y0), 0.01, 0.99)` (ȳ the ends' mean y) with pick
   `outermost`, then `widest`, then `nth(1)`, `nth(2)`, … `nth(k)` (k = the spans at that row).
3. Vertical candidates: (a) `extent` side `left` (`(x0, y0)`, `(x0, y1)`), (b) `extent` side `right`; no gap.
4. A matched `gap` with placement Across stores `across_height = across_height_of(mask, ends)` clamped to [0.05, 0.95]
   (the inverse of LA2 (d); `None` → absent, the default 0.5).
5. No match → `example`, with the ends and their words. Every chosen spec keeps `ends`. Placement `across` on an
   `extent` match is refused by LA's rule, so an Across horizontal line that matches only `extent` becomes `example`.
6. Deterministic: the same silhouette, ends, kind, placement and side always give the same spec.

### SN — Snapping (MC-VA4)
1. **Outline** (`example_outline`): the silhouette scaled (nearest) to a long edge of 512 px: `{width, height, rows:
   [[start, end], …] per row}` (opaque runs, inclusive, left to right).
2. Candidates for a point `p = (x, y)` in outline px: **x-candidates** = every run's start and end on row `round(y)`
   (left/right edges and the inner edges of the parts around an empty span); **y-candidates** = at column `round(x)`:
   the first and last opaque row (top and bottom edges), every last opaque row of a run of opaque pixels followed by an
   empty run going down (the underside of a part above an opening), and the outline's bottom row (the floor line).
3. `r` = 9 display px ÷ the display scale (display px per outline px). x snaps to the nearest x-candidate within `r`,
   y to the nearest y-candidate within `r`, independently; ties → the smaller value. ⌥ held → no snap. The result is
   normalised (÷ width, ÷ height).
4. The TypeScript `snapEnd` (drags, VA3b) and the Rust `setup::snap_end` (answers, VA4a) implement 1–3 identically; one
   shared table `crates/illustrate/fixtures/snap_cases.json` (new, VA3b writes it from SN's rules, synthetic outlines)
   is asserted by both test suites.
5. Points from the setup call snap after the answer (MC-VA2), never with ⌥.
6. Joins of a `parts` answer are **not** candidates in this track (no setup answer carries joins).

### SV — Sample values and As published (VA-D14)
1. **Sample value** of a measurement (`sample_values(item_type)`): the value of its attribute key on the most recent
   session (greatest `sessions.created_at`, then id) of an item of this type whose stored value for the key is valid and
   not `cleared` (DI1.3; a list: every entry valid). None → the measurement's name is drawn instead of a number.
2. **As published** (`example_render(view_id, set_id, highlight)`): the example drawing composed by
   `psm_illustrate::compose` exactly as a delivered drawing (house look, LA layout, CR35 export shape), lines from OE
   (rule lines placed on the silhouette, others at their `ends`; `none` lines not drawn), numbers from (1) through the
   same label code as a piece (`cm_label`, parts one number per entry, a sum from its members' sample values, a sum
   with a member without a sample → the sum's name); no call; a PNG path in the render cache (as `reference_render`).
   Since CR40 its extension lines carry the crossing gaps (08D §24) and a note under the example names lines that cross
   (master plan v26 XG).

### DR — Line drafts: the state object (VA-D11, VA-D12)
1. A **draft** is a line that is not (yet) a guide line: `thinking`, `proposed`, `question` or `unplaced`. A guide line is
   always `confirmed`. Readers of the guide (research, publish, sets, `illustrations_list`) never read drafts.
2. `draft_add(view_id, set_id, {a, b, dimension_id?, sum_of?, line_id?, kind, placement, side})`: ends normalised in [0, 1];
   `dimension_id` must be a dimension of the effective guide (in a set: the set's), else `NotFound`; state `unplaced`
   (by hand) — VA4a's `setup_begin` turns it `thinking`.
3. `draft_update(id, patch)`: any of `dimension_id`, `sum_of`, `kind`, `placement`, `side`, `a`, `b` (words dropped for a
   moved end), `state` (`unplaced` only), `part`; a `proposed` draft stays `proposed` (VA-D11: every part can be
   changed by hand before Accept).
4. `draft_confirm(id, spec)`: refuses `pick a measurement first` with no `dimension_id` and no `sum_of`; writes the line
   through the same validation as `line_set` / `line_sum_add` (Original) or `set_line_set` / `set_line_sum_add` (set),
   then deletes the draft — **one transaction**. The `spec` is RC's, computed by the command (`rule_for`) from the
   draft. A draft with `line_id` (a revision of a confirmed line) replaces that line's spec (same id); when its measurement
   (or sum) differs from the line's, the old line is removed and the new one written in the same transaction (a new
   id). Returns `Confirmed`.
5. `line_move(view, set, dimension, spec)` = a confirmed line's ends moved: RC again, the line's spec replaced (same id).
6. `history` = `[{kind: 'proposal'|'question'|'answer'|'by_hand'|'landed_wrong', text, at}]`, appended by VA4a only.
7. Snapping applies to `a`, `b` before they are sent (the page's `snapEnd`), never in the store.
8. **Cascades:** `view_remove` deletes the view's drafts and example rows; `dimension_remove` deletes drafts whose
   `dimension_id` is it or whose `sum_of` contains it; `rule_delete` deletes the set's drafts; a draft in a set whose
   view is left out is not listed (it stays until the view comes back).

### SC — The setup call (MC-VA2, VA-D11) — VA4a
1. `setup_begin(draft_id)`: AV first (unavailable → the draft stays/turns `unplaced` with `reason` = AV's reason, no
   call); a draft not `unplaced`/`proposed`/`question` → `this line is not waiting for the assistant`; else `thinking`.
2. `setup_finish(draft_id)`: one `setup` run, one call: stage `setup`, unit `setup:<draft id>:<turn>`, model/effort
   `illustrator.models.setup`; `drawings[0]` = the example drawing on white, long edge 1024, every confirmed line of the
   view drawn in ink and the draft's line drawn highlighted (the engine's highlight render); `input` = `{type, measurements:
   [{key, name, hint, list: bool, sample}], lines: [{name, a_words, b_words}], drawn: {a: {x, y}, b: {x, y}}, history,
   shop_fields: [{key, name}] (eligible fields not in the guide)}`; strict schema `setup_schema()` = `{state:
   "proposed"|"question"|"unplaced", field: string|null, sum: [string], kind: "single"|"repeat"|"sum", mode: "across"|
   "outside", ends: {a: {x, y, words}, b: {x, y, words}}, sentence: string, question: {text, choices: [string]} | null,
   add_field: string|null, part: string|null}` (`additionalProperties: false`, all keys required; nullable by type union).
3. **Answer accepted** (else the draft becomes `unplaced` with reason `The assistant's answer could not be used`):
   `field` ∈ the type's measurement keys or null; `sum` ⊆ them with ≥ 2 when `kind = sum`; `repeat` only for a list
   field; a `question` has 2–3 choices; `add_field` ∈ `shop_fields` keys; ends in [0, 1] → snapped (SN.5); `proposed`
   needs a field or a sum. Written: state, field, sum, kind, mode → placement, ends + words, sentence, question,
   add_field, part; history appended (`proposal` or `question`). An `add_field` answer is a question with the choices
   `Add <name>` / `Pick another measurement` (design).
4. `setup_answer(draft_id, {choice | text})`: appends `answer` to history, then 1–3 again (a new turn). `Add <name>`
   first adds the dimension (`dimension_add` / `set_dimension_add`) and sets the draft's field, then confirms nothing
   by itself (the next answer is a proposal). `setup_by_hand` → `unplaced`, history `by_hand`, no call.
5. `setup_fix(view, set, dimension, illustration_id, at)`: creates a draft with `line_id` = that line, the line's ends
   and kind, history `landed_wrong` ("landed wrong at (x, y) on <sku>"), then 1–3.
6. Never: a call while the draft is `thinking`; a confirmed line changed by a turn (only Accept writes, DR.4).

### XC — The example call for pieces (MC-VA3, VA-D13) — VA5a
1. **Which lines:** the effective guide's `example` lines of the views whose source is the drawing's photo, without
   `human` points; their view's example must be `ready` (else the line is `Unplaced(SpotNotFound)` as LX.5).
2. **One call per drawing** (the run's unit `example`, stage `example`, model `illustrator.models.example`), in the same
   run step as the spots call (DI4) and after it; input text = `transfer.py`'s instruction (recorded in the evidence)
   with `Example lines: <name>: <a words> to <b words>; …`; `drawings[0]` = the example drawing on white with those lines
   drawn and named (long edge 1024), `drawings[1]` = the new drawing on white (IMG.3); strict schema `example_schema()` =
   `{lines: [{name, found, a: {x, y}, b: {x, y}}]}` (the live test's, `transfer.py` lines 8–9).
3. **Accepted** per line: `found` and both ends within `SPOT_TOLERANCE_SHARE × max(width, height)` of a silhouette pixel
   (as DI4); stored origin `model` in the geometry; not found / missing / call cannot run → `Unplaced(SpotNotFound)`
   (`needs points`, "Show where <name> goes"). Precedence human > model > rule (MC-DI2) unchanged.
4. **Redraws:** an `example` line whose spec (ends, words) changed → GS.7 (b) treats it as a `spots` line: its stored
   model ends are kept only while its spec is unchanged; else one `place` run is queued. A value change never calls.
5. Legacy `spots` lines are untouched until their view's line is edited (VA-D13).
6. Log `illustrator.example lines=<n> found=<k> illustration=<id>` per call (M-VA2).

### TO — Try on recent pieces (VA-D15) — VA5a, VA5b
1. `try_candidates(view, set)`: the illustrations of this view (newest `changed_at` first, at most 12) whose drawing
   exists, each `{illustration_id, session_id, sku, name, drawing path}`.
2. `try_on(view, set, ids)`: for each id, in order: the drawing's silhouette; the view's effective lines placed as a new
   piece would be (rule lines by rule, `example` lines by **one** XC call per drawing in a `setup` run — no call when
   the view has no `example` line; `spots` lines unplaced, no spots call); a render of that drawing with the lines and the
   piece's own values (no file of the piece written); result `{illustration_id, path, lines: [{line_id, name, a, b,
   found}]}`. AV first: unavailable → refused with AV's reason before any call. Nothing written to `illustrations`.
   Since CR40 each `TryResult` also carries `crossings` (the pairs that cross on that piece), summed into the "cross on n
   of m pieces" note (master plan v26 XG).
3. Marks (VA5b) live in the page's state only (VA-D15 "kept while the page is open").

## 6. Delegated choices decided once (each one sentence in a narrative's "Choices made for you")
- The `›` on a Settings row is drawn by CSS, so the row's name stays the category (KT.3).
- Settings' assistant costs count in the spending totals and the day limit and are not listed among the costliest
  sessions (SR.2).
- The example drawing is made from the shot's example photo turned black and white, at most 1536 px, checked once like
  a piece's drawing and never retried by itself; what the check noticed is shown beside "Redraw example" (EX.4).
- A view keeps one example drawing per shot it used, so going back to an earlier shot costs nothing (EX.1).
- A line that only matches the outer edges but should be drawn across is drawn by example (RC.5).
- Undo goes back one change at a time, up to 40; removals you confirmed in a dialog, paid actions and switching item
  type, set or view clear it (UD.5).
- Text fields save on Enter, on leaving the field, or after a short pause in typing (UD.6).
- The Measurements page is one column as the design draws it (at most 560 px): the list, then the selected
  measurement's details under it (VA2).
- An empty measurement name falls back to the shop field's name, as today (UD.6).
- Until the Views page lands (VA3b), the Views rows in the nav open the old views editor for that item type, with its
  set bar (VA2).
- Kind follows the measurement picked (One line, One per part for a list, Sum for a sum); it is shown, and changed only
  through Measures (VA3b).
- "Drawn at" is offered for gap lines drawn across; other across lines are moved by their ends (VA3b).
- The Views group in the nav lists the views of the guide you are editing (the Original, or the chosen set's) (VA3b).
- Changing a view's shot in the page header makes that shot's example drawing (about 3¢) unless the view already has one
  for that shot (EX.6, VA-D9).
- Until drawing by example lands (VA5a), a line drawn by example asks for its points on new pieces (LX.5).
- Try on shows the 12 newest drawings of the view (TO.1).
- Moving a view, removing it and forgetting its kept drawing are in the Views page header's "⋯" menu (VA3b).
- A number can sit on the line (today's), or beside it (LX.3).
- A line drawn after arming a measurement still goes to the assistant when it is on (VA4b); asking clears ⌘Z's history
  (paid), accepting is undoable (UD.5).

## 7. Tracker and milestones
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). Current: all eight
`NOT_STARTED` (2026-12-09). Counts derived from the plan files (`grep -cE '^\| VA[0-9ab]+·C[0-9]+\([a-z]\)'` for rows;
distinct `VA…·C<n>` for criteria), 2026-12-09:
| Id | Builds | Units | Criteria | Rows | Implementer | Difficulty | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|
| `VA1_kit_and_shell` | the kit, the shell with every category, the Assistant container, save/undo helpers | 3 | 17 | 42 | fable | normal | `CR36_lines_across_and_sums` | yes: the new Settings frame, every page as before |
| `VA2_measurements` | Dimensions' Level 2, the Measurements page, always saved with ⌘Z, sets | 3 | 12 | 27 | fable | high | VA1 | yes: the Measurements page |
| `VA3a_views_backend` | spec and engine additions, example drawings, reads on the example, drafts, commands | 4 | 21 | 56 | default | high | VA2 | no screen change |
| `VA3b_views_by_hand` | the Views page by hand; the old section and editor removed | 5 | 20 | 46 | fable | high | VA3a | yes: Views on the example drawing |
| `VA4a_setup_agent` | the setup call, its turns, availability, commands | 2 | 11 | 25 | default | high | VA3b | no screen change |
| `VA4b_assistant_on_views` | proposals, questions, can't tell, pending, unavailable on screen | 2 | 7 | 17 | fable | normal | VA4a | yes: the assistant proposes and asks |
| `VA5a_drawing_by_example` | the example call for new pieces; Try on's backend | 2 | 9 | 20 | default | high | VA4b (+ §9 fixtures) | yes: new pieces drawn by example |
| `VA5b_try_on_pieces` | the Try on panel, marks, Fix on the example | 1 | 5 | 9 | fable | normal | VA5a | yes: Try on |
| **Total** | | **22** | **102** | **242** | | | | |

## 8. Environment (verified on this Mac, 2026-12-09, main checkout, while CR36 builds in it)
| What | Command (repo root unless stated) | Measured |
|---|---|---|
| Node | `node --version` | v22.22.3 |
| Frontend deps | `apps/desktop/node_modules` present | no `npm ci` needed; `radix-ui` 1.8.1, `@tanstack/react-query` ^5.108.7, `motion` 14.6.0, `lucide-react` 1.61.0, `vitest` 5.0.5, `jsdom` 26.1.0 (`apps/desktop/package.json`) |
| UI tests, Settings | `cd apps/desktop && npx vitest run src/features/settings` | 55 files, 329 tests, all passed, 13.3 s (with CR36·U4's work in the tree) |
| UI tests, query + shell | `cd apps/desktop && npx vitest run src/lib/query src/features/shell` | 16 files, 100 tests, 2.5 s; **3 failed**: `cr30_read_guard.test.ts` `cr30_c14a–c` report `dimensionGuideLineSumAdd` and `dimensionGuideSetLineSumAdd` unclassified — CR36·U3's new exports are not yet in `CLASSES` (CR36's closing gate must fix it; **VA1 starts only on a green baseline**) |
| Rust | not run by planning | `CR36_lines_across_and_sums` was building in this tree (`run_phase.sh` running); a second cargo would wait on the build lock (flow §4A). Measured values from `master_plan_illustrator.md` §8 stand: suite stem ~13 s incl. build; research engine module ~2 s after build; full suite ~9 min warm |
| Behaviour tests, one stem | `cargo test -p psm-testkit --test suite -- illustrator::va3a_drafts::` | per §4.8 stems |
| Research engine tests | `cargo test -p psm-research --test engine -- va3a_ va4a_ va5a_` | — |
| Engine tests | `cargo test -p psm-illustrate --test engine va3a_` | — |
| Bindings | `cd apps/desktop && npm run build && cd ../.. && cargo test -p psm-desktop export_bindings` | regenerates `apps/desktop/src/services/bindings.ts` |
| Dev app on scratch data (try-outs) | `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-settings-dev npm run tauri -- dev` | — |
Closing gate of VA3a, VA4a, VA5a, once, one command after the other, never in the background, never piped into `head`:
`cd apps/desktop && npm run build` · `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` ·
`cargo fmt --all -- --check` · `cd apps/desktop && npm run typecheck` · `npm test`. Of VA1, VA2, VA3b, VA4b, VA5b: §3
Closing gate. If reality disagrees with this table, the session updates it.

## 9. Sequencing
`VA1_kit_and_shell` → `VA2_measurements` → `VA3a_views_backend` → `VA3b_views_by_hand` → `VA4a_setup_agent` →
`VA4b_assistant_on_views` → `VA5a_drawing_by_example` → `VA5b_try_on_pieces`, strictly. VA1 needs
`CR36_lines_across_and_sums` APPROVED (same tree, the same guide spec and `DimensionLineEditor.tsx` it edits) and a green
`cr30_read_guard.test.ts`. A run that stops: after VA1, the new Settings shell with every page as before; after VA2, the
Measurements page; after VA3a, nothing new on screen (the old views editor still works); after VA3b, Views by hand on
the example drawing; after VA4a, nothing new on screen; after VA4b, the assistant proposes and asks; after VA5a, new
pieces drawn by example; after VA5b, Try on.

**Before launching VA5a (orchestrator, paid ≈ $0.02, owner-approved class of the 2026-12-09 live test):** capture the
example call's answers once, with the live test's script, into `crates/illustrate/fixtures/responses/example/` (new):
`python3 tools/spikes/view_assistant/transfer.py <example png> <target png> "<name>: <a words> to <b words>|…" medium
<out>` (lines joined by `|`, as the script splits them; the words are the ones the example's lines were drawn between)
for the three pairs
(`table_main` → `table_extended`, `chest_front` → `sideboard_front`, `chest_front` → `cabinet_front`; the example images
are the fixture drawings with their lines drawn by `cargo run -p psm-illustrate -- draw --drawing
crates/illustrate/fixtures/drawings/<name>.png --view <view.json> --out <png>`, the view JSON of extent bottom
("Width"), extent right ("Height") and gap at 0.10 ("Leg gap")); keep, per pair `<example>__<target>`, the example
input PNG (`.input.png`), `<out>.json` (the script's `{answer, usage}`) and `<out>.png` (its overlay), and add a line to
`crates/illustrate/fixtures/README.md`. VA5a's rows replay these files; its plan gates on their presence.
**The setup call (VA4a) has no live recording** (the 2026-12-09 test covered the example call only): its rows use
answers built to our strict schema `setup_schema()` (a strict schema answer has exactly that shape), each named in the
test; its first live answers come from the VA4b try-out (logged, `view_setup.asked`), and M-VA1 measures it.

## 10. Log
- **v1 (2026-12-09, planner).** Created from 08E (RATIFIED E21) and the planning prompt
  `prompts/reviewer/settings_plan_r1.md`. Planning findings beyond the book: the guide has no snapshot restore that keeps
  ids (undo is inverse commands, UD.3); `ImageEditRequest` accepts only a session photo (EX needs `EditSource::File`);
  the gateway needs a run (SR: `setup` runs, session 0); lines without a measurement cannot live in
  `dimension_guide_lines` (`UNIQUE(view_id, dimension_id)`, DR drafts); the engine draws no number beside the line and
  no extra distance (LX.2–LX.3); legacy `spots` lines have no ends on a new example (OE (3)–(4)); jsdom cannot check the
  924 × 640 layout (§3); the live test's answers are not in the repository (§9 capture).
- **v2 (2026-12-09, orchestrator, after VA1 review r1).** SH.1: the shell is a frame; the category / sub-page / params
  state lives in `SettingsPage` (reviewer note 3). UD.1, UD.2: the built signatures (note 4). ⌘Z while a dialog is open
  → VA2 task 6 (note 5). The Assistant registration's render loop and Esc order → VA3b tasks 1 and 4, the first page
  that registers (notes 1–2; the reviewer routed them to VA4b, but VA3b registers first and tests the Esc order, C16(c)).
- **v3 (2026-12-09, orchestrator, after VA2 review r1).** UD.4: the set row split (a measurement the set added is
  deleted by `set_leave_out`; inverse `…SetDimensionAdd`, or the stack cleared when the set's lines draw it; note 1).
  VA2's three candidate tests (`va2_c5d…` UD.6 pause, `va2_c10d…` add in a set, `va2_task6…` ⌘Z in a dialog) are
  accepted as VA2 rows retroactively: each guards a contract line (note 5). Notes 3, 4, 6, 7 → VA3b "Carried from VA2".
  Note 2 (a set's own measurement drawn by the set's lines goes without a question) is the owner's, in VA2's narrative.
- **v4 (2026-12-10, orchestrator, after VA3a review r2).** Decisions on the reviewer's orchestrator routes
  (`backlog_settings/VA3a_views_backend.md`): RC.4 — an Across gap's two drawn ends that differ in y take their mean y
  for `across_height` (as RC.2 (c) does for `at`); EX.4 — a refusal before any call (`no_key`, `day_limit`, `offline`)
  leaves a `ready` row for the key as it is (the refusal is reported, not stored over it); `view_line_move` keeps the
  line's `part`, `direction` and `flip` like `row`; As published draws a legacy Across gap line through the rule path
  (its across height). Deferred to VA5a planning: a legacy `parts` line's place on the example (OE (2) "its outline
  segment" is not defined; until then it opens as "Place it on the drawing") and splitting a parts line per part on As
  published. All carried as VA3b "Carried from VA3a".
- **v5 (2026-12-10, orchestrator, after VA3b review r1).** UD.1: a change dropped because the scope changed (item type,
  set, view) is not tracked at all: the header keeps its status, no `Not saved`, no Retry (note 4). "Editing off" under
  As published (note 6) stays as built: the card and ⌫ still edit and the picture is made again; the owner can say "no
  editing while As published is on" (VA3b narrative). Notes 1, 3, 4, 5 → VA4b "Carried from VA3b"; note 7 none.
- **v6 (2026-12-10, orchestrator, VA4a implement r1 BLOCKED).** §4.6 vs AV: `assistant_status` is the one VA4a command
  that answers when the app has no illustrator: `{available: false, reason: 'no_research'}` (the page must say why the
  Assistant is off, VA-D17); every other VA4a command still answers `research_unavailable` (C11(b) covers those). The
  three `psm-illustrate` Vision tests that failed to load the ANE model in the closing suite are environmental (no
  Vision code changed); the reviewer re-runs them once and records the result.
- **v7 (2026-12-10, orchestrator, after VA4a review r2).** SC.3: `sum` is non-empty only with `kind: sum` and
  `dimension_key` only with `kind: single`/`parts`; any other mix is refused (the line becomes `unplaced`), never
  guessed. SN.5: an answer end in the picture's margin stays refused for now (owner may say "pull ends outside the
  drawing back onto its edge", VA4a narrative). VA4a notes on `thinking` after a quit, By hand during a turn, the turn
  number, the `calls=1` log line and C6(b)'s snap test → VA4b "Carried from VA4a"; `setup_render`'s copied loop →
  VA5a at its next touch; `GuideDraftsChanged` is emitted twice per turn (VA4b's tests must not count on one).
- **v8 (2026-12-10, orchestrator, after VA4b review r1).** A failed or interrupted turn's reason on the card, and a
  `thinking` draft freed on the command's `Err` → VA5a "Carried from VA4b". Process (§3): the closing gate's
  `cargo test --workspace` may be run per crate when one command exceeds 10 minutes; the handoff lists each run.
- **v9 (2026-12-10, orchestrator).** §9 capture done (29acecf1, owner-approved, ≈ $0.02): three pairs in
  `crates/illustrate/fixtures/responses/example/`. Deviation: `table_main`'s Leg gap at 0.10 finds no opening
  (`NoEmptySpan`), so the table pair's view JSON has the gap at **0.30** (chest pairs keep 0.10); VA5a's fakes use the
  pair's own value. The example inputs are flattened on white (the CLI writes transparent WebP).
- **v10 (2026-12-10, orchestrator, after VA5a review r1).** XC.4 holds as written: an `example` line not found on a
  piece is asked again only when **that line's** spec changed, not at every edit of its view (reviewer note 2; the
  narrative's "ask again only when I change that line" becomes the built behaviour, fixed in VA5b). Card words for AV
  codes and Try on's line names → VA5b. Process (§3): the closing gate runs `cargo test --workspace --no-fail-fast`.
