---
phase: CR2_search_window
title: The search window as the place to check what research found — trackpad pinch and two-finger move on web pages (WebKit's own magnification, pages still unable to reach the app) and on every zoomable photo (one shared zoom); research source links open as a new tab of the item's Search this photo window (⌘-click still opens the browser); and Keep link stores the page's address in a chosen shop field, asked once per page
difficulty: medium
projection: no
depends_on: [CR1_quick_fixes]
blocked_on: none
---
# CR2 — The search window (changelog A35 (3), (2), (1))

**Tracker:** APPROVED (2026-11-28, opus) — review r1 APPROVED_WITH_NOTES: perimeter = the four unit checkpoints plus the evidence commit, all paths declared (deviations disclosed); review-mode checks green; all 53 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 7 backlog notes.

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
Changelog **A35** corrections (3), (2), (1):
(U1) web pages in the search window zoom with the trackpad (pinch around the pointer, two fingers move the magnified
page) through WebKit's own magnification; proven on this Mac; the trust rule unchanged (ZM2).
(U2) one shared photo zoom for every zoomable photo: pinch zooms around the pointer, two fingers move a zoomed photo,
only the photo under the pointer reacts (ZM1). Built here, reused by CR3.
(U3) research source links open as a new tab of the item's Search this photo window; ⌘-click opens the default browser
(RL).
(U4) the source-link field: Settings → Research names it; the window's address bar has Keep link; the first put-in from
a page asks once whether to keep its link; Shopify lists of links become writable (SL).
**Not here:** the form's large view and the mention previews (CR3 uses U2's component); any change to how a page may
navigate (`allowed_navigation`), to Ask AI or to visual search; LabelCard's link (stays `ExternalLink`).

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 4 units, in order; after each, its **Unit test commands**, then a `CHECKPOINT (not approved):`
commit of that unit's paths. Row ids `CR2·C<n>(<row>)`; tests named after their row (`cr2_c3a_<slug>`). Open details:
A35 first, then `master_plan_corrections.md` §5 and §6, then the smallest option; recorded under **Assumptions**.
Reviewer notes: `docs/implementation/backlog_corrections/CR2_search_window.md`. Implementer: the runner default (Codex).

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | Pages: WebKit trackpad magnification, the probe, the trust-rule guard (ZM2) | 1 | 2 | yes (Rust, guide) |
| U2 | The shared photo zoom (ZM1) | 2 | 13 | yes (TypeScript, guide) |
| U3 | Research links open in the search window (RL1, RL2) | 3 | 13 | yes (Rust, TypeScript, guide) |
| U4 | The source-link field: setting, Keep link, ask once, lists of links (SL1–SL5) | 5 | 25 | yes (Rust, TypeScript, guide) |
| **Total** | | **11** | **53** | |

## Read first (whole milestone)
`docs/process/flow.md` (§4, §4A, §6, §7A, §10) · `master_plan_corrections.md` §3, §4.2, **§5 ZM, RL, SL**, §6, §8, §9 ·
changelog A35 (1), (2), (3) and the A12, A13, A14, A18 entries (the window as it is) · book `08A` §7–§9 (A35 amendment
paragraph), `07A` MC-13 (the type map), `05A` MC-30 (undo) · guide `03_rules_and_principles.md` (the search-window trust
rule row), `02_architecture.md` §`apps/desktop/src-tauri` "Search this photo window", `04_change_impact.md` (the search
window rows).

## What planning found (the causes; each unit fixes its own)
- **(3) Pages zoom only by the toolbar.** Page webviews are native child webviews (`search_window.rs` `page_webview()`
  lines 821–921), with no capability (`capabilities/search.json` names only `search-ui-*`); zoom is `search_web_zoom` →
  page zoom. wry 0.57.1 exposes no `allowsMagnification` setter; WKWebView has one, reachable through Tauri's
  `Webview::with_webview` (tauri 2.12.5 in `Cargo.lock`; `objc2 = "0.6"` is already a dependency of the desktop crate and
  `msg_send!` is already used in `search_window.rs:774–789`). The planner could not open the installed tauri source from
  this session (outside its allowed folders): U1 task 0 grounds it.
- **(3) The side photo.** `features/search/ZoomablePhoto.tsx`: a plain wheel zooms (factor 0.0025/px), ctrl+wheel zooms
  (0.01/px); there is no two-finger move and no WebKit gesture handling. The compose editor already handles WebKit's
  pinch both ways (`features/compose/machine.ts` rules 7, 11: wheel+ctrl and `gesture*` events, "WebKit sends both").
