---
plan: NE11_looks_settings
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# Review: NE11_looks_settings, round 1

## Gate
The tracker read IMPLEMENTED, and checkpoint `1debd4bb` exists in `git log`. Its 25 paths equal the declared files:
- the plan's Files list;
- four declared deviations: `AdjustSlider.tsx`, `SettingsNav.tsx`, `t1_settings_drawer.test.tsx` and `va1_shell.test.tsx`;
- the plan file itself.

No path is extra or missing.

## Checks (Review mode: screen phase, no Rust changed; master plan §3 Closing gate)
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ok (only the usual chunk-size warning) |
| `npm run typecheck` | clean |
| `npx vitest run src/features/settings src/features/compose src/components/settings-kit` | 112 files, 744 tests passed |

The implementer's full `npm test` stamp (2501 passed, plus `va1` re-run green) stands. No cargo was run, because no Rust file changed.

## Verified correct
| Row | Production | Test observes / would fail if wrong |
|---|---|---|
| C1(a) | `categories.tsx` puts `looks` after `shooting-templates`; `SettingsPage` mounts `LooksPage` and hides the legacy slot | It checks the nav index equals Shooting templates' index + 1, and the heading "Looks". |
| C1(b) | `whereUsedLine` and `inUse` come from `where_used`; Remove is disabled and `aria-describedby` points to "Still used" | It checks the exact line "Chair · Front · 3 photos", the disabled button with its description, and `lookRemove(9)` called once. |
| C1(c) | The NameField's Enter calls `lookCreate(name, null)`; Duplicate calls `lookDuplicate(id)` | It checks the exact arguments, each called once. |
| C2(a) | `LOOK_GROUPS` (Light/Colour/Detail/Lens) and the `data-control` attribute on every slider, compound control and curve channel | The test iterates the registry answer of `developControls` per tab and expects exactly one element for each id. A missing or doubled control fails it. The group order and slider labels are asserted exactly. |
| C2(b) | `AdjustSlider`'s new `onSave` routes the release to `lookSave(look, layer, {id: value})` | It checks that nothing is saved before release, then one call `(5, 'subject', {saturation: -20})`. |
| C2(c) | `addPoint` refuses a sixth point; `movePoint` clamps to the neighbour's x − 1; `finish` saves once per gesture | The test asserts five points, no sixth save, and the dragged point at x 499 beside 500. |
| Core `movePoint` | the real function | Neighbour stops, ends at 0 and 1000, y clamped, at most 5 points. |
| C3(a) | `LookPreview` takes `src` from `lookGet().reference.before/after.url` | It checks both exact URLs. |
| C3(b) | `ReferencePicker` lists the active session's photos and calls `lookSetReference` | It checks `(5, 102)`, called once. |
| C4(a) | `MatchDialog`: picker, `lookMatch`, `lookAnswered`, close | It checks the exact path argument and the "Matched…" line with Remove match in the editor. |
| C4(b) | The `not_same_photo` code is mapped to the sentence; the dialog stays open | It checks the alert text, the open dialog, and that no other look call was made. |
| C4(c) | `MatchedState` | It checks the earlier-version line, and that Fit again opens the dialog. |
| C5(a) | `LooksPage.setDefault` | It checks `saveSettings({development: {main_look: 9}})`, called once. |
| C6(a) | `BaselineCard` | It checks the sentence for no baseline, then the camera name and "Revision 1 · ΔE mean 1.4 · max 3.2". |
| C7(a) | The `TemplatesSection` Look selects use `setShotLook`, `setRuleShotLook` (with `inherit`) and `setAddedShotLook` (all NE10 commands) | It checks `(1, B)`, then `(41, 2, true, null)` (look absent), then `(41, 2, false, B)`. |
| C8(a) | `AdjustPanel.onMore` calls `openLookInSettings`, and `LooksPage` reads `takeRequestedLook` | It checks that `goTo('#/settings')` was called, then that the Settings page shows "Look Spare" selected. |

Also verified:
- **Subject and Background controls.** The set disabled on Subject / Background (vibrance, sharpening ×3, noise ×3, moiré) equals the registry's `tonal: false` controls in `crates/core/src/mechanisms/develop.rs`. The service's `tonal_only` refusal and the screen therefore agree.
- **Colour balance conversion.** `hueAmountOf` is the exact inverse of `shiftOf`: x = 1.5·a·cos h, y = 1.5·a·sin h.
- **Photo editor unchanged.** `AdjustSlider`'s new props default to the old behaviour (`live` true, `onSave` absent → `developAdjust`). The NE9 tests are green.
- **Hard constraints H1–H8.**
  - The diff touches only `apps/desktop/src` and `docs`.
  - No core module and no core table changed (H7, H8). The H7 grep for `objc2_core_image|objc2_vision|CIRAW|VNGenerate` finds nothing.
  - The UI holds only presentation logic: the hue/amount conversion and the "Unchanged" display. The service still refuses in-use removals and non-tonal controls on the masked layers.
  - There is no "retouch" wording, and no personal path is committed.
- **Guide.** `docs/guide/02_architecture.md` now has the NE11 paragraph.
- **Assumptions.** None of them contradicts the intention.
  - Colour ranges have no width: the registry (N15) has none.
  - The option order in a set's shot select ("Unchanged" first) is consistent with ND15. Task 7's "first option Settings' main look" holds for shots and added shots.
  - "No look" in the default selects is a setting value, not a template-shot option. NE6 note 4 is respected: a shot offers only "Settings' main look", never both.

## Findings
None blocking (B1–B4).

## Notes written to backlog
These notes are under `docs/implementation/backlog.md` › NE11 reviewer r1.

1. **The photo editor's look picker still lists only the photo's own look.** `ComposeMode.tsx:312` still passes `looks={[]}`. This was carried from NE9 and NE10, but NE11's plan did not list that file. Destination: NE15 or the next corrections pass.
2. **The reference picture can say "Developing the reference photo…" forever** when `lookGet` fails (NE10 note 2). Destination: NE15.
3. **Colour balance loses a hue chosen while the amount is 0.** The hue slider snaps back to 0. Destination: NE15, with the owner's try-out to judge.
4. **Two NE10 notes are still open.**
   - Note 1: the Settings look check is in the command, not the service. Destination: the phone/settings phase.
   - Note 3: render queueing on `looks_changed` for every kept `qk.look`. NE11 keeps each opened look's query, so the effect grows. Destination: NE14/NE18.
5. **"Unchanged" and an explicit equal look are not distinguished** on a set's type shot (implementer assumption, recorded).

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1 look picker `looks={[]}` | NE15 / next corrections |
| 2 stuck "Developing…" | NE15 |
| 3 hue lost at amount 0 | NE15 (owner try-out) |
| 4a settings look check in the service | phone/settings phase |
| 4b `look_get` render queueing | NE14 / NE18 |
| 5 Unchanged vs explicit equal look | recorded only |

## Lessons for the plans
- A backlog item carried "to NE<n>" must also appear in that plan's Files and Tasks. NE9 note 1 was carried to NE11 twice, but `ComposeMode.tsx` was never in NE11's perimeter, so it could not be done.

## Probe declaration
No production file was edited, not even temporarily. Files written by this review:
- `docs/implementation/backlog.md` (appended)
- `docs/implementation/plans/NE11_looks_settings.md` (Tracker line and Review log)
- this handoff
- `docs/implementation/narratives/NE11_looks_settings.md`

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
