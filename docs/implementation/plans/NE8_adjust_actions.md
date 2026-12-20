---
phase: NE8_adjust_actions
title: The person's adjustment actions — adjust, Back to look, the look picker, Copy to selected, Save as look, the session layer; interactive renders over psm-img with one undo step per gesture
difficulty: high
projection: no
implementer: default
depends_on: [NE6_following_and_pinning, NE7_adjustment_stack]
---
# NE8 — Adjust actions (book `10K` §What the photographer gets 2, NS7; `10M` MC-ND9 §2, MC-ND10 §2, MC-ND15 §2, §6)

**Tracker:** APPROVED (2026-12-21, opus; review r1 APPROVED_WITH_NOTES: 17 rows verified at their boundaries, phase tests + native suite + clippy + fmt + typecheck + read guard green; 7 notes in backlog)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE6_following_and_pinning.md` and `plans/NE7_adjustment_stack.md` read APPROVED.)

## Goal
The backend the Look section calls: thin Tauri commands over `DevelopService` for every action of the editor, the
interactive render that never crosses the bridge as bytes (an in-memory image at `psm-img://photo/<id>/<render12>`,
announced by an event), and "a slider drag is one undo step".
**Not here:** the screen (NE9); looks management and Match (NE10); clean-up's controls (SC9).

## Read first
`docs/process/flow.md` §4, §4A, §6 · `master_plan_native.md` §3 (registries, read guard), **§4.6, §4.8**, §5 PC-2 ·
book `10K` §What the photographer gets 2, NS7, §Design 2 · book `10M` MC-ND9 §2, §4, MC-ND10 §2, MC-ND15 §2, §6 · book
`05A` MC-30 · `apps/desktop/src-tauri/src/commands/compositions.rs` (thin commands, revision checks),
`apps/desktop/src-tauri/src/lib.rs` (`run()`, `collect_commands!`, `TauriEvents`), `crates/core/src/services/history.rs`,
`crates/integrations/src/develop/mod.rs`, `apps/desktop/src-tauri/tauri.conf.json` (the content security policy the
new scheme must be allowed by).

## Files expected to change
`crates/core/src/services/develop.rs`, `crates/core/src/domain/develop.rs` (`DevelopView` controls part),
`crates/core/src/events.rs` (append `DevelopRendered`, `LooksChanged`), `crates/core/src/services/history.rs`
(coalescing by gesture), `crates/integrations/src/develop/{mod.rs, interactive.rs}` (`interactive.rs` new),
`apps/desktop/src-tauri/src/commands/develop.rs`, `apps/desktop/src-tauri/src/lib.rs` (commands appended; the
`psm-img` scheme; `TauriEvents`), `apps/desktop/src-tauri/tauri.conf.json` (CSP `img-src` gains `psm-img:`),
`apps/desktop/src-tauri/src/ne_tests.rs`, `apps/desktop/src/services/{bindings.ts, develop.ts}`,
`apps/desktop/src/lib/query/{readGuard.ts, bridge.ts}`, `crates/testkit/tests/suite/native/{mod.rs, ne8_actions.rs}`,
`docs/guide/02_architecture.md`, `docs/guide/03_rules_and_principles.md`.

## Core mechanisms (the only functions that may have unit tests)
`develop::interactive::ImageCache` (`put`, `get`, eviction: the newest 8 images per window).

## Tasks (in order)
1. `DevelopView` gains, for the editor: the look (id, name, where it came from: `template_shot` with the shot's name,
   `settings_main`, `settings_condition` or `picked`), `by_hand`, pin state, and per layer (`global`, `subject`,
   `background`) each control's resolved value and whether the photo layer holds it. `develop_controls()` returns
   `CONTROLS` (id, unit, range, default) so no screen hard-codes a range.
2. Commands (master plan §4.8): `develop_adjust(photo_id, layer, changes, gesture_id)`,
   `develop_back_to_look(photo_ids)`, `develop_set_look(photo_ids, look_id)`, `develop_copy_to(photo_id, photo_ids)`,
   `develop_save_as_look(photo_id, name)`, `develop_session_layer_set(session_id, changes)`; each one call into
   `DevelopService`, none awaits a render (MC-ND15 §6). Each returns the new `DevelopView`(s).