- **(2) Links leave the app.** Every research link is `components/ExternalLink.tsx` (`openUrl`, plugin-opener):
  `AiPopover.tsx:91`, `AiReviewTab.tsx:172`, `ResearchPanel.tsx:120`. The window opens only on a photo
  (`search_window_open`, `commands/search.rs:84–109`; `window::open` `search_window.rs:665–720` emits `search_photo` to an
  open window); its first tab always starts a Lens search of that photo (`SearchWindow.tsx:334–340`).
- **(1) No source link.** The window knows each tab's URL (`search_web_page`, `SearchWindow.tsx:347–353`). Put in goes
  `search_put_text`/`search_put_value` → `put()` (`commands/search.rs:545–632`) → `set_value(…, Provenance::Human)`; Undo
  by `search_put_back`. **Lists of links are not writable today:** `type_map.rs::to_core` maps `list.url` to `Reference`
  (`_ =>` arm, line 109), never written; `list.single_line_text_field` is `Tags` (a JSON array of strings, order kept,
  duplicates dropped, `values.rs:245–255`), and writes send the definition's own `platform_type`
  (`adapter.rs:1378–1379`), so Tags' array is exactly a `list.url` value. No research setting names a source field.

## Shared for all units
- **UI boundary:** the component rendered with `@/services/*` and `@tauri-apps/plugin-opener` mocked, as
  `features/search/__tests__/a18_search_tabs.test.tsx` and `features/form/__tests__/*` do.
- **Rust boundary:** inline `#[cfg(test)]` rows in the desktop crate (`search_window.rs`, `commands/search.rs`), core
  and integrations; a `TestApp` for the service (U4).
- **WebKit events in jsdom:** a pinch is dispatched as `new Event('gesturestart' | 'gesturechange' | 'gestureend')`
  with `scale`, `clientX`, `clientY` assigned (the shape `useComposeGesture.ts` reads, `GestureLike`), and/or a
  `WheelEvent('wheel', {deltaX, deltaY, ctrlKey, clientX, clientY, cancelable: true})`; element rectangles stubbed with
  `getBoundingClientRect` (jsdom has no layout).
- **Core mechanisms** (the only unit tests, flow §4): `components/zoom/zoom.ts` (U2), `search_window.rs::pin_for_url`
  and `search_route` (U3), `crates/core/src/mechanisms/source_link.rs` (U4).

## Unit 1 — Pages: WebKit's trackpad magnification (A35 (3); ZM2)

**Unit id:** `CR2·U1` · **Rows:** CR2·C1 · **Changes app files:** yes (Rust, guide)

### Goal
`allow_magnification` on every new page webview; the probe on this Mac; the trust-rule guard as a test. Fallback per
ZM2 when the API is not there.

### Read first
`apps/desktop/src-tauri/src/search_window.rs` (`page_webview`, `ensure_tab`, the `objc2` block at 774–789, the tests at
939+), `apps/desktop/src-tauri/capabilities/{default.json, search.json}`, `apps/desktop/src-tauri/src/page_popups.js`,
`apps/desktop/src-tauri/Cargo.toml` (`objc2`), the installed `tauri-2.12.5/src/webview/mod.rs` (task 0).

### Files
Edited: `apps/desktop/src-tauri/src/search_window.rs` (function, call in `ensure_tab`, tests). Guide:
`docs/guide/03_rules_and_principles.md` (trust-rule row: magnification is native, no script), `02_architecture.md`
(Search this photo window).

### Core mechanisms
None.

### Ordered tasks
0. **Ground the API** (installed source, rule 17): in `~/.cargo/registry/src/*/tauri-2.12.5/src/webview/mod.rs` find
   `with_webview` and, for macOS, `PlatformWebview::inner` (what it returns: the `WKWebView` pointer). Record both with
   `file:line` in the handoff. If absent or not a `WKWebView`: the **fallback** of ZM2 (log `allowed=unavailable`, nothing
   else) and say so in the handoff; continue with the rest of the milestone.
1. `allow_magnification`: `with_webview` → on macOS `msg_send![wk, setAllowsMagnification: true]`, read
   `allowsMagnification` back, log `search_window.magnification session= tab= allowed=`; on other platforms nothing.
   Call it once per page webview right after `ensure_tab` adds it.
2. **Probe on this Mac** (rule 1 exemption: a hardware check; record in the Review log and the handoff): run the dev app
   (`cd apps/desktop && PSM_DATA_DIR=$HOME/psm-corrections-dev npm run tauri -- dev`), open a session's search window,
   and read the log line `allowed=true` for the first tab. If the session cannot drive the GUI, record "probe not run:
   <why>" and the owner's try-out step 1 covers it.
3. The guard rows; guide.

