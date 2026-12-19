---
phase: SC8_studio_set_page
title: Settings › Studio set — plates per shot and the wide plate with its outline, roller kinds and their calibration, the order of methods, the contact shadow, Even background and the reference white, and the clean-up options of a template shot
difficulty: normal
projection: no
implementer: fable
depends_on: [NE19_chart_card, SC7_studio_calibration]
---
# SC8 — The Studio set page (book `10L` §Design "Settings › Studio set", §Owed 2; `08E` kit rules)

**Tracker:** NOT_STARTED

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE19_chart_card.md` and `plans/SC7_studio_calibration.md` read APPROVED.)

## Goal
The page where the studio is set up, built from the Settings kit as the design board draws it, plus the clean-up
options on a template shot.
**Not here:** taking a plate (the shooting view: SC9, SC10 — this page shows states and says where to take them);
the editor's clean-up controls (SC9).

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3, §4.7, §4.8, §6 · book `10L` §Design, §Owed 2, SR8, SR11,
SR14, §Rollers: what to buy · **`docs/intention/evidence/design/10L_studio_set.dc.html`** · book `08E`,
`master_plan_settings.md` §4.1, §5 KT · `apps/desktop/src/features/settings/{categories.tsx, SettingsPage.tsx,
TemplatesSection.tsx, looks/}`, `apps/desktop/src/features/compose/FourPointHandles.tsx` (the handle style),
`apps/desktop/src/components/settings-kit/`, `apps/desktop/src/services/studio.ts`.

## Files expected to change
`apps/desktop/src/features/settings/studio/{StudioSetPage.tsx, PlatesCard.tsx, OutlineDialog.tsx, RollerKindsCard.tsx,
RollerKindDialog.tsx, MethodsCard.tsx, ContactShadowDialog.tsx, EveningCard.tsx, useStudio.ts}` (new),
`apps/desktop/src/features/settings/{categories.tsx, SettingsPage.tsx, TemplatesSection.tsx}`, tests
`apps/desktop/src/features/settings/__tests__/{sc8_plates_card.test.tsx, sc8_roller_kinds.test.tsx,
sc8_methods_evening.test.tsx, sc8_template_cleanup.test.tsx}` (new), `docs/guide/01_product.md`,
`docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
None.

## Tasks (in order)
1. Category `{ id: 'studio-set', label: 'Studio set' }` appended after `looks`.
2. `PlatesCard`: the active session's item type's template shots, one row each with its plate state — "Plate · <time>",
   "Camera moved since the plate", "Plate not checked (plain set)", "No plate yet" — and for hand-held use the line "No
   plate needed: surrounding floor"; a note "Take plates from the shooting view." The **wide plate** row: its time or
   "No wide plate yet", and **Edit outline…** (`OutlineDialog`: the wide plate's picture with the outline as draggable
   points; add a point by clicking an edge, remove with Backspace; Save → `studioSetOutline`).
3. `RollerKindsCard`: each kind with its height, "Found by" chips (Colour, Shape, Location under the feet) and its
   calibration state ("Calibrated" / "Not calibrated"); `RollerKindDialog` to edit name, height (mm), the chips, the
   threshold; **Calibrate (shoot it alone)…** picks a photo of the open session → `rollerKindCalibrate`; **Add roller
   kind (shoot it alone)…** creates one then asks for its shot.
4. `MethodsCard`: the methods in order — Clean plate, Surrounding floor — reorderable (dnd-kit, and Move up / Move down
   buttons), and "AI fill" shown disabled with "Later"; **Calibrate (3 shots)…** for the contact shadow
   (`ContactShadowDialog`: choose ≥ 3 photos → `contactShadowCalibrate`), with its current radius and strength.
5. `EveningCard`: the **Even background** switch (`studioSetEvenBackground`) with the note "Remembered for this set.
   A photo can override it in the editor. Published photos keep theirs."; Reference white: a swatch, **Measure from the
   plate** (`referenceWhiteMeasure`) and **Set…** (a colour value).
6. Template shot editor: a **Clean-up** group on a shot — Remove rollers (switch), Replace what is outside the set
   (switch), Frame beyond the edge (four margins 0…50 % for left, right, top, bottom; all 0 = off); on a rule's shot
   change "Unchanged" or its own values.
