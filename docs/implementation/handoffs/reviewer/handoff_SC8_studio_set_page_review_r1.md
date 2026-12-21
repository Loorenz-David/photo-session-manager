---
plan: SC8_studio_set_page
role: review
round: 1
verdict: CHANGES_REQUESTED
state: DONE
date: 2026-12-21
actor: opus (pipeline-reviewer)
---
# SC8_studio_set_page — review r1

**Gate:** passed. The tracker read `IMPLEMENTED`; checkpoints `be86fd56` and `ab4523e9` are in `git log`.

## Verified correct
- **Perimeter.** `git show --stat` of `be86fd56` (22 paths) and `ab4523e9` (21 paths) equals the handoff's declared
  files plus its disclosed deviations (`SettingsNav.tsx`; `va1_shell` / `t1_settings_drawer` category lists;
  `commands/studio.rs`; `ne_tests.rs` exact JSON gains `preview_path: null`; `integrations/studio/mod.rs`;
  `native/sc8_studio_settings.rs` + one line in `native/mod.rs`). After `ab4523e9` only the implementer handoff and the
  review prompt changed. The working tree was clean.
- **Checks, reviewer run once each (flow §4A, no full suite):**
  - `npx vitest run` on the four `sc8_*` files + `va1_shell` + `t1_settings_drawer`: 6 files, 26 tests passed.
  - `npm run typecheck`: exit 0.
  - `cargo test -p psm-testkit --test suite native::sc8_studio_settings::`: 1 passed.
  - `cargo test -p psm-desktop -- ne_tests::sc1:: cr15_`: 6 passed.
  - `cargo fmt --all -- --check`: exit 0. `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
  - The implementer's full-suite stamp stands. Its 80 failures are the known camera / isolated-process load flake
    (SC1 review note 5). They were re-run in the foreground: 158 passed. No SC8 file is on their path.
- **Rows (production read, then test; each test asserts the exact outcome and fails on a wrong one):**
  - C1(a): Studio set's nav index = Looks + 1; the region labels are exactly Wide plate, Rollers, Removing rollers,
    Background.
  - C2(a): the exact "Wide plate · 09:12", Retake and Edit outline… enabled, the exact note, no list items.
  - C2(b): the drag gives (0.2, 0.2); the edge click inserts (0.9, 0.5) after point 2 (re-derived from the
    400 × 300 stage); one exact `studioSetOutline` polygon; the `img` src is the plate's preview path.
  - C2(c): No wide plate yet / Take wide plate / Edit outline… disabled.
  - C2(d): `plateArm(7)` once; the armed label; `plateArmCancel()` once; disabled with the sentence.
  - C3(a)–(c): the exact chips and state; `[colour, shape, location]`, `height_mm: 45`, and the kind's params sent
    back; `rollerKindCalibrate(5, 102)` with the refusal shown inside the open dialog.
  - C4(a): order, `aria-disabled` + "Later", no button, no `studioSetMethods`.
  - C4(b): with two photos, disabled + "Choose at least three"; then `[201, 203, 204]`; the line goes from exactly
    "Not calibrated" to "Contact shadow: 30 % · 12 px".
  - C5(a), C5(b): exact calls. The sRGB→linear step was re-derived (0x80 → 0.2158605). Measure is disabled without a
    plate.
  - C6(a): exactly `{rollers: false, set_extension: true, margins: {left: 0.2}}`. C6(b): "At most 50 %" and no save.
  - C7(a): the exact single-field patch, then literal defaults (not the exported constant).
  - C7(b) at `TestApp`: 0.8 and 0.05 read back; six bad values refused with `InvalidValue`; `studio` unchanged.
- **Core merge (`services/settings.rs`):**
  - Unknown blocks or fields are refused before anything is written.
  - The stored `studio` object is kept, including `mask`.
  - `max_texture` must be finite and > 0. The registration rules are unchanged.
  - `to_dto` fills every field from the `StudioSettings` defaults.
- **Assumptions:** none contradicts 10L / 10M. Reset also restoring the texture limit is within Task 7, and the rest
  are delegated or presentational.
- **H1–H8:**
  - No external write and no RAW touched.
  - Plate files are only read (a directory listing).
  - Commands stay thin (DTO mapping only).
  - No live service.

## Findings
### SC8-R1-B1 (B1, route: production): the outline editor cannot load the wide plate's picture in the app
- **What is wrong.**
  - `studio_get` returns `wide_plate.preview_path` = `<data>/plates/<set>/<plate>-analysis-<key>.png` (`PlateFiles`,
    `crates/infra/src/media_store.rs`).
  - `OutlineDialog` loads that path through `previewUrl` → `convertFileSrc`, i.e. the asset protocol.
  - The window's asset protocol may read only the folders of `asset_scope_dirs` (`apps/desktop/src-tauri/src/lib.rs`):
    `previews`, `templates`, `quick`, `illustrations`, `dimension_guide`. `cr15_c1a` pins that exact list, and the
    reviewer ran it green.
  - `plates` is not in the list, so the request is refused. The person gets a broken picture (its alt text) instead of
    the plate, and the stage stays at 3 : 2.
  - The UI test mocks `previewUrl`, so the suite cannot see this.
- **Authority.** This plan's orchestrator note 2: "`OutlineDialog` draws it under the points via `convertFileSrc`".
  Row C2(b): "the dialog shows an image whose source is the plate's preview".
- **Correction.**
  - Add `paths.plates()` to `asset_scope_dirs`.
  - Add `/d/plates` to the expected list in `cr15_c1a_asset_scope_has_previews_templates_and_quick`.
  - Update the guide line that names the scoped folders (`02_architecture.md` ~l.624 says "`previews/` and
    `templates/`").
- **Files the fix may touch:** `apps/desktop/src-tauri/src/lib.rs`, `docs/guide/02_architecture.md`.

## Notes written to backlog
1. The contact-shadow line keeps the dialog's answer for the card's lifetime. A calibration made elsewhere is not
   shown until Settings is reopened.
2. A brand-new wide plate has no picture under the outline until its first analysis (assumption 4).
3. C2(b) mocks `previewUrl`, so the suite cannot see whether a returned path is loadable (how B1 slipped through).

## Lessons for the plans
- A row that puts a file path from Rust on screen should name the asset scope (or the `psm-img` scheme) in its
  perimeter. The orchestrator note widened the perimeter to the studio files but not to `lib.rs`'s scope list.

## Mutation-probe declaration
None (flow §4: no probes). No file was edited except this handoff, the plan's Tracker line and Review log, and
`docs/implementation/backlog.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
