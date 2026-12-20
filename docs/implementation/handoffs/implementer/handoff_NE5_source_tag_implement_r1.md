---
plan: NE5_source_tag
role: implement
round: 1
state: DONE
date: 2026-12-20
actor: opus
---
# NE5_source_tag — implement r1

Gate: intention RATIFIED; `plans/NE4_shadow_previews.md` Tracker reads APPROVED; NE5 was NOT_STARTED. Passed.

## What was built
- **The source tag.** The Original / Adjusted pill below the stage now reads "Adjusted · CAPTURE ONE" (or "NATIVE"):
  the tag names the rendering shown. When the photo has both a Capture One preview and a current native preview, the
  tag is a button; a click switches the Adjusted picture to the other rendering ("Show the native rendering" / "Show
  the Capture One rendering"). With one rendering it is plain text. While Original is shown the tag stays, dimmed, and
  does nothing.
- **One choice for the whole window.** After clicking Native, every photo that has a native preview shows it; a photo
  without one shows its Capture One preview with a plain "Capture One" tag, and going back to a photo that has one shows
  Native again. The choice lives only while the window is open: never stored, never sent to the Mac (no command
  exists for it).
- **The editor.** The same tag sits at the end of the editor's toolbar and switches the editor's picture (and the
  loupe). The framing, the handles and the values do not move.
- **The read behind it.** `develop_get(photo_id)` answers the photo's own source, Capture One's Adjusted preview, and
  the native preview with its `render12` **only while it is current** (`rendered_gen = adjusted_gen` and the file
  recorded); otherwise `stale = true` and no native path, so an old native image is never offered.
  `develop_changed` invalidates exactly `qk.develop(photoId)`.
- Untouched: the grid's thumbnails, export, publish, the phone (each keeps the photo's own source).

Code: `DevelopView` (`core/domain/develop.rs`), `DevelopService::view` (`core/services/develop.rs`),
`commands/develop.rs` (`develop_get`, `DevelopViewDto`, `DevelopSourceDto`), appended to `collect_commands!` and
`commands/mod.rs`; `services/develop.ts` (`developGet` READ, `onDevelopChanged` EVENT), `qk.develop`, `reads.develop`,
the bridge row; `useWorkspaceState.ts` (`ShownSource`, `useShownRendering`, `forgetShownSource` for tests),
`TogglePill.tsx` (`SourceTagView`), `Stage.tsx`, `EditorToolbar.tsx`, `ComposeMode.tsx`.

