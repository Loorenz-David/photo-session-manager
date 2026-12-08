---
phase: CR27_page_view
title: The page view — beside the photo panel's normal view, a view of the session as the shop page will show it: the photos that will be published in the gallery, in publish order, each with its framing, two columns and as many rows as needed, no headings, statuses, badges or buttons; the panel twice as wide while it shows; a button with the key on hover and the shortcut G switch views; the choice is remembered across sessions and restarts; clicking a photo shows it on the stage
difficulty: medium
projection: no
depends_on: [IC4_piece_and_points]
blocked_on: none
---
# CR27 — The page view (changelog E13 (6); book 06 §Page view)

**Tracker:** APPROVED (2026-12-08, opus: review r1 APPROVED_WITH_NOTES; perimeter = the declared paths of `c384023a` and `05779530`; 3 Rust CR27 tests, 219 workspace UI tests, core/testkit/desktop crates in full, clippy, fmt, typecheck green; 4 backlog notes)

(This line is the milestone's tracker row. Sessions change only this line of this file. The gate for `depends_on` is
the Tracker line of the plan named there.)

## Goal
(U1) **the page's photos from the publish rule** (`master_plan_corrections.md` §5 **PV1**): one read that answers the
photo ids the publish confirmation freezes as the gallery (`mechanisms::publish::frozen_main`), so the view never has a
second rule. (U2) **the page view** (§5 **PV2–PV6**): the toggle (button and G), the two-column grid of framed pictures,
the doubled panel, the remembered choice, view-only clicks.
**Not here:** reordering, classifying or framing in the page view (they stay in the normal view); condition photos and
drawings (they go to the damage report and the drawings field, not the gallery); the phone; the Unassigned session (no
page: nothing there is published); a change to what is published.

## How to work this plan (flow.md §10, master_plan_corrections.md §3)
One runner phase of 2 units, **in order**. After each unit, run its **Unit test commands**, then make a
`CHECKPOINT (not approved):` commit of that unit's paths.
- **Row ids** are `CR27·C<n>(<row>)`. Tests are named after their row (`cr27_c1a_<slug>`, Rust and TypeScript).
- **Open details:** read book `06` §Page view and changelog E13 (6), then `master_plan_corrections.md` §5 **PV**, §4.24,
  §6 (v15), §8 (v15); `10D` §"every shortcut has a control"; then the smallest option. Record each under
  **Assumptions**.
- §3's Perimeter rule applies.
- **Reviewer notes** go to `docs/implementation/backlog_corrections/CR27_page_view.md`.
- **Implementer:** the runner default (Codex; Claude Opus when Codex is out). The plan sets no `implementer:` key.
- **Never in the suite:** Shopify, Capture One, the camera, the phone, the network.
- **The normal view is unchanged** when the page view is off: every existing `features/workspace` test passes unchanged.

| Unit | What it builds | Criteria | Rows | Changes app files |
|---|---|---|---|---|
| U1 | The page's photos from the publish rule; command and binding (PV1) | 1 | 4 | yes (core, desktop commands, bindings; suite) |
| U2 | The page view: toggle, grid, width, remembered, view only (PV2–PV6) | 4 | 15 | yes (workspace UI, services; vitest) |
| **Total** | | **5** | **19** | |

## Read first (whole milestone)
- `docs/process/flow.md` (§4, §4A, §6, §7A, §10).
- `master_plan_corrections.md` §3 (v15 delta), **§4.24, §5 PV**, §6 (v15), §8 (v15); §5 BP (the confirmation, unchanged).
- Book `06` §Page view, §Order (Main 01 the cover); `07` §Publish (the confirmation surface); `07A` MC-10 `frozen_main`;
  changelog **44** (1) (unreviewed photos are published after the Main photos) and E13 (6); `10D` MC-28 §Thumbnail (the
  framed thumbnail in CSS).
- Guide: `02_architecture.md` §Publish, §Frontend structure; `04_change_impact.md` §Backend ↔ frontend contract.