3. `develop_interactive(photo_id, layer, changes)`: resolves the photo's recipe with the unsaved changes on top, asks
   the lane for purpose `interactive`, returns at once with the `render12` it will produce. When the render finishes
   and is still current (MC-ND15 §2), the JPEG is put in `ImageCache` and `DevelopRendered { photo_id, render12, url }`
   is emitted. Nothing is stored.
4. The `psm-img` scheme: `psm-img://photo/<photo_id>/<render12>` answers the cached JPEG (`image/jpeg`,
   `Cache-Control: immutable`), 404 otherwise.
5. Undo: writes carrying the same `gesture_id` for the same photo and layer coalesce into one `StepKind::Develop` whose
   `before` is the state before the first write; a different or absent `gesture_id` starts a new step.
6. Copy to selected copies the source photo's overrides and `look_id` onto each target as a person's write on that
   target (one undo step for the whole action). Save as look creates a look whose layers are the photo's resolved
   look-plus-photo values (session layer and baseline excluded), then sets the photo to it with empty overrides.
7. `readGuard.ts`: the new exports as ACTION; `develop_rendered` as EVENT. Guide: "pixels never cross the bridge".

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE8·C1(a) | Tauri command `develop_adjust` (`ne_tests.rs`) | global exposure +10 on a `following` photo | returns a view with `by_hand = true`, pin state `look_pinned`, exposure 10 held by the photo layer; `develop_changed` emitted once | MC-ND9 §2 |
| NE8·C1(b) | same | exposure 501 | error code `control_out_of_range`; the view read afterwards is unchanged | MC-ND8 §2 |
| NE8·C1(c) | same, with the fake engine held | any accepted adjust | the command returns while the engine is still held (it does not await the render) | MC-ND15 §6 |
| NE8·C2(a) | `develop_back_to_look` | a `look_pinned` photo with two overrides | view: no control held by the photo layer, `by_hand = false`, `following`; one undo step | MC-ND9 §2, 10K ND13 |
| NE8·C2(b) | `develop_set_look` | look B picked for a photo stamped with look A from its template shot | `look_id` = B, the view's origin `picked`, state per MC-ND9 §2 "person writes the photo layer" | MC-ND9 §1–§2 |
| NE8·C3(a) | `develop_copy_to` | photo 1 (look A, exposure +10, Subject contrast +5) copied to photos 2 and 3 | both targets hold the same overrides and `look_id`, `by_hand = true`; photo 1 unchanged; one undo restores both targets | 10K §What the photographer gets 2, MC-ND9 §2 |
| NE8·C3(b) | same | the targets include a `pinned` native photo | it stays `pinned`, is re-resolved on its pins, and its session becomes dirty | MC-ND9 §2, §4 |
| NE8·C4(a) | `develop_save_as_look` | a photo with look A (contrast 20) and own exposure +10; name "Oak" | a new look "Oak" at revision 1 holding contrast 20 and exposure 10; the photo names it with no overrides; its `resolved_hash` is unchanged by the action | 10K §Design 2, MC-ND8 §4 |
| NE8·C5(a) | `develop_interactive` + the lane + events | changes for a photo; the fake engine released | the command returned `render12` before the render; one `develop_rendered` with that `render12` and `url = psm-img://photo/<id>/<render12>`; `photo_develop` is unchanged (nothing saved) | MC-ND15 §6, MC-ND10 §2, 10K NS7 |
| NE8·C5(b) | same | three interactive requests for one photo while the engine is held | exactly one `develop_rendered`, for the last request | MC-ND15 §2, M-ND15 |
| NE8·C5(c) | the scheme handler | the URL from C5(a); a URL with another 12-character key | 200 with `image/jpeg` bytes that decode to the preview size; 404 | MC-ND10 §2 |
| NE8·C5(d) | same | the same changes requested again later | the same `render12` and URL (an address always contains its render key) | MC-ND10 §2, M-ND11 |
| NE8·C6(a) | `History` through the commands | five `develop_adjust` calls with one `gesture_id` (a drag), then one undo | one step; after the undo the photo's layer equals the state before the first call | 10K §What the photographer gets 2, 05A MC-30 |
| NE8·C6(b) | same | two adjusts with different `gesture_id`s, then one undo | only the second is undone | 05A MC-30 |
| NE8·C7(a) | `develop_session_layer_set` | a session exposure trim on a session with `following`, `look_pinned` and `pinned` photos | a new `session_develop` revision; the first two re-resolve, the pinned one does not; no session becomes dirty | MC-ND9 §3–§4 |
| NE8·C8(a) | `cr30_read_guard.test.ts` (unchanged) | the new exports | passes | E14 rule 7 |
| NE8·C8(b) | Tauri command `develop_controls` | — | one entry per entry of `CONTROLS`, each with the same unit, minimum, maximum and default (the test iterates `CONTROLS`) | MC-ND8 §2 |