### Criteria (1 criterion, 2 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR2·C1(a) | the capability files | every `*.json` in `apps/desktop/src-tauri/capabilities/`, parsed | no `windows` or `webviews` entry equals `*` or starts with `search-web`; no file has a `remote` key | ZM2, Invariant ZM, trust rule |
| CR2·C1(b) | `popup_script()` (the only script page frames run) | its text | contains none of `__TAURI`, `invoke`, `ipc`, `postMessage` | ZM2, Invariant ZM |

### Delegated choices
How `allow_magnification` is written for non-macOS targets (a no-op behind `cfg`) · whether the read-back is logged at
`info` or `debug` (info: it is the probe's evidence).

### Notes
- Pinching over a page reaches only the native page view (it is a separate view above the app's page), so "the gesture
  acts on the container under the pointer" holds without code.
- The toolbar zoom (page zoom) and magnification are independent; both may be in effect.

### Unit test commands
`cd apps/desktop && npm run build` (once) · `cargo test -p psm-desktop --lib search_window::` · `cargo clippy -p
psm-desktop --all-targets -- -D warnings`

## Unit 2 — The shared photo zoom (A35 (3); ZM1)

**Unit id:** `CR2·U2` · **Rows:** CR2·C2–C3 · **Changes app files:** yes (TypeScript, guide)

### Goal
`components/zoom/zoom.ts` (pure, ZM1's `wheelAction` and the A18 functions moved) and `components/zoom/ZoomablePhoto.tsx`
(moved; wheel per `wheelAction`, WebKit gestures, `data-view`, `onSearch` optional). The search window imports it;
`features/search/ZoomablePhoto.tsx` is removed.

### Read first
`features/search/ZoomablePhoto.tsx`, `features/search/SearchWindow.tsx` (its use, line ~540),
`features/compose/{machine.ts (rules 7, 11), useComposeGesture.ts (lines 196–277)}`, the tests in
`features/search/__tests__/` that touch the side photo (`a18_search_tabs.test.tsx`, `a12_search_window.test.tsx`).

### Files
New: `components/zoom/zoom.ts`, `components/zoom/ZoomablePhoto.tsx`, `components/zoom/__tests__/{cr2_core.test.ts,
cr2_zoom.test.tsx}`. Edited: `features/search/SearchWindow.tsx` (import). Removed: `features/search/ZoomablePhoto.tsx`.
An existing search test that asserts a **plain** wheel zooms the side photo changes to a ⌘/ctrl wheel (A35 (3):
two fingers now move), listed in the handoff. Guide: `02_architecture.md` §Frontend structure (shared zoom),
`04_change_impact.md` (a row: "a zoomable photo" → use `components/zoom`).

### Core mechanisms
`zoom.ts`: `wheelAction` (one test per rule (1)–(4) of ZM1), `zoomAround`, `keepInside`, `panBy`.

### Ordered tasks
1. Move the pure functions; add `PINCH_PER_PX`, `panBy`, `wheelAction`.
2. `ZoomablePhoto`: wheel by `wheelAction` (prevent default only when it says so), `gesturestart/change/end` on the
   element, `data-view`, `onSearch` optional; click, double-click and drag as before.
3. Search window import; tests; guide.

### Criteria (2 criteria, 13 rows)
C2: `wheelAction` and the geometry, input → output (box 400 × 300, view `FIT` unless a row says otherwise).
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR2·C2(a) | `wheelAction` | `{dx: 0, dy: −50, ctrlKey: true}`, `gestureActive` false | `{kind: "zoom", factor: exp(0.5)}` | ZM1 (2) |
| CR2·C2(b) | `wheelAction` | `{dy: −50, metaKey: true}` | `{kind: "zoom", factor: exp(0.5)}` | ZM1 (2) |
| CR2·C2(c) | `wheelAction` | view `{scale: 2, x: 0, y: 0}`, `{dx: 30, dy: 40}` | `{kind: "pan", view: {scale: 2, x: −30, y: −40}}` | ZM1 (3) |
| CR2·C2(d) | `wheelAction` | view `{scale: 2, x: −190, y: 0}`, `{dx: 30, dy: 0}` | `{kind: "pan", view: {scale: 2, x: −200, y: 0}}` (`keepInside`: half the overflow, 200) | ZM1 (3), A18 bounds |
| CR2·C2(e) | `wheelAction` | view `FIT`, `{dx: 0, dy: 40}` | `{kind: "pass"}` | ZM1 (4) |
| CR2·C2(f) | `wheelAction` | `{dy: −50, ctrlKey: true}`, `gestureActive` true | `{kind: "swallow"}` | ZM1 (1) |
| CR2·C2(g) | `zoomAround` | view `{scale: 2, x: 10, y: 0}`, scale 1.0005 | `FIT` | ZM1 (A18 fit rule) |
| CR2·C3(a) | `ZoomablePhoto` | ctrl wheel `deltaY −100` at 100 px right of centre | `data-zoom` "2.72"; `data-view` = `zoomAround(FIT, e, {x: 100, y: 0}, box)` to 2 decimals; the event's `defaultPrevented` true | ZM1 (2), A35 (3) |
| CR2·C3(b) | same | zoomed to 2× (ctrl wheel), then a plain wheel `deltaX 30, deltaY 40` | `data-view` x and y each 30 and 40 lower than before (inside bounds); `defaultPrevented` true | ZM1 (3), A35 (3) ("two fingers move") |
| CR2·C3(c) | same | at 1×, a plain wheel `deltaY 40` | `data-view` "1.00,0.00,0.00"; `defaultPrevented` false | ZM1 (4) |
| CR2·C3(d) | same | `gesturestart` at centre, `gesturechange` scale 2, then a ctrl wheel `deltaY −100`, then `gestureend`, then the same ctrl wheel | after the change `data-zoom` "2.00"; the wheel during the gesture leaves it "2.00"; the wheel after `gestureend` raises it | ZM1 (1), gesture rules |
| CR2·C3(e) | two `ZoomablePhoto`s side by side | a ctrl wheel on the first | the first's `data-zoom` > 1; the second's "1.00" | ZM1 ("the container under the pointer only") |
| CR2·C3(f) | same | rendered without `onSearch` | no button named "Search this photo"; with `onSearch`, the button is there and calls it | ZM1, A35 (4) (the form drops the pill) |

### Delegated choices
Whether `ZoomablePhoto` keeps `motion`'s spring for wheel pans (a pan from a wheel may skip the spring, as a drag does) ·
the internal shape of `wheelAction`'s result beyond the four kinds.

### Notes
- Click-to-zoom (2.5×), double-click to fit and drag pan stay as A18 built them; their existing tests keep passing.

### Unit test commands
`cd apps/desktop && npx vitest run src/components/zoom src/features/search` · `npm run typecheck`

## Unit 3 — Research links open in the search window (A35 (2); RL1, RL2)

**Unit id:** `CR2·U3` · **Rows:** CR2·C4–C6 · **Changes app files:** yes (Rust, TypeScript, guide)

### Goal
RL2: `search_window_open_url`, `pin_for_url`, `search_route`, the `search_open_url` event; the window opening on a URL
(route) or adding a URL tab (event). RL1: `ResearchLink` in the popover, the review tab and the research panel.

### Read first
`apps/desktop/src-tauri/src/commands/search.rs` (`web_url`, `search_window_open`, `search_web_go`),
`apps/desktop/src-tauri/src/search_window.rs` (`window::open`, `ensure_tab`), `apps/desktop/src/services/search.ts`,
`features/search/SearchWindow.tsx` (`newTab`, `searchInNewTab`, `onSearchEvents`, the route parsing),
`components/ExternalLink.tsx`, `features/form/{AiPopover.tsx, AiReviewTab.tsx, ResearchPanel.tsx, FormDialog.tsx}`
(where `sessionId` is in scope), `crates/core/src` MC-5 display order (`features/workspace/order.ts` is its TS form).

### Files
Edited: `apps/desktop/src-tauri/src/{commands/search.rs, search_window.rs, lib.rs}` (+ bindings),
`apps/desktop/src/services/search.ts`, `features/search/SearchWindow.tsx`, `features/form/{AiPopover.tsx,
AiReviewTab.tsx, ResearchPanel.tsx}` (and the components between `FormBody` and them that must pass `sessionId`). New:
`apps/desktop/src/components/ResearchLink.tsx`, `features/form/__tests__/cr2_research_links.test.tsx`,
`features/search/__tests__/cr2_open_url.test.tsx`. Guide: `01_product.md` §Research assistant (links open in the search
window), `02_architecture.md` (Search this photo window: opening on a URL), `04_change_impact.md` (search-window tabs row).

### Core mechanisms
`pin_for_url`, `search_route` (inline tests).

### Ordered tasks
1. `pin_for_url`, `search_route`, the command (refusals `not_a_web_page`, `no_photo`), the event; registration, bindings.
2. `SearchWindow`: the route's `url` → first tab is a page tab (`goTo`, no `startLens`); the event → a new current tab.
3. `ResearchLink` and its three uses.
4. Tests; guide.

### Criteria (3 criteria, 13 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR2·C4(a) | `pin_for_url` | Main photos 30 (position 2), 31 (position 1); a Condition photo 40 | `Some(31)` | RL2, MC-5 |
| CR2·C4(b) | `pin_for_url` | no Main; unreviewed 50 (`captured_at` 9), 51 (`captured_at` 5); Condition 40 | `Some(51)` | RL2, MC-5 |
| CR2·C4(c) | `pin_for_url` | only Condition 41 (position 2), 40 (position 1); and separately: no photo, or only Deleted ones | `Some(40)`; `None` | RL2 |
| CR2·C4(d) | `search_route` | `(7, 12, Some("https://www.pamono.se/x?a=1&b=2"))`; `(7, 12, None)` | `index.html#/search/7/12?url=https%3A%2F%2Fwww.pamono.se%2Fx%3Fa%3D1%26b%3D2`; `index.html#/search/7/12` | RL2 |
| CR2·C4(e) | the command's URL check (`web_url`) | `file:///etc/hosts`, `http://localhost:1420/`, `http://192.168.1.2/`, `tauri://localhost`, `javascript:alert(1)`; `https://www.pamono.se/x` | the five refused `not_a_web_page`; the last accepted | RL2, trust rule |
| CR2·C5(a) | `AiPopover` (session 5) | click a source link `https://www.pamono.se/x` | `openSearchWindowOnUrl(5, "https://www.pamono.se/x")` once; `openUrl` not called | RL1, A35 (2) |
| CR2·C5(b) | same | ⌘-click (`metaKey: true`) the same link | `openUrl("https://www.pamono.se/x")` once; `openSearchWindowOnUrl` not called | RL1 |
| CR2·C5(c) | `AiReviewTab` (session 5) | click a source chip | as (a) | RL1 |
| CR2·C5(d) | `ResearchPanel` (session 5) | click a step's source link | as (a) | RL1 |
| CR2·C5(e) | `AiPopover` | `openSearchWindowOnUrl` rejects with code `no_photo`; separately with code `search_tab_refused`, message "x" | first: `openUrl(url)` once, no toast; second: toast "Could not open the link: x", `openUrl` not called | RL1 |
| CR2·C6(a) | `SearchWindow` | route `#/search/7/12?url=https%3A%2F%2Fwww.pamono.se%2Fx` | one tab; `goTo(7, <that tab>, "https://www.pamono.se/x")`; `startLens` not called; the pinned photo is 12 | RL2 |
| CR2·C6(b) | same | an open window (route without `url`, one Lens tab) receives `search_open_url {session_id: 7, url: "https://a.se/p"}` | two tabs; the new one is current; `goTo(7, <new tab>, "https://a.se/p")`; the pinned photo unchanged | RL2 |
| CR2·C6(c) | same | the event with `session_id: 8` | still one tab; `goTo` not called for it | RL2 |

### Delegated choices
The new tab's title until the page reports one (the host) · whether `ResearchLink` keeps `ExternalLink`'s look (it does,
same classes) · how `sessionId` reaches the three components (props from `FormBody`).

### Notes
- The window event for an open window brings it forward exactly as `window::open` does for a photo today.

### Unit test commands
`cd apps/desktop && npm run build` (once) · `cargo test -p psm-desktop --lib cr2_` · `cargo test -p psm-desktop
export_bindings` · `cd apps/desktop && npx vitest run src/features/search src/features/form` · `npm run typecheck`

## Unit 4 — The source-link field (A35 (1); SL1–SL5)

**Unit id:** `CR2·U4` · **Rows:** CR2·C7–C11 · **Changes app files:** yes (Rust, TypeScript, guide)

### Goal
SL5 in the type map; SL1 the setting (`research.source_link_key`) and `eligible`; SL2 `keep_link`; SL3
`AttributesService::keep_link` and the commands `search_source_field`, `search_keep_link`; SL4 Keep link and the
ask-once question in the window; the Settings → Research row.

### Read first
`crates/integrations/src/commerce/shopify/type_map.rs` (`to_core`, `from_platform_string`, `to_platform_string`, its tests),
`crates/core/src/mechanisms/values.rs` (Tags), `crates/core/src/services/attributes.rs` (`set_value`),
`crates/core/src/services/history.rs` (`HistoryService::undo`), `crates/research/src/config.rs` (`ResearchSettings`,
`validate`), `apps/desktop/src-tauri/src/commands/search.rs` (`put`, `search_put_back`), `search_window.rs` (`nav_kind`),
`features/search/{SearchWindow.tsx, SelectionBar.tsx}`, `features/settings/{ResearchSection.tsx, ShopFieldPicker.tsx}`,
`components/ui/select.tsx` (`ChoiceSelect`), tests `features/search/__tests__/{a14_selection_bar.test.tsx,
a15_keep_selection.test.tsx}`, `crates/testkit/tests/suite/` a test that writes attribute values and undoes them (e.g.
`p10_attributes.rs`).

### Files
Edited: `crates/integrations/src/commerce/shopify/type_map.rs`, `crates/core/src/mechanisms/mod.rs`,
`crates/core/src/services/attributes.rs`, `crates/core/src/error.rs`, `apps/desktop/src-tauri/src/commands/items.rs`
(code map), `crates/research/src/config.rs`, `apps/desktop/src-tauri/src/commands/search.rs` (+ registration, bindings),
`apps/desktop/src/services/search.ts`, `features/search/SearchWindow.tsx` (and `SelectionBar.tsx` only if the question
is raised from its put-in path), `features/settings/ResearchSection.tsx`. New: `crates/core/src/mechanisms/source_link.rs`,
`crates/testkit/tests/suite/cr2_source_link.rs` (+ `mod` line), `features/search/__tests__/cr2_keep_link.test.tsx`,
`features/settings/__tests__/cr2_source_link_setting.test.tsx`. Guide: `01_product.md` (Keep link, the setting, lists of
links; §Book pending updates: `list.url`), `02_architecture.md` (Search this photo window: Keep link),
`03_rules_and_principles.md` (trust row: Keep link writes only from a click in the app's page), `04_change_impact.md`
(type map row; search window rows).

### Core mechanisms
`source_link.rs`: `keep_link` (one test per SL2 table line), `page_address`, `eligible`.

### Ordered tasks
1. SL5 (`list.url` → Tags) and its test.
2. `source_link.rs`; the settings key and its validation; `AttributesService::keep_link`; the error code.
3. Commands, bindings, TS wrappers.
4. The window: Keep link in the address bar; the ask-once state keyed by `page_address`; the question after a
   successful Put in / Ask AI fill; toasts with Undo (`putBack`).
5. Settings → Research row; tests; guide.

### Criteria (5 criteria, 25 rows)
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR2·C7(a) | `keep_link` | Tags, none, `https://a.se/p#top` | `Write {value: ["https://a.se/p"], outcome: Added}` | SL2 row 1, `page_address` |
| CR2·C7(b) | `keep_link` | Tags, `["https://b.se/q"]`, `https://a.se/p` | `Write {value: ["https://b.se/q", "https://a.se/p"], outcome: Added}` | SL2 row 2 |
| CR2·C7(c) | `keep_link` | Tags, `["https://a.se/p#x"]`, `https://a.se/p` | `Already` | SL2 row 3 (no duplicate) |
| CR2·C7(d) | `keep_link` | Url, none, `https://a.se/p`; Text, none, same | both `Write {value: "https://a.se/p", outcome: Added}` | SL2 row 4 |
| CR2·C7(e) | `keep_link` | Url, `"https://b.se/q"`, `https://a.se/p`; Text, `"Bukowskis"`, same | both `Write {value: "https://a.se/p", outcome: Replaced}` | SL2 row 5 |
| CR2·C7(f) | `keep_link` | Url, `"https://a.se/p"`, `https://a.se/p#y` | `Already` | SL2 row 6 |
| CR2·C7(g) | `keep_link` | Choice, Textarea, MultiChoice, Reference, each with none | each `NotEligible` | SL2 row 7, SL1 |
| CR2·C8(a) | `AttributesService::keep_link` | `research.source_link_key` = a writable Tags shop field holding `["https://b.se/q"]`; `keep_link(item, key, "https://a.se/p")` | stored value `["https://b.se/q","https://a.se/p"]`, provenance `human`; result `added`, `previous` `Some("[\"https://b.se/q\"]")` | SL3, MC-30 |
| CR2·C8(b) | `HistoryService::undo` | after (a), undo once; then undo again | after the first: the field is `["https://b.se/q"]`; the second undo does not change the field (one step) | SL3, MC-30 |
| CR2·C8(c) | `AttributesService::keep_link` | the key `""`; a key not a definition; a Choice field; a non-writable Url field | each refused `source_link_unavailable`; no value written (the field unchanged) | SL1, SL3 |
| CR2·C8(d) | research settings `validate` | patch `{"source_link_key": 5}`; `{"source_link_key": ""}`; `{"source_link_key": "custom.sources"}` | the first refused (the text names `source_link_key`); the other two accepted | SL1 |
| CR2·C9(a) | `type_map::to_core` | `"list.url"` with an access that permits writing | `(CoreType::Tags, true)` | SL5 |
| CR2·C9(b) | `from_platform_string` / `to_platform_string` | `"list.url"`, `"[\"https://a.se/p\"]"`; Tags, `["https://a.se/p"]` | `["https://a.se/p"]`; `"[\"https://a.se/p\"]"` | SL5 |
| CR2·C10(a) | `SearchWindow` | `sourceField` resolves `null`; a tab on `https://www.pamono.se/x`; a successful Put in | no button named "Keep link"; no question toast | SL1, A35 (1) ("no setting chosen") |
| CR2·C10(b) | same | `sourceField` → `{key: "custom.sources", label: "Sources", kind: "list"}`; tab on `https://www.pamono.se/x#a`; press "Keep link"; `keepLink` → `{outcome: "added", previous: null}`; press the toast's "Undo" | `keepLink(7, "https://www.pamono.se/x")`; toast "Link kept in Sources"; Undo → `putBack(7, "custom.sources", null)` | SL3, SL4 |
| CR2·C10(c) | same | tabs on `https://www.google.com/search?q=chair`, `https://lens.google.com/upload`, `https://consent.google.com/x`; a Put in on each | "Keep link" disabled with title "Open a page to keep its link" on each; no question | SL4 (keepable) |
| CR2·C10(d) | same | on page P a Put in succeeds | toast "Keep this page's link in Sources?" with "Keep link" and "No"; pressing "Keep link" calls `keepLink(7, P)` | SL4, A35 (1) |
| CR2·C10(e) | same | after (d) answered "No": a second Put in on P; navigate to Q and Put in; back to P and Put in | no question on P; one question on Q; none on P again | SL4 ("asks once … a different page asks again") |
| CR2·C10(f) | same | press "Keep link" on P, then a Put in on P | no question | SL4 |
| CR2·C10(g) | same | on P (not asked) `askAi` in "Fill fields" mode resolves with 1 suggestion written; separately an answer-mode "Put in" (`putValue`) on page R | one question for P; one question for R | SL4 ("given to Ask AI and accepted") |
| CR2·C10(h) | same | `keepLink` → `{outcome: "already"}` | toast "Already in Sources" with no "Undo" | SL2, SL4 |
| CR2·C10(i) | same | the field already holds P (`sourceField` plus the form value read the window uses shows P in the list) and a Put in on P | no question | SL4 |
| CR2·C11(a) | Settings → Research | definitions: Text `custom.src_text`, Url `custom.src_url`, Tags `custom.sources`, Choice `custom.style`, Textarea `custom.notes`, a non-writable Url `custom.locked`, a core field | the "Source link field" select offers exactly "None", "Src text (custom.src_text)", "Src url (custom.src_url)", "Sources (custom.sources)" | SL1 |
| CR2·C11(b) | same | choose "Sources (custom.sources)" and save | the settings patch carries `research.source_link_key` = `"custom.sources"`; choosing "None" saves `""` | SL1 |
| CR2·C11(c) | same | no shop connected (`shopDomain` null) | the select is replaced by "Connect a shop to choose fields" | SL1 |

### Delegated choices
Where Keep link sits in the address bar (beside Save page, the bar's button style) · how the window learns that the
field already holds the page (the stored value returned by `keepLink`/`putText`, or a read of the field's value through
an existing command; the smallest that answers C10(i)) · whether the question's toast stays until answered (it does not
block anything; dismissed counts as asked).

### Notes
- Keep link is a field write like Put in; it never runs from the page webview (trust rule): only a click in the app's
  page calls `search_keep_link`.
- A Shopify `list.url` field becomes a tag list in the form too (SL5); Shopify checks that each entry is a URL when it
  publishes.

### Unit test commands
`cargo test -p psm-core --lib source_link::` · `cargo test -p psm-integrations --lib type_map::` · `cargo test -p
psm-research --lib config::` · `cargo test -p psm-testkit --test suite cr2_source_link::` · `cargo test -p psm-desktop
export_bindings` · `cd apps/desktop && npx vitest run src/features/search src/features/settings` · `npm run typecheck`

## Guide files (flow §7A)
Named per unit above. In short: `01_product.md` (§Research assistant: links open in the search window, Keep link and
the source-link field, trackpad zoom; §Book pending updates: `list.url` → Tags), `02_architecture.md` (Search this photo
window: magnification, opening on a URL, Keep link; Frontend structure: `components/zoom`), `03_rules_and_principles.md`
(the trust-rule row: magnification is native and adds no script; Keep link only from the app's page),
`04_change_impact.md` (search-window rows, type-map row, a zoomable-photo row).

## Closing gate (once, after the last unit)
`cd apps/desktop && npm run build` (first) · `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D
warnings` · `cargo fmt --all -- --check` · `tools/sidecar/build.sh --stub --test` · `cd apps/desktop && npm run
typecheck` · `npm test`. One command at a time.

## Review mode
The reviewer reads the units in order and runs, once: `cargo test -p psm-desktop --lib search_window::` · `cargo test
-p psm-desktop --lib cr2_` · `cargo test -p psm-core --lib source_link::` · `cargo test -p psm-integrations --lib
type_map::` · `cargo test -p psm-testkit --test suite cr2_source_link::` · `cd apps/desktop && npx vitest run
src/components/zoom src/features/search src/features/form src/features/settings` · `npm run typecheck`. Only B1–B4
block. Also check, by reading: the handoff cites the installed tauri source for `with_webview`/`inner` (or records the
fallback) and the probe's result; no capability, script or IPC was added for pages (B3 if one was); `wheelAction`'s
four rules are ZM1's; the three research link sites use `ResearchLink` and LabelCard does not; `keep_link` is SL2's
table; the ask-once key is `page_address` and its scope one window; the changed tests are exactly those listed. Notes go
to `docs/implementation/backlog_corrections/CR2_search_window.md`.

## Manual try-out (the narrative is built from this)
On this Mac, the app built from this branch, with the real data and the trackpad:
1. Open a session's **Search this photo** window. On the Google page, pinch: the page zooms in around your fingers; move
   two fingers: the magnified page moves. Pinch out to go back.
2. Over the photo on the right, pinch: it zooms around your fingers; move two fingers: the zoomed photo moves; the page
   beside it does not react.
3. In the form's AI review, click a source link of a suggestion: it opens as a new tab of the search window, beside the
   item's photos. ⌘-click another: it opens in your browser.
4. In **Settings → Research**, choose the **Source link field** (your shop's field for sources).
5. In the search window, on a dealer's page, select the designer's name and Put it in: the window asks "Keep this page's
   link in …?"; press Keep link. Put in the manufacturer from the same page: no question. Open another page and put
   something in: it asks again. Check the field in the form: the addresses are there, each once; ⌘Z takes back the last.

## Review log
- 2026-11-28, codex, implement r1: U1 `48ca4908`, U2 `a4605ff4`, U3 `2e2ac56b`, U4 `20e74508`. Built native WKWebView magnification, shared photo zoom, URL-open research tabs, and source-link storage/setting/window flow. Assumptions: non-macOS magnification is unavailable; an offered source prompt counts as asked as soon as displayed; the window reads a source field's held value from the form. Deviation: removed the popup shim's no-op `postMessage` property to meet C1(b); added route wiring in `main.tsx`, settings DTO in `commands/settings.rs`, generated bindings and fixture updates. Native GUI probe not run in this unattended shell session; owner try-out covers it. Closing gate: build, workspace suite, clippy, fmt, stub sidecar, typecheck, UI suite all green. Focused criterion tests added after the closing gate passed; their four UI files and core/type-map modules were rerun green, with no production change after the gate.
- 2026-11-28, opus, review r1: **APPROVED_WITH_NOTES.** Perimeter: `48ca4908`, `a4605ff4`, `2e2ac56b`, `20e74508` and the evidence commit `7f2a5180` (test-only additions and the handoff) equal the handoff's file list. Every path outside the units' lists is disclosed and allowed by the §3 perimeter rule (`page_popups.js`, `main.tsx`, `commands/settings.rs`, `bindings.ts`, `MetafieldInput.tsx`/`FormDialog.tsx`, five settings fixtures, the changed `a18` wheel test and the `a11` source-link test). Review-mode checks run once, all green: desktop `search_window::` 20/20, desktop `cr2_` 7/7, core `source_link::` 9/9, integrations `type_map::` 5/5, testkit `cr2_source_link::` 3/3, research `config::` 10/10, Vitest zoom/search/form/settings 55 files 322 tests, typecheck. Verified by reading: the Tauri citation (`webview/mod.rs:199–205` `inner()` → WKWebView, `:1857–1866` `with_webview`), checked in the installed source; probe not run, recorded; no capability, script or IPC added for pages (`postMessage` removed from the stand-in only); `wheelAction` is ZM1's four rules in order; the three research link sites use `ResearchLink`, LabelCard does not; `keep_link` is SL2's table; the ask-once key is `page_address`, kept in the window's state; `?url=` route parse checked by hand against the Rust encoder. No assumption contradicts A35 or §5. Notes: `backlog_corrections/CR2_search_window.md` (keepable rule differs from `nav_kind` on country Google domains; two §6 texts; route parse untested; `postMessage` removal; field rule in a command; wheel pan reads last render; live probe pending).