## Tests → criterion rows
| Row | Test |
|---|---|
| NE5·C1(a) | `apps/desktop/src-tauri/src/ne_tests.rs` `ne5::ne5_c1a_capture_one_photo_with_its_shadow_preview_offers_both` (IPC; whole answer compared) |
| NE5·C1(b) | same file `ne5::ne5_c1b_stale_native_preview_is_never_offered` (session layer changed, resolve → adjusted_gen 2, rendered_gen 1) |
| NE5·C2(a) | `features/workspace/__tests__/ne5_source_tag.test.tsx` `ne5_c2a_both_renderings_nothing_clicked_tag_reads_capture_one_and_is_a_button` |
| NE5·C2(b) | same file `ne5_c2b_only_capture_one_rendering_tag_reads_capture_one_and_is_not_a_button` |
| NE5·C2(c) | same file `ne5_c2c_original_selected_tag_shown_dimmed_and_a_click_does_nothing` (`TogglePill`) |
| NE5·C3(a) | same file `ne5_c3a_click_the_tag_shows_the_native_preview_and_a_second_click_returns` (`Stage`) |
| NE5·C3(b) | same file `ne5_c3b_native_chosen_a_photo_without_one_shows_its_capture_one_preview_and_back_shows_native` |
| NE5·C4(a) | `features/compose/__tests__/ne5_editor_tag.test.tsx` `ne5_c4a_editor_tag_switches_the_picture_to_native_framing_unchanged` (`ComposeMode` via the compose harness; image transform, every handle's place, no save) |
| NE5·C5(a) | `lib/query/__tests__/ne5_bridge.test.ts` `ne5_c5a_develop_changed_invalidates_exactly_its_photos_develop_key` (seven kept keys, only `['develop',7]` invalidated) |
| NE5·C5(b) | `lib/query/__tests__/cr30_read_guard.test.ts` unchanged, passes (`developGet` in READ, `onDevelopChanged` in EVENT) |
| NE5·C6(a) | `ne5_source_tag.test.tsx` `ne5_c6a_clicks_on_the_tag_send_no_command_but_the_develop_read` (every `commands.*` call recorded through a mocked `services/bindings`; after three clicks and two photo moves the log is exactly `['developGet']`) |

No core-mechanism unit tests (the plan lists none).

## Assumptions
1. **Tag styling** (delegated): a small uppercase muted label inside the pill's rounded group, tokens only; the pill's
   absolute placement moved to a wrapping `.toggle-pill-group`. In the editor it sits at the end of the toolbar.
2. **No grid-tile hint** that a native rendering exists (delegated; default none).
3. The tag is not drawn until the photo's develop view has been read (no guessed label), and not for a shot still on
   its way (stand-in, negative id).
4. On screen, the Capture One path is the photo's own `adjusted_preview_path` (kept current by the workspace events);
   the view's `capture_one_preview` carries the same value from the Mac (C1(a) asserts both).
5. `render12` is absent whenever `native_preview` is (it names the native file shown).
6. The command takes the App build's `develop_service` Arc under `AppState::mutate` (instant) and reads outside the
   lock; `AppHandles` has no develop service and the plan's perimeter does not include `state.rs` or the integrations crate.
7. Tracker actor written as `opus` (this session runs on Claude Opus 5.5, as NE4's did); the prompt's template said `codex`.

## Deviations
- `apps/desktop/src/features/compose/ComposeMode.tsx` (outside Files): the editor has to hand the shown photo to
  `ComposeStage` and the loupe and the tag to `EditorToolbar`; nothing else can reach them. Three lines.
- `apps/desktop/src/features/workspace/workspace.css` (outside Files): the tag's style and the group wrapper.
- `apps/desktop/src/features/compose/editorPicture.ts`: only a doc line; the substitution happens before it, so its
  logic did not need to change.

## Files changed
Production: `crates/core/src/domain/develop.rs`, `crates/core/src/services/develop.rs`,
`apps/desktop/src-tauri/src/commands/develop.rs` (new), `apps/desktop/src-tauri/src/commands/mod.rs`,
`apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/services/bindings.ts` (generated),
`apps/desktop/src/services/develop.ts` (new), `apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts, readGuard.ts}`,
`apps/desktop/src/features/workspace/{TogglePill.tsx, Stage.tsx, useWorkspaceState.ts, workspace.css}`,
`apps/desktop/src/features/compose/{EditorToolbar.tsx, editorPicture.ts, ComposeMode.tsx}`.
Tests: `apps/desktop/src-tauri/src/ne_tests.rs`, `apps/desktop/src/features/workspace/__tests__/ne5_source_tag.test.tsx`,
`apps/desktop/src/features/compose/__tests__/ne5_editor_tag.test.tsx`, `apps/desktop/src/lib/query/__tests__/ne5_bridge.test.ts`.
Docs: `docs/guide/02_architecture.md` (§Native development: the comparison view), `docs/implementation/plans/NE5_source_tag.md`
(Tracker line, Review log). No other state recorded (no archgraph in this repo).

## Checkpoint SHA
`a9e01301` — `CHECKPOINT (not approved): NE5_source_tag — develop_get and the source tag on the Original / Adjusted pill` (24 paths).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | built |
| `cargo test --workspace --no-fail-fast` | 5 037 passed, 3 failed: `ucn_settings_log::ucn_c4a/b/c` "Bad file descriptor" (master plan §7.7: output redirected); re-run `cargo test -p psm-testkit --test suite -- ucn_settings_log::` → 3 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | exit 0 |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 2 464 passed, 1 failed: the known flake `p33_split_grid.test.tsx` C4(d) (backlog rows P35/P37/P41/P45: 1 s `waitFor` under full-suite load); the previous full run was green; the file alone 5/5 green |
| While working: `cargo test -p psm-desktop --lib ne_tests::ne5` | 2 passed |
| While working: `npx vitest run src/features/workspace src/features/compose src/lib/query` | 81 files, 545 passed |

## Manual try-out
1. Start the app (`cd apps/desktop && npm run tauri -- dev`) and open a session shot after NE4 was installed (or import
   two RAWs and wait a few seconds for the background native previews).
2. Select a photo. The pill below the stage reads "Adjusted · CAPTURE ONE".
3. Click "CAPTURE ONE": the picture changes to the app's own rendering and the tag reads "NATIVE". It looks flat and
   low in contrast for now (no tone curve or look until NE7). Click again to go back.
4. With Native chosen, step to a photo whose native preview is not ready: it shows Capture One's picture and the tag
   is plain text; step back and Native shows again.
5. Press Space (Original): the tag stays, dimmed, and clicking it does nothing.
6. Press R to open the editor: the same tag sits at the end of its toolbar and switches the editor's picture; the frame
   does not move.
7. Export the session: the files are the same as before (Capture One's).

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
