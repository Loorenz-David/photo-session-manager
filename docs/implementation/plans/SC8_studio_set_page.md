---
phase: SC8_studio_set_page
title: Settings › Studio set — the wide plate with Retake wide plate and its outline, roller kinds and their calibration, the removal methods, the contact shadow, Even background and the reference white, and the clean-up options of a template shot (amended N14)
difficulty: normal
projection: no
implementer: opus
depends_on: [NE19_chart_card, SC7_studio_calibration]
---
# SC8 — The Studio set page (book `10L` §Design "Settings › Studio set", §Owed 2, SR17; `08E` kit rules; amended N14)

**Tracker:** APPROVED (2026-12-21, opus: re-review r2 — fix `107edc9f` touched only `lib.rs`, the guide row and this plan's tracker/log; SC8-R1-B1 resolved: `plates` is in `asset_scope_dirs` and pinned by `cr15_c1a`; `psm-desktop` 203/203, clippy, fmt, typecheck green; no new findings)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE19_chart_card.md` and `plans/SC7_studio_calibration.md` read APPROVED.)

## Goal
The page where the studio is set up, built from the Settings kit as the design board draws it, plus the clean-up
options on a template shot.
**Amended by N14 (owner, 2026-12-20; 10L SR17, R53):** no plates per shot; the page shows the set's one wide plate and
can arm it (Take / Retake wide plate), as a session's three-dot menu can (SC9, SC10).
**Not here:** the session's three-dot entry (SC9, SC10); the editor's clean-up controls (SC9).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3, §4.7, §4.8, §6 · book `10L` §Design, §Owed 2, SR8, SR11,
SR14, SR17, §Rollers: what to buy · **`docs/intention/evidence/design/10L_studio_set.dc.html`** · book `08E`,
`master_plan_settings.md` §4.1, §5 KT · `apps/desktop/src/features/settings/{categories.tsx, SettingsPage.tsx,
TemplatesSection.tsx, looks/}`, `apps/desktop/src/features/compose/FourPointHandles.tsx` (the handle style),
`apps/desktop/src/components/settings-kit/`, `apps/desktop/src/services/studio.ts`.

## Files expected to change
`apps/desktop/src/features/settings/studio/{StudioSetPage.tsx, WidePlateCard.tsx, OutlineDialog.tsx, RollerKindsCard.tsx,
RollerKindDialog.tsx, MethodsCard.tsx, ContactShadowDialog.tsx, EveningCard.tsx, useStudio.ts}` (new),
`apps/desktop/src/features/settings/{categories.tsx, SettingsPage.tsx, TemplatesSection.tsx}`, tests
`apps/desktop/src/features/settings/__tests__/{sc8_wide_plate_card.test.tsx, sc8_roller_kinds.test.tsx,
sc8_methods_evening.test.tsx, sc8_template_cleanup.test.tsx}` (new), `docs/guide/01_product.md`,
`docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. Category `{ id: 'studio-set', label: 'Studio set' }` appended after `looks`.
2. `WidePlateCard` (N14): the set's wide plate from `studioGet` — "Wide plate · <time>" with **Retake wide plate**, or
   "No wide plate yet" with **Take wide plate**. The button arms the next exposure for the open session
   (`plateArm(sessionId)`); while armed it reads "Next shot is the wide plate…" and a second click cancels
   (`plateArmCancel()`); with no session open it is disabled with "Open a session to take it". The note "Rollers are
   removed from the surrounding floor on every shot. Retake the wide plate when the lights or the paper change." No
   row per template shot. **Edit outline…** (`OutlineDialog`: the wide plate's picture with the outline as draggable
   points; add a point by clicking an edge, remove with Backspace; Save → `studioSetOutline`).
3. `RollerKindsCard`: each kind with its height, "Found by" chips (Colour, Shape, Location under the feet) and its
   calibration state ("Calibrated" / "Not calibrated"); `RollerKindDialog` to edit name, height (mm), the chips, the
   threshold; **Calibrate (shoot it alone)…** picks a photo of the open session → `rollerKindCalibrate`; **Add roller
   kind (shoot it alone)…** creates one then asks for its shot.
4. `MethodsCard`: the methods in order — Surrounding floor, the only active one (N14) — then "Clean plate per shot" and
   "AI fill" shown disabled with "Later"; nothing to reorder while one method is active (`studioSetMethods` is not
   called; reordering comes with a second method); **Calibrate (3 shots)…** for the contact shadow
   (`ContactShadowDialog`: choose ≥ 3 photos → `contactShadowCalibrate`), with its current radius and strength.
5. `EveningCard`: the **Even background** switch (`studioSetEvenBackground`) with the note "Remembered for this set.
   A photo can override it in the editor. Published photos keep theirs."; Reference white: a swatch, **Measure from the
   wide plate** (`referenceWhiteMeasure`; disabled while the set has no wide plate) and **Set…** (a colour value).
6. Template shot editor: a **Clean-up** group on a shot — Remove rollers (switch), Replace what is outside the set
   (switch), Frame beyond the edge (four margins 0…50 % for left, right, top, bottom; all 0 = off); on a rule's shot
   change "Unchanged" or its own values.
7. Advanced (folded): the registration thresholds and the surrounding-floor texture limit, each a number field saved to
   `studio.registration.*` / `studio.surround.max_texture`, with "Reset to defaults".
8. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC8·C1(a) | `SettingsPage` (DOM) | Settings opened | "Studio set" is listed after "Looks"; the page shows the cards Wide plate, Rollers, Removing rollers, Background in that order | 10L §Design |
| SC8·C2(a) | `WidePlateCard` | `studioGet` with a wide plate taken at 09:12 | "Wide plate · 09:12" with Retake wide plate; Edit outline… enabled; the note shown; no row per template shot | MC-SR7 §5, MC-SR8 §4 (N14), 10L SR17 |
| SC8·C2(b) | `OutlineDialog` | a point dragged; a point added; Save | one `studioSetOutline(points)` with the changed polygon as fractions of the wide plate | 10L MC-SR6a |
| SC8·C2(c) | `WidePlateCard` | no wide plate | "No wide plate yet" with Take wide plate; Edit outline… is disabled | 10L §Design, SR17 |
| SC8·C2(d) | same | session 7 open: the button clicked; `studioGet` then reports the arm; the button clicked again; no session open | `plateArm(7)`; the button reads "Next shot is the wide plate…"; `plateArmCancel()`; the button is disabled with "Open a session to take it" | MC-SR7 §1 (N14), 10L SR17 |
| SC8·C3(a) | `RollerKindsCard` | two kinds, one calibrated with finders colour + location | rows with name, "60 mm", chips "Colour" and "Location under the feet", "Calibrated"; the other "Not calibrated" | 10L §Design, SR8 |
| SC8·C3(b) | `RollerKindDialog` | the Shape chip toggled on, height changed to 45, Save | one `rollerKindSave` with finders `[colour, shape, location]` and `height_mm: 45` | 10L §Domain model |
| SC8·C3(c) | same | Calibrate (shoot it alone)… and a photo chosen; the service rejects with its sentence | `rollerKindCalibrate(kindId, photoId)`; the sentence is shown in the dialog | 10L MC-SR5 |
| SC8·C4(a) | `MethodsCard` | the set's order `['surround']` | "Surrounding floor" is listed as the active method; "Clean plate per shot" and "AI fill" are shown disabled with "Later"; no move control is shown and no `studioSetMethods` call is made | 10L SR11, SR17, §Design |
| SC8·C4(b) | `ContactShadowDialog` | two photos chosen; three chosen and confirmed | the confirm is disabled with "Choose at least three"; `contactShadowCalibrate([3 ids])` | 10L MC-SR5 |
| SC8·C5(a) | `EveningCard` | the switch turned on | one `studioSetEvenBackground(true)`; the note is shown | 10L SR14 |
| SC8·C5(b) | same | Measure from the wide plate; Set… with a value; a set without a wide plate | `referenceWhiteMeasure()`; `studioSetReferenceWhite(value)`; Measure from the wide plate is disabled | 10L MC-SR5 (N14) |
| SC8·C6(a) | `TemplatesSection` | on a shot: Remove rollers off, left margin 20 % | the template save carries `cleanup: {rollers: false, set_extension: true, margins: {left: 0.2}}` | 10L §Domain model, MC-SR13 §1 |
| SC8·C6(b) | same | a margin typed as 60 | the field shows "At most 50 %" and the save is not sent | MC-SR13 §1 |
| SC8·C7(a) | Advanced | "Largest alignment error" changed to 0.8; Reset to defaults | `settingsSet({studio: {registration: {max_rms_px: 0.8}}})`; then the six defaults of master plan §4.7 | MC-SR8 §2 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Plain-language labels of the advanced fields.

## Manual try-out (owner; about 10 minutes; best on the studio's first day)
1. Settings › **Studio set**.
2. **Rollers → Add roller kind (shoot it alone)…**: name it, type its height, then shoot the roller alone on the floor
   and choose that photo. It reads "Calibrated".
3. **Removing rollers**: Surrounding floor is the method, on every shot, tripod or hand-held. Clean plate per shot
   reads "Later": it comes only if a textured floor needs it.
4. **Wide plate**: with a session open, zoom out, empty the set, click **Take wide plate** and shoot once. The card
   reads "Wide plate · <time>". Adjust the outline with **Edit outline…**.
5. **Background**: leave Even background off for now; click **Measure from the wide plate**.
6. Settings › Shooting templates → a shot → **Clean-up**: leave both switches on.

## Guide files
`docs/guide/01_product.md` (the studio set), `docs/guide/02_architecture.md`.

## Notes
- Kit only (KT.1). No layout assertions.
- The first-day tuning values (registration thresholds, the texture limit) are the Advanced fields; 10L §White studio,
  day 1.
- N14 (2026-12-20): `PlatesCard` (per-shot states) became `WidePlateCard`; C2(a) re-scoped, C2(d) added (arming from
  this page), C4(a) and C5(b) re-scoped. The criteria count is unchanged.

## Orchestrator note (2026-12-21, implement r1 BLOCKED; binds this plan; continue from checkpoint `be86fd56`)
Only what follows remains; everything else of r1 stands (its Assumptions and Deviations accepted).
1. **Advanced settings reach the app (fixes the plan defect).** Perimeter widened to
   `apps/desktop/src-tauri/src/commands/settings.rs`, `crates/core/src/services/settings.rs`,
   `apps/desktop/src/services/bindings.ts` (regenerated), `apps/desktop/src/services/settings.ts` and the existing
   settings tests. `SettingsDto` and `SettingsPatchDto` gain `studio: Option<StudioSettingsDto>` (the six
   `registration` fields of master plan §4.7 and `surround.max_texture`; read tolerantly with the defaults); the core
   merge accepts `studio.surround.max_texture` (finite, > 0) and a `studio` block without `registration`. Build Task 7
   as written. Add **C7(b)** (Rust, `TestApp`): `settings_set` with `studio.registration.max_rms_px = 0.8` and
   `studio.surround.max_texture = 0.05`, then `settings_get` returns both; a non-finite or ≤ 0 value is refused and
   nothing changes.
2. **The outline is edited over the plate's picture.** `WidePlate` gains `preview_path: Option<String>` (the absolute
   path of the plate's analysis rendition already on disk; none when absent); `OutlineDialog` draws it under the points
   via `convertFileSrc` (as `services/sessions.ts` does). C2(b) adds: the dialog shows an image whose source is the
   plate's preview. Perimeter: `crates/core/src/domain/studio.rs`, `crates/core/src/services/studio.rs` (and the store
   read that fills it).
3. **The contact shadow's values are shown.** `StudioView` gains `contact_shadow: Option<{radius_px, density, rev}>`
   (the newest `studio_calibration`); the card reads e.g. "Contact shadow: 30 % · 12 px" or "Not calibrated". C4(b)
   adds this line after a successful calibration.
4. Closing gate: master plan §3's Rust gate (§7.3) plus the screen gate, since Rust changed.

## Review log

### 2026-12-21 — implement r1 (implementer, Claude Opus)
**Built.** Settings › **Studio set** (category `studio-set` straight after Looks; `StudioSetPage` with the cards Wide
plate, Rollers, Removing rollers, Background over the one read `qk.studio()`; every write's answer is kept with
`studioAnswered`). `WidePlateCard`: "Wide plate · HH:MM" + Retake wide plate, or "No wide plate yet" + Take wide plate;
`plateArm(open session)`, armed → "Next shot is the wide plate…" and a second click `plateArmCancel()`; no session →
disabled + "Open a session to take it"; the N14 note; Edit outline… (disabled without a wide plate) → `OutlineDialog`
(NE17's `FourPointHandles` with any number of points; click an edge to add, Backspace/Delete removes down to three,
arrows nudge; Save → `studioSetOutline(fractions)`). `RollerKindsCard` + `RollerKindDialog` (name, height mm, threshold,
"Found by" chips in fixed order; Save → `rollerKindSave` with the kind's `params` sent back; Add → `rollerKindCreate` then
the photo chooser; Calibrate → `rollerKindCalibrate(kind, photo)`, a refusal's sentence in the dialog). `MethodsCard`
(the set's methods, then Clean plate per shot and AI fill `aria-disabled` with "Later"; no move control) +
`ContactShadowDialog` (≥ 3 photos, else the confirm is disabled with "Choose at least three"). `EveningCard` (the Even
background switch with its note; reference white swatch; Measure from the wide plate, disabled without a wide plate;
Set… a `#RRGGBB` colour converted to linear RGB). Template shot editor: the **Clean-up** group (Remove rollers, Replace
what is outside the set, four margins 0…50 %, all 0 → `margins: null`, only non-zero sides sent) on the Original's shots
(`setShotCleanup`), a set's added shots (`setAddedShotCleanup`) and a set's type shots ("Unchanged" / "Own values ·
Unchanged" → `setRuleShotCleanup`). Guide 01 and 02 updated.
**Not built — plan defect (Task 7, row C7(a)).** The Advanced fields cannot be saved or read through the app:
`apps/desktop/src-tauri/src/commands/settings.rs` `SettingsPatchDto` has no `studio` field (serde drops it silently, so
`settingsSet({studio: …})` would save nothing), `SettingsDto` has no `studio` (the current values cannot be shown), and
`crates/core/src/services/settings.rs` accepts only `studio.registration.*` (it refuses `studio.surround.max_texture`).
The plan's perimeter has no Rust file and the phase's closing gate is the screen-phase one. Fix: add `studio` to both
DTOs (+ bindings) and accept `surround.max_texture` in the core settings merge, then build Task 7.
**Assumptions.** See the handoff (labels, outline default, colour entry, calibrated rule, photo chooser).
**Deviations.** `SettingsNav.tsx` (the `SettingsSection` union gains `'studio-set'`, compiler-required);
`va1_shell.test.tsx`, `t1_settings_drawer.test.tsx` (their exact category lists gain "Studio set"; they failed only
because of the declared category). The wide plate's picture is not under the outline (no command serves it); the
contact shadow's current radius and strength are not shown (`StudioView` does not carry the calibration).

### 2026-12-21 — implement r1, continued (implementer, Claude Opus; orchestrator note of 2026-12-21)
**Built.** (1) **Advanced reaches the app.** `SettingsDto.studio` (the six `registration` fields and `surround.max_texture`,
read tolerantly with the defaults) and `SettingsPatchDto.studio` (partial, both blocks optional); bindings regenerated;
the core merge (`services/settings.rs`) takes a `studio` block with `registration` and/or `surround` (`max_texture`
finite and > 0; registration rules unchanged; refusal = `InvalidValue`, nothing saved). Task 7 built in
`StudioSetPage.tsx` (`StudioAdvanced`: a folded Disclosure under the four cards, seven number fields saved one at a time
on leaving the field or Enter, a wrong value shown and not sent, **Reset to defaults** = master plan §4.7's values).
(2) **The outline over the plate's picture.** `WidePlate.preview_path` (the newest `<plate_id>-analysis-*.png` beside the
plate's copy, found by a hook `StudioService::with_plate_preview` wired in `integrations::studio::service_of_app`);
`OutlineDialog` draws it under the points via `previewUrl` (`convertFileSrc`), the stage taking the picture's shape.
(3) **The contact shadow's values.** `StudioView.contact_shadow` (`{radius_px, density, rev}` of the newest
`studio_calibration`); the Removing rollers card reads "Contact shadow: 30 % · 12 px" or "Not calibrated".
**Tests.** C2(b) asserts the picture's source; C4(b) the line before and after calibrating; C7(a) (UI) and C7(b) (Rust,
`native::sc8_studio_settings`). **Assumptions / deviations:** see the handoff (Reset also restores the texture limit;
labels; the picture hook's wiring file; the new Rust test file).


### 2026-12-21 — review r1 (reviewer, Claude Opus) — CHANGES_REQUESTED
**Verified correct.** Perimeter: `be86fd56` (22 paths) + `ab4523e9` (21 paths) equal the handoff's declared files and
disclosed deviations (`SettingsNav.tsx`, two category tests, `commands/studio.rs`, `ne_tests.rs`, `integrations/studio/mod.rs`,
the new `native/sc8_studio_settings.rs`); tree clean. Checks (reviewer run): the four `sc8_*` UI files + `va1_shell` +
`t1_settings_drawer` 26/26, `native::sc8_studio_settings::` 1/1, `psm-desktop` `ne_tests::sc1::` + `cr15_` 6/6, clippy
`-D warnings`, `fmt --check`, typecheck green; the implementer's full-suite stamp stands (the 80 background-run failures
are the known camera/isolated-process load flake, re-run green in the foreground, no SC8 file on their path). Rows:
C1(a) nav order by index and the four card labels in order; C2(a) exact "Wide plate · 09:12", the note, no list items;
C2(b) drag → (0.2, 0.2), edge click → (0.9, 0.5) inserted after point 2, one exact `studioSetOutline` polygon, `img`
src = the preview path; C2(c); C2(d) `plateArm(7)` once, armed label, `plateArmCancel()` once, disabled + sentence; C3(a)–(c)
exact chips/state, `[colour, shape, location]` + 45 + params round-trip, `rollerKindCalibrate(5, 102)` + refusal in the
dialog; C4(a) order, `aria-disabled` + "Later", zero buttons, no `studioSetMethods`; C4(b) disabled + "Choose at least
three", `[201, 203, 204]`, line "Not calibrated" → "Contact shadow: 30 % · 12 px"; C5(a)/(b) exact calls, linear
conversion re-derived (0x80 → 0.2158605), Measure disabled without a plate; C6(a) exact `{rollers: false,
set_extension: true, margins: {left: 0.2}}`; C6(b) "At most 50 %" and no save; C7(a) exact patch then literal defaults;
C7(b) at `TestApp`: 0.8 and 0.05 read back, six bad values refused with `InvalidValue`, `studio` unchanged. Core merge
read: unknown blocks/fields refused before anything is written, stored blocks (incl. `mask`) kept, `max_texture`
finite > 0. `to_dto` fills every field from `StudioSettings` defaults. Assumptions: none contradicts 10L/10M (Reset also
restoring `max_texture` is within Task 7). H1–H8 hold.
**Findings.**
- **SC8-R1-B1 (B1, route: production).** The outline editor cannot show the wide plate's picture in the app.
  `studio_get` returns `preview_path` under `<data>/plates/<set>/` (`PlateFiles::analysis_path`), and `OutlineDialog`
  loads it with `convertFileSrc`; but the window's asset protocol may read only `asset_scope_dirs` (`previews`,
  `templates`, `quick`, `illustrations`, `dimension_guide`; `apps/desktop/src-tauri/src/lib.rs`, pinned by
  `cr15_c1a`). The request is refused, so the person sees a broken picture instead of the plate. Authority: this plan's
  orchestrator note 2 ("draws it under the points via `convertFileSrc`"), row C2(b). Correction: add `paths.plates()`
  to `asset_scope_dirs` and the expected list of `cr15_c1a_asset_scope_has_previews_templates_and_quick` (and the guide
  row that lists the readable folders, if any). Files: `apps/desktop/src-tauri/src/lib.rs`, `docs/guide/02_architecture.md`.