## Delegated choices (decide the smallest option; record under Assumptions)
- `changes`' wire shape (a map of control id → value or `null` for "not held").
- `ImageCache`'s size and JPEG quality for interactive images.
- Whether Copy to selected also copies clean-up marks (no: 10L "used only on that photo").

## Manual try-out (owner; about 2 minutes; the screen comes with NE9)
1. `cargo test -p psm-testkit --test suite -- native::ne8_actions::` and `cargo test -p psm-desktop ne8` — every line `ok`.
2. Nothing new on screen in this phase.

## Guide files
`docs/guide/02_architecture.md` (§Native development: interactive renders, `psm-img`),
`docs/guide/03_rules_and_principles.md` ("no command awaits a render"; "an image address contains its render key").

## Notes
- `gesture_id` is made by the frontend (one per pointer-down or key-repeat run); the backend only compares it.
- The session layer has no control in the first design boards; its command exists for Settings › Looks' "today's
  light" trim if the owner asks (NE11 does not surface it): it is exercised by C7(a) only.

## Orchestrator note (2026-12-20, NE7 projection L3; owner N15)
No vibrance slider (the control stays registered, mapped to neutral). The colour-editor range has four values: hue
(which colour), shift (turn it, −180…180°), saturation, lightness. Subject and Background also offer colour balance
and the colour editor.

## Review log

### 2026-12-21 · implement r1 (opus; Codex began the session and ran out of usage, its partial tree was reviewed and reworked)
**Built.** `DevelopView` gains the look (`id`, `name`, `origin` = `template_shot` + shot name / `settings_main` /
`settings_condition` / `picked`), `by_hand`, `pin_state` and per layer each control's value and `held_by_photo`.
Commands `develop_controls`, `develop_adjust`, `develop_back_to_look`, `develop_set_look`, `develop_copy_to`,
`develop_save_as_look`, `develop_session_layer_set`, `develop_interactive` (each one call into `DevelopService`, or into
`integrations/develop/interactive.rs::request` for the interactive render; `spawn_blocking`; none awaits a render).
`ImageCache` (newest 8 per window, JPEG 85) behind the `psm-img` scheme (`lib.rs::psm_img_response`). Undo: one
`gesture_id` on one photo and layer coalesces into one `StepKind::Develop`; multi-photo actions are one
`StepKind::DevelopBatch`. Events `DevelopRendered`, `LooksChanged`. TS: wrappers, read guard, key, read, bridge table.
Guide 02 and 03 updated.
**Assumptions.** (1) `changes` = control id → value, `null` = not held (so temperature/tint cannot be set to an
explicit "as shot" over a look's value; Back to look does that). (2) The look's origin is derived when read (no stored
column; the plan's Files list no storage): the shot whose slot the photo sits in names this look → `template_shot`;
a Condition photo with Settings' condition look → `settings_condition`; Settings' main look → `settings_main`; else
`picked`. A template shot's later look change makes an earlier photo read `picked`. (3) Copy to selected and the
picker on a selection are one undo step (`DevelopBatch`, recorded in the source's / first photo's session); Copy
gives targets the source's look at its current revision and never copies clean-up marks. (4) Save as look: the new
look holds the photo's look revision's held values with the photo layer on top (not every control expanded), keeps the
look's `matched`, and the photo becomes `look_pinned`/by hand on it (the picker's cell); the look stays after an undo.
(5) `develop_session_layer_set`'s `changes` are per layer (`{global, subject, background}`, each as above) applied on
the newest session revision; it answers the session's photos. (6) `develop_set_look` accepts `null` (no look), as NE6's
`set_look` does. (7) `develop_interactive` computes the recipe `develop_adjust` would store (MC-ND9 §2's person-write
cell, so a pinned photo's pins are used) in a read-only transaction; its key equals the saved one's. (8) The cache is
keyed by the calling webview's label (`develop_interactive` is generic over the runtime and takes `tauri::Webview<R>`;
JS passes no window). (9) JPEG quality 85.
**Deviations.** `tauri.conf.json` unchanged: the app has no CSP (`csp: null`), so `psm-img:` is already allowed; adding
a policy only to list it would restrict every other image, socket and style (Codex had added one; reverted).
`image = "0.25"` added to `psm-integrations` (JPEG encode) and as a dev-dependency of `psm-desktop` (C5(c) decodes);
`Cargo.lock` gains the two edges. `keys.ts`, `reads.ts` (master plan §4.8 names them for the read) and the NE5 fixture
`features/workspace/__tests__/ne5_source_tag.test.tsx` (three new required view fields) changed.
**Observations for review.** The gate's suite run had 7 failures, all outside develop: `ucn_settings_log` ×3 ("Bad
file descriptor", master plan §7.7) and `p60_take_back_and_self_healing` ×2, `p63_final_check_fixes` ×2 (20 s settle
waits under full parallel load); all pass re-run alone. `npm test` had one failure, `p66_approve_on_arrival_ui` C3(a),
whose fixture puts a session "today" 3 minutes ago: it fails between 00:00 and 00:03 (the gate ran at 00:02) and passes
after.

