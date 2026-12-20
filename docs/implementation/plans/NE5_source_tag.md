---
phase: NE5_source_tag
title: The source tag on the Original / Adjusted pill — Native or Capture One, and a click that switches which rendering is shown
difficulty: normal
projection: no
implementer: opus
depends_on: [NE4_shadow_previews]
---
# NE5 — The source tag (book `10K` §What the photographer gets 7, §Design 3; `10M` MC-ND10 §4)

**Tracker:** APPROVED (2026-12-20, opus; review r1 APPROVED_WITH_NOTES: perimeter = the 24 declared paths (`a9e01301`; `ComposeMode.tsx`, `workspace.css` disclosed); `ne_tests::ne5` 2/2, `native::` 56/56, UI workspace+compose+query 545/545, clippy, fmt, typecheck green (reviewer run, code tree `a9e01301`); all 11 rows have a boundary test that fails on a wrong outcome; H1–H8 hold; 3 backlog notes)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker line of
`plans/NE4_shadow_previews.md` reads APPROVED.)

## Goal
The comparison view of migration step 1: the Original / Adjusted pill carries a source tag; when a photo has both a
Capture One preview and a native preview, clicking the tag switches which Adjusted picture the workspace stage and the
editor show. Nothing else changes: the grid's thumbnails, export, publish and the phone keep the photo's own source.
**Not here:** the Look section and any control (NE9); switching a session's or photo's development source (NE12,
NE15: the tag only chooses what is *shown*); the phone.

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3 (read guard, registries, layout rows), §4.8, §5 PC-2 · book
`10K` §Design 3 · `docs/intention/evidence/design/10K_editor.dc.html` (the toolbar: pill "Original | Adjusted", tag
"Native") · book `11` E14 rule 7 · `apps/desktop/src/features/workspace/TogglePill.tsx`, `Stage.tsx`, `StageImage.tsx`,
`apps/desktop/src/features/compose/EditorToolbar.tsx`, `editorPicture.ts`, `apps/desktop/src/lib/query/{keys.ts,
reads.ts, bridge.ts, readGuard.ts}`, `apps/desktop/src-tauri/src/commands/photos.rs` (a thin command).