**Notes (backlog).** Contact-shadow line keeps the dialog's answer; a fresh wide plate has no picture until analysed;
C2(b) mocks `previewUrl`.

### 2026-12-21 — fix r2 (fix, Claude Opus) — fix 1
**SC8-R1-B1.** `asset_scope_dirs` (`apps/desktop/src-tauri/src/lib.rs`) now ends with `paths.plates()`, so the window's
asset protocol may read `<data>/plates/<set>/<plate>-analysis-<key>.png` and the outline editor's picture loads; its doc
comment names the folders. `cr15_c1a_asset_scope_has_previews_templates_and_quick` expects `/d/plates` last.
`docs/guide/02_architecture.md` names every scoped folder. `tauri.conf.json` keeps `scope: []` (the scope is only the
runtime list, `cr15_c1b`). Checks: `cargo test -p psm-desktop` 203/203 (incl. `cr15_` 2/2), clippy `-D warnings`,
`fmt --check`, typecheck green; full suite not run (no shared code changed).

### 2026-12-21 — re-review r2 (reviewer, Claude Opus) — APPROVED
**Perimeter.** `git show --stat 107edc9f`: `apps/desktop/src-tauri/src/lib.rs`, `docs/guide/02_architecture.md`, this
plan (tracker line + Review log). All allowed by SC8-R1-B1. Later commits: the fix handoff and this re-review prompt only.
**SC8-R1-B1 resolved as written.** `asset_scope_dirs` ends with `paths.plates()` (= `<data>/plates`, `paths.rs`);
`PlateFiles::analysis_path` puts `<plate>-analysis-<key>.png` beside the plate copy under that folder, and the setup
allows each listed folder recursively (`allow_directory(dir, true)`), so the `preview_path` that `OutlineDialog` loads is
now readable. `cr15_c1a` expects `/d/plates` in the exact list; `cr15_c1b` (only the list is allowed) unchanged.
The guide row names all six folders. **Checks (once each, foreground):** `cargo test -p psm-desktop` 203/203 (incl.
`cr15_` 2/2); clippy `-D warnings` exit 0; `fmt --check` exit 0; `npm run typecheck` exit 0. No UI file changed.
**Triage:** no blocking item remains. **Notes:** none new (r1's three stay in the backlog).
