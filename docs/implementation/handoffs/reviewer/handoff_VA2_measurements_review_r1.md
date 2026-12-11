---
plan: VA2_measurements
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-09
actor: opus
---
# VA2 — Measurements — review r1

**Verdict: APPROVED_WITH_NOTES.** The perimeter matches the declared files. The plan's review-mode checks are green. All
27 rows have a boundary test that would fail on a wrong outcome. The retired tests are exactly the declared ones. No
assumption contradicts the book. H1–H8 hold. Seven notes are in `backlog_settings/VA2_measurements.md` (the plan's and
master plan §3's reviewer-notes file; the prompt's generic `backlog.md` is superseded by the track's rule).

## ⚠ OWNER DECISIONS REQUIRED (0)
None. One owner-facing choice (a set's own measurement drawn by the set's lines goes without a question) is in the
narrative's "Choices made for you" with the phrase to change it.

## Gate
Tracker line read `IMPLEMENTED`; checkpoints `0d86bd45` (U1), `1c0cdf94` (U2), `517797cf` (U3) and the close commit
`fd1609f4` exist in `git log` over `85884e06`. Intention RATIFIED. Gate passed.

## Verified correct
- **Perimeter.** `git diff --name-status 0d86bd45^ fd1609f4`: 27 paths, equal to the handoff's Files changed list
  (new: `dimensions/{MeasurementsPage.tsx, useDimensionsNav.ts, guideUndo.ts}`, the two `va2_*` test files, the
  implementer handoff; edited: `SettingsPage.tsx`, `categories.tsx`, `LegacyPages.tsx`, `DimensionsSection.tsx`, kit
  `ItemList.tsx`, `kit.css`, `useUndoStack.ts`, `Switch.tsx`, 9 test files, `docs/guide/02_architecture.md`,
  `04_change_impact.md`, the plan; deleted `cr34_guide_fields.test.tsx`). No Rust file. The kit files and the
  `va1_shell` / `ic2_c10b` edits are declared deviations under master plan §3's Perimeter rule.
- **Checks, once, as Review mode says** (tree `fd1609f4`, clean): `cd apps/desktop && npx vitest run
  src/features/settings src/components/settings-kit src/lib/query` → 62 files / 410 tests, all passed; `npm run
  typecheck` → clean. The implementer's closing gate (`npm run build`, `npm run typecheck`, `npm test` 282 files / 2034
  tests) stands: `fd1609f4` adds only docs over `517797cf`.
- **Rows (27/27).** Read production then test for each:
  - C1(a)–(c): `useDimensionsNav` builds SH.6's Level 2 (scope = template types, `link` with the guide's count, `group`
    Views, `rich` rows with `shotLabel`, `add`); `SettingsPage` renders `MeasurementsPage` in the slot; with no
    template the page shows the refusal and `onOpenTemplates` → `open('shooting-templates')`. Tests assert the
    combobox value, `Measurements 3`, both rich rows' name + sub, `+ New view`, the slot heading; `dimensionGuideGet`
    with `'Chests'` and Chests' rows replacing Tables'; `aria-current="page"` on Shooting templates.
  - C2(a)/(b): `fieldLine` + `KIND_WORDS`; exact ordered row texts including the `field_missing` text. C2(b) mounts the
    real `AssistantProvider` + `Assistant`, so a registration would render the `Assistant` button: discriminating.
  - C3(a)/(b), C4(a)/(b): menu items exactly `['Depth', 'Floor clearance']`, add called once with `('Tables','depth')`,
    the new row `aria-current` and its Name placeholder; the empty caption with no `menuitem`; the form's controls,
    `fieldChoices` exactly `['Height','Depth','Floor clearance']`; ↑/↓ disabled exactly at the ends.
  - C5–C9: `perform` → `save.track(attempt(), attempt)`; `TextField` (Enter, blur, 600 ms, unchanged → nothing, empty →
    `null`); exact `mock.calls` arrays (so "once" and the arguments are both asserted); C6(a) holds the reorder answer
    to prove the order shows before the Mac answers; C7(b) and C9(b) push a reorder first so `UndoButton` disabled is
    discriminating; C8(a)–(e) assert the inverse arguments of UD.4 (C8(e) also the add → update → reorder order via
    `invocationCallOrder`, with the new id 12); C9(a) asserts `Not saved`, the field still `Top`, and the retried call.
  - C10(a)–(c), C11(a), C12(a): `QuietSelect` `Set` only when `sets.length > 0` (asserted both ways); marks and ghosts
    from `marks` / `left_out`; in a set Name/Hint/Required `disabled` with `ORIGINAL_ONLY`, Field enabled only for
    `added`, no ↑/↓; `…SetDimensionField(7, OWN+1, 'depth')`; leave out → ⌘Z → `…SetRestore(7,'dimension',1)` → Restore
    `…SetRestore(7,'dimension',2)`; the views editor without `Add dimension` / `guide-dimension-*`; no
    `[data-section="dimensions"]` before or after opening Dimensions.