## What planning found (verified in code on df9b7e0d, 2026-12-08)
- **What the page shows is `frozen_main`.** `crates/core/src/mechanisms/publish.rs::frozen_main` (:19–35): the `main`
  photos in display order (position, then capture time, then id), **then the `unreviewed` ones** (changelog 44 (1)
  replaced N2's exclusion for publishing: unreviewed photos are published after the Main photos; the confirmation says so,
  `publish_summary` :74–77). `PublishService::split` (`services/publish.rs` :728–750) applies it to a session's photos for
  the preview and the confirmation. The planning prompt's "unreviewed photos excluded, N2" is the older rule; the shop
  page shows them after the Main photos, so the page view does too (§8 v15).
- **A split photo is two pictures on the shop** (`render_output` `OutputSlot::Left/Right`, `split_halves`); the
  frontend has `features/compose/geometry.ts::splitHalves` (:134) and `ComposedPicture`/`composedLayout`
  (`features/compose/`), used by `PhotoTile.tsx`'s `TileComposition` (:57–68) for the framed thumbnail.
- **The panel.** `PhotoPanel.tsx` renders the "Main images" section (`ContainerGrid` when templated, else `PhotoGrid`),
  "Condition" and `DimensionsStrip`; its tools (`panel-tools`) are Sessions, Import photos, Fold panel, each with a
  `Hint` (name, key, description). Width: `.workspace { --photo-panel-width: 340px }` and 280px under 1000px
  (`workspace.css` :8, :158).
- **Keys in use** in the workspace: A, C, ⌫/Delete, arrows, Space, F, I, Esc (`useKeyboard.ts`), D and R
  (`WorkspacePage.tsx` :406–408), N on the sessions list (`App.tsx` :235). **G is free.**
- **UI preferences** are kept in `localStorage` with a `try` around every access (`features/compose/useToolsPanelState.ts`
  keys `tools.hidden`, `tools.sections`; `ThemeToggle.tsx`); they survive restarts (the webview's storage).

## Unit 1 — The page's photos from the publish rule

**Unit id:** `CR27·U1` · **Rows:** CR27·C1 · **Changes app files:** yes (core, desktop commands, bindings; suite)

### Goal
§5 PV1: `PublishService::page_photos(session_id)` = the first part of `split` (no other rule; the session's local
photos, so not the details-only short cut `preview` takes for a remote-only session); command
`publish_page_photos(session_id)`; TS `publishPagePhotos`.

### Read first
§5 PV1, §4.24 · `crates/core/src/{mechanisms/publish.rs (frozen_main), services/publish.rs (split, preview)}` ·
`apps/desktop/src-tauri/src/commands/publish.rs`, `lib.rs` (`specta_builder`) · `apps/desktop/src/services/publish.ts` ·
`crates/testkit/tests/suite/cr1_batch_preview.rs` (a session with photos and a preview through the App).

### Files
New: `crates/testkit/tests/suite/cr27_page_view.rs` (registered in `suite/main.rs`). Edited:
`crates/core/src/services/publish.rs`, `apps/desktop/src-tauri/src/{commands/publish.rs, lib.rs}`,
`apps/desktop/src/services/{publish.ts, bindings.ts (generated)}`.

### Core mechanisms (the only functions with unit tests)
None (`frozen_main` already has its unit tests; PV1 calls it).

### Ordered tasks
1. `page_photos` (PV1); the command; bindings; the TS wrapper.
2. Tests.

### Criteria (1 criterion, 4 rows)
Boundary: `PublishService` through the App (testkit), with photos stored through the App's own services (positions,
classifications, capture times as `cr1_batch_preview.rs` makes them); the bindings file.
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR27·C1(a) | `page_photos` | Main M1 (position 2), M2 (position 1), M3 (position 3); unreviewed U1 (captured t = 10), U2 (t = 20); condition K1, K2; a deleted D1 | [M2, M1, M3, U1, U2] | PV1, 06 §Page view, 07A MC-10, changelog 44 |
| CR27·C1(b) | `page_photos` vs the confirmation | the session of (a) (with an item, never published: not details-only) | equal to `PublishService::preview(&[s])`'s item `main` (`PublishPreviewItem.main`), in order | PV1 ("reuse the derivation, never a second rule") |
| CR27·C1(c) | `page_photos` | a session with only condition photos; a session with no photo | [] each | PV1 |
| CR27·C1(d) | bindings | `cargo test -p psm-desktop export_bindings` | `bindings.ts` holds `publishPagePhotos(sessionId: number)` answering the ids; `npm run typecheck` passes | PV1, §4.24 |

