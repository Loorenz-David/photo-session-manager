# Corrections of 28 November — master plan (v1, 2026-11-28)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, environment §7) and wins
over it on a name listed here. Process: `docs/process/flow.md` §10 (milestones of units) with the deltas of §3.
Planner: Claude Opus 5.5 (`pipeline-planner`), from book changelog **A35** (`docs/intention/book/16_changelog.md`; the
book is RATIFIED 2026-10-24, A35 recorded with the owner's answers of 28 Nov) and the amendments that point to it
(`08A` §7, §8, §9; `08B` MC-A4; `07` §Publish; `07A` MC-10; `04` S-H). Branch `feature/corrections`, worktree
`~/Desktop/Developer/Photo-Session-Manager-corrections` (from `origin/main` at `3428c782`). Running log:
`docs/implementation/STATUS_corrections.md` (the orchestrator's).
**v2 (2026-11-29, planner Opus 5.5, plan round 2):** the fourth milestone `CR4_photo_numbers_and_paid_cost` from the
**A35 follow-up (10), (11)** (owner 2026-11-29, after the CR3 review); amends §5 EK1 and SP, adds EK1A, §4.5, and the
CR4 rows of §3, §4.4, §6, §7, §8, §10.

## 1. Goal
Build A35 (1)–(9): the owner's corrections after daily use of research, the search window and publishing. Semantics live
in A35 and the chapters it amends; §5 below is what A35 leaves to planning: the exact rules of the mechanisms that can
fail silently. Where A35 and this file differ, A35 wins and this file is amended. **v2:** also the A35 follow-up
(10) one numbering for photos and (11) paid AI cost stays counted (milestone CR4).

**Not in this track:** live preview (10J untouched); the phone; a Claude Design prototype (owner: "a simple and straight
forward design using what we already have": existing components and tokens only, `docs/intention/evidence/design_handoff.md`);
the export of research files (MC-A11) does not gain the evidence kind; the measuring tape (10I, parked).

## 2. Sources of truth (additions to `master_plan.md` §2)
| Content | Where |
|---|---|
| What each correction means | changelog A35 (1)–(9) and the amended chapters named above |
| Exact rules of this track's silent-failure mechanisms | §5 of this file (HD, BP, SP, ZM, RL, SL, PN, PM, EK) |
| Names (commands, DTOs, settings keys, tables, files, test stems) | §4 of this file |
| Phase-local tasks, criteria, Review log | `plans/CR1_quick_fixes.md`, `plans/CR2_search_window.md`, `plans/CR3_photos_while_checking.md`, `plans/CR4_photo_numbers_and_paid_cost.md` |
| Run order | `docs/implementation/phases_corrections.txt` |
Fold-back rule: a semantic change amends the book (the orchestrator, with the owner); a name or contract change amends
this file; a phase plan is never patched into divergence. Two book rows this track makes stale are listed in §8 (the
orchestrator folds them).

## 3. Process deltas (flow §10 applies; these add to it)
- **Perimeter rule (orchestrator 2026-11-28, after CR1 implement r1 BLOCKED on file lists; applies to CR1–CR3).** A unit's
  **Files** list is the expected perimeter, not a fence. An implementer may also edit (a) a constructor, `impl`, `mod`
  line, registration or re-export elsewhere that the compiler requires because of a declared change (e.g. a new struct
  field's other initialisers), and (b) an existing test or mock outside the list that fails **only** because of a
  declared addition (a new table in an exact table list, a new export missing from a module mock, a new DTO field in a
  fixture), without changing what it asserts about behaviour. Each such file is listed under **Deviations** with one
  line why. BLOCKED stays for a contradiction with A35/the book/§5, or a change of behaviour outside the milestone.
- **No mechanism-inventory session** (owner, planning prompt). §5 stands in for it, as `master_plan_live.md` §5 did: one
  contract per silent-failure mechanism, each with its invariant. Trace cells cite A35 (n), the contracts of §5, the
  book's contracts (`MC-A4`, `MC-A8`, `MC-A9`, `MC-A10`, `MC-A11`, `MC-10`, `MC-13`, `MC-30`, `MC-5`, `MC-4`), and
  `[rule]` only for rendering rows (design handoff).
- **Three milestones of units** (owner): `CR1_quick_fixes`, `CR2_search_window`, `CR3_photos_while_checking`. One
  implementer session works the units in order with a `CHECKPOINT (not approved):` commit after each, then **one**
  review, one fix budget, one narrative per milestone. Recorded reason for more than 8 criteria per milestone (charter):
  the owner asked for three build milestones; every unit stays ≤ 8 criteria.
- **Implementer: Codex, the runner default, for all three.** No plan carries `implementer: fable` (owner: "we use codex
  for implementing"). CR3 is `difficulty: high` (the runner gives Codex effort `high`).
- **CR4 (v2, 2026-11-29).** A fourth milestone of two units (A35 follow-up (10), (11); the owner: "after those two we
  will be ready"), `depends_on: [CR3_photos_while_checking]`, `difficulty: medium`, projection off (every fixture is
  our own shape: our requests, our output schema answered by the fake model, our ledger; the one external fact, OpenAI
  strict schemas accepting `description`, has no row and is stated in the plan's Notes). **Implementer: Claude**: the
  orchestrator launches with `PSM_IMPLEMENTER=claude` (owner 2026-11-28 "you can continue using claude"); the plan sets
  no `implementer:` key. CR4 needs no other backlog item.
- **Projection off for all three.** Reason: every criterion fixture is this repo's own shape (our commands and DTOs, our
  structured-output schema for the model, which the fake model answers; the research harness's fakes). The externally
  owned shapes at a test boundary are grounded, not invented: WebKit's trackpad events as this app already receives them
  (pinch = `wheel` with `ctrlKey` **and** `gesturestart/gesturechange/gestureend` with `scale`, "WebKit sends both",
  `features/compose/machine.ts` rules 7 and 11, proven on this Mac in P31/P32); radix HoverCard / ContextMenu in jsdom as
  `features/sessions/HoverPreview.tsx` and `features/workspace/PhotoMenu.tsx` tests already drive them. The one native
  API (WKWebView magnification through Tauri's `with_webview`) has **no criterion row**: CR2·U1 grounds it in the
  installed source and proves it by a probe (§5 ZM2), with a fallback that changes nothing else.
- **Test runs** (flow §4, §4A, §10). While working: the unit's **Unit test commands** only. The full closing gate runs
  **once, at the end of each milestone** (all three change app files). Several testkit stems go after `--`:
  `cargo test -p psm-testkit --test suite -- <stem>:: <stem>::`.
- **Row ids** `CR<n>·C<k>(<row>)`, numbered once per milestone across its units; tests named after their row
  (`cr1_c4a_<slug>`, Rust and TypeScript alike). Reviewer notes: `docs/implementation/backlog_corrections/<milestone>.md`
  (new folder).
- **Data.** No numbered migration on this branch: new columns and tables are idempotent `ensure` steps (precedent
  `ensure_research_columns`, `psm_research::schema::ensure`), so a build of this branch opens the owner's real data and
  `main`'s migration numbers cannot collide.
- **Guide** (flow §7A): every milestone updates `docs/guide/` in the same change; each plan names the files. Where the
  code now leads the book, a row is added to `01_product.md` §Book pending updates (§8 lists the two known rows).
- **Changed earlier tests** are listed in each plan (behaviour that A35 changed). Any other changed test is a declared
  deviation in the handoff.

## 4. Names (registry; exact)

### 4.1 CR1 — header, batch publish, spending
- **Core** `crates/core/src/services/sessions.rs`: `SessionsService::row(&self, session_id: i64) -> Result<Option<SessionRow>>`
  (HD1); the per-record body of `list` moves into one private function both call. `crates/core/src/ports/store.rs`:
  `Store::session_list_record(&self, id: i64) -> Result<Option<SessionListRecord>>`; `crates/infra/src/sqlite/store.rs`
  implements it with the same per-row reads as `session_list_records` (one shared private function, so the two never
  drift).
- **Command** `session_row(session_id) -> Option<SessionRowResponse>` (`apps/desktop/src-tauri/src/commands/sessions.rs`,
  the same row type `sessions_list` returns per row; registered in `specta_builder()`); TS wrapper
  `sessionRow(sessionId: number): Promise<SessionRow | null>` in `apps/desktop/src/services/sessions.ts`.
- **Header** `apps/desktop/src/features/shell/Header.tsx`: `useSessionIdentity` reads `sessionRow`; slots
  `data-header-slot` = `details`, `arrange`, `output`, `menu`; CSS classes `header-slot-arrange`, `header-slot-output`
  in `apps/desktop/src/styles/globals.css`. `usePublish(sessionId)` takes the open session's label from `sessionRow`
  (its full-list read stays only for the bell's count).
- **Publish preview** `crates/core/src/domain/publish.rs` `PublishPreviewItem` + `name: String` (item type, else title),
  `sku: String`; the command DTO and bindings follow.
- **Batch** `apps/desktop/src/features/sessions/SessionsPage.tsx`: "Review & publish N" opens `PublishPopover` with
  `modal` and the selected ids. **Removed:** `apps/desktop/src/features/publish/BatchQueue.tsx`; `FormDialog` props
  `queueStrip`, `queueConfirm`, `publishSlot` (only BatchQueue used them; removed with it).
- **Spending** (research crate, SP): table `research_call_costs` (§5 SP1) in `crates/research/src/store.rs` `TABLES`;
  backfill in `crates/research/src/schema.rs::ensure`; `store::record_call_cost(conn, call_id)` (copies the call row's
  `run_id, stage, started_at, cost_micro_usd`; upsert), called in every transaction that sets a call's cost (beside each
  `store::add_run_cost`, `crates/research/src/gateway.rs`). New `crates/research/src/spending.rs`: `SpendingReport
  {today: Period, month: Period, total: Period, sessions: Vec<SessionSpend>}`, `Period {total_micro_usd: i64,
  by_source: [SourceSpend; 3], by_stage: Vec<StageSpend>, earlier_micro_usd: i64}`, `SourceSpend {source: Source,
  micro_usd}`, `Source {Research, Writer, SearchWindow}` (serialized `research`, `writer`, `search_window`),
  `StageSpend {stage: Stage, micro_usd}`, `SessionSpend {session_id, name, sku, micro_usd}`; pure `fn report(calls:
  &[LedgerCall], runs: &[RunCost], sessions: &[(i64, String, String)], now_ms: i64, tz: &impl TimeZone) ->
  SpendingReport` (core mechanism). `ResearchApi::spending(&self) -> Result<SpendingReport>`.
  `crates/research/src/api.rs` `RunView` + `cost_micro_usd: i64`.
- **Command** `research_spending() -> SpendingDto` (`apps/desktop/src-tauri/src/commands/research.rs`; answers
  `research_unavailable` as the other research commands); TS `researchSpending()` in `apps/desktop/src/services/research.ts`.
- **UI** new `apps/desktop/src/features/settings/SpendingSection.tsx`; `SettingsNav.tsx` section id `ai-spending`,
  label "AI spending", after Writer, shown only with research (as Research and Writer). `money()` moves from
  `features/form/WriterPanel.tsx` to `apps/desktop/src/lib/money.ts` (WriterPanel imports it; text unchanged).
  `ResearchPanel.tsx` shows the run's cost (`data-run-cost`).

### 4.2 CR2 — zoom, links, source link
- **Page magnification** `apps/desktop/src-tauri/src/search_window.rs`: `fn allow_magnification<R: Runtime>(web:
  &tauri::Webview<R>, session_id: i64, tab: i64)` (ZM2), called once for every page webview right after it is added
  (`ensure_tab`); log line `search_window.magnification session= tab= allowed=true|false|unavailable`.
- **Shared photo zoom** new `apps/desktop/src/components/zoom/zoom.ts` (pure: `View`, `FIT`, `PHOTO_MIN_ZOOM`,
  `PHOTO_MAX_ZOOM`, `PHOTO_CLICK_ZOOM`, `PINCH_PER_PX = 0.01`, `zoomAround`, `keepInside`, `panBy`, `wheelAction`) and
  `apps/desktop/src/components/zoom/ZoomablePhoto.tsx` (moved from `features/search/ZoomablePhoto.tsx`, which is
  removed; `onSearch` becomes optional; the root keeps `data-testid="zoomable-photo"`, `data-zoom`, and gains
  `data-view="<scale>,<x>,<y>"`, each to 2 decimals).
- **Links** command `search_window_open_url(session_id, url)` (`apps/desktop/src-tauri/src/commands/search.rs`); pure
  `pin_for_url(photos: &[Photo]) -> Option<i64>` and `search_route(session_id, photo_id, url: Option<&str>) -> String`
  in `search_window.rs`; window event `search_open_url {session_id, url}`; UI route `#/search/<sid>/<photo>?url=<enc>`.
  TS `openSearchWindowOnUrl(sessionId, url)` in `services/search.ts`; new `apps/desktop/src/components/ResearchLink.tsx`
  (`ResearchLink {sessionId?: number, href, className?, children?}`) used by `AiPopover.tsx`, `AiReviewTab.tsx`,
  `ResearchPanel.tsx`. `ExternalLink.tsx` stays (LabelCard and the ⌘-click path use `openExternal`).
- **Source link** settings key `research.source_link_key: String` (default `""` = none; `ResearchSettings`,
  `crates/research/src/config.rs`; `validate` refuses a non-string). Core pure `crates/core/src/mechanisms/source_link.rs`:
  `eligible(definition: &Definition) -> bool`, `page_address(url: &str) -> String`, `keep_link(core_type: CoreType,
  current: Option<&serde_json::Value>, url: &str) -> Result<Kept, NotEligible>`, `Kept {Write {value, outcome:
  Added|Replaced}, Already}`. Service `AttributesService::keep_link(item_id, key: &str, url: &str) ->
  Result<KeepLinkResult {outcome, stored: Option<Value>, previous: Option<String>}>` (`crates/core/src/services/attributes.rs`);
  error `Error::SourceLinkUnavailable` (code `source_link_unavailable`, added where the desktop maps codes,
  `apps/desktop/src-tauri/src/commands/items.rs`).
  Commands `search_source_field(session_id) -> Option<SourceFieldDto {key, label, kind: "list" | "single"}>` and
  `search_keep_link(session_id, url) -> KeepLinkDto {outcome: "added" | "replaced" | "already", stored:
  Option<AttributeValueDto>, previous: Option<String>}`; TS `sourceField`, `keepLink` in `services/search.ts`; the
  window's undo is the existing `search_put_back`. UI: `SearchWindow.tsx` (Keep link in the address bar; ask-once state),
  `ResearchSection.tsx` row "Source link field" (`ChoiceSelect`, id `source-link-field`).
- **Type map** `crates/integrations/src/commerce/shopify/type_map.rs` `to_core`: `"list.url" => CoreType::Tags`
  (SL5).

### 4.3 CR3 — form photos, mentions, evidence
- **Photo numbers** TS `apps/desktop/src/features/form/photoNumbers.ts` `photoNumbers(photos) -> Map<number, string>`;
  Rust `crates/core/src/mechanisms/photo_numbers.rs` `form_labels(photos: &[Photo]) -> Vec<(i64, String)>` (PN1).
- **Form** `features/form/MediaColumn.tsx` (badges, context menu), new `features/form/LargePhoto.tsx` (the large view),
  `FormDialog.tsx` (state of the large view; Esc).
- **Mentions** Rust new `crates/research/src/rules/mentions.rs`: `map_mentions(text: &str, table: &[(String, i64)]) ->
  String`, `legacy_step_text(text: &str, photo_ids: &[i64]) -> String`, `token(photo_id) -> String`; instruction
  sentence constant `MENTION_RULE`; `config::INSTRUCTIONS_VERSION` 3 → 4. `writer/note.rs` `Observation` + `photo_id:
  Option<i64>`. TS new `apps/desktop/src/components/photo/PhotoMention.tsx` (`MentionText {text, photos}`, `PhotoChip
  {photoId, photos}`) and `components/photo/PhotoPeek.tsx` (HoverCard with `ZoomablePhoto`); the form's photos reach
  them through new `features/form/FormPhotos.tsx` (`FormPhotosProvider`, `useFormPhotos()`).
- **Evidence** Rust `crates/core/src/domain/attribute.rs`: `AiEvidence {kind: EvidenceKind, photo_ids: Vec<i64>}`,
  `EvidenceKind {Photos, LabelPhoto, Listings, SelectedPage}` (serialized `photos`, `label_photo`, `listings`,
  `selected_page`); `Value` + `ai_evidence: Option<AiEvidence>`; `PriorReview` + `ai_evidence: Option<AiEvidence>`
  (`#[serde(default)]`). Column `attribute_values.ai_evidence TEXT` (JSON; added in `ensure_research_columns`). Research
  `crates/research/src/rules/evidence.rs` `evidence_of(…) -> Option<AiEvidence>` (EK2, core mechanism); `Decision` +
  `evidence: Option<AiEvidence>`; photo reads gain `photos` (EK1). DTO `AttributeValueDto` + `ai_evidence`. TS
  `features/form/EvidenceLine.tsx`.

### 4.4 Tests (stems; each Rust stem with its `mod` line)
- **CR1:** `crates/testkit/tests/suite/cr1_session_row.rs`, `cr1_batch_preview.rs`; `crates/research/tests/engine/cr1_spending.rs`;
  UI `apps/desktop/src/features/shell/__tests__/cr1_header_steady.test.tsx`,
  `features/sessions/__tests__/cr1_batch_publish.test.tsx`, `features/settings/__tests__/cr1_spending.test.tsx`,
  `features/form/__tests__/cr1_run_cost.test.tsx`; unit tests of `spending::report` inline (`spending.rs`).
- **CR2:** inline `#[cfg(test)]` rows in `search_window.rs` and `commands/search.rs` (`cr2_…`); `crates/core` inline in
  `mechanisms/source_link.rs`; `crates/testkit/tests/suite/cr2_source_link.rs`; inline in `type_map.rs`; UI
  `apps/desktop/src/components/zoom/__tests__/{cr2_core.test.ts, cr2_zoom.test.tsx}`,
  `features/form/__tests__/cr2_research_links.test.tsx`, `features/search/__tests__/{cr2_open_url.test.tsx,
  cr2_keep_link.test.tsx}`, `features/settings/__tests__/cr2_source_link_setting.test.tsx`.
- **CR3:** inline in `mechanisms/photo_numbers.rs`, `rules/mentions.rs`, `rules/evidence.rs`;
  `crates/research/tests/engine/{cr3_mentions.rs, cr3_evidence.rs}`; `crates/testkit/tests/suite/research/cr3_evidence_seam.rs`
  (listed in `research/mod.rs`); UI `features/form/__tests__/{cr3_core.test.ts, cr3_form_photos.test.tsx,
  cr3_mentions_ui.test.tsx, cr3_evidence_ui.test.tsx}`.
- **CR4 (v2):** `crates/research/tests/engine/{cr4_photo_numbers.rs, cr4_ledger.rs}`; inline in `spending.rs`;
  `crates/testkit/tests/suite/research/cr4_paid_cost.rs` (listed in `research/mod.rs`); UI
  `apps/desktop/src/features/settings/__tests__/cr4_deleted_session.test.tsx`.

### 4.5 CR4 — photo numbers, paid cost (v2, 2026-11-29)
- **Photo numbers** (research crate, `stages.rs`): `OBSERVE`, `CONDITION` texts of EK1A; request `photos` entries
  without `index`; `config::INSTRUCTIONS_VERSION` 4 → **5**; `adapters/openai/schema.rs`: read `photos` and
  `marking_photos` `[string]`, Condition note `photo` `string`, each with EK1A's `description`. No new public name.
- **Ledger** (research crate): table `research_call_costs` in its SP1 v2 shape (columns `id`, `call_id`, `run_id`,
  `session_id`, `deleted_session`, `source`, `stage`, `started_at`, `cost_micro_usd`); `source` values `research`,
  `writer`, `search_window` (the serialisation of `spending::Source`; one mapping `Source::of(trigger)` = SP3);
  backfill in `schema::ensure`; `store::record_call_cost(conn, call_id)` (same name, fills the new columns);
  `store::delete_call` detaches; today's spend reads the ledger (one store function, replacing `store::call_costs`).
  `spending::LedgerCall` gains `run_id: Option<i64>`, `session_id: Option<i64>`, `deleted_session: Option<i64>`,
  `source: Source`, `stage: Option<Stage>`; `report` reads ledger rows and sessions only (no runs);
  `SessionSpend.session_id: Option<i64>` (`None` = a deleted session, `name`/`sku` `""`).
- **Delete** (infra `crates/infra/src/sqlite/session_delete.rs`): detaches the session's ledger rows (SP2A) and its
  header comment says why the ledger is detached, not deleted.
- **Desktop:** `SessionSpendDto.session_id: Option<i64>` (TS `number | null`), bindings regenerated;
  `SpendingSection.tsx` shows a `null` id as the text "Deleted session".

## 5. Contracts (stand in for the mechanism inventory; plans implement them verbatim)

### HD — The session header does not move (A35 (9))
**HD1 One session's row.** `SessionsService::row(id)` returns exactly the `SessionRow` that `list(ListFilter::All, None)`
returns for `id` (every field: counts, `status`, `label` incl. the remote-item and cleared rules MC-H3.7/MC-H3.7A and
`WaitingForEditor`, `progress`, `arranged`, cover, `publish`, `changes`), computed from that session's own records:
`Store::session_list_record(id)`, the remote inputs of that one row, and whether it is cleared. `None` for the
Unassigned session (1) and for an unknown id. The header reads its identity (name = item type, else title; SKU;
arranged; archived = label `archived`; `changes`) and the open session's publish label from `session_row` only, on open
and again on `sessions_changed` and publish progress; nothing in the header waits on `sessions_list`.
**HD2 Slots.** For a session ≠ 1 the header's action group (`.header-actions`) renders, **from the first frame**, the
same sequence of children whatever has or has not arrived: … `HistoryButtons`, `ConversationsButton`, bell, Settings,
Details (`data-header-slot="details"`), the **arrange slot** (`data-header-slot="arrange"`, class
`header-slot-arrange`), the **output slot** (`data-header-slot="output"`, class `header-slot-output`: Export when no
integration, Publish when one; empty while `integrationKind` is unknown), the ⋯ menu (`data-header-slot="menu"`). The two
slot classes have a fixed CSS `width` and `flex: none`; their content never changes their width (text truncates with an
ellipsis). The arrange slot holds "Arranged — next" / "Arranged ✓ — next" / "Next to review (n left)" once the row and
the research overview are known; before that, and for an archived session, it is empty (the button is not rendered;
the slot keeps its width). `PublishProgress` moves to the **first** child of `.header-actions` (left of the disk
warning), so its appearance moves nothing to its right. The Unassigned session's header is unchanged (known from the id
at once).
**Invariant HD.** For a session ≠ 1, the list of `data-header-slot` values of `.header-actions`'s children, and the
number of children after Details, are the same at the first render and after every read has answered; no read of the
whole sessions list decides what the header shows.

### BP — Publishing a selection (A35 (8); amends 07 §Publish, 07A MC-10, 04 S-H)
**BP1 Path.** "Review & publish N" (`BatchBar`) opens `PublishPopover` with `modal` and the N selected session ids in
the order of the selection (as today's `[...selected]`). No form opens; `getForm` and `getSessionView` are not called
for it. The popover is the safeguard (H1): it shows, per item, its heading (BP2), photos, details count, withheld
suggestions, conflicts and "Research is still running…", exactly as it does for one session; Confirm calls
`publishConfirm(ids, summary, shown)` once for all N (MC-10's one transaction, unchanged). After a confirmed publish
the dialog closes, the selection is cleared and the list reloads. **Cancel** (or Esc) closes the dialog with no call
and **keeps the selection**. The single-session Publish (header, row) is unchanged.
**BP2 Heading.** Each preview item carries `name` (item type, else title) and `sku`; the popover heads each item block
"<name> · <sku>" (`data-session=<id>` as today). Order of items = the order asked.

### SP — AI spending (A35 (7); MC-A8, MC-A9, MC-A11)
**Amended v2 (2026-11-29, changelog A35 follow-up (11) "paid AI cost stays counted"; CR4·U2):** SP1, SP2, SP4, SP5,
SP6 and the invariant below are replaced by their **v2** paragraphs that follow SP6; SP3 stands. The v1 text stays for
the record of what CR1 built. Cause (backlog `CR1_quick_fixes.md`, first note): deleting a session deleted the runs the
v1 report joined every ledger row to, and today's spend read `research_calls`, so both dropped; and `sessions`,
`research_runs`, `research_calls` reuse the newest deleted ids (no `AUTOINCREMENT`), so a ledger row keyed only by ids
can be overwritten or adopted.

**SP1 Ledger.** `CREATE TABLE IF NOT EXISTS research_call_costs (call_id INTEGER PRIMARY KEY, run_id INTEGER NOT NULL,
stage TEXT NOT NULL, started_at INTEGER NOT NULL, cost_micro_usd INTEGER NOT NULL)`. Retention (MC-A11) never deletes
from it (it holds no request, response or image). `schema::ensure` backfills it after creating it: `INSERT OR IGNORE
INTO research_call_costs SELECT id, run_id, stage, started_at, cost_micro_usd FROM research_calls` (idempotent: a
second run adds nothing).
**SP2 Write rule.** Every transaction that sets or changes a call's `cost_micro_usd` (today: the three
`add_run_cost` sites of `gateway.rs`) also upserts that call's ledger row from the call row (`ON CONFLICT(call_id) DO
UPDATE SET cost_micro_usd = excluded.cost_micro_usd`). **Invariant SP.** For every `research_calls` row the ledger row
has the same `run_id, stage, started_at, cost_micro_usd`; for every run, Σ ledger(run) ≤ `research_runs.cost_micro_usd`,
equal for every run whose calls all still exist.
**SP3 Sources.** By the run's trigger: `auto`, `manual`, `follow_up`, `arranged`, `look` → **Research**; `write` →
**Writer**; `browse` (Ask AI, visual search) → **Search window**. (`look` = "Look again", photo looks of stages 1 and 6:
research stages, shown in "What research saw".)
**SP4 Periods.** A ledger row belongs to **today** when the local calendar date of `started_at` (the Mac's time zone at
evaluation, `chrono::Local`; MC-4 calendar dates, never "now − 24 h") is today's; to **this month** when its local year
and month are today's; to **total** always. So `today.total` equals MC-A8's today's spend over the same calls.
**Earlier runs:** `earlier(run) = run.cost − Σ ledger(run)` when > 0 (only runs whose calls the retention deleted before
this version); dated by the run's `started_at`, else `queued_at`, with the same rule; counted in that period's
`total_micro_usd`, in its source, and in `earlier_micro_usd`, never in a stage.
**SP5 Report.** Per period: `total_micro_usd` = Σ sources = Σ stages + `earlier_micro_usd`; `by_source` always the three
sources in the order Research, Writer, Search window (zeros kept); `by_stage` the stages with a non-zero sum, in the
order of `Stage` (observe, find, read, compare, labels, condition, decide, write). `sessions` = the 5 sessions with the
greatest total (ledger + earlier, every source), greater first, ties by session id ascending, zero totals left out,
sessions whose row no longer exists left out; `name` = item type, else title. Money is integer micro-USD (MA15).
**SP6 Display.** `money()` (moved, unchanged): "$<USD with 2 decimals>", and "< $0.01" for 1–9 999 micro-USD. The
research panel shows "Cost <money>" for the latest research run (`RunView.cost_micro_usd` = `research_runs.cost`).

**SP1 v2 Ledger.** `research_call_costs (id INTEGER PRIMARY KEY, call_id INTEGER UNIQUE, run_id INTEGER, session_id
INTEGER, deleted_session INTEGER, source TEXT NOT NULL, stage TEXT, started_at INTEGER NOT NULL, cost_micro_usd INTEGER
NOT NULL)`. `call_id`, `run_id`, `session_id` name a call, run, session **only while that row exists** (NULL after);
`deleted_session` is a number given when the session was deleted (SP2A), never an id; `stage` NULL = an earlier run's
remainder. Retention never deletes a row (MC-A11). **Backfill, once**, inside the `schema::ensure` that creates this
shape (the table absent, or in the v1 shape: rebuilt in one transaction, guarded by the absence of the `source`
column); a later ensure changes nothing:
1. each v1 row is copied: its run is **kept** when `research_runs` has that id and the row's `started_at` ≥ the run's
   `queued_at` (a run id reused after a delete is newer than the row), giving `run_id`, `session_id` = the run's,
   `source` = SP3 of the run's trigger; otherwise `run_id`, `session_id` NULL and `source` `research` (an orphan: its
   run is gone, so its source and session cannot be known; it counts in every period and stage, in no session entry);
   `call_id` is kept when `research_calls` has that id with the same `run_id`, else NULL; `stage`, `started_at`, cost
   copied;
2. each `research_calls` row with no ledger row gets one as SP2 v2 writes it (the path of a database that never had the
   ledger);
3. each run whose `cost_micro_usd` exceeds the sum of its rows gets one row `(call_id NULL, run_id, session_id, source
   SP3, stage NULL, started_at = the run's started_at, else queued_at, cost = the difference)` (v1's "earlier runs").
**SP2 v2 Write rule.** Every transaction that sets or changes a call's cost (the gateway's `record_call_cost` sites,
unchanged) upserts its row from the call **and its run**: `(call_id, run_id, session_id = the run's, source = SP3 of the
run's trigger, stage, started_at, cost)`, `ON CONFLICT(call_id) DO UPDATE SET cost_micro_usd`. The source is fixed when
written (a run's trigger only ever changes among Research triggers: `run_again` → `manual`).
**SP2A v2 Detaching** (nothing else deletes a ledger row or changes its source, stage, date or cost):
(a) **retention**: `store::delete_call` sets the row's `call_id` NULL in the transaction that deletes the call;
(b) **Delete session** (`session_delete.rs`, inside its transaction, when the table has the `deleted_session` column):
`n` = 1 + the greatest `deleted_session` (0 when none), read in that transaction; `UPDATE research_call_costs SET
call_id = NULL, run_id = NULL, session_id = NULL, deleted_session = n WHERE run_id IN (<the session's runs>) OR
session_id = <the session>`. Why the ledger is detached, not deleted: it holds money only (no photo, request, response,
text or image), A35 (11) says that cost has been paid, and once detached no column names the deleted session, its runs
or its calls, so A17's rule "nothing left pointing at a session that no longer exists" and its schema check hold
unchanged; the header comment of `session_delete.rs` says this.
**SP4 v2 Periods.** The report **and today's spend for the day limit** read **all** ledger rows (detached included),
nothing else: a row belongs to today / this month / total by the local calendar date of its `started_at` (unchanged
rule, `chrono::Local`, MC-4). A row with `stage` NULL counts in its period's `total_micro_usd`, its source and
`earlier_micro_usd`, never in a stage. MC-A8's today's spend = Σ cost of the ledger rows whose local date is today = the
report's `today.total_micro_usd` (the same rows).
**SP5 v2 Report.** Per period as v1 (Σ sources = Σ stages + `earlier_micro_usd`; three sources in order, zeros kept;
non-zero stages in `Stage` order). `sessions`: one entry per live `session_id` that is a row of `sessions` (name = item
type, else title; sku) and one per `deleted_session` number (`session_id: None`, `name` `""`, `sku` `""`); total = Σ the
entry's rows; zero totals left out; rows with neither column, and a `session_id` not among the sessions rows, count in
the periods only; the 5 greatest, greater first, ties: live entries by session id ascending, then deleted entries by
deletion number ascending.
**SP6 v2 Display.** As v1, plus: a `sessions` entry with `session_id` null shows the text "Deleted session <money>" and
is not a button (nothing opens); a live entry stays the button that opens the session.
**Invariant SP v2.** Every non-NULL `call_id`, `run_id`, `session_id` of the ledger names an existing row; for every
existing call the row with its `call_id` has the same `run_id`, `stage`, `started_at`, cost; for every run, Σ the rows
with its `run_id` = its `cost_micro_usd`; deleting a session or expiring calls never changes the total, any source or
any stage of any period, nor today's spend.

### ZM — Zoom with the trackpad (A35 (3); trust rule guide 03)
**ZM1 Photos** (`components/zoom/zoom.ts`; every zoomable photo: the search window's side photo, the form's large view,
a mention's preview). `wheelAction(event {dx, dy, ctrlKey, metaKey}, view, gestureActive) ->` the first that holds:
(1) `gestureActive` → `swallow` (prevent default, no change; WebKit sends wheel and gesture events for one pinch, the
gesture wins); (2) `ctrlKey || metaKey` → `zoom` by `exp(−dy · PINCH_PER_PX)` around the pointer (`zoomAround`), prevent
default; (3) `view.scale > 1.001` → `pan`: `keepInside({scale, x: x − dx, y: y − dy})` (two fingers move the zoomed
photo), prevent default; (4) else `pass`: no change and **no** `preventDefault` (the form or panel under it scrolls).
`gesturestart` (point p) → gesture starts from the current view, anchor p; `gesturechange {scale s}` →
`zoomAround(start view, start.scale · s, p)`; `gestureend` ends it; all three prevent default. Listeners are on the
photo's own element only, so a gesture acts on the container under the pointer only. Unchanged from A18: click zooms to
2.5× on the spot, double-click fits, drag pans, `PHOTO_MAX_ZOOM` 6, a new photo starts fitted, `keepInside` bounds.
A plain mouse wheel no longer zooms (it scrolls, or pans a zoomed photo); ⌘/ctrl + wheel zooms.
**ZM2 Pages.** Each page webview gets WebKit's own trackpad magnification (pinch around the pointer; two-finger scroll
moves the magnified page): `allow_magnification` calls `Webview::with_webview` and, on macOS, sends
`setAllowsMagnification: YES` to the `WKWebView` that `PlatformWebview::inner()` returns, then reads
`allowsMagnification` back and logs it. No script is injected for it, no capability changes, no IPC: the page stays
unable to call any command. The toolbar/menu zoom (`search_web_zoom` → page zoom) is unchanged. CR2·U1 task 0 grounds
the two API facts in the installed source (`~/.cargo/registry/src/*/tauri-2.12.5/src/webview/mod.rs`: `with_webview`,
`PlatformWebview::inner` on macOS) and records the citation in the handoff. **Fallback** (the API is absent or
`inner()` is not a `WKWebView`): `allow_magnification` logs `allowed=unavailable` and does nothing; pages keep the
toolbar zoom; nothing else is added (no script, no `postMessage`, no capability); the handoff says so and the owner is
told in the narrative.
**Invariant ZM.** No capability names `search-web-*` or a remote URL; the only script a page frame runs is
`page_popups.js` (reads nothing, calls nothing in the app); a photo gesture changes only the photo under the pointer.

### RL — Research links open in the search window (A35 (2); replaces A6's "open in the default browser")
**RL1 Click.** A research source link (AI popover, AI review tab, research panel step) is a `ResearchLink`: a plain
click calls `search_window_open_url(sessionId, url)`; a click with ⌘ (`metaKey`) calls `openExternal(url)` (default
browser, as before). A non-web address is plain text (as `ExternalLink`). A refusal `no_photo` falls back to
`openExternal(url)` with no toast; any other refusal shows the toast "Could not open the link: <message>". Without a
`sessionId` (none in scope) it behaves as `ExternalLink`.
**RL2 Command.** `search_window_open_url(session_id, url)`: the URL must pass the command's `web_url` check (http/https
and `allowed_navigation`), else refusal `not_a_web_page`; nothing opens. Window **open** → it is brought forward
(unminimised, focused) and the event `search_open_url {session_id, url}` is emitted; the pinned photo is unchanged.
Window **closed** → it opens on `pin_for_url(photos)` (the first Main photo by MC-5 order, else the first unreviewed
photo, else the first Condition photo; none → refusal `no_photo`) with the route
`index.html#/search/<sid>/<photo>?url=<encodeURIComponent(url)>`. The window: a route `url` → its first tab is a page tab
navigated to the URL (`search_web_go`, TS `goTo`), **no** Lens search starts (`startLens` not called); the event → a new tab, current, navigated to the URL;
an event for another session is ignored. The page loads under the same navigation rule as any page (trust rule).

### SL — The source link of what was taken from a page (A35 (1))
**SL1 Setting and eligibility.** `research.source_link_key` names one shop field (`""` = none). `eligible(d)` = `d` is a
shop field (integration ≠ `core`), `writable`, and `core_type ∈ {Text, Url, Tags}` (Text = a single line without
choices; Url = a link; Tags = a list of single-line text **or of links**, SL5). `search_source_field(sid)` returns the
field with `kind` `list` (Tags) or `single` (Text, Url), or `None` when the key is empty, not a definition of the
session's item, or not eligible. No field → no Keep link and no question.
**SL2 Rule** (`keep_link`, total over eligible types; `u = page_address(url)` = the URL with its `#fragment` removed,
otherwise verbatim):
| Field type | Current value | Result |
|---|---|---|
| Tags | none | write `[u]`, `added` |
| Tags | list without an element equal to `u` (compared after `page_address` of each element) | write list + `u` at the end, `added` |
| Tags | list with such an element | `already`, nothing written |
| Text / Url | none | write `u`, `added` |
| Text / Url | a value whose `page_address` ≠ `u` | write `u`, `replaced` |
| Text / Url | a value whose `page_address` = `u` | `already`, nothing written |
| any other type | — | `NotEligible` |
**SL3 Write.** `AttributesService::keep_link` writes through `set_value(…, Provenance::Human)`: a person's edit, one undo
step of the session's history (MC-30). It answers `previous` (the stored JSON text the field held, `None` when empty) so
the window's toast Undo uses `search_put_back` as Put in does. Refusal `source_link_unavailable` (no setting, unknown
key, not eligible) writes nothing.
**SL4 Ask once per page.** Scope: one search window (its React state; closing the window forgets it). Key:
`page_address(tab URL)` (so two tabs on one page share it; a different page, or the same page with another query, is
another key). A page is **asked** once any of these happened for its key: the question was answered (Keep link or No) or
dismissed, or Keep link was pressed. The question shows when, on a **keepable** page (`nav_kind` = `Other`: not Google's
search, Lens, consent or sorry pages), a Put in (selected text, or a value from an Ask AI answer) succeeded, or an Ask AI
"Fill fields" call wrote ≥ 1 suggestion, and the key is not asked, and a source field exists, and the field does not
already hold the address (Tags: an element equal to it; single: equal). Keep link is enabled only on a keepable page.
**SL5 Lists of links.** Shopify `list.url` maps to `CoreType::Tags` (was `Reference`, never written): its value is a
JSON array of strings both ways (`from_platform_string` and `to_platform_string` of Tags), and the write keeps the
definition's own `platform_type` (`adapter.rs` metafield `type`), so Shopify receives a `list.url` value. Amends the
`list.url` row of 07A MC-13 in effect (§8).

### PN — Photo numbers (A35 (4))
**PN1.** A session's photos numbered in the MC-5 display order (`displayOrder`): Main by position, then unreviewed by
`captured_at` then id (both numbered `1`…`n` together, as they publish in Main), then Condition by position numbered
`C1`…`Cn`; null positions last by id; Deleted photos get no number. The TS `photoNumbers` and the Rust `form_labels`
give the same labels for the same photos (the same fixture in both test rows). Numbers are computed from the current
photos each time they are shown; nothing stores a number.

### PM — Photos the AI mentions (A35 (5); 08A §9 amendment, 08B MC-A4 amendment)
**PM1 Storage.** A mention of a photo in any stored text research or the writer produces (step summaries and details,
`ai_reason`, product-note observations, writer findings and questions) is the token `[[photo:<photo id>]]`. Nothing
stored names a photo by a position, a call index or a bare id.
**PM2 Labels in calls.** Every model call that lists photos gives each its `label` = its PN1 label at the run's start
(Observe and Condition: `photos[i].label` beside today's `index`; Labels: the one photo's label; Decide: the labels of
each field's evidence photos, EK3; the writer: an observation's photo as `[photo C<n>]`). Each stage's instructions
include `MENTION_RULE` = "Refer to a photo only as [photo <label>], with the label given in `photos`." The call's table
`label → photo id` is built from the same list for Observe, Condition and Labels; for Decide and the writer (whose texts
may name any photo of the piece) it is the PN1 labels of every photo of the session at the run's start.
`INSTRUCTIONS_VERSION` becomes 4 (so units are not reused across the
change, MC-A7).
**PM3 Model output.** On commit, `map_mentions(text, table)` replaces each `[photo <label>]` (the word `photo` in any
case, one space, a label of the table; brackets required) by `[[photo:<id>]]`; a bracketed label not in the table becomes
the words "a photo"; text outside brackets is unchanged; an existing token is left as it is. Our own step texts write the
token directly (e.g. "Read the marking on [[photo:<id>]]", "[[photo:<id>]]: <PHOTO_REMOVED>").
**PM4 Old runs.** At read (`StepView`), `legacy_step_text(text, step.photo_ids)` turns `photo <id>` into the token when
`<id>` is one of the step's `photo_ids` (the only form our earlier code wrote). Old `ai_reason` and writer texts are
shown as stored.
**PM5 Rendering.** `MentionText` shows each token as a `PhotoChip` with the photo's **current** PN1 label; a token whose
photo is not among the form's photos (deleted, moved to another session) shows the words "a removed photo", no chip. A
chip never shows the id. Hovering a chip (radix HoverCard, `openDelay` 350, `closeDelay` 80, side right, 400 px, as
`HoverPreview`) shows the photo's preview in a `ZoomablePhoto` (ZM1), the chip's text staying visible beside it.

### EK — Where a value came from (A35 (6); 08B MC-A4 amendment)
**EK1 Inputs.** Photo reads name their photos: the Observe (with photos) and Condition schemas give each read `photos:
[integer]` (the indexes, from 1, of the listed photos that show it), mapped to ids through the call's sent list; an
index outside it is ignored. A visible field's read taken from a stage 5 label statement (today's fallback in
`Evidence::photo_read`) keeps that label's `photo_id`.
**EK1 amended (2026-11-29, changelog A35 follow-up (10) "one numbering for photos"; CR4·U1; replaces the paragraph
above).** Photo reads name their photos by their **PN1 labels**: the Observe (with photos) and Condition schemas give
each read `photos: [string]` = the labels, as listed in the call's `photos`, of the photos that show it (the property
carries EK1A's description and the instructions say it); each label is mapped to a photo id through the call's table
(EK1A); an element that is not a string, or a string that is not a label of that table, names no photo; a repeat counts
once; ids in the order given. A visible field's read taken from a stage 5 label statement keeps that label's
`photo_id` (unchanged). Cause: the CR3 text asked for indexes here while `MENTION_RULE` (PM2), in the same
instructions, asked for labels; with the order sent ≠ the form order (CR3·C6(a): index 3 = label "4") a model
following either numbering could point "From photos" at the wrong photos (backlog `CR3_photos_while_checking.md`, first
note).
**EK1A One numbering (2026-11-29, A35 follow-up (10); CR4·U1).**
- **In.** Every request that lists photos lists each by its label only, in the order the images are given: Observe
  `{label, role}`, Condition `{label}`, Labels `{label}`; no `index` or other position anywhere in a request.
- **The call's table** = `label → photo id` of the photos **sent**: those rendered and not dropped by the gateway's
  eligibility check (MC-A5). It maps every photo number the reply returns (a read's `photos`, `marking_photos`, a
  Condition note's `photo`) and every `[photo <label>]` in the reply's texts (PM3). (Narrows PM2's "built from the same
  list" for Observe and Condition to the list actually sent; Labels has one photo, Decide and the writer keep the
  session table: they return no photo number.)
- **Out.** Observe `marking_photos: [string]`: labels mapped through the table give the Labels units; any other item is
  ignored and the Observe step's detail gets the line `marking label <the ignored items, joined ", "> ignored: not
  among the photos sent` (a string as given, anything else as its JSON text). A Condition note's `photo: string`: its
  label's id as `photo_id`; `""`, a label not in the table or a non-string → `photo_id` null.
- **Texts (exact).** `OBSERVE` = "The photos show one piece. Each photo is listed in `photos`, in the order the images
  are given, with its label (its number on the item's form, such as "2" or "C1") and its role. The wide photo says what
  the piece is and how many there are; read wood, material, colour and surface from the closer photos. Give one answer
  per listed field, from the photo that shows it best, with the field's own choice string when one names the same
  thing, and mark it sure or unsure; in its `photos`, give the labels of the photos that show it. In `marking_photos`,
  give the labels of the photos that show a label, stamp or marking. Also write `note`: short factual observations of
  what the piece is, its form, construction, materials and visible details, each tagged with the keys from
  `note_fields` it bears on (none when it bears on no field)." `CONDITION` = "For each listed condition field, read the
  wear the condition photos show. Each photo is listed in `photos`, in the order the images are given, with its label
  (such as "C1"). Mark each read sure or unsure, and in its `photos` give the labels of the photos that show it. Also
  write `note`: per photo, named in `photo` by its label, the wear it shows and where, tagged with the condition keys
  from `note_fields` it bears on." (`MENTION_RULE` is appended as before; `LABELS` unchanged.) Schema descriptions: read
  `photos` "The labels of the photos that show this value, as listed in `photos` (for example "2" or "C1")."; 
  `marking_photos` "The labels of the photos that show a label, stamp or marking, as listed in `photos`."; Condition
  note `photo` "The label of the photo this observation is about, as listed in `photos`."
- **Version.** `INSTRUCTIONS_VERSION` 5.
- **Reuse.** An Observe or Condition unit is copied from an earlier run (MC-A7 reuse) only when that run's settings
  snapshot has the same `instructions_version` as this run's; otherwise it is looked at again (as W1 does for a look
  without a note). Reason: the Condition identity (MC-A7 table) holds no instructions version, so the bump alone would
  let a version-4 Condition look, its photos read as positions, be copied.
- **Invariant EK1A.** No request gives a photo a position; every photo id derived from a model's answer is the id of a
  photo sent in that call whose label the answer gave; no photo look committed under another instructions version is
  reused.
**EK2 Derivation** (`evidence_of`, total; value and confidence are MC-A4's and never change here):
| Field class | Decision | Evidence |
|---|---|---|
| Visible | written from a stage 1 read | `photos`, the read's photo ids |
| Visible | written from a label statement (stage 5 fallback) | `label_photo`, that label's photo |
| Visible | no read; written from listings (`w`) | `listings`, no photos |
| Attribution | written value has ≥ 1 label item stating it | `label_photo`, the distinct photos of those label items, in label order |
| Attribution | written from listing items only | `listings` |
| Measured | written | `listings` |
| Condition | written from the stage 6 read | `photos`, the read's photo ids |
| Ask AI "Fill fields" (A12 suggest) | suggestion written | `selected_page`, no photos |
| any | not determined | none |
Stored as `attribute_values.ai_evidence` JSON `{"kind": "...", "photo_ids": [...]}`, written and cleared exactly where
`ai_reason` is (MC-A12 writes, Keep previous restores it through `PriorReview`, a human edit clears it). Rows written
before this track read `None` (shown as today).
**EK3 Decide input.** Each decided field's entry carries `evidence: {"kind", "photos": [labels]}` (PN1 labels of its
photo ids). `DECIDE` adds: "`evidence` says where the value comes from. A value whose evidence is `photos` or
`label_photo` was read from those photos: say so, and treat `sources` only as agreeing listings; never say such a value
was found on the web or in the listings." plus `MENTION_RULE`.
**EK4 Display** (AI popover and AI review tab lead with it; texts exact): `photos` with photos → "From photo" (one) /
"From photos" (several) followed by their chips in PN1 order; `photos` with none → "From the photos"; `label_photo` →
"From the label in photo" + chip; `listings` → "From 1 listing" / "From <n> listings" (n = `ai_sources` count; the links
listed as today); `selected_page` → "From the page you selected". For `photos` and `label_photo` with `ai_sources`
non-empty, a secondary button "also on 1 listing" / "also on <n> listings" that shows the source links (`ResearchLink`)
when pressed. `None` → no lead (as today).

## 6. Texts (exact; UI)
- Header: unchanged labels ("Arranged — next", "Arranged ✓ — next", "Next to review (n left)").
- Spending: section title "AI spending"; period headings "Today", "This month", "Total"; sources "Research", "Writer",
  "Search window"; stages "Look at photos" (observe), "Visual search" (find), "Read pages" (read), "Compare" (compare),
  "Labels" (labels), "Condition" (condition), "Decide" (decide), "Write texts" (write); "Earlier runs (not split by
  stage)" (only when non-zero); "Costliest sessions"; empty report "No AI costs yet". Research panel "Cost <money>".
- Search window: button "Keep link" (title "Keep this page's address in <field label>"; disabled title "Open a page to
  keep its link"); toasts "Link kept in <field label>" (action "Undo"), "Already in <field label>"; question toast "Keep
  this page's link in <field label>?" with actions "Keep link" and "No". Settings → Research: label "Source link field",
  first option "None", others "<label> (<key>)", hint "Keep link in the search window saves the page's address here."
- Form: badges "1"…, "C1"…; thumbnail `aria-label` "Photo <label>"; context menu "View larger", "Search this photo";
  large view `aria-label="Large photo"`, title "Photo <label>", buttons `aria-label` "Previous photo", "Next photo",
  "Close large photo".
- Mentions: "a removed photo"; evidence texts as EK4.
- Spending (v2, CR4): a deleted session among the costliest: "Deleted session" (then its money; not a button). Observe
  step detail: `marking label <items> ignored: not among the photos sent` (EK1A).

## 7. Tracker
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). Current (2026-11-28): all
three `NOT_STARTED`. (2026-11-29, v2: CR1–CR3 APPROVED per their Tracker lines; `CR4_photo_numbers_and_paid_cost`
`NOT_STARTED`.)

## 8. Points recorded by planning (no card; each is a delegated choice the narratives state)
- **Book rows the code will lead** (added to `docs/guide/01_product.md` §Book pending updates by the milestone that
  makes them true; folded into the book by the orchestrator): 07A MC-13 `list.url` → Tags (CR2·U4, SL5); 08B MC-A8 /
  MC-A11 the cost ledger that retention keeps (CR1·U3, SP1).
- **"Look again" counts as Research** (SP3), not Writer.
- **A plain mouse wheel no longer zooms a photo** (ZM1: A35 makes two fingers move the zoomed photo); ⌘/ctrl + wheel
  and the click still zoom.
- **Cancel in the batch confirmation keeps the selection** (BP1), so a form can be fixed and the batch reopened.
- **Keep link is off on Google's own pages** (SL4: a search page is not where information came from).
- **The arrange slot keeps its width for an archived session** (HD2): a blank space rather than a moving header.
- **Earlier runs' costs** (before the ledger existed and already past the record period) are in the totals and by
  source, not by stage (SP4).
- **(v2, CR4) Costs orphaned before CR4** (a session deleted under CR1–CR3) count in every period and stage as source
  Research, in no session entry (SP1 v2 step 1): their run is gone, so neither can be known.
- **(v2, CR4) Two deleted sessions are two "Deleted session" entries** (one per deletion, SP5 v2), not one merged line.
- **(v2, CR4) Book row the code will lead** (CR4 adds it to `docs/guide/01_product.md` §Book pending updates): 08B MC-A7
  reuse — a photo look is reused only from a run of the same instructions version (EK1A).

## 9. Environment (verified in this worktree, 2026-11-28)
| What | Command (repo root unless stated) | Measured |
|---|---|---|
| Frontend deps | `apps/desktop/node_modules` present | no `npm ci` needed |
| Typecheck | `cd apps/desktop && npm run typecheck` | clean |
| UI tests, folders | `cd apps/desktop && npx vitest run src/features/shell src/features/publish src/features/search` | 20 files, 116 tests, 9.9 s, all passed |
| Rust build | no `target/` in this worktree yet | the first cargo command builds cold (several minutes); not run by planning |
| Behaviour tests, some stems | `cargo test -p psm-testkit --test suite -- <stem>:: <stem>::` | `master_plan_live.md` §8 (two filters before `--` are refused) |
| Research crate | `cargo test -p psm-research --test engine <stem>::`; `cargo test -p psm-research --lib <module>::` | `master_plan_research.md` §7.2 |
| Desktop crate (inline command tests, bindings) | `cd apps/desktop && npm run build` once (the crate needs `dist/`), then `cargo test -p psm-desktop --lib <filter>`; bindings `cargo test -p psm-desktop export_bindings` | guide `02_architecture.md` §Generated TypeScript bindings |
| Core inline tests | `cargo test -p psm-core --lib <module>::` | — |
| Integrations inline tests | `cargo test -p psm-integrations --lib <module>::` | — |
| Dev app on scratch data (manual try-out) | `cd apps/desktop && PSM_DATA_DIR=$HOME/psm-corrections-dev npm run tauri -- dev` | — |
Closing gate of every milestone, once, one command after the other: `cd apps/desktop && npm run build` (first) ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run typecheck` · `npm test`. If reality disagrees with
this table, the session updates it.

## 10. Sequencing
| Id | Builds | Units | Criteria | Rows | Implementer | Projection | depends_on | Useful on its own |
|---|---|---|---|---|---|---|---|---|
| `CR1_quick_fixes` | A35 (9) header, (8) publish a selection, (7) AI spending | 3 | 9 | 37 | default (Codex) | no | — | the header stays put; a batch goes straight to the confirmation; Settings shows AI costs |
| `CR2_search_window` | A35 (3) trackpad zoom (shared), (2) links in the search window, (1) the source-link field | 4 | 11 | 53 | default (Codex) | no | CR1 | pages and photos zoom with the trackpad; research links open beside the photos; Keep link |
| `CR3_photos_while_checking` | A35 (4) the form's photos, (5) photo mentions, (6) evidence kind | 4 | 14 | 59 | default (Codex), `difficulty: high` | no | CR2 | photos large beside the form; chips with a preview; "From photos 2, 5" |
| `CR4_photo_numbers_and_paid_cost` (v2) | A35 follow-up (10) one numbering for photos, (11) paid AI cost stays counted | 2 | 10 | 22 | Claude (`PSM_IMPLEMENTER=claude`), `difficulty: medium` | no | CR3 | "From photos" names the photos that show the value; deleting a session leaves AI spending and the day limit unchanged ("Deleted session") |
Totals (counted with `grep` in the plan files: rows = lines matching `^| CR<n>·C<k>(<row>)`, criteria = the distinct
`CR<n>·C<k>`): 4 milestones, 13 units, 44 criteria, 171 rows; every unit ≤ 8 criteria (CR1 3/2/4, CR2 1/2/3/5, CR3
4/3/4/3, CR4 4/6).

`CR1_quick_fixes` → `CR2_search_window` → `CR3_photos_while_checking`, strictly (each needs the previous APPROVED, gate =
the Tracker line of the plan named in `depends_on`). CR2 needs CR1 because both edit `features/form/ResearchPanel.tsx`
(CR1 the run's cost, CR2 its links), the research settings screen area and the same guide files, in one worktree. CR3
needs CR2's shared `ZoomablePhoto` (`components/zoom/`) for the form's large view and the mention preview, and its
`ResearchLink` for the evidence line's listings. **CR4 (v2)** needs CR3 APPROVED: U1 rewrites the EK1 mapping, the
labels and the tests CR3 built (`stages.rs`, `cr3_mentions.rs`, `cr3_evidence.rs`); U2 rewrites CR1's ledger and report
in the same worktree. Runner: `tools/pipeline/run_phase.sh phase CR1_quick_fixes`, then the
same for CR2, CR3 and CR4 (CR4 launched with `PSM_IMPLEMENTER=claude`). Each closes with the owner's try-out on this Mac (no trackpad, Shopify or browser row is
automated; the suite never needs a network, Shopify, Capture One or the camera).
