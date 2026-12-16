# UCf_measuring_opens_and_drawings — reviewer notes (r1, 2026-12-16, opus)

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

- **N1 — a new run can briefly show the previous run's drawing.** `reads.measuringDrawings` and `useMeasuringDrawings`
  now use `placeholderData: keepPreviousData` for every key change, including a new `run_id`. When the drawing frame
  stays mounted from one run to the next, the old item's drawing stays shown until the new read lands (before UCf the
  frame emptied). Narrow `keepPreviousData` to a change of `drawings_rev` / `rule_id` within the same run if the owner
  sees it (try-out step 5). → next measuring screen phase (UCg or later).
- **N2 — the phone image route now does the whole drawings read per image.** `view_drawing` calls
  `measuring_drawings`, which runs `IllustratorApi::list` and a `points_get` (a render to a content-addressed file) for
  every illustrated view, once per image request. Correct, but slower as views grow; a cache keyed by the run's
  `drawings_rev` would remove it. Also: a `list` error fails the whole read (no example fallback), unlike a
  `points_get` error. → backlog, measuring performance.
- **N3 — Assumption 1 changes the old fallback.** When `needs_properties` cannot read the item (no item, store error) it
  now opens Properties; the old closure opened Dimensions in that case. Reasonable (Properties is where the person can
  fix the item) and told to the owner in the narrative. → none.
- **N4 — any guide or example change bumps the open run.** `GuideExampleChanged` / `GuideSaved` of another item type
  also bump `drawings_rev` (as DR says): one extra drawings read, harmless. → none.
- **N5 — plan lesson: run-id literals.** The plan listed `mt1_c5a/b/f`, `mt1_c19d` but not `mt1_c6f` (`open(..) == 2`).
  A plan that changes an id seed should grep the suite for literal ids. → coordinator, planning lessons.
- **N6 — full-suite flakes seen at the closing gate.** `manager::mg7_row::mg7_c6a` (known, MG7 N4),
  `p29_master_and_output_render::c8b_…` (`NotFound("job-2")`) and `p50_camera_settings_and_support::c6b_…` (count 1 vs
  2) failed under the parallel workspace run and passed alone. → backlog, test stability.
