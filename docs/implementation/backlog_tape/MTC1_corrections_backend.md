# MTC1_corrections_backend — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · The guide states the old count order.** `docs/guide/02_architecture.md` (Measuring tape, after the MT3
  paragraph) says the count comes "from the stored list length when it has entries, then the answer held for that
  step". The code and book 10I §Corrections 4 put the answer first. The MT3 "Phone API" paragraph also still mentions
  "illustration line and drawing reads". Why it matters: the next agent reads the guide before the code (flow §7A).
  Destination: the MTC1 fix round (the guide file is in U1's perimeter), else MTC2.
- **N2 · C1(a) is tested one layer below the Mac command.** `mtc1_c1a_…` calls `AppHandles::measuring_drawings`; the
  `measuring_drawings_get` command's run-id check and its serde transcode into `MeasuringDrawingsDto` are verified by
  reading only (`SetupEnd {x, y, words?}` → `MeasuringPointDto`, `PathBuf` → string: compatible). Why it matters: MTC2
  is the first caller; a DTO drift would fail only at run time. Destination: MTC2 (a `mt_tests` call of the command
  while it wires the Mac screen).
- **N3 · One bad example file empties every view's drawing.** `AppHandles::measuring_drawings`
  (`crates/integrations/src/lib.rs`) returns an error for the whole read when a ready example's PNG is missing on disk
  or not a PNG, so the other views lose their drawings too; it also reads each whole file for 24 header bytes. Why it
  matters: a deleted or damaged guide file blanks the measuring drawing for every step, not just its view. Destination:
  MTC2 or a later tidy-up: degrade that view to `drawing = null` and log it.
- **N4 · `measured` is false for unavailable steps.** `has_value` returns false for an unavailable step, which
  `empty_count` excludes. A screen that marks every `measured = false` row would mark a dimmed (unavailable) row as
  "not measured" while the "n of m" total ignores it. Destination: MTC2/MTC3 (mark only available rows), or the
  field's rule if the owner prefers.
- **Settled by B1-1's fix:** MT2's note (1) "the count question prefills 0 for an empty list" comes from the same
  `Some(0)` count while asking; with the count unknown, `CountQuestion` / `PhoneCard` fall back to no prefill.
