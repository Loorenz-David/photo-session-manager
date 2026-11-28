---
plan: corrections
role: plan
round: 1
date: 2026-11-28
---
# Plan the owner's corrections of 28 November (book changelog A35)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`, made from `origin/main` at `3428c782`; never touch the `main` checkout, `STATUS.md` or other
tracks' files).

## Context
The owner used the app in real work and wrote nine corrections. They are recorded as **changelog A35** in
`docs/intention/book/16_changelog.md` (read it whole: it is the authority for this track), with amendments that point
to it in `08A_research_agent.md` §7, §8, §9, `08B_research_contracts.md` MC-A4, `07_session_states_and_publishing.md`
§Publish, `07A_publish_contracts.md` MC-10 and `04_workflow_and_scenarios.md` S-H. Process: `docs/process/flow.md`
(§10 milestones of units apply to this track, as for the live and research tracks; §4 tests; §4A test budget; §7A
guide). Orientation: `docs/guide/README.md`, then `01_product.md` §Research assistant, `02_architecture.md` §Search this
photo window and §Research, `03_rules_and_principles.md` (search-window trust rule, research hard rules),
`04_change_impact.md` (§Research, search window rows, publish row, hover-card row). Live preview (10J) is not touched.

## Owner's constraints for this plan
- **Three build milestones**, one runner phase each (flow §10: ordered units ≤ 8 criteria with `CHECKPOINT (not
  approved):` commits, one review, one fix budget, one narrative per milestone). Ids and names:
  - `CR1_quick_fixes` — A35 (9) header, (8) publish a selection, (7) AI spending. `depends_on: []`.
  - `CR2_search_window` — A35 (3) the shared trackpad zoom (built here, reused by CR3), (2) research links open in the
    search window, (1) the source-link field. `depends_on: [CR1_quick_fixes]` only if they share files; otherwise `[]`.
  - `CR3_photos_while_checking` — A35 (4) the large view in the form and the right-click menu and photo numbers, (5)
    photo mentions as chips with a hover preview, (6) evidence kind per value. `depends_on: [CR2_search_window]` (the
    shared zoom). `difficulty: high`.
