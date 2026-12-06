# Backlog: CR25_split_frame_and_rule_units (reviewer notes; none of them blocks)

- **CR25 reviewer r1 N1 (note, route: verification; destination: any phase touching `src/features/workspace` tests):
  the `p33_split_grid.test.tsx` C4(d) flake recurred.** The review's single run of the Review-mode vitest set (134 files,
  1,029 tests, clean `90eea7f0`) failed only C4(d) (`waitFor` at :127 timed out, stage bar not on "Main 4–5 of 6");
  the file alone passed 7/7 and `src/features/workspace` passed 138/138 twice. CR25 changed no file that test reads.
  Why it matters: a runner stamp or a review can go red at random (B4); the fix proposed since P35 (wait for the default
  active photo after `openWorkspace`) is still open.
- **CR25 reviewer r1 N2 (note, route: production; destination: next composition phase): the phone's save fits twice.**
  `set_at_revision_made_on` fits `values` for the "same values save nothing" compare, then passes the fitted values and
  the same `made_on` to `set_made_on`, whose `set_unrecorded` fits again. Harmless today: `refit_rect` leaves a rect that
  validates bit-identical, so no second `composition.refit` line and no change. Why it matters: if `refit_rect` ever
  returned a rect still invalid on the stored frame, one phone save would log two refit lines and refit from the wrong
  `from` frame. Fix: pass `None` as `made_on` to the inner `set_made_on` after the first fit, or fit only in
  `set_unrecorded` and compare there.
- **CR25 reviewer r1 N3 (process, route: plan; destination: orchestrator, `tools/pipeline` implement prompt template):
  the tracker actor says `codex` though Claude Opus 5.5 ran the implementer session** (`PSM_IMPLEMENTER=claude`, as the
  plan states). The implementer disclosed it. Why it matters: the tracker is the provenance record; the template should
  write the actor the runner actually launched.
