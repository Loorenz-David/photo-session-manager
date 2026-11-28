---
plan: CR2_search_window
role: implement
round: 1
state: DONE
date: 2026-11-28
actor: codex
---

# CR2 search window — implement r1

## What was built

Pages in Search this photo now request native WebKit trackpad magnification. The side photo uses a shared zoom component with pointer-centred pinch, two-finger pan, and fit on double-click. Research source links open in a new tab beside the item's photo; ⌘-click still opens the browser. Settings → Research offers a Source link field, and the search window can keep a dealer page's address in it, with Undo and one question per page after a successful Put in or Ask AI fill. Shopify `list.url` fields are writable ordered link lists.

## Tests → criterion rows

- C1(a–b): `search_window::tests::cr2_c1a`, `cr2_c1b` inspect every capability JSON and the actual popup script.
- C2(a–g): `components/zoom/__tests__/cr2_core.test.ts` exercises the pure wheel and geometry rules.
- C3(a–f): `components/zoom/__tests__/cr2_zoom.test.tsx` exercises the rendered photo and gesture boundary.
- C4(a–d): `search_window::tests::cr2_c4a` through `cr2_c4d`; C4(e): `commands::search::cr2_tests::cr2_c4e`.
- C5(a,b,e): `features/form/__tests__/cr2_research_links.test.tsx` renders the AI popover and refusal paths. C5(c): changed `a11_ai_review_tab.test.tsx` checks its source chip. C5(d): `cr2_research_links.test.tsx` renders the research panel's source step.
- C6(a,b): `a18_search_tabs.test.tsx`; C6(c): `cr2_open_url.test.tsx` exercises the event filter.
- C7(a–g): `crates/core/src/mechanisms/source_link.rs` tests; additional eligibility and fragment tests exercise its other named core mechanisms.
- C8(a–c): `crates/testkit/tests/suite/cr2_source_link.rs` exercises stored values, provenance, undo and refusals. C8(d): `config::cr2_tests`.
- C9(a,b): `type_map::tests::cr2_c9a`, `cr2_c9b`.
- C10(a–i): `features/search/__tests__/cr2_keep_link.test.tsx` exercises the window against service mocks, including the two C10(g) paths; the C10(c) test enumerates search, Lens and consent URLs.
- C11(a–c): `features/settings/__tests__/cr2_source_link_setting.test.tsx` checks the picker, saved key and unconnected shop.

## Assumptions

- Non-macOS targets log `allowed=unavailable` and leave page zoom as it was.
- A page counts as asked when the question toast is shown; dismissing it therefore does not ask again.
- A field's existing source address is read from the form already loaded in the search window. The chosen source field is a shop definition; if it is hidden from that form's layout, the backend still deduplicates on Keep link.
- A newly opened URL tab shows its host until its page reports a title.

## Deviations

- Removed the popup shim's no-op `postMessage` property (`page_popups.js`, outside U1's listed files). It made the exact C1(b) script rule fail, and removing it does not change navigation or app access.
- Added `main.tsx` for URL route handoff, `commands/settings.rs` for the research settings DTO, and generated `services/bindings.ts`; these are required wiring for declared changes.
- Updated existing search, form and settings test fixtures for changed behavior and the new required setting key. The prior plain-wheel test now uses ctrl-wheel. Focused coverage additions after the closing gate changed only tests.
- The native GUI probe was not run: this unattended shell session has no reliable way to open a session's search window and inspect its log. The source was grounded in the installed Tauri version and the owner try-out below remains the live check.

## Files changed

Production: `apps/desktop/src-tauri/src/{search_window.rs,page_popups.js,commands/search.rs,commands/settings.rs,commands/items.rs,lib.rs}`, `crates/core/src/{mechanisms/source_link.rs,mechanisms/mod.rs,services/attributes.rs,error.rs}`, `crates/research/src/config.rs`, `crates/integrations/src/commerce/shopify/type_map.rs`, `apps/desktop/src/{main.tsx,services/search.ts,services/bindings.ts,components/ResearchLink.tsx,components/zoom/,features/search/SearchWindow.tsx,features/form/AiPopover.tsx,features/form/AiReviewTab.tsx,features/form/ResearchPanel.tsx,features/form/FormDialog.tsx,features/form/MetafieldInput.tsx,features/settings/ResearchSection.tsx}`. Tests: `crates/testkit/tests/suite/{main.rs,cr2_source_link.rs}` and the focused frontend tests named above, plus the five settings fixtures. Guide: `docs/guide/{01_product.md,02_architecture.md,03_rules_and_principles.md,04_change_impact.md}`. Process: this handoff and the plan's tracker/Review log.

## Checkpoint SHA

1. U1: `48ca4908`
2. U2: `a4605ff4`
3. U3: `2e2ac56b`
4. U4: `20e74508`

## Stamp

- Installed Tauri source: `~/.cargo/registry/src/*/tauri-2.12.5/src/webview/mod.rs:200–205` documents `PlatformWebview::inner()` as the WKWebView handle and returns `*mut c_void`; `:1857–1865` exposes `Webview::with_webview` and passes `PlatformWebview` to the closure.
- Unit commands: U1 build, desktop `search_window::` tests, clippy passed; U2 zoom/search Vitest and typecheck passed; U3 build, desktop `cr2_`, binding export, form/search Vitest and typecheck passed; U4 core, integrations, research, testkit tests, binding export, settings/search Vitest and typecheck passed.
- Closing gate, in order: `npm run build` (pass), `cargo test --workspace` (pass), `cargo clippy --workspace --all-targets -- -D warnings` (pass), `cargo fmt --all -- --check` (pass), `tools/sidecar/build.sh --stub --test` (pass), `npm run typecheck` (pass), `npm test` (171 files, 1,285 tests passed). The final focused test-only additions passed in four Vitest files (22 tests), core source-link tests (9), integrations type-map tests (5), and typecheck.

## Manual try-out

1. Open Search this photo in a session. Pinch over the Google page and move two fingers over the magnified page. Inspect the app log for `search_window.magnification session=… tab=… allowed=true` on its first tab.
2. Pinch over the side photo, then move two fingers; confirm only the photo moves.
3. In AI review, click a source chip. Confirm it appears in a new search-window tab. ⌘-click another and confirm it opens in the default browser.
4. In Settings → Research choose the Source link field and save. On a dealer page Put in selected text, answer the Keep link prompt, then Put in another value from that page. Confirm it asks only once. On another page, confirm it asks again. Check the stored field and use ⌘Z to undo the last write.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
