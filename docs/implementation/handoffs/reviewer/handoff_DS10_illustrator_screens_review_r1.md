---
plan: DS10_illustrator_screens
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: claude-opus (pipeline-reviewer)
---
# Review: DS10_illustrator_screens, round 1

**Gate.** Tracker read `IMPLEMENTED`; DS2, DS8 and DS9 read `APPROVED`; checkpoint `19b8385e` exists. Passed. Only the implement handoff
and this review's prompt were committed after it.

## ⚠ OWNER DECISIONS REQUIRED (0)
none

## Verified correct
- **Perimeter.** `git show --stat` gives 21 paths, the number the handoff declares (it refers to the commit instead of listing them).
  The paths outside the plan's list are named under its Deviations. No Rust and no bindings changed.
- **Checks** (reviewer run, no code changed). The plan has no Review mode, so the prompt's default applies:

| Command | Result |
|---|---|
| `npm run typecheck` | ok |
| `npx vitest run` on settings, workspace, form, settings-kit, labels, conversations | 198 files, 1 310 tests passed |
| `npx vitest run src/lib src/services src/features/shell src/features/publish` | 154 tests passed |
| `cargo clippy --workspace --all-targets -- -D warnings`; `cargo fmt --all -- --check` | ok |

  The Rust tests and the full UI suite were not run again. The implementer's stamp stands; it was taken in two parts, as declared.

- **Rows** (production code and test read for each):

| Row | Judgment |
|---|---|
| C1 | One test per state, on the card and the large view, with and without a delivered drawing. Exact sentence; no Draw, Redraw, Approve or Tap the piece. |
| C2 | Goes from the strip through the address to the real Settings page: view, item type and set are asserted. The Original case is separate. |
| C3 | "1 to check" with three cards; the waiting one shows its sentence. The review form lists and counts only the needs-check one. |
| C4 | A stored `export` in the fixture; the save's payload is exactly `{ auto: false }`. |
| C5 | Two presses, one call; disabled with "2 of 4"; then "3 redone, 1 need attention". The one-call assertion is the row's own outcome. |
| C6 | Titles and needs per row in order; the second row opens session 52. |
| C7 | The delivered image is fitted, not cropped, and on the checkerboard. jsdom does no layout, so this proves the style rules, not pixels. |

- **Assumptions, checked against the Rust code.**
  - Use another shot is refused without a size (`sized_or_refused`), but not on "Waiting for shot" or "Too many lines", which
    `session_sizes` does not return. Back to shot N is accepted on a waiting view.
  - A set's own ids start at `GUIDE_SET_ID_BASE` (2^40), so finding the set by the view's id is sound.
  - `redone + attention` of `total` is the definition in `redo.rs`; "Looking…" covers the moment when `total` is still 0.
  - None contradicts the intention. They are in the narrative in plain words.
- **H1–H8.** Hold: a screen change only. No photo, file, database or shop path is touched; Redo says that nothing is sent.
- **Guide.** `01_product.md`, `02_architecture.md` and `04_change_impact.md` match the code.

**Not verified:** the app was not started, by the implementer or by me. The look of the link and the list is the owner's try-out.

## Findings
None blocking (B1–B4).

## Notes written to backlog
1. When only the set in use makes an Original's view impossible to size, the link opens the Original, where nothing asks to be confirmed
   (found by the implementer; allowed by the plan). The card could name the set meanwhile.
2. The link reads the guide, and for a set's own view each set, before Settings opens. The card shows nothing meanwhile, and Settings
   still opens if the owner has moved to another page.

## Write perimeter
This file; the plan's Tracker line and Review log; `docs/implementation/backlog.md`; `docs/implementation/narratives/DS10_illustrator_screens.md`.
No mutation probes, no archgraph delta, no commit.