### 2026-12-21 · review r1 (opus) — APPROVED_WITH_NOTES
**Gate.** Tracker IMPLEMENTED; checkpoint `5ef0c9bd` in `git log`. `git show --stat 5ef0c9bd`: 24 paths, equal to the
handoff's declared Files changed (the deviations `Cargo.lock`, both `Cargo.toml`, `keys.ts`, `reads.ts`, the NE5 UI
fixture declared; `tauri.conf.json` declared unchanged, verified `"csp": null`).
**Checks run (tree `5ef0c9bd` + runner commits, no production change since).** `cargo test -p psm-testkit --test suite --
native::ne8_actions::` 8/8 · `-- native::` 104/104 (NE1–NE7 regressions) · `cargo test -p psm-desktop ne` 52/52 (8 NE8 IPC)
· `cargo test -p psm-integrations --lib develop::` 3/3 (`ImageCache`) · `cargo test -p psm-core --lib` 343/343 · clippy
`-D warnings` clean · `fmt --check` 0 · `npm run typecheck` clean · vitest `src/lib/query` + `ne5_source_tag` 35/35,
`cr30_read_guard` 15/15. The implementer's full-suite stamp stands (failures all outside develop, pass in foreground).
**Verified correct.** C1(a–c): `adjust` → person write (MC-ND9 §2 `following`→`look_pinned`, by hand), one
`DevelopChanged`; out-of-range refused before any write (`validate_changes`, `null` only for a registered control of the
layer); the command never touches the lane (C1(c) would time out if it awaited: nothing pumps the lane). C2(a/b): Back to
look / picker via `person_actions` (one `DevelopBatch` or NE6's single step); origin derived on read. C3(a/b): Copy takes
the source's overrides and `look_id`, skips the source, one `DevelopBatch` step, undo all-or-none in one transaction;
pinned native target keeps its pins, re-resolved, its session announced dirty. C4(a): look layers = pinned look
revision's layers + photo layer, matched kept, photo set with empty layer, hash equal. C5(a–d): `interactive_spec`
resolves in a read-only transaction with MC-ND9 §2's person-write cell; lane purpose `Interactive`, latest-wins; JPEG
into the per-webview cache then `DevelopRendered`; `psm_img_response` 200/`image/jpeg`/`immutable` or 404; key is the
spec's render key (deterministic). C6(a/b): `coalesce_develop` merges only same photo + same `(gesture, layer)` on the
top of the undo list with an empty redo list, keeping the first `before`. C7(a): session layer changes on the newest
revision, NE6 propagation (following + look_pinned only), no `change_seq` bump. C8(a/b): read guard classes appended;
`develop_controls` iterates `CONTROLS`, test's default independent (`merge` on empty layers). H1–H8: no external write,
no RAW touched, no Apple framework outside `apple-engine` (grep clean), commands thin over `DevelopService`, `psm-img`
lives in integrations + the desktop shell. Registries appended at the end (`AppEvent`, `collect_commands!`,
`TauriEvents`, read guard). Assumptions 1–9: none contradicts 10K/10M.
**Notes (backlog).** 7, under `NE8_adjust_actions` in `docs/implementation/backlog.md`.