### Delegated choices
Whether the command lives in `commands/publish.rs` or `commands/sessions.rs` (the name `publish_page_photos` is fixed).

### Unit test commands
`cargo test -p psm-testkit --test suite cr27_page_view::` · `cargo test -p psm-desktop export_bindings` · `cd
apps/desktop && npm run typecheck` · `cargo clippy --workspace --all-targets -- -D warnings`

## Unit 2 — The page view: toggle, grid, width, remembered, view only

**Unit id:** `CR27·U2` · **Rows:** CR27·C2–C5 · **Changes app files:** yes (workspace UI, services; vitest)

### Goal
§5 PV2–PV6 in the existing look ("follow the minimalistic approach we have"; no Claude Design): a toggle in the panel's
tools, the key G, the grid, the doubled width, the remembered choice, clicks that show the photo on the stage.

### Read first
§5 PV2–PV6, §6 (v15) · `apps/desktop/src/features/workspace/{PhotoPanel.tsx, PhotoTile.tsx (TileComposition, Thumb),
PhotoGrid.tsx, ContainerGrid.tsx, WorkspacePage.tsx (the D and R keys, the `.workspace` root), useKeyboard.ts,
workspace.css}` · `features/compose/{geometry.ts (splitHalves, pixelRect), ComposedPicture.tsx, composed.ts}` ·
`features/compose/useToolsPanelState.ts` (the storage pattern) · `components/ui/tooltip.tsx` (`Hint`) · tests
`features/workspace/__tests__/{p08_workspace_ui, p33_split_grid, p35_composed_display, t2_template_containers}.test.tsx`
(the workspace with mocked services; split and composed fixtures).

### Files
New: `apps/desktop/src/features/workspace/{PageView.tsx, usePhotosView.ts}`, `features/workspace/__tests__/
cr27_page_view.test.tsx`. Edited: `apps/desktop/src/features/workspace/{PhotoPanel.tsx, WorkspacePage.tsx,
workspace.css}`.

### Core mechanisms (the only functions with unit tests)
None.

### Ordered tasks
1. `usePhotosView` (PV5): `localStorage` key `photos.view` (`'page'` or absent), read once at mount, every access in a
   `try`.
2. The toggle (PV2): the panel's button with its `Hint` and the key G in `WorkspacePage` (enabled as the D key is: no
   dialog open, not composing); none in the Unassigned session.
3. `PageView` (PV3, PV6): reads `publishPagePhotos(session)` when shown and again when the session's photos change; the
   grid; a split photo as two cells; clicks show the photo on the stage.
4. The width (PV4): `data-photos-view="page"` on `.workspace`; the CSS rule doubling `--photo-panel-width` (both widths,
   340 → 680 and 280 → 560).
5. Tests.

