---
plan: CR2_search_window
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-11-28
actor: opus
---
# Handoff: CR2_search_window, review r1

**Verdict: APPROVED_WITH_NOTES.** All four units do what A35 (1)–(3) and the contracts ZM, RL and SL ask, at the
boundaries the user and Shopify can observe. Every one of the 53 rows has a test at its boundary that would fail on a
wrong outcome. All review-mode checks are green and H1–H8 hold. There are no blocking findings. Seven notes went to the
milestone backlog. Tracker set to APPROVED. Narrative written.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
- The tracker line read `IMPLEMENTED (2026-11-28, codex) — four unit checkpoints; …`.
- Checkpoints `48ca4908` (U1), `a4605ff4` (U2), `2e2ac56b` (U3) and `20e74508` (U4) exist in `git log`, followed by
  the evidence/handoff commit `7f2a5180`. The tree was clean at HEAD `4b420a3c`. Gate passed.

## Verified correct
**Perimeter.** I read the units in order (`git show --stat` for each, plus `7f2a5180`). The committed paths equal the
handoff's Files changed. Paths outside the units' lists are all disclosed under Deviations, and all are allowed by
`master_plan_corrections.md` §3's perimeter rule:
- `page_popups.js`
- `main.tsx` (route hand-off)
- `commands/settings.rs` (the DTO field)
- generated `bindings.ts`
- `MetafieldInput.tsx` / `FormDialog.tsx` (pass `sessionId`, which the plan allows)
- five settings fixtures (only the new required key added)
- `a18` (the plain-wheel test is now ctrl-wheel, as the plan lists; C6(a)/(b) were added there instead of in
  `cr2_open_url.test.tsx`)
- `a11` (C5(c): its source link now opens the search window, the behaviour A35 (2) changes)

`7f2a5180`'s changes to `source_link.rs` and `type_map.rs` are test-only.

**Checks (Review mode, run once, one cargo command at a time):**

| Check | Result |
|---|---|
| `cargo test -p psm-desktop --lib search_window::` | 20/20 |
| `cargo test -p psm-desktop --lib cr2_` | 7/7 |
| `cargo test -p psm-core --lib source_link::` | 9/9 |
| `cargo test -p psm-integrations --lib type_map::` | 5/5 |
| `cargo test -p psm-testkit --test suite cr2_source_link::` | 3/3 |
| `cargo test -p psm-research --lib config::` (C8(d)) | 10/10 |
| Vitest `src/components/zoom src/features/search src/features/form src/features/settings` | 55 files, 322 tests |
| `npm run typecheck` | clean |

The implementer's full closing-gate stamp (workspace suite, clippy, fmt, sidecar stub, UI 1,285) stands. Nothing
contradicts it.

**Rows, by reading the production code and then the test:**
- **U1 (C1(a), C1(b)).**
  - `allow_magnification` sends `setAllowsMagnification:` through `with_webview` and `inner()`, reads the value back
    and logs `allowed=`. It logs `unavailable` on error and on other platforms. It is called once per page webview,
    right after `add_child`.
  - The Tauri citation is real: in the installed `tauri-2.12.5/src/webview/mod.rs`, lines 199–205 show `inner()`
    returning the WKWebView, and lines 1857–1866 show `with_webview`.
  - The probe was not run (no GUI in the session). This is recorded, and the owner's try-out covers it.
  - No capability, script or IPC was added. C1(a) parses every capability file. C1(b) checks the real
    `popup_script()`.
- **U2 (C2(a)–(g), C3(a)–(f)).**
  - `wheelAction` is ZM1's four rules, in ZM1's order: swallow, then zoom `exp(−dy·0.01)`, then pan through
    `keepInside` above 1.001, then pass.
  - `ZoomablePhoto` calls `preventDefault` only when the action is not `pass`. Gesture listeners sit on its own
    element. It has `data-view` and an optional `onSearch`.
  - Each C3 test fires real `WheelEvent`s and gesture events on the element and checks `data-zoom`, `data-view` and
    `defaultPrevented`, all of which a wrong rule would change.
