---
phase: NE9_look_section
title: The Look section in the editor's Tools panel — folded header, look picker, Adjust this photo with Global, Subject and Background, live picture, Back to look, Copy to selected, Save as look
difficulty: normal
projection: no
implementer: opus
depends_on: [NE5_source_tag, NE8_adjust_actions]
---
# NE9 — The Look section (book `10K` §What the photographer gets 2, §Design 1–2)

**Tracker:** IMPLEMENTED (2026-12-21, opus; the Look section, Adjust panel, sliders and live picture; 16 rows, one behaviour test each, + 3 core-mechanism unit tests; build, typecheck, `npm test` 357 files / 2484 tests green; the picker's look list waits for NE10, see Review log)

(This line is the phase's tracker row. Sessions change only this line of this file. Gate: the Tracker lines of
`plans/NE5_source_tag.md` and `plans/NE8_adjust_actions.md` read APPROVED.)

## Goal
The second section of the editor's Tools panel, as the design board draws it: folded by default with the look's name
and a dot for own changes; open, the look picker with where the look came from, and the disclosure "Adjust this
photo…" (Global | Subject | Background; Light; Colour; Back to look · Copy to selected · Save as look…), with the
picture following a drag live.
**Not here:** the clean-up summary, its switch, Show clean-up, Mark roller and Even background (SC9: the section leaves
their place empty); Settings › Looks (NE11); the Perspective row (NE17); the phone.

## Read first
`docs/process/flow.md` §4, §6 · `master_plan_native.md` §3 (screens, layout rows, read guard), §4.8, §6 · book `10K`
§Design 1–2 · **`docs/intention/evidence/design/10K_editor.dc.html`** (texts and order are the contract for labels) ·
`apps/desktop/src/features/compose/{ToolsPanel.tsx, CompositionSection.tsx, useToolsPanelState.ts, ComposeMode.tsx,
editorPicture.ts, StraightenControl.tsx (a slider with typed value), useComposeKeys.ts, compose.css}`,
`apps/desktop/src/services/develop.ts`, `apps/desktop/src/lib/query/` (kept data rules).

## Files expected to change
`apps/desktop/src/features/compose/{LookSection.tsx, AdjustPanel.tsx, AdjustSlider.tsx, useDevelop.ts}` (new),
`apps/desktop/src/features/compose/{ToolsPanel.tsx, ComposeMode.tsx, editorPicture.ts, useToolsPanelState.ts,
compose.css}`, `apps/desktop/src/lib/query/bridge.ts` (`develop_rendered` → the editor's picture store, not a query),
tests `apps/desktop/src/features/compose/__tests__/{ne9_look_section.test.tsx, ne9_adjust.test.tsx,
ne9_live_picture.test.tsx}` (new), `docs/guide/02_architecture.md`.

## Core mechanisms (the only functions that may have unit tests)
`useDevelop.ts`: `gestureId()` and `throttleLatest` (at most one `developInteractive` in flight; the newest value wins).

## Tasks (in order)
1. `ToolsPanel`: a second section `{ id: 'look', title: 'Look' }` after Composition, folded by default
   (`useToolsPanelState.ts`: `tools.sections` remembers it as today). Folded header: the look's name and a dot
   (`aria-label` "This photo has its own changes") when `by_hand`.
2. Open: the look picker (a select of `looksList`), and under it the origin line: "From the template's <shot> shot",
   "Settings' main look", "Settings' condition look" or "Chosen for this photo".
3. "Adjust this photo…" disclosure (closed by default, per window): the layer tabs Global | Subject | Background; group
   **Light**: Exposure, Contrast, Highlights, Shadows; group **Colour**: Temperature, Tint, Saturation; the link
   "Colour ranges, curves, detail ›" (opens Settings › Looks on this look: master plan §6; until NE11 the link is
   hidden); the row Back to look · Copy to selected · Save as look….
4. A slider: drag → `developInteractive` (throttled, newest wins) and, on release, one `developAdjust` with the drag's
   `gesture_id`; arrow keys step by one unit (a key-repeat run is one gesture); a typed value commits on Enter;
   double-click resets the control to "not held". A value held by the photo layer shows its reset mark.
5. Live picture: on `develop_rendered` for the open photo the editor's picture `src` becomes the event's URL; when the
   saved preview for the new state arrives (`develop_changed` → `qk.develop`) the picture returns to the file's URL.
6. Capture One-sourced photos: the section shows and works on the photo's shadow recipe only while the tag shows
   Native; while it shows Capture One the section reads "Adjustments apply to the native rendering" with a button
   "Show Native".
7. Back to look (disabled without own changes), Copy to selected (disabled with no other photo selected; label "Copy to
   N selected"), Save as look… (asks a name; Enter confirms).
8. Guide: the section.

## Criteria
| Row | Boundary | Input | Exact outcome | Trace |
|---|---|---|---|---|
| NE9·C1(a) | `ToolsPanel` (DOM) | the editor opened on a photo with look "Main shot", `by_hand = false` | sections in order Composition, Look; Look is folded; its header reads "Main shot"; no dot; Composition is open and unchanged | 10K §Design 1–2 |
| NE9·C1(b) | same | `by_hand = true` | the dot is present with its label | 10K §Design 2 |
| NE9·C2(a) | `LookSection` open | origin `template_shot` "Front"; `settings_main`; `picked` | "From the template's Front shot"; "Settings' main look"; "Chosen for this photo" | 10K §Design 2 |
| NE9·C2(b) | same | another look chosen in the picker | one `developSetLook([id], lookId)` call; nothing else | MC-ND9 §1 |
| NE9·C3(a) | `AdjustPanel` | the disclosure opened | tabs Global, Subject, Background (Global selected); groups Light (Exposure, Contrast, Highlights, Shadows) and Colour (Temperature, Tint, Saturation) in that order | 10K §Design 2 |
| NE9·C3(b) | same | Subject tab; Contrast set to 15 by typing and Enter | one `developAdjust(id, 'subject', {contrast: 15}, <gesture>)` | 10K §What the photographer gets 2 |
| NE9·C4(a) | `AdjustSlider` with fake timers | a drag from 0 through 5 values to 31, then release | `developInteractive` calls ≤ the number of moves, never two in flight, the last one carries 31; exactly one `developAdjust` with 31; every call of the drag carries one `gesture_id` | 10K §What the photographer gets 2, MC-ND15 §2 |
| NE9·C4(b) | same | two separate drags | two different `gesture_id`s | 05A MC-30 |
| NE9·C4(c) | same | double-click on a held control | `developAdjust` with that control `null` (not held) | MC-ND8 §3 |
| NE9·C5(a) | `ComposeMode` (DOM) + a `develop_rendered` event | an event for the open photo with URL `psm-img://photo/7/abc…` | the editor picture's `src` is that URL | 10K NS7, MC-ND10 §2 |
| NE9·C5(b) | same | an event for another photo; an event that arrives after the editor moved to another photo | the picture is unchanged in both cases | MC-ND15 §2 |
| NE9·C6(a) | `LookSection` | Back to look with no own changes; with own changes, clicked | disabled; one `developBackToLook([id])` | 10K ND13 |
| NE9·C6(b) | same | three photos selected, the open one among them; Copy clicked | label "Copy to 2 selected"; one `developCopyTo(id, [the other two])` | 10K §What the photographer gets 2 |
| NE9·C6(c) | same | Save as look…, name "Oak", Enter; then an empty name | one `developSaveAsLook(id, 'Oak')`; the confirm is disabled for an empty name | 10K §Design 2 |
| NE9·C7(a) | `LookSection` | a Capture One photo with the tag on Capture One | the sliders are not rendered; the text "Adjustments apply to the native rendering" and the button "Show Native", which switches the tag | PC-2, 10K §Design 3 |
| NE9·C8(a) | `useComposeKeys` | focus in a slider's number field; the keys the editor already binds (arrows, R, Escape) | they do not move the framing or close the editor while the field has focus; Escape leaves the field first | 10D §What the photographer sees (the editor's keys), 10K §Design 1 |

## Delegated choices (decide the smallest option; record under Assumptions)
- Slider look and number format (Exposure in EV with two decimals, Temperature in K, the rest as integers).
- Where the "disclosure open" state lives (window memory; not stored).
- Whether the picker lists removed looks (no).

## Manual try-out (owner; about 6 minutes)
1. Open a session, select a photo, press C. In the pill's tag choose **Native**.
2. In the left panel a folded **Look** section sits under Composition. Open it: the look's name and where it came from.
3. Open **Adjust this photo…**, drag Exposure: the picture follows while you drag. Release.
4. Cmd+Z once: the whole drag is undone.
5. Click **Subject**, raise Contrast: only the piece changes. **Background**, lower Saturation: only the background.
6. The section header now shows a dot. Click **Back to look**: the photo returns to its look and the dot goes.
7. Select three photos in the grid, open the editor on one, adjust, click **Copy to 2 selected**: the other two match.
8. Framing, straighten and Split work exactly as before.

## Guide files
`docs/guide/02_architecture.md` (§Native development: the Look section; live picture path).

## Notes
- Labels and order come from the design file; layout (spacing, widths) is the reviewer's reading and the owner's
  try-out (master plan §3 "Layout is not a criterion").
- Until NE12 every photo is Capture One-sourced, so the owner sees the section through the Native tag (C7(a)).

## Orchestrator note (2026-12-20, NE7 projection L3; owner N15)
No vibrance slider (the control stays registered, mapped to neutral). The colour-editor range has four values: hue
(which colour), shift (turn it, −180…180°), saturation, lightness. Subject and Background also offer colour balance
and the colour editor.

## Review log

### 2026-12-21 · implement r1 (opus)
**Built.** `LookSection.tsx` (picker, origin line, disclosure, the Capture One note with Show Native), `AdjustPanel.tsx`
(Global | Subject | Background; Light; Colour; Back to look · Copy to N selected · Save as look… with an inline name
field), `AdjustSlider.tsx` (drag → `developInteractive` through `throttleLatest`, release → one `developAdjust` with the
drag's `gestureId()`; arrows step one unit, a key-repeat run is one gesture saved on key-up; typed value on Enter;
double-click / reset mark → `null`), `useDevelop.ts` (`gestureId`, `throttleLatest`, `useDevelopView`,
`useDevelopControls`, `useNativeShown`), `ToolsPanel` header summary + `useToolsPanelState` `FOLDED_BY_DEFAULT`
(`look`), `editorPicture.ts` live-picture store (`pictureRendered`, `setEditorPhoto`, `useEditorPhoto`), bridge
subscribes `develop_rendered`. Guide `02_architecture.md` §Native development.
**Assumptions.** (1) Exposure shown in EV with two decimals, Temperature in K, the rest (Tint included, in its 1/10
unit) as integers; an unset white balance reads "As shot" with the thumb at 5500 K / 0. (2) The disclosure's open state
is a module variable (window memory, never stored). (3) The picker lists no removed looks (it lists what it is given).
(4) The "Colour ranges, curves, detail ›" link is not rendered until NE11 (task 3). (5) Copy targets = the selection
minus the open photo. (6) Save as look… asks the name in an inline field under the row (Enter or Save confirms, Escape
or Cancel closes). (7) While a change leaves the native preview stale (the window would fall back to Capture One's
picture), the editor stays on Native for that photo and keeps drawing the last native file (`useNativeShown`,
`useEditorPhoto`), so the section does not flip to the Capture One note mid-edit. (8) The live picture returns to the
file when the develop view reports a current preview whose `render12` equals the live image's. (9) NE8 note 1 (origin
derived on read) accepted as is: the line shows what `develop_get` says.
**Deviation / plan defect.** Task 2 names `looksList` for the picker; it is NE10's command (master plan §4.8) and does
not exist yet (NE9 does not depend on NE10). The picker takes a `looks` prop and always includes the photo's own look;
ComposeMode passes `[]`, so until `looks_list` exists the picker shows only the current look. NE9·C2(b) is proven at
the `LookSection` boundary with a two-look list. Wiring `looksList` into ComposeMode's `looks` belongs to NE10 or NE11.
**Not done (no data for it).** NE8 note 7 (Subject/Background not applied on an untrusted mask, R55): `DevelopView`
carries no mask-trust field, so the section cannot say so yet.