### Criteria (4 criteria, 15 rows)
Boundary: `WorkspacePage` (or `PhotoPanel` where a row names only the panel) with Vitest and Testing Library; services
mocked as `p08_workspace_ui.test.tsx` mocks them, plus `services/publish.ts` (`publishPagePhotos`); `localStorage` the
jsdom one, cleared before each test (and replaced by a throwing stub in C4(d)). The fixture session S has Main M1, M2
(M2 framed with a rect: a composed picture), M3 a split photo, unreviewed U1, condition K1; `publishPagePhotos(S)`
answers [M1, M2, M3, U1].
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| CR27·C2(a) | the panel's button | open S; click "Page view"; click it again | the button has `aria-pressed="false"`, then `"true"` with the page grid (`data-testid="page-view"`) shown and no "Main images" / "Condition" section and no Dimensions strip; then the normal view again | PV2, PV3, 06 §Page view |
| CR27·C2(b) | the key | press G; press G again; then G typed in the item's form field; then ⌘G | page view on, then off; the field keeps the letter and the view does not change; ⌘G changes nothing | PV2, 10D (every shortcut has a control) |
| CR27·C2(c) | the hint | hover the button | the hint reads "Page view" with the key "G" (the `Hint` text of §6 v15) | PV2, 10D |
| CR27·C2(d) | Unassigned | open session 1 (Unassigned); press G | no "Page view" button; the panel stays in its normal view | PV2 (§8 v15) |
| CR27·C3(a) | the grid | page view on, S | cells in the order M1, M2, M3 (two cells), U1 (`data-photo-id` of each cell: M1, M2, M3, M3, U1); K1 absent; M2's cell holds its composed picture (the tile's `ComposedPicture` with M2's values), M1's the plain thumbnail | PV3, 06 §Page view |
| CR27·C3(b) | nothing but the pictures | page view on, S (U1 unreviewed, M2 with a failed upload badge in the normal view) | no tile number, "Cover", "Processing", upload badge, "Re-frame", crop mark, unreviewed mark, checkbox or container heading inside `page-view` | PV3 |
| CR27·C3(c) | two columns | page view on | the grid element's inline style `grid-template-columns` is `repeat(2, minmax(0, 1fr))` | PV3 |
| CR27·C3(d) | the split | M3 split (Normal → Split, its rect a 2:1 band) | M3's two cells hold its first half then its second half (`data-half="1"`, `"2"`), each a composed picture of that half | PV3, 10D (a split is two pictures) |
| CR27·C4(a) | the width | page view on; off | `.workspace` has `data-photos-view="page"`; then no such attribute | PV4 |
| CR27·C4(b) | remembered | turn page view on; then off | `localStorage['photos.view']` = `'page'`; then the key is absent | PV5 |
| CR27·C4(c) | across sessions and restarts | `localStorage['photos.view']` = `'page'` before mounting (a restart); then switch to another session | the page view shows at first render; it is still on in the other session | PV5, 06 §Page view ("remembered across sessions and restarts") |
| CR27·C4(d) | no storage | `localStorage.getItem`/`setItem` throw | the normal view at first; G still switches for this run; no error is shown or thrown | PV5 |
| CR27·C5(a) | view only | page view on, click M2's cell | the stage shows M2 (the active photo becomes M2, as a click on its tile does) | PV6 |
| CR27·C5(b) | no editing | page view on | no cell is sortable (no `aria-roledescription="sortable"`), ⌘-click on a cell selects nothing, A/C/⌫ act on the active photo as in the normal view | PV6 |
| CR27·C5(c) | fresh | page view on; the session's photos change (U1 classified Main: the workspace's photos update) and `publishPagePhotos(S)` now answers [M1, M2, M3, U1] with U1 Main; then a read that rejects | `publishPagePhotos(S)` read again and the grid shows its answer; on the rejection the grid shows "The page could not be read." | PV3, PV6 |

### Delegated choices
The toggle's icon (`LayoutGrid` or `Columns2`, lucide) · whether `PageView` reuses `Thumb`/`TileComposition` by export
or a small shared component · the cells' gap (existing spacing tokens; the cells touch nothing else) · how a split half
is built (from `splitHalves(pixelRect(…))` back to fractions; the outcome of C3(d) is fixed).

### Notes
- jsdom computes no layout: the doubled width is a CSS rule (`.workspace[data-photos-view='page']`) checked by reading
  and in the try-out; C4(a) asserts the attribute it keys on. The grid's two columns are an inline style so C3(c) can
  read it (precedent: `cr7_frame_position.test.tsx` reads inline `transform` strings).

### Unit test commands
`cd apps/desktop && npx vitest run src/features/workspace` · `npm run typecheck`

## Closing gate (once, after the last unit; master_plan_corrections.md §9)
One command after the other, never in the background, never piped into `head`: `cd apps/desktop && npm run build` ·
`cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all -- --check` ·
`cd apps/desktop && npm run typecheck` · `npm test`. A git `index.lock` refusal inside the sandbox is environmental.

## Guide files (flow §7A)
`docs/guide/02_architecture.md` §Frontend structure (the page view, its storage key) and §Publish (`page_photos` reads
`frozen_main`) · `docs/guide/04_change_impact.md`: a row "publish's gallery rule (`frozen_main`, `PublishService::split`)
↔ the page view (`publish_page_photos`): a change to what is published changes the page view with it; never a second
rule in the UI" · `docs/guide/05_working.md` §Keyboard (if it lists the workspace keys): G.