- **Review-mode reading checks.**
  - Every write on `MeasurementsPage` goes through `perform` (→ `save.track`) and pushes `inverseOf` / `inverseOfSet`,
    except: the dialog-confirmed removal (`change: 'clear'`), a change of type or set (effect on `[itemType, setId]` →
    `clear()`, and `scope` drops late answers), and — one more than the plan lists — a set's own measurement drawn by
    the set's lines (`'clear'`; note 1).
  - Reads: `useWindowQuery({...reads.*})` and `freshRead(reads.dimensionUsage(id))`; writes to the kept guide through
    `writeAnswer(qk.dimensionGuide(…))` / `qk.dimensionSet(…)`. `cr30_read_guard` green in `src/lib/query`.
  - Retired tests: before/after test-name diff shows only `id3_c1a`–`id3_c3b` (9), `cr34_c12a`–`c` (file deleted),
    `ic2_c11a`, `ic2_c11b` gone; `ic2_c10c` / `ic2_c11c` lost their measurement parts only. Each mapped to a covering
    row in the implementer handoff's table.
  - LY: `.sk-page { flex: 1; min-width: 0 }`, `.sk-page-body { min-width: 0; overflow-y: auto }`, `.sk-page-column {
    max-width: 560px; min-width: 0 }`; `.sk-item-move` 22 px; nothing fixed wider; no `overflow-x: scroll`.
  - KT.1: no `<button` or `role="switch"` in `features/settings/dimensions/`; ↑/↓ and the switch `title` were added to
    the kit (`ItemList`, `Switch`).
- **UD.3/UD.4.** `inverseOf` addresses measurements by `attribute_key`, resolved to ids from the page's current guide
  when the undo runs; the removal inverse resolves the new id and the order from each answered guide. UD.2 kit fix:
  `useUndoStack` skips ⌘Z while `[role="dialog"]` / `[role="alertdialog"]` is open.
- **Upstream claim confirmed.** `crates/core/src/services/dimension_guide.rs` `set_leave_out` (~283) deletes a
  set-added dimension and its lines (incl. sums); `set_restore` (~332) only drops change rows. UD.4's listed inverse
  would show "Undone" with nothing back; the built `set_own_removed` → `…SetDimensionAdd` is right.
- **Assumptions (12).** None contradicts 08E VA-D3/VA-D5/VA-D6/MC-VA6, SH, UD or the plan. All are in the narrative in
  plain words. Assumption 8 keeps IC2's "no confirmation in a set" for a set's own measurement with lines; surfaced as
  an owner choice, not a contradiction.
- **H1–H8.** Hold: frontend only, existing guide commands; no external platform write (H1), no file or RAW work (H2),
  no pixels (H3), no app automation (H5), works without Shopify (H6; see note 4 for the empty menu), no platform
  concept in core (H7), no Tauri in logic (H8). No secrets, no live service.
- **Guide (flow §7A).** `02_architecture.md` (Dimensions category: `useDimensionsNav`, `MeasurementsPage`, `guideUndo`,
  `OldViewsPage`) and `04_change_impact.md` (guide command ↔ undo inverse) updated in the same change.

## Findings
None blocking (B1–B4: none). Over-engineering test applied to the two `va2_*` files: assertions are on rendered text,
roles and the mocked commands' arguments at the service boundary; nothing a behaviour-preserving refactor would break.

## Notes written to backlog
In `docs/implementation/backlog_settings/VA2_measurements.md` (7):
1. UD.4's set row is wrong for a set-added measurement (built inverse right); fold UD.4 and the Review-mode sentence;
   candidate row `VA2·C10(e)` → orchestrator.
2. A set's own measurement drawn by the set's lines goes, with its lines, without a question → owner (narrative).
3. A change queued behind a pending save is dropped when the type or set changes, and the header still says "Saved"
   → VA3b (same `perform` shape there).
4. "+ Add from the shop" opens blank when the shop has no eligible field → VA3b (§4.9 text).
5. Three candidate tests (`va2_c5d…`, `va2_c10d…`, `va2_task6…`) to fold as rows or refuse → orchestrator.
6. `va1_shell` and `ic2_c10b` edited outside the declared list (disclosed, Perimeter rule) → VA3b plan lists them.
7. Old CSS (`.guide-row-label`, `.guide-row-hint`, `.guide-no-template`) unused → VA3b.

## Carry-forward dispositions
| Note | Destination |
|---|---|
| 1, 5 | orchestrator (master plan §5 UD.4 fold; candidate rows) |
| 2 | owner, via the narrative's "Choices made for you" |
| 3, 4, 6, 7 | `VA3b_views_by_hand` plan |

## Lessons for the plans
- A contract table of inverses should be checked against the store's real semantics per entity class before it is
  ratified: UD.4 already knew that "in a set `…SetLeaveOut` of an added line deletes it", but not the same for an added
  measurement.
- A plan that removes a legacy section should list every suite that counts or switches to that section (`va1_shell`)
  among its re-derivations.

## Probe declaration and write perimeter
No production or test file touched; no probe applied (flow §4: no mutation regime). No database, archgraph or other
tool state. Files written by this session:
- `docs/implementation/plans/VA2_measurements.md` (Tracker line; Review log entry appended)
- `docs/implementation/narratives/VA2_measurements.md` (planning draft replaced)
- `docs/implementation/backlog_settings/VA2_measurements.md` (new)
- `docs/implementation/handoffs/reviewer/handoff_VA2_measurements_review_r1.md` (this file)
