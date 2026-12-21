---
phase: NE11_looks_settings
title: Settings › Looks — the looks list with where each is used, the look editor with Before / After and every control, Match to an approved photo, the default looks, and the look field of a template shot
difficulty: normal
projection: no
implementer: opus
depends_on: [NE9_look_section, NE10_looks_and_match]
---
# NE11 — Settings › Looks (book `10K` §What the photographer gets 4, §Design 4; `08E` kit rules)

**Tracker:** APPROVED (2026-12-21, opus; review r1 APPROVED_WITH_NOTES: all 15 rows tested at their boundary, build/typecheck/touched tests green; five notes to backlog)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE9_look_section.md` and `plans/NE10_looks_and_match.md` read APPROVED.)

## Goal
The page where looks are really edited, built from the Settings kit as the design board draws it, plus the look field
in the template shot editor and the two default looks.
**Not here:** the Camera baseline card's Calibrate from chart (NE19: this phase shows the card read-only: camera,
revision, "Not calibrated" or its ΔE numbers); the Studio set page (SC8).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3, §4.8, §6 · book `10K` §Design 4, §The adjustment set · book
`08E` (kit rules) and `master_plan_settings.md` §4.1, §5 KT · **`docs/intention/evidence/design/10K_looks.dc.html`** ·
`apps/desktop/src/features/settings/{categories.tsx, SettingsNav.tsx, SettingsPage.tsx, TapePage.tsx (a kit page),
TemplatesSection.tsx}`, `apps/desktop/src/components/settings-kit/`, `apps/desktop/src/features/compose/{AdjustPanel.tsx,
AdjustSlider.tsx}` (NE9: re-used, not copied).

## Files expected to change
`apps/desktop/src/features/settings/looks/{LooksPage.tsx, LooksList.tsx, LookEditor.tsx, LookPreview.tsx,
CurveEditor.tsx, ColourRanges.tsx, ColourBalance.tsx, MatchDialog.tsx, BaselineCard.tsx, useLooks.ts}` (new),
`apps/desktop/src/features/settings/{categories.tsx, SettingsPage.tsx, TemplatesSection.tsx}`,
`apps/desktop/src/features/compose/{AdjustPanel.tsx, LookSection.tsx}` (controls list as a prop; the link of NE9
task 3 shown), `apps/desktop/src/styles/` (only if a kit token is missing), tests
`apps/desktop/src/features/settings/__tests__/{ne11_looks_list.test.tsx, ne11_look_editor.test.tsx,
ne11_match.test.tsx, ne11_template_look.test.tsx}` (new), `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`CurveEditor.tsx`'s `movePoint(points, index, to)` (keeps x strictly increasing, at most 5 points, 0…1000).

## Tasks (in order)
1. Category `{ id: 'looks', label: 'Looks' }` appended after `shooting-templates` in `CATEGORIES`.
2. `LooksList`: each look with its where-used line ("Chair · Front, Settings: main look · 3 photos"), **New look**,
   and per look Duplicate, Rename, Remove (disabled with the reason "Still used" when in use).
3. `LookEditor` for the selected look: the reference photo with **Before / After** and **Change reference photo…**
   (a picker over the current session's photos); tabs Global | Subject | Background; groups **Light** (Exposure,
   Contrast, Brightness, Highlights, Shadows, Black level, White level), **Colour** (Temperature, Tint, Saturation,
   Colour balance, Colour ranges, Curves), **Detail** (Sharpening amount, radius, threshold; Noise luma, colour,
   detail; Moiré), and **Lens** ("Lens corrections are always on"). Every change is a `lookSave` on release (the live
   picture through `developInteractive`'s look counterpart: the After URL of `lookGet`).
4. **Match to an approved photo…**: a file picker, then `lookMatch`; on `not_same_photo` the dialog shows the
   sentence; a fitted look shows "Matched to an approved photo" with **Remove match**, and "Fitted on an earlier
   version of this look" with **Fit again** when the state says so.
5. Default looks: two selects at the top of the page, "Main shots without a look" and "Condition photos", saved to
   `development.main_look` / `condition_look`.
6. `BaselineCard` (read-only here): one row per camera in `baselinesList`, or "No camera baseline yet. Photos are
   developed with the camera's own neutral colour."
7. Template shot editor (`TemplatesSection.tsx`): a **Look** select on a shot, on a rule's shot change ("Unchanged" +
   the looks) and on an added shot; first option "Settings' main look".
8. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE11·C1(a) | `SettingsPage` (DOM) | Settings opened | the navigation lists "Looks" directly after "Shooting templates"; choosing it shows the page heading "Looks" | 10K §Design 4 |
| NE11·C1(b) | `LooksList` | `looksList` returns two looks, one used by "Chair · Front" and 3 photos, one unused | the first row reads its where-used line and its Remove is disabled with "Still used"; the second row's Remove calls `lookRemove(id)` | 10K §Design 4 |
| NE11·C1(c) | same | New look, name "Detail", Enter; Duplicate on a row | `lookCreate('Detail', null)`; `lookDuplicate(id)` | 10K §Design 4 |
| NE11·C2(a) | `LookEditor` | a look selected | tabs Global, Subject, Background; groups Light, Colour, Detail, Lens in that order with the controls of task 3; every control of the service's control list is rendered exactly once per tab (the test iterates the list) | 10K §The adjustment set, §Design 4 |
| NE11·C2(b) | same | Subject tab, Saturation dragged to −20 and released | one `lookSave(id, 'subject', {saturation: -20})` | MC-ND8 §1 |
| NE11·C2(c) | `CurveEditor` | a fifth point added, then a sixth attempted; a point dragged past its right neighbour | five points, the sixth is not added; the point stops one unit before its neighbour; one `lookSave` on release with the curve | MC-ND8 §2 |
| NE11·C3(a) | `LookPreview` | Before / After toggled | the picture's `src` is the Before URL, then the After URL of `lookGet` | 10K §Design 4 |
| NE11·C3(b) | same | Change reference photo…, a photo chosen | `lookSetReference(id, photoId)` | 10K §Design 4 |
| NE11·C4(a) | `MatchDialog` | a file chosen; the service resolves | `lookMatch(id, path)`; the editor shows "Matched to an approved photo" and Remove match | MC-ND17 §1 |
| NE11·C4(b) | same | the service rejects with `not_same_photo` | the dialog shows "This picture is not of the same photo" and stays open; no other call | MC-ND17 §1 |
| NE11·C4(c) | `LookEditor` | a look whose `matched` state is `fitted_on_earlier_version` | the line "Fitted on an earlier version of this look" and the button Fit again | MC-ND17 §4 |
| NE11·C5(a) | `LooksPage` | "Main shots without a look" changed to look B | `settingsSet({development: {main_look: B}})` | MC-ND9 §1 |
| NE11·C6(a) | `BaselineCard` | no baseline; one baseline (mean 1.4, max 3.2) | the "No camera baseline yet…" sentence; a row with the camera's name and "ΔE mean 1.4 · max 3.2" | 10K NS3, §Design 4 |
| NE11·C7(a) | `TemplatesSection` (DOM) | a shot's Look select changed to B; a rule's shot change set to "Unchanged" then to B | the template save carries `look: B` for the shot; `look` absent, then `look: B`, on the rule's change | MC-ND9 §1, 10K ND15 |
| NE11·C8(a) | `LookSection` (editor) | "Colour ranges, curves, detail ›" clicked | Settings opens on Looks with the photo's look selected | 10K §Design 2, master plan §6 |

## Delegated choices (decide the smallest option; record under Assumptions)
- The colour-balance control's form (three small wheels or three hue + amount pairs), the colour ranges' form (a list
  of ranges with hue, width, and hue / saturation / lightness shifts).
