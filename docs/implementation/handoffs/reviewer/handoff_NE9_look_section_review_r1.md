---
plan: NE9_look_section
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# NE9_look_section — review r1

**Gate:** passed. The Tracker read IMPLEMENTED, and checkpoint `868fc5ba` is in `git log`.
**Perimeter:** `git show --stat 868fc5ba` lists exactly the files the handoff declares (12 app files,
`docs/guide/02_architecture.md`, the plan). No Rust file and no `services/*.ts` export changed.
**Checks:** this is a screen phase, so the implementer's closing-gate stamp stands (`npm run build`, `typecheck`, and
`npm test` at 357 files / 2484 tests). No code changed after the checkpoint. I re-ran
`npx vitest run src/features/compose src/lib/query` (38 files / 259 tests, green) and `npm run typecheck` (exit 0).

## Verified correct
- **C1(a)/(b):**
  - `FOLDED_BY_DEFAULT {look}` in `useToolsPanelState` folds the section, and an explicit `tools.sections` value
    still wins.
  - The header shows the look name and the dot, labelled "This photo has its own changes" as in the design.
  - The test checks the order, both fold states, the Composition body and the exact header text.
- **C2(a):** the `lookOrigin` strings match the design. The three origins are asserted exactly.
- **C2(b):** the picker calls only `developSetLook([id], lookId)` and skips the current look. The test asserts one call
  and no other action.
- **C3(a):**
  - Tabs and groups appear in the design's order.
  - Registry controls the design does not show (`brightness` in the fixture) stay out.
  - Labels match `10K_editor.dc.html`.
- **C3(b):** typing a value and pressing Enter makes exactly one `developAdjust(1,'subject',{contrast:15},id)`.
  `skipBlur` stops the blur that follows from saving a second time, so "exactly one" catches a double save.
- **C4(a)/(b):**
  - `throttleLatest` keeps at most one call in flight, and a newer waiting value replaces an older one.
  - Releasing the pointer anywhere in the window (`pointerup`) ends the gesture and saves once with the drag's id.
  - The test counts calls in flight against a 40 ms fake answer. It would fail on two calls in flight, a lost final
    value or two saves.
  - Two drags give two different ids.
- **C4(c):** double-click sends `{control: null}` on the slider's own layer.
- **C5(a)/(b):**
  - `pictureRendered` keeps an image only for the photo open in the editor.
  - `setEditorPhoto` drops a live image of another photo.
  - The test drives the real bridge subscription and covers both cases: another photo, and a late image after the
    editor moved on.
- **C6(a)–(c):**
  - The disabled states and the three calls match the rows.
  - Copy targets are the selection minus the open photo. The test selects real tiles in the workspace.
  - An empty name cannot be confirmed.
- **C7(a):** the section works only when `nativeShown || source === 'native'`. Otherwise it shows the note and
  **Show Native**, which uses the tag's own switch. The test switches the real tag and then finds 7 sliders.
- **C8(a):** keys are kept inside the field in two ways: the field stops their propagation, and `useComposeKeys`'
  `isTyping` guard also skips them. The test asserts that the framing transform and the editor stay unchanged, and
  that Escape leaves the field first.
- **Unit tests:** only `gestureId` and `throttleLatest` have them, and both are in the plan's Core mechanisms list.
  No orphan tests.
- **Assumptions 1–10:** none contradicts book 10K §Design 1–3, MC-ND9 or MC-ND15. The plan's deviation (no
  `looks_list` yet) is a real sequencing gap, handled at the smallest scope.
- **H1–H8:**
  - The diff is frontend only: no RAW write, no UI automation and no engine names outside `apple-engine`.
  - Commands are unchanged.
  - Fixtures are synthetic, with no secrets and no personal paths.
- **Guide:** `02_architecture.md` §Native development covers the section and the live-picture path.

## Findings
None blocking (B1–B4).

## Notes written to backlog
1. **Picker list (carry → NE10/NE11).** The picker lists only the photo's own look because `ComposeMode` passes
   `looks={[]}`. Wire `reads.looks()` into it.
2. **Live picture can stick (carry → the SC phase that puts clean-up into the saved preview).** The live image is
   dropped only when the develop view's `render12` equals the live one. `interactive_spec` hashes with clean-up off,
   so once saved previews include clean-up, the two keys never match. The editor would then keep the interactive JPEG
   until it changes photo.
3. **Failed save.** A failed `developAdjust` after a drag resets the slider, but the live picture keeps showing the
   unsaved value.
4. **Tint display.** Tint is shown as an integer in its stored 1/10 unit, so "50" means 5.0. The owner judges this in
   the try-out.
5. **Untrusted mask (carry → the mask-trust phase).** NE8 note 7 (R55) is still unaddressed: `DevelopView` has no
   field for it, so the section cannot say so.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 | NE10 or NE11 (whichever lands `looks_list` in the window first) |
| 2 | the first SC phase that renders saved previews with clean-up on |
| 3, 4 | backlog (owner's try-out decides 4) |
| 5 | the SC / mask-trust phase (R55) |

## Lessons for the plans
- A plan task that names another phase's command (task 2: `looksList`, owned by NE10) without that phase in
  `depends_on` leaves the implementer to stub it. The planner should check each named command against the registry
  phase column.

## Write perimeter and probes
- **Written:** this handoff, `plans/NE9_look_section.md` (Tracker line and Review log entry),
  `docs/implementation/backlog.md` (one NE9 entry), `narratives/NE9_look_section.md`.
- **Probes:** none. No production or test file was touched, and nothing was committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