7. Advanced (folded): the registration thresholds and the surrounding-floor texture limit, each a number field saved to
   `studio.registration.*` / `studio.surround.max_texture`, with "Reset to defaults".
8. Guide.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| SC8·C1(a) | `SettingsPage` (DOM) | Settings opened | "Studio set" is listed after "Looks"; the page shows the cards Plates, Rollers, Removing rollers, Background in that order | 10L §Design |
| SC8·C2(a) | `PlatesCard` | `platesState` with the four states for four shots | the four texts of task 2, one per row, with the plate's time on the first | MC-SR8 §4, 10L §Design |
| SC8·C2(b) | `OutlineDialog` | a point dragged; a point added; Save | one `studioSetOutline(points)` with the changed polygon as fractions of the wide plate | 10L MC-SR6a |
| SC8·C2(c) | `PlatesCard` | no wide plate | "No wide plate yet"; Edit outline… is disabled | 10L §Design |
| SC8·C3(a) | `RollerKindsCard` | two kinds, one calibrated with finders colour + location | rows with name, "60 mm", chips "Colour" and "Location under the feet", "Calibrated"; the other "Not calibrated" | 10L §Design, SR8 |
| SC8·C3(b) | `RollerKindDialog` | the Shape chip toggled on, height changed to 45, Save | one `rollerKindSave` with finders `[colour, shape, location]` and `height_mm: 45` | 10L §Domain model |
| SC8·C3(c) | same | Calibrate (shoot it alone)… and a photo chosen; the service rejects with its sentence | `rollerKindCalibrate(kindId, photoId)`; the sentence is shown in the dialog | 10L MC-SR5 |
| SC8·C4(a) | `MethodsCard` | Surrounding floor moved above Clean plate with the Move up button | one `studioSetMethods(['surround', 'plate'])`; "AI fill" is shown disabled with "Later" and cannot be moved | 10L SR11, §Design |
| SC8·C4(b) | `ContactShadowDialog` | two photos chosen; three chosen and confirmed | the confirm is disabled with "Choose at least three"; `contactShadowCalibrate([3 ids])` | 10L MC-SR5 |
| SC8·C5(a) | `EveningCard` | the switch turned on | one `studioSetEvenBackground(true)`; the note is shown | 10L SR14 |
| SC8·C5(b) | same | Measure from the plate; Set… with a value | `referenceWhiteMeasure()`; `studioSetReferenceWhite(value)` | 10L MC-SR5 |
| SC8·C6(a) | `TemplatesSection` | on a shot: Remove rollers off, left margin 20 % | the template save carries `cleanup: {rollers: false, set_extension: true, margins: {left: 0.2}}` | 10L §Domain model, MC-SR13 §1 |
| SC8·C6(b) | same | a margin typed as 60 | the field shows "At most 50 %" and the save is not sent | MC-SR13 §1 |
| SC8·C7(a) | Advanced | "Largest alignment error" changed to 0.8; Reset to defaults | `settingsSet({studio: {registration: {max_rms_px: 0.8}}})`; then the six defaults of master plan §4.7 | MC-SR8 §2 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Plain-language labels of the advanced fields.
- Which session's shots the Plates card lists when no session is open ("Open a session to see its shots").

## Manual try-out (owner; about 10 minutes; best on the studio's first day)
1. Settings › **Studio set**.
2. **Rollers → Add roller kind (shoot it alone)…**: name it, type its height, then shoot the roller alone on the floor
   and choose that photo. It reads "Calibrated".
3. **Removing rollers**: leave Clean plate first, Surrounding floor second (on a plain white floor the second does most
   of the work).
4. **Background**: leave Even background off for now; click **Measure from the plate** once a plate exists.
5. Settings › Shooting templates → a shot → **Clean-up**: leave both switches on.
6. Plates are taken from the shooting view (next phase); come back here to see their states and to adjust the wide
   plate's outline with **Edit outline…**.

## Guide files
`docs/guide/01_product.md` (the studio set), `docs/guide/02_architecture.md`.

## Notes
- Kit only (KT.1). No layout assertions.
- The first-day tuning values (registration thresholds, the texture limit) are the Advanced fields; 10L §White studio,
  day 1.

## Review log
