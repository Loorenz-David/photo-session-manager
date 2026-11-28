# Corrections of 28 November — master plan (v1, 2026-11-28)

Short on purpose. It adds to `docs/implementation/master_plan.md` (roles, standing rules §3, environment §7) and wins
over it on a name listed here. Process: `docs/process/flow.md` §10 (milestones of units) with the deltas of §3.
Planner: Claude Opus 5.5 (`pipeline-planner`), from book changelog **A35** (`docs/intention/book/16_changelog.md`; the
book is RATIFIED 2026-10-24, A35 recorded with the owner's answers of 28 Nov) and the amendments that point to it
(`08A` §7, §8, §9; `08B` MC-A4; `07` §Publish; `07A` MC-10; `04` S-H). Branch `feature/corrections`, worktree
`~/Desktop/Developer/Photo-Session-Manager-corrections` (from `origin/main` at `3428c782`). Running log:
`docs/implementation/STATUS_corrections.md` (the orchestrator's).

## 1. Goal
Build A35 (1)–(9): the owner's corrections after daily use of research, the search window and publishing. Semantics live
in A35 and the chapters it amends; §5 below is what A35 leaves to planning: the exact rules of the mechanisms that can
fail silently. Where A35 and this file differ, A35 wins and this file is amended.

**Not in this track:** live preview (10J untouched); the phone; a Claude Design prototype (owner: "a simple and straight
forward design using what we already have": existing components and tokens only, `docs/intention/evidence/design_handoff.md`);
the export of research files (MC-A11) does not gain the evidence kind; the measuring tape (10I, parked).

## 2. Sources of truth (additions to `master_plan.md` §2)
| Content | Where |
|---|---|
| What each correction means | changelog A35 (1)–(9) and the amended chapters named above |
| Exact rules of this track's silent-failure mechanisms | §5 of this file (HD, BP, SP, ZM, RL, SL, PN, PM, EK) |
| Names (commands, DTOs, settings keys, tables, files, test stems) | §4 of this file |
| Phase-local tasks, criteria, Review log | `plans/CR1_quick_fixes.md`, `plans/CR2_search_window.md`, `plans/CR3_photos_while_checking.md` |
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

## 7. Tracker
Each plan file's **Tracker** line is that milestone's row (sessions change only that line). Current (2026-11-28): all
three `NOT_STARTED`.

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
Totals (counted with `grep` in the plan files: rows = lines matching `^| CR<n>·C<k>(<row>)`, criteria = the distinct
`CR<n>·C<k>`): 3 milestones, 11 units, 34 criteria, 149 rows; every unit ≤ 8 criteria (CR1 3/2/4, CR2 1/2/3/5, CR3
4/3/4/3).

`CR1_quick_fixes` → `CR2_search_window` → `CR3_photos_while_checking`, strictly (each needs the previous APPROVED, gate =
the Tracker line of the plan named in `depends_on`). CR2 needs CR1 because both edit `features/form/ResearchPanel.tsx`
(CR1 the run's cost, CR2 its links), the research settings screen area and the same guide files, in one worktree. CR3
needs CR2's shared `ZoomablePhoto` (`components/zoom/`) for the form's large view and the mention preview, and its
`ResearchLink` for the evidence line's listings. Runner: `tools/pipeline/run_phase.sh phase CR1_quick_fixes`, then the
same for CR2 and CR3. Each closes with the owner's try-out on this Mac (no trackpad, Shopify or browser row is
automated; the suite never needs a network, Shopify, Capture One or the camera).