## Review mode
The reviewer runs, once: `cargo test -p psm-testkit --test suite cr27_page_view::` · `cd apps/desktop && npx vitest run
src/features/workspace` · clippy, fmt, typecheck. The implementer's full-suite stamp stands. Only B1–B4 block. Also
check, by reading: the page's order comes only from `publish_page_photos` (no classification or position sort in
TypeScript); the normal view is unchanged; the CSS doubles both panel widths. Notes go to
`docs/implementation/backlog_corrections/CR27_page_view.md`.

## Manual try-out (the narrative is built from this)
On the work Mac.
1. Open a session with several Main photos (some framed, one split if you have one). Press **G**: the panel is twice as
   wide and shows only the photos that will be published, two per row, each as it will be cropped, the cover first; no
   headings, numbers or badges. Is everything aligned and does it look good together?
2. Click a photo: it shows on the stage. Press **G** again: the normal view, where you reorder and sort.
3. Hover the page button in the panel's top bar: it says "Page view" and **G**.
4. Turn the page view on, quit the app and open it again: the page view is still on, in every session.

## Review log

- 2026-12-08, codex implement r1: U1 `page_photos` reads the existing `split`/`frozen_main` derivation and exposes it through `publish_page_photos` and the generated TypeScript binding. U2 adds the remembered G/button toggle, two-column framed gallery cells (including split halves), doubled panel width, view-only stage click, and guide updates. Assumptions: `LayoutGrid` for the toggle; existing spacing token for cell gaps; CSS-composed halves derived from `splitHalves(pixelRect(...))`; a stored page preference is ignored while Unassigned is open and resumes in a normal session. No implementation deviations. Unit checkpoints `c384023a` (U1), `05779530` (U2). CR27 targeted tests and all 219 workspace UI tests pass. Closing gate: build, Clippy, fmt, typecheck pass. Full Rust suite stops in `psm-illustrate` at three Vision cutout tests because macOS cannot load its `/System/Library/Frameworks/Vision.framework` ANE model (the same errors on isolated reruns); `npm test` has one `cr15_quick_readers` failure under full load, then its file passes alone (2/2). No Capture One, camera, Shopify or network calls were made.
- 2026-12-08, opus review r1: **APPROVED_WITH_NOTES.** Perimeter: `c384023a` (7 paths) and `05779530` (8 paths) equal the
  handoff's declared files; `51f4614e` holds only the plan line and the handoff. Reviewer runs, one at a time: `cargo test -p
  psm-testkit --test suite cr27_page_view::` 3/3; `npx vitest run src/features/workspace` 30 files, 219/219 (no existing
  workspace test changed); clippy, `cargo fmt --check`, `npm run typecheck` green; `export_bindings` regenerates
  `bindings.ts` byte-identical (`publishPagePhotos(sessionId: CommandId) → CommandId[]`, `CommandId = number`). The
  implementer's `cargo test --workspace` stopped at the three known `psm-illustrate` Vision failures (macOS model, CR26 N2)
  before the app suite, so the reviewer ran `cargo test -p psm-core -p psm-testkit -p psm-desktop --no-fail-fast`: all
  green. Verified by reading: `page_photos` = `split(..).0` (`frozen_main`), no second rule; `PageView` keeps the answer's
  order and only filters/draws (no classification or position sort in TypeScript); split halves =
  `splitHalves(pixelRect(rect, turned))` back to fractions (C3(d) values re-derived: 2414 × 1207 band → two 1207 squares);
  CSS doubles both widths (680 px, 560 px under 1000 px) and the attribute drops while folded or composing (PV4); G uses
  the generic `isTyping`/modifier guard on the D key's conditions; Unassigned has neither button nor key. All 19 rows have
  a test at their boundary that fails on a wrong outcome. H1–H8 hold (read-only command over a core service; CSS-only
  framing). Assumptions are inside the delegated choices and §8 v15. Notes (backlog_corrections/CR27_page_view.md): N1
  without a shop the page view says "could not be read"; N2 the page read is outside the E14 query client (CR29); N3
  C5(c)'s second answer equals the first; N4 the square cells letterbox non-square pictures (owner's try-out).
