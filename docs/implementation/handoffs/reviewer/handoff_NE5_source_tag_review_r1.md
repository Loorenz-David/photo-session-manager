---
plan: NE5_source_tag
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-20
actor: opus
---
# NE5_source_tag — review r1

Gate: plan Tracker read IMPLEMENTED; checkpoint `a9e01301` exists in `git log`. Passed.
Mode: first review; process per `docs/process/flow.md` (no mutation probes, no production edits).

## Verified correct
- **Perimeter.** `git show --stat a9e01301` = the 24 paths the handoff declares: 18 production (including the
  disclosed `ComposeMode.tsx` and `workspace.css` outside Files), 4 test, 2 docs. HEAD differs from the checkpoint
  only by the implement handoff and this review's prompt, so the code tree reviewed is `a9e01301`.
- **Checks (reviewer, one cargo command at a time).** `cargo test -p psm-desktop --lib ne_tests::ne5` 2/2;
  `cargo test -p psm-testkit --test suite native::` 56/56 (core develop service touched); `cargo clippy --workspace
  --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` exit 0; `npm run typecheck` clean;
  `npx vitest run src/features/workspace src/features/compose src/lib/query` 81 files / 545 passed. The implementer's
  full-suite stamp (known `ucn_settings_log` fd and `p33_split_grid` C4(d) flakes, both green alone) stands.
- **C1(a), C1(b).** `DevelopService::view` sets `stale = adjusted_gen > rendered_gen`, offers `native_preview` only when
  not stale and `preview_path` is recorded, `render12 = hash12(render_key)` only with a native path,
  `capture_one_preview = photo.adjusted_preview_path`, `source` = the row's. Tests go through Tauri IPC with a real
  arrival + fake render; C1(a) compares the whole answer; C1(b) reaches staleness through a real session layer and
  `resolve` (gens (2, 1), the old file still recorded) and asserts no native path, no render12, `stale = true`. Both
  fail on a wrong outcome.
- **C2(a)–(c).** `SourceTagView`: a `<button>` with the plan's aria-labels only when both paths exist; plain `<span>`
  otherwise; `aria-disabled` and a guarded click while Original. Tests assert label text exactly, element kind and
  that `onSwitch` is not called.
- **C3(a), C3(b).** `useShownRendering`: chosen rendering when the photo has it, else its own; one module value
  (`'own'` → `'native'`/`'capture_one'`), never stored or sent. Tests assert the newest stage image's `src` across two
  clicks and across a move to a photo without a native preview and back.
- **C4(a).** `ComposeMode` passes the shown photo to `ComposeStage` and the loupe and the tag to `EditorToolbar`. Test
  asserts the editor image `src`, the image transform, every handle's place, the image style and no composition save.
- **C5(a), C5(b).** NE4's `shadow_finished` emits `AppEvent::DevelopChanged`, forwarded as `develop_changed
  {photo_id}` (lib.rs 3456); the bridge invalidates exactly `qk.develop(id)`; the test keeps seven keys and finds only
  `['develop',7]` invalidated. `developGet` is READ and `onDevelopChanged` EVENT in the guard; the guard test passes.
- **C6(a).** Every `commands.*` call is logged through a mocked `services/bindings` proxy; after three clicks and two
  moves the log is exactly `['developGet']` (photo 2's first read). Would fail on any other command.
- **Seams outside the rows.** Native files live under `<root>/previews/…`, inside `asset_scope_dirs`, so the real
  app can load them. Grid tiles, export, publish and phone files are untouched (no diff there). Tag wording matches
  book 10K §Design 3 ("source tag (Native, or Capture One …)"; click switches when both exist).
- **H1–H8.** No external write (H1); no RAW touched (H2); no pixel work added (H3); reads only (H4 n/a); no UI
  automation (H5); no commerce (H6); `DevelopView` in core carries no vendor ids beyond the existing `DevelopSource`
  enum (H7); `develop_get` is thin over `DevelopService::view` (H8).
- **Assumptions.** None contradicts the intention. 1–2 are the plan's delegated choices; 3–5 are the smallest options
  consistent with 10K §Design 3; 6 (Arc under `mutate`) is noted below; 7 (actor `opus`) is factual.
- **Guide.** `docs/guide/02_architecture.md` gained "The comparison view (NE5)" and the NE1–NE5 heading.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
1. A recipe change (`resolve` raising `adjusted_gen`) emits no `develop_changed`, and the window keeps
   `qk.develop(id)` with `staleTime: Infinity`, so the previous native preview stays offered until the new render
   finishes (MC-ND10 §2). Not reachable today: no command changes a layer. **Carry to NE9.**
2. `develop_get` reads through `DevelopService::get` → `photo_develop_or_create` (a READ can insert a row) and takes
   `AppState::mutate` to clone the service Arc. Harmless now; tidy when NE6 touches state.
3. NE4 note (1) still open and now visible: photos with no native preview show a plain "Capture One" tag. **Carry to NE6.**

| Note | Destination |
|---|---|
| 1 stale view after a recipe change | NE9 |
| 2 read creates row / write lock | NE6 |
| 3 photos never given a native preview | NE6 |

## Lessons for the plans
- The plan's try-out says "Press C to open the editor"; the editor's key is R (narrative uses R).
- The plan's Files list missed `ComposeMode.tsx` (the only place the editor's picture and toolbar meet) and the CSS file.

## Write perimeter
`docs/implementation/plans/NE5_source_tag.md` (Tracker line, Review log entry), `docs/implementation/backlog.md`
(one entry), `docs/implementation/narratives/NE5_source_tag.md` (new), this handoff. No production or test file
touched; no probes applied; no database or state side effects.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
