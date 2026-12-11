---
plan: CR43_place_points_parts
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-11
actor: opus
---
# CR43_place_points_parts — review r1

## Verified correct
- **Gate.** Plan Tracker line `IMPLEMENTED`; checkpoints `5b3bd6ab` (U1) and `7d1d07c8` (U2) are in `git log`.
- **Perimeter.** `git diff --stat 5b3bd6ab^ 7d1d07c8` = 14 paths, equal to the handoff's declared code, test and guide
  files (plan + handoff landed separately in `31cb6ea6`). No extra or missing path.
- **Checks (plan Review mode, run once).**
  - `cargo test -p psm-research --test engine -- cr43_ cr38_set_view_examples:: cr40_cut_at_crossings::` → 32 passed.
  - `cd apps/desktop && npx vitest run src/features/workspace` → 40 files, 269 tests passed.
  - Implementer's full-suite stamp stands (only the documented Vision and `cr18` process-isolation failures; clippy,
    fmt, typecheck, build green).
- **Rows (production read, then its test).**
  - C1(a)–(d) (PX2): `illustration_points_get`'s `PartsPlacement::Unplaced(_)` branch lists
    `human[place::part_key(line, i)]` clamped 0..1 with origin `human`, else no ends; `Placed(segments)` unchanged.
    Tests assert the exact `(part, name, a, b, origin)` tuples, state and reason; C1(c) checks the `"<ext>:1"` key is
    gone; C1(d) the line completing to `to_check`. Each fails on the old code (the stored part would be listed empty).
  - C2(a)–(c) (PX4): `place::line_name` is the moved body; `ResearchService::field_labels` replaces three inline
    copies; `lines_on_example` and `try_on` name with it (try_on keeps the empty-name fallback). C2(a) pins the
    crossing names to `"Leg gap"` / `"Width"` (breaking `cr40_c7b`'s circularity), C2(b) `"Width"`, `"Extensions"`,
    `"Width + Extensions"` with no `measurements.`, C2(c) `published_labels` names. Each fails on field-key names.
  - C3(a)–(d) (PX1): `shownRect` is the contract formula; `toNormalised` keeps its results (same offsets, same zero
    guard; `id3_c24a` not edited). One `.place-frame` holds img, `svg.place-lines` and the handles; measured in a
    layout effect and on each `ResizeObserver` callback, disconnected on unmount; `.place-surface` fills the stage, no
    aspect-ratio sizing. Tests compute `drawnAt` from the frame's inline px and the handle's %, for a tall surface, a
    wide off-corner surface, a wide drawing and a resize; all would fail with the old surface-relative drawing.
  - C4(a)–(h) (PX3): nothing stored → `onDone()` with no read; stored → `fetchQuery({...reads.points(id), staleTime:
    0})`; no missing → close; first time missing → `told`, pick `missing[0]`, drop only the stored drafts, §6 v28
    text in `role="status"`, enabled again; once told → store and close. Read/store errors keep it open with `told`
    unchanged. Dropping `invalidateQueries(refetchType 'none')` loses nothing: the view re-reads at every open
    (`refetchOnMount: 'always'`). Tests assert set/get calls, open/closed, the exact texts, the list and the pressed
    line, and the kept half-placed handle's drawn position.
- **Plan's reading checks.** `place_parts`, `settled_placements`, `illustration_points_set` / `_reset`,
  `replace_points` not in the diff; `Placed` listed as before; no `ExampleLine` / `TryLine` name from an empty labels
  map; Done with nothing stored closes without a read; declared re-derivations are `cr38_c3b` (`W` → `"Width"`),
  `id3_c23b` (later read carries the stored ends) and `ready_table_example` → `pub(crate)` (plus `LEG`, see notes).
- **Assumptions** (first missing in the service's order; half-placed draft kept, stored drafts dropped; second Done
  closes regardless) agree with PX3 and book `08D` §26 rule 3. None contradicts the intention.
- **H1–H8.** No external write (H1), no RAW touch (H2), no pixel processing (CSS layout only, H3), no Tauri dependency
  or UI-held business rule added (H8); H4–H7 untouched. No live service, no secret in the suite.
- **Guide (§7A).** `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md` updated as the plan lists.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR43_place_points_parts.md` (the plan's named place):
1. The card reason `Show where "<name>" goes` (`place.rs` ~1421) still names with an empty labels map, so a field key
   can show on the card; kept by PX5, but now contradicts the new guide rule.
2. After Done stays open, `clicked` is forced to `'a'`, so with a kept half-placed draft the next click moves the start
   instead of placing the end (literal to PX3 (b); one-line change if wanted).
3. `cr40_cut_at_crossings.rs` also made `LEG` `pub(crate)` (undeclared, harmless).
4. Planning lesson: the closing gate's bare `npm test` should read `cd apps/desktop && npm test`.

## Write perimeter
- `docs/implementation/plans/CR43_place_points_parts.md` (Tracker line → APPROVED; Review r1 entry appended)
- `docs/implementation/narratives/CR43_place_points_parts.md` (rewritten from the planning draft)
- `docs/implementation/backlog_corrections/CR43_place_points_parts.md` (new)
- this handoff
No production or test file touched; no commit made.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