- **U3 (C4(a)–(e), C5(a)–(e), C6(a)–(c)).**
  - `pin_for_url` orders Main by position, then unreviewed by `captured_at`, then Condition, and ignores Deleted.
  - `search_route` percent-encodes exactly like `encodeURIComponent`. I checked the TS `searchRoute` decode of the
    `?url=` route by hand.
  - The command rejects an address that fails `web_url` (`not_a_web_page`) and a session with no photo (`no_photo`).
    An open window gets `search_open_url` and no re-pin. A closed window opens on the route.
  - `ResearchLink` follows RL1: plain click, ⌘-click, `no_photo` fallback, toast text, and no-`sessionId` fallback.
    It is used at all three sites. LabelCard still uses `ExternalLink`.
- **U4 (C7(a)–(g), C8(a)–(d), C9(a)–(b), C10(a)–(i), C11(a)–(c)).**
  - `keep_link` is SL2's table, line for line, with `page_address` stripping only the fragment. `eligible` is SL1's
    rule.
  - `AttributesService::keep_link` refuses before it writes. It writes through `set_value(…, Human)` and returns
    `previous`. The testkit rows check the stored JSON, the provenance, exactly one undo step, and that the four
    refusals write nothing.
  - `list.url` maps to writable Tags.
  - The window's ask-once set is a per-window `useRef` keyed by `page_address`. A key is added when the question shows
    or Keep link is pressed. The question is raised after Put in, after an answer-mode Put in, and after a Fill with at
    least one suggestion. It is suppressed when the loaded form already holds the address.
  - Settings shows exactly the writable shop Text/Url/Tags fields, saves `""` for None, and shows the no-shop text.

**Assumptions.** None contradicts A35 or §5:
- Non-macOS logs `unavailable`. This is ZM2's fallback.
- A question counts as asked once shown. SL4 already counts a dismissed question as asked.
- The window reads the held value from the form. This is a delegated choice.
- A URL tab shows its host until the page reports a title. This is a delegated choice.

All four are in the narrative in plain words.

**Hard constraints H1–H8.**
- H1: Keep link writes the local field only. Publishing still needs confirmation.
- H2–H5: not touched. The magnification call goes to the app's own web view, not to another app.
- H7: `source_link.rs` has no Shopify concept (it tests `integration != "core"`). `list.url` stays in the
  integrations type map.
- H8: the write lives in `AttributesService` and the rules in core. One small eligibility filter sits in a command
  (a note, below).
- The no-live-services rule holds: all tests use fakes and mocks.

**Guide.** `01_product.md` (behaviour, plus the book-pending row for `list.url`), `02_architecture.md`,
`03_rules_and_principles.md` and `04_change_impact.md` were updated for each unit.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
All seven are in `docs/implementation/backlog_corrections/CR2_search_window.md`, the file the plan's Review mode names:
1. The window's `keepable()` uses its own host rule, not SL4's `nav_kind = Other`. On country Google domains
   (`www.google.se/search`, `consent.google.se`) it would enable Keep link and ask. Low impact today.
2. Two §6 texts differ: the Keep link title says "link" where §6 says "address", and the Settings hint line is missing.
3. The `?url=` branch of `searchRoute` has no test. C6(a) passes the prop directly. I checked the parse by hand, and
   it is correct.
4. Removing `postMessage` from the popup stand-in (to meet C1(b)'s word rule) can throw in a page's own popup script.
   Route: plan wording.
5. `search_source_field` applies a Product-group rule inside the command, and the service's `keep_link` does not
   apply it (H8 thinness, two paths that can disagree).
6. A `ZoomablePhoto` wheel pan reads the view from the last render, so fast pans could drop a delta. Not seen live.
7. The live magnification probe is still to be done (owner try-out step 2).

## Write perimeter (this session)
- `docs/implementation/plans/CR2_search_window.md`: the Tracker line, plus one Review log entry.
- `docs/implementation/backlog_corrections/CR2_search_window.md`: new.
- `docs/implementation/narratives/CR2_search_window.md`: new.
- This handoff.

No production or test file was edited. No probe touched any file: the route check ran in a throwaway `node -e`
outside the repo. No commits; the runner commits these files.