- **Implementer: Codex, the runner default, for all three.** No plan carries `implementer: fable` (owner: "we use codex
  for implementing"). Projection off unless you see a concrete reason (say it in the handoff).
- **No inventory session**: write `docs/implementation/master_plan_corrections.md` with a short contracts section for
  the mechanisms that can fail silently: the evidence-kind derivation (a total function beside MC-A4's class table,
  value and confidence unchanged), the photo-mention encoding (stored as photo ids, rendered with the current form
  number; how model output is mapped from the call's photo positions to ids), source-link writes by shop type (list
  append with no duplicate / single replace / which shop types qualify), "ask once per page" (scope and key), and the
  header's no-shift rule. Names, settings keys, commands, DTOs, test module stems and the environment, as
  `master_plan_live.md` / `master_plan_research.md` do; it wins over `master_plan.md` on a name of this track.
- **No design prototype**: the owner said these screens are "a simple and straight forward design using what we
  already have". Reuse existing components and tokens (`docs/intention/evidence/design_handoff.md`): the search
  window's `ZoomablePhoto` and side panel, the session list's `HoverPreview`/`HoverCard`, `PhotoContextMenu`'s radix
  context menu, `Thumb`.
- Behaviour tests at boundaries (flow §4); the suite never needs a network, Shopify, Capture One or the camera.
- Guide updates in the same change (flow §7A), and `01_product.md` §Book pending updates where the code now leads.

## What was found in the code (verify each cause before writing rows; paths relative to the root)
**(9) Header shift.** `apps/desktop/src/features/shell/Header.tsx`: `useSessionIdentity` (:45-81) sets identity to
null on each session change and fills it only after `listSessions({filter:'all'})` returns the whole list
(`sessions_list` → `SessionsService::list`, `crates/core/src/services/sessions.rs:457-600`, per-row queries in
`crates/infra/src/sqlite/store.rs:2510-2545`, one `Mutex<Connection>`). The "Arranged — next" button (:228-246) renders
after Details (:227) in a right-anchored flex group (`globals.css:185,187`), so it pushes Details left under the
pointer. Its text then swaps to "Next to review (n left)" (`features/sessions/reviewQueue.ts:42-44`, research overview
cleared on open, `ResearchPill.tsx:132-160`); PublishProgress (:252) also appears late. Tests today:
`features/shell/__tests__/r11_arranged_button.test.tsx`, `a11_header_review.test.tsx`.
**(8) Publish a selection.** `features/sessions/BatchBar.tsx:26-28` → `SessionsPage.tsx:302-306` →
`features/publish/BatchQueue.tsx` (FormDialog per session, Confirm & next, Publish N confirmed) →
`PublishPopover modal`. The confirmed list is React state only; Rust never checks it; every safeguard is in
`PublishPopover`/`PublishService::confirm` (`crates/core/src/services/publish.rs:782-940`). Make sure the popover
handles N sessions well (it already takes a list for the batch path).
**(7) Spending.** `research_calls.cost_micro_usd`, `research_runs.cost_micro_usd` (`crates/research/src/store.rs:15-70`,
`:315`), `rules/cost.rs`, export (`export.rs:225,319`). UI shows only the writer's cost (`features/form/WriterPanel.tsx`)
and nothing in `ResearchPanel.tsx`. Check whether writer calls and `browse` calls (Ask AI, visual search;
`crates/research/src/browse.rs:399,647` only log cost) are stored per call; store any that are not. Settings nav:
`features/settings/SettingsNav.tsx:26-36`; research settings `ResearchSection.tsx`.
**(3) Zoom.** Side photo: `features/search/ZoomablePhoto.tsx` (ctrl+wheel/pinch zoom, drag pan, no two-finger pan;
pure `zoomAround`/`keepInside`). Composition's gesture code handles wheel and WebKit `gesture*`
(`features/compose/useComposeGesture.ts:211-277`). Web pages: native child webviews (`apps/desktop/src-tauri/src/search_window.rs`
`page_webview()` :821-921, no capability, trust rule guide 03 :95); zoom only by toolbar/menu (`search_web_zoom` →
`set_zoom`). wry 0.57.1 exposes no `allowsMagnification`; WKWebView's own trackpad magnification (set through the
platform webview handle, e.g. `with_webview`) would give pinch plus two-finger move with no script and no IPC. Plan a
first unit that proves the page approach on this Mac and records the result in the handoff; if native magnification
cannot be enabled, the fallback must still keep pages unable to call any command.
**(2) Links.** All research links go through `apps/desktop/src/components/ExternalLink.tsx` (`openUrl`, plugin-opener):
`AiPopover.tsx:87-94`, `AiReviewTab.tsx:170-175`, `ResearchPanel.tsx:119-122` (also `labels/LabelCard.tsx:94`, which
stays as is). The window opens through `search_window_open` (`src-tauri/src/commands/search.rs:84-109`) with a photo;
a new command (or argument) must open it, or a new tab in it, on a URL, passing `allowed_navigation`.
**(1) Source link.** The window knows each tab's URL (`search_web_page` event, `SearchWindow.tsx:347-353`). Puts go
`search_put_text` → `put()` (`commands/search.rs:545-632`) → `set_value(…, Provenance::Human)`, undo via
`search_put_back`. Shop types map in `crates/integrations/src/commerce/shopify/type_map.rs` (`url` → `CoreType::Url`);
precedents for a configured field: `ShopFieldPicker`, `ChoiceSelect` in `ResearchSection.tsx`, `condition_photos_key`
in `crates/infra/src/settings_file.rs:211-232`. Owner: list types gain the link (no duplicate), single link/text types
are replaced; asked once per page.
**(4) Form photos.** `features/form/MediaColumn.tsx` (300 px, click = `openSearchWindow`, hover "Search" pill),
`FormDialog.tsx:151` (dialog `w-[min(1120px,96vw)]`), `:455-457` (media column, fields section). Context menu
precedent `features/workspace/PhotoMenu.tsx:66-89`. The large view must not take width from the fields (A35 (4)).
**(5) Photo mentions.** Values carry no photo reference (`crates/core/src/domain/attribute.rs:218,241`; DTO
`src-tauri/src/commands/attributes.rs:82-98`). Steps carry `photo_ids` (`crates/research/src/api.rs:16-28`) that the UI
never reads; `stages.rs:1329` writes "Read the marking on photo {photo.id}" (internal id — the owner-visible bug).
Observe numbers photos from 1 per call (`stages.rs:47-54, 874, 905-948`); label evidence keeps `photo_id`
(`decide.rs:143-153`, `rules/confidence.rs:84`); product-note observations become "condition photo n"
(`writer/note.rs:185-186, 417-419`); writer findings/questions have no photo field (`writer/api.rs:62-75`, the writer
sees no images, HW4). Hover card precedent: `features/sessions/HoverPreview.tsx` (shadcn HoverCard, 400 px).
**(6) Evidence kind.** `decide_visible` (`rules/confidence.rs:286-332`) always writes the photo read and attaches the
listings as sources when they agree; the Decide prompt (`stages.rs:68`, input `decide.rs:246-255`) gets key, label,
value, confidence, sources — not the evidence kind — so it explains photo values as web findings (the owner's
screenshot). `Provenance` has no evidence kind (`attribute.rs:107-114`). Writes: `writes.rs:155-224`.

## Write
- `docs/implementation/master_plan_corrections.md` (registry, environment, contracts, sequencing, tracker).
- `docs/implementation/phases_corrections.txt` (CR1, CR2, CR3 in order, with a header comment as `phases_live.txt`).
- `docs/implementation/plans/CR1_quick_fixes.md`, `CR2_search_window.md`, `CR3_photos_while_checking.md`, in the format
  of `plans/LV9_preview_corrections.md` (frontmatter `phase`, `title`, `difficulty`, `projection`, `depends_on`,
  `blocked_on`; Tracker line; units table; Read first; what planning found; criteria tables with row id, boundary,
  input, exact outcome, trace to A35 (n) or a contract; core mechanisms; delegated choices; manual try-out; guide files;
  closing gate; empty Review log).
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r1.md` (frontmatter `plan: corrections`,
  `role: plan`, `round: 1`, `state`, `date`, `actor`): files written, counts, the three milestones in plain words (what
  each changes, what the owner can try after it), `⚠ OWNER DECISIONS REQUIRED (n)` with cards verbatim (only where A35
  and the book leave a real gap; otherwise decide the smallest option and list it under Delegated choices).
Commit nothing. Change no code. Do not edit the book.
