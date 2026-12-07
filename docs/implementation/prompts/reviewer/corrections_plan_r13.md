---
plan: corrections
role: plan
round: 13
date: 2026-12-06
---
# Plan "sessions from the phone" (10J LV-D26, changelog D32) — two milestones

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections` (git worktree, branch
`feature/corrections`; never touch the `main` checkout, `STATUS.md` or other tracks' files).

## Context
CR1–CR22 are APPROVED (`docs/implementation/STATUS_corrections.md`). Read the book entries, they are the contract:
`docs/intention/book/10J_live_preview.md` row **LV-D26** (amends LV-D18), changelog **D32**, and the instant standard
(`11_architecture_and_packaging.md` "Instant actions, one standard", D31) which this must follow. The owner reviewed a
proposal page (screens: shooting with ‹ SKU at top left; Done in place of Next after the last shot — same size, the
lower bar must never resize; Sessions screen with search + scan icon and open sessions; search results grouped
Sessions / Start a new session / New item; barcode photo; the set fields step with Start shooting; the Mac showing
"Opened on the phone"; the Menu with Arranged — next and Sessions on top). Earlier plans: `plans/CR21_instant_standard.md`,
`CR22_instant_everywhere.md` (IA contract, lanes, `lib/instant/`, `crates/integrations/src/instant.rs`), `CR13_…` (PL),
`CR17_…` (SH1/SH2 shop values at pick, barcode search). Process: `docs/process/flow.md` §10, §4, §7A.

## Facts (orchestrator survey 2026-12-06; verify)
- Phone: `apps/desktop/src/phone/PhoneApp.tsx` shows not-paired / removed / `Companion`; with no active session it shows
  only `TEXT.noSession` (~:681–685). The phone always follows `store.active_session_id()` (`GET /session`,
  `crates/integrations/src/phone/routes.rs` ~:215–251, ~:637–650; ws `session` message on `ActiveSessionChanged`,
  `ws.rs` ~:153–193). Every action is guarded `body.session_id == active` (`routes.rs` ~:127–133). Routes list
  `routes.rs` ~:60–99; `FEATURES` in `wire.rs` ~:211 (append new ones). `ItemDrawer.tsx`, `ControlBar.tsx`,
  `PropertiesPage.tsx` (empty placeholder).
- Active session: `SessionsService::activate` / `deactivate` (`crates/core/src/services/sessions.rs` ~:237–330);
  `crates/integrations/src/session_switch.rs` `open` / `leave` take only `AppHandles` (Tauri-free). **Blocker:** the
  Mac frontend never listens to `active_session_changed` (emitted `src-tauri/src/lib.rs` ~:3163); `useCaptureTarget` /
  `useResumeActiveSession` in `App.tsx` ~:100–147 drive activation from the Mac's route only. The Mac must follow an
  activation made elsewhere without a loop (route change → activate → event → route change).
- New session on the Mac: `NewSessionDialog.tsx` (nextSku; local search 75 ms; shop search 300 ms; adopt / refresh via
  `crates/integrations/src/item_pick.rs`; create local item `ItemsService::create_local`; `SessionsService::create`;
  properties step `template_rule_keys` + `form_get` + `setAttributeValue`; then navigate → activate). The search helpers
  `search_local`, `search_shop`, `session_page` live privately in `src-tauri/src/commands/items.rs` /
  `sessions.rs` — move them into a Tauri-free place so the Mac commands and the phone routes call the same code.
- Sessions list: `SessionsService::page` / `list` (sessions.rs ~:583–720): substring on title/SKU only (not barcode);
  rows carry `cover_preview_path` (Mac path) — no phone route serves covers.
- "Arranged — next": `crates/integrations/src/instant.rs` `arrange` (~:301–317) → `arranged::arrange`; takes
  `AppHandles` + request id; Mac Header `arrangeAtTap`.
- Instant on the phone: `PhoneAction` always carries `session_id`; `predict(view, …)` refuses another session; open /
  start / finish act with no view or on another session → a sessionless lane (as captures, `{sessionless}`
  PhoneApp.tsx ~:206) or a "sessions" subject; say which, within the IA contract.
- Transport: plain HTTP (LV3) → no `getUserMedia`; the scan uses `<input type="file" accept="image/*" capture>` and
  decodes on the phone. No barcode library today: choose a small, pinned, MIT/Apache decoder (e.g. a zxing build) or
  `BarcodeDetector` where present with the library as fallback; bundle it locally (the phone page has no CDN); decode
  EAN-13/EAN-8/UPC/Code-128 at least; say the bundle size cost and load it lazily only when Scan is tapped.

## What to plan
1. **The Mac follows** (first): an activation made by the phone (or any non-route path) moves the Mac window to that
   session, or to the Sessions list on leave; "Opened on the phone" note; no loop, no double Capture One switch; the
   Mac's own route-driven activation unchanged. Behaviour while the Mac has a dialog or Compose open: say (close it
   and follow, keeping saved work; unsaved drafts follow the existing leave rules).
2. **Shared actions** (book LV-D26 (7)): one Tauri-free module of session actions (search sessions+items, list open
   sessions, open, leave, start from a hit / new item, arrange-and-leave) on the instant standard (ids, lanes,
   `action.done` log), used by both the Mac commands and the phone routes; the Mac's New session dialog and Header
   switch to it with no behaviour change. Search includes barcode for sessions (item barcode) and items (as SH today).
3. **Phone Sessions screen** (LV-D26 (1), (3), (8)): shown when no session is active and from ‹ SKU / Menu → Sessions;
   search with debounce like the Mac; open sessions newest first (paged, small covers via a new cover route with cache
   headers, never full previews); open at the tap (instant; the phone's view cache / skeleton until the session view
   arrives); shutter hidden; minimal, the phone's existing look (`phone.css` tokens, Helvetica, the mono SKU).
4. **Done and the Menu** (LV-D26 (2)): Next → **Done** after the last shot of the template in use, same element, same
   size (a test asserts the control bar's box does not change); Done and Menu → Arranged — next = arrange in the
   background + Sessions at once with the search focused; Menu → Sessions.
5. **Start from the phone** (LV-D26 (4), (5)): tap a shop hit / Mac item / New item (next SKU + item type picker) →
   the session starts and opens; when the type has rule keys, the set-fields step (only those fields, filled from the
   shop after the SH1 wait, saved with the same attribute writes, shows "Set in use: …" from the rule chooser) then
   Start shooting; the barcode scan.
6. **Not slower** (owner): no polling; the Sessions screen reads only on open and on the revisioned change signal
   (IA "told once, read once"); search requests cancel/ignore stale answers; covers are small and cached; nothing new
   runs on the Mac while no phone is on the Sessions screen; log `action.done` for the new actions.

## Constraints
- **Two milestones:** `CR23_phone_sessions` (`depends_on: [CR22_instant_everywhere]`): items 1, 2 (open / leave /
  arrange / search sessions), 3, 4, 6. `CR24_phone_start_session` (`depends_on: [CR23_phone_sessions]`): item 2 (start
  / new item / item search), 5. Projection off; ordered units; ≤ 8 criteria per unit. Implementer: Claude
  (`PSM_IMPLEMENTER=claude`).
- Additive schema only (`ensure.rs`), probably none needed — say.
- Phone wire: additive (new routes, new `FEATURES` entries); an older phone page against a newer Mac and the reverse
  keep working (say how the phone hides Sessions when the Mac lacks the feature).
- Behaviour tests at boundaries: Rust testkit / phone server test client (routes, guard, idempotent ids, open/leave/
  arrange/start through the shared module, the Mac's commands calling the same module, barcode search, cover route
  cache headers, no work while idle); vitest phone (Sessions screen, search grouping, open at the tap with a
  never-resolving fake, Done replaces Next with the same box, Menu rows, set-fields step, scan with a fake decoder);
  vitest Mac (follows an activation event without a loop; "Opened on the phone"; New session dialog unchanged on the
  shared module). No camera, phone, Capture One, Shopify, OpenAI or network in the suite.
- Planner lessons: search every component that renders a changed element (all places that show Next; all listeners of
  the active-session change); write rules the phone predicts into the contract before the rows; count fixtures by type.
- Keep it simple and minimal, the owner's style; no design prototype beyond the reviewed page.
- Format as `plans/CR22_instant_everywhere.md`. Manual try-out in owner words: finish a session with Done on the phone
  and type the next SKU while walking; open another session from the phone and see the Mac follow; ‹ SKU and back;
  start a shop product's session from the phone (a table with Extension Quantity → the set fields step); New item;
  scan a barcode label; the Mac's New session still works.
- Guide updates (flow §7A): `02_architecture.md` (shared session actions; Mac follows activation), `04_change_impact.md`
  (session actions ↔ Mac commands ↔ phone routes; active-session event ↔ Mac route), `05_working.md` (new routes, log
  lines, the barcode decoder). Amend master plan contracts (dated, citing LV-D26 / D32): a short contract for the
  phone's session actions and the Mac following; IA (the sessionless/sessions subject).

## Write
- `docs/implementation/plans/CR23_phone_sessions.md`, `CR24_phone_start_session.md`; append to
  `docs/implementation/phases_corrections.txt`; amend `docs/implementation/master_plan_corrections.md`.
- Handoff `docs/implementation/handoffs/reviewer/handoff_corrections_plan_r13.md` (as r12), the milestones in plain
  words, `⚠ OWNER DECISIONS REQUIRED (n)` only for a real gap the book leaves open.
Commit nothing. Change no code. Do not edit the book.