- Whether a look edit is saved on release or with a Save button (release, as the editor; the kit's undo applies).
- The reference photo picker's scope.

## Manual try-out (owner; about 8 minutes)
1. Settings › **Looks**. Click **New look**, name it "Main shot".
2. Click **Change reference photo…** and pick a photo of a typical piece. Toggle **Before / After**.
3. Under Light raise Contrast; under Colour lower Saturation a little; open Curves and bend the curve: the After
   picture follows.
4. **Subject** tab: raise Exposure slightly. **Background**: lower Saturation.
5. At the top set "Main shots without a look" to "Main shot".
6. Settings › Shooting templates: open a type, pick a shot, set its **Look**. The next photo arriving on that shot uses it
   (see it through the Native tag).
7. Back in Looks: **Match to an approved photo…** and choose an export of the same photo you liked (from Capture One):
   the After picture moves towards it. This is the quick way to carry your current look over.
8. Change the look again: photos you adjusted by hand keep their values; untouched ones follow.

## Guide files
`docs/guide/02_architecture.md` (§Native development: Settings › Looks; the template look field).

## Notes
- Kit only (KT.1): no page-local CSS for layout the kit already has; `ne11_*` tests do not assert layout.
- M-ND3 (the owner's blind comparison) starts being possible here; it is the owner's judgement, recorded in NE15.

## Review log
- **2026-12-21 implement r1 (opus).** Built Settings › Looks (`features/settings/looks/`: LooksPage, LooksList,
  LookEditor, LookPreview, CurveEditor, ColourBalance, ColourRanges, MatchDialog, BaselineCard, useLooks), the
  category after Shooting templates, the Look select on template shots / set changes / added shots, and the editor's
  "Colour ranges, curves, detail ›" link (opens Looks on the photo's look). Tests: `ne11_looks_list` (C1a–c, C5a, C6a),
  `ne11_look_editor` (C2a–c, C3a–b, C8a, `movePoint` ×3), `ne11_match` (C4a–c), `ne11_template_look` (C7a).
  Assumptions: colour balance = per zone hue + amount (converted to the registry's `[r,g,b]`); colour ranges = a list
  of `{hue, shift, saturation, lightness}` (no width: the registry has none); every edit saves on release; the
  reference photo picker lists the active session's photos; Vibrance shown after Saturation (it is in the registry);
  whole-photo controls (vibrance, sharpening, noise, moiré) shown disabled on Subject / Background; a set's type shot
  reads "Unchanged" when its effective look equals the Original's; default-look selects offer "No look" + the looks.
  Deviations: `AdjustSlider.tsx` (optional `onSave` / `live` / `disabled` props, so the look editor re-uses it),
  `SettingsNav.tsx` (`'looks'` in the section type), `t1_settings_drawer.test.tsx` and `va1_shell.test.tsx` (expected
  category lists gain "Looks"). No Rust changed: gate = `npm run build`, `npm run typecheck`, `npm test` (master plan §3).
- **2026-12-21 review r1 (opus): APPROVED_WITH_NOTES.** Gate: tracker IMPLEMENTED, checkpoint `1debd4bb` exists; its 25
  paths equal the declared files (Files list + four declared deviations + plan). Checks: `npm run build` ok, `npm run
  typecheck` clean, `npx vitest run src/features/settings src/features/compose src/components/settings-kit` 112 files /
  744 tests green; implementer's full `npm test` stamp stands (no Rust changed). Verified correct: C1(a) category order and
  page; C1(b) where-used line from `where_used`, Remove disabled with described "Still used", unused Remove → `lookRemove(9)`;
  C1(c) `lookCreate('Detail', null)`, `lookDuplicate(5)`; C2(a) tabs, group order, and every registry id once per tab via
  `data-control` (test iterates the mocked `developControls` answer, would fail on a missing or doubled control); the
  disabled set on Subject/Background equals the registry's non-tonal controls (`mechanisms/develop.rs` `tonal: false`);
  C2(b) one `lookSave(5,'subject',{saturation:-20})` on release only; C2(c) five points, sixth refused, dragged point stops at
  499 before 500, one save per gesture; `movePoint` unit tests on the real function; C3(a)/(b) Before/After `src` from
  `lookGet`, `lookSetReference(5,102)`; C4(a)–(c) match, `not_same_photo` sentence with the dialog open and no other call,
  earlier-version line + Fit again; C5(a) `saveSettings({development:{main_look:9}})`; C6(a) both baseline states; C7(a)
  `setShotLook(1,B)`, `setRuleShotLook(41,2,true,null)` then `(41,2,false,B)`; C8(a) link → Settings on Looks with the
  photo's look selected. ColourBalance `hueAmountOf` is the exact inverse of `shiftOf`. H1–H8: no Rust, no core change, no
  H7 names, no personal paths; UI conversions are presentation only (H8). Guide updated. Notes (backlog): editor's look
  picker still `looks={[]}`; reference picture stuck on "Developing…" when `lookGet` fails; colour-balance hue lost at
  amount 0; NE10 notes 1 and 3 still open; "Unchanged" vs an explicit equal look not distinguished. No probes; no file
  outside the review's own outputs touched.