## Files expected to change
`crates/core/src/domain/develop.rs` (`DevelopView`: `source`, `native_preview`, `capture_one_preview`, `render12`,
`stale`), `crates/core/src/services/develop.rs` (`view`), `apps/desktop/src-tauri/src/commands/develop.rs` (new:
`develop_get`), `apps/desktop/src-tauri/src/commands/mod.rs`, `apps/desktop/src-tauri/src/lib.rs`
(`collect_commands!`, appended), `apps/desktop/src-tauri/src/ne_tests.rs`, `apps/desktop/src/services/bindings.ts`
(generated), `apps/desktop/src/services/develop.ts` (new), `apps/desktop/src/lib/query/{keys.ts, reads.ts, bridge.ts,
readGuard.ts}`, `apps/desktop/src/features/workspace/{TogglePill.tsx, Stage.tsx, useWorkspaceState.ts}`,
`apps/desktop/src/features/compose/{EditorToolbar.tsx, editorPicture.ts}`, tests
`apps/desktop/src/features/workspace/__tests__/ne5_source_tag.test.tsx`,
`apps/desktop/src/features/compose/__tests__/ne5_editor_tag.test.tsx`,
`apps/desktop/src/lib/query/__tests__/ne5_bridge.test.ts` (new), `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. `develop_get(photo_id)`: the photo's source and the asset paths of both Adjusted previews when they exist (the native
   one only when `rendered_gen = adjusted_gen` and its file is recorded). Master plan §4.8 names: `developGet` · READ ·
   `qk.develop(photoId)`; `develop_changed` invalidates that key (bridge).
2. The shown source is window state (`useWorkspaceState.ts`): one value for the window, `'own'` (each photo's own
   source) until the person clicks a tag, then `'native'` or `'capture_one'`; kept while the window lives, not stored.
3. `TogglePill`: a tag after "Adjusted" reading "Native" or "Capture One" = the rendering currently shown. With both
   renderings available it is a button (`aria-label` "Show the Capture One rendering" / "Show the native rendering");
   with one it is plain text.
4. Stage and editor picture: Adjusted shows the chosen rendering when the photo has it, else the photo's own.
5. Guide: the comparison view.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE5·C1(a) | Tauri command `develop_get` (`ne_tests.rs`) | a Capture One photo with a finished shadow native preview | `source = "capture_one"`, both preview paths present, `render12` = the native file's key | MC-ND10 §4, 10K §Design 3 |
| NE5·C1(b) | same | the same photo while `adjusted_gen > rendered_gen` | `native_preview` is absent and `stale = true` (an old native image is never offered as current) | MC-ND10 §2, MC-ND9 §4 |
| NE5·C2(a) | `TogglePill` (DOM) | a photo with both renderings; nothing clicked | the tag reads "Capture One" and is a button | 10K §Design 3 |
| NE5·C2(b) | same | a photo with only the Capture One rendering | the tag reads "Capture One" and is not a button | 10K §Design 3 |
| NE5·C2(c) | same | Original selected | the tag is still shown, dimmed (`aria-disabled`), and a click does nothing | 10K §Design 3 |
| NE5·C3(a) | workspace `Stage` (DOM) | both renderings; click the tag | the stage image's `src` is the native preview's asset URL; the tag reads "Native"; a second click returns to the Capture One URL | 10K §What the photographer gets 7 |
| NE5·C3(b) | same | after choosing Native, the selection moves to a photo that has no native preview | the stage shows that photo's Capture One preview and its tag reads "Capture One" (not a button); moving back shows Native again | MC-ND10 §4 |
| NE5·C4(a) | `ComposeMode` (DOM) | the editor opened on a photo with both; click the tag in the toolbar | the editor's picture is the native preview; the framing handles and values are unchanged | 10K §Design 3, MC-ND13 §1 |
| NE5·C5(a) | bridge (`ne5_bridge.test.ts`) | a `develop_changed` event for photo 7 | exactly `qk.develop(7)` is invalidated; no other key | E14 rule 7 |
| NE5·C5(b) | `cr30_read_guard.test.ts` (unchanged) | the new `services/develop.ts` | passes: `developGet` is READ | E14 rule 7 |
| NE5·C6(a) | the services mock's call log | any click on the tag | no service call other than reads (`developGet`); in particular no settings, composition or photo action | PC-2, 10K ND12 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The tag's styling (a small label inside the pill, tokens only).
- Whether the workspace grid tile shows any hint that a native rendering exists (default: none).

## Manual try-out (owner; about 3 minutes)
1. Start the app and open a session shot after NE4 was installed (or import two RAWs and wait a few seconds).
2. Select a photo. The pill above the stage reads "Original | Adjusted · Capture One".
3. Click "Capture One": the picture changes to the app's own rendering and the tag reads "Native" (neutral colour for
   now: looks arrive in the next phases). Click again to go back.
4. Press C to open the editor: the same tag is in its toolbar and switches the editor's picture.
5. Export the session: the files are the same as before (still Capture One's).

## Guide files
`docs/guide/02_architecture.md` (§Native development: the comparison view; "shown source is window state").

## Notes
- The shown source is never stored and never sent to the backend: no command exists for it.
- The phone keeps showing each photo's own source; no phone file changes.

## Orchestrator note (2026-12-20, from NE3 projection L1)
The native develop is scene-linear (no Apple tone boost). Until NE7 adds the baseline tone curve and the look, the
native preview looks flat and low in contrast next to Capture One's. The try-out says so; the comparison of the look
itself starts after NE7.

## Review log

### 2026-12-20 — implement r1 (opus)
**Built.** `develop_get(photo_id)` (`commands/develop.rs`, thin over the new `DevelopService::view`): the photo's own
`source`, Capture One's Adjusted preview, and the native preview with its `render12` only while `rendered_gen =
adjusted_gen` and the file is recorded (else `stale = true`, no native path). Window: `services/develop.ts`
(`developGet` READ, `onDevelopChanged` EVENT), `qk.develop(photoId)`, `reads.develop`, the bridge invalidates exactly
that key on `develop_changed`. The shown source is one module value in `useWorkspaceState.ts` (`'own'` until a tag is
clicked); `useShownRendering(photo)` gives the photo as Adjusted shows it plus the tag. `TogglePill` gains the tag
(`SourceTagView`: a button only with both renderings, dimmed while Original); `Stage` shows the chosen rendering;
`ComposeMode` passes the same to the editor's picture and loupe and the tag to `EditorToolbar`.
**Assumptions.** Tag styling: a small uppercase muted label inside the pill's rounded group (tokens only; the pill's
absolute placement moved to a wrapping `.toggle-pill-group`). No grid-tile hint for a native rendering. The tag is not
shown until the photo's develop view is read (no guessed label), nor for a shot still on its way. The Capture One path
used on screen is the photo's own `adjusted_preview_path` (kept current by the workspace's events); `capture_one_preview`
in the view is the same value from the Mac. `render12` is absent whenever `native_preview` is.
**Deviations.** Outside the Files list: `ComposeMode.tsx` (the editor must hand the shown photo to `ComposeStage` and the
loupe and the tag to `EditorToolbar`; neither can reach it otherwise), `workspace.css` (the tag's style). `editorPicture.ts`
gets only a doc line: the substitution happens before it, so its logic is unchanged.


### 2026-12-20 — review r1 (Claude Opus 5.5, `pipeline-reviewer`): APPROVED_WITH_NOTES
**Verified correct.** Perimeter: `git show --stat a9e01301` = the 24 paths the handoff declares (deviations outside
Files disclosed: `ComposeMode.tsx`, `workspace.css`); HEAD differs from the checkpoint only by the implement handoff
and this review's prompt. Checks (reviewer, one at a time): `cargo test -p psm-desktop --lib ne_tests::ne5` 2/2,
`cargo test -p psm-testkit --test suite native::` 56/56, clippy `-D warnings`, `fmt --check`, `npm run typecheck`,
`vitest run src/features/workspace src/features/compose src/lib/query` 81 files / 545 green; the implementer's
full-suite stamp stands. Production read against every row: `DevelopService::view` offers `native_preview` and
`render12` only when `adjusted_gen <= rendered_gen` and `preview_path` is recorded, `capture_one_preview` = the photo's
`adjusted_preview_path`, `source` = the row's (C1(a), C1(b); the C1(b) test reaches staleness through a real session
layer + `resolve`, gens (2, 1), old file still recorded). The command is thin (H8): Arc taken under the lock, read in
`spawn_blocking`. `useShownRendering` picks the chosen rendering when the photo has it, else its own; the tag is a
button only when both paths exist, and `setShownSource` is the only effect of a click (no command exists; C6(a) proves
it at the `commands` proxy: the log after three clicks and two moves is exactly one `developGet`). `TogglePill` keeps
the tag while Original, `aria-disabled`, click guarded (C2(c)). Stage and `ComposeMode` (picture, loupe, toolbar) use
the same hook; grid tiles, export, publish and the phone files are untouched. `develop_changed` is emitted by NE4's
`shadow_finished` with `{photo_id}` (lib.rs 3456) and the bridge invalidates exactly `qk.develop(id)` (C5(a): seven
kept keys, one invalidated); `developGet` READ / `onDevelopChanged` EVENT in the guard (C5(b)). Native files live
under `<root>/previews`, inside `asset_scope_dirs`, so the stage can load them. Tag text matches 10K §Design 3. H1–H8
hold (no external write, no RAW touched, no pixel work, core free of Tauri/vendor terms). No assumption contradicts
the book.
**Notes (backlog).** (1) A recipe change (`resolve` raising `adjusted_gen`) emits no `develop_changed`; the window's
kept view (staleTime ∞) keeps offering the previous native file until the new render finishes. No command reaches a
recipe change today; carry to NE9. (2) `develop_get` reads through `DevelopService::get` (`photo_develop_or_create`),
so a READ can insert a row, and takes the `mutate` lock for the Arc. (3) NE4 note (1) still open: photos without a
native preview (older photos, copies, brought-back) show a plain "Capture One" tag; carry to NE6.
