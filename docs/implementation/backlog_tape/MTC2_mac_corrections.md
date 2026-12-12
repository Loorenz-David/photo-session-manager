# MTC2_mac_corrections — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · Two implementer changes sit in a runner commit.** The network cut at 18:28 made the runner's
  `aaea5d8c` ("pipeline: implement handoff") sweep up the deletion of `features/workspace/KeepAsGuideDialog.tsx` and
  the `master_plan_tape.md` §4.13 "MTC2" registry. Neither is in a `CHECKPOINT` commit, and the handoff's Files list
  leaves out `master_plan_tape.md`. Both changes are correct and expected (the plan names the dialog; the orchestrator
  asked implementers to add their registry section). Why it matters: `git diff <first checkpoint>^ <last checkpoint>`
  alone misses them, so a fix perimeter or a later reviewer can misread the phase's footprint. Destination: the runner
  (after an implementer cut, commit the work tree as a checkpoint before the handoff commit) or the orchestrator's
  continuation note.
- **N2 · At the start of a run every row says "Not measured".** The mark shows on any available, non-current row with
  `measured = false`. `measured` means "has a value", so on a fresh run every row except the card reads "Not measured"
  instead of "—". This follows the plan's row (C3) and the book's sentence literally. The owner may want the mark only
  on steps already passed, or only from Done. Destination: the owner, via the narrative; MTC3 uses the same rule on the
  phone.
- **N3 · The frame can still be blank.** Three cases leave it blank:
  - while the drawings read is loading (the first open);
  - when the read fails: `views = []`, so there is no target. With MTC1 N3 still open (one missing or damaged example
    PNG fails the whole read), a damaged file blanks every step;
  - when no view of the guide has a drawing: a step without a line and Done show nothing, not the missing-drawing
    words.

  Why it matters: 10I §Corrections 2 says "never an empty square". Destination: MTC3 or a tidy-up. Fall back to the
  step's view name with `NO_DRAWING` when there is no target, and settle MTC1 N3 in the backend.
- **N4 · Start over clears like the form's Clear, not like a human write.** `AttributesService::clear_values` marks each
  row `ai_status = cleared`, keeps its provenance and records a `cleared` feedback row, as `clear` does. The run's other
  writes use `set_value_as(.., Provenance::Human, ..)`. The book (10I §Corrections 8) says "written like the run's other
  writes (provenance human, an edit for Manager's activity signal)". The Edit signal is there (tested). Values the tape
  or typing wrote are human already, so nothing visible changes. For a dimension the AI had suggested, the clear also
  records feedback that the photographer cleared the suggestion. Destination: a book fold-back sentence if the owner
  wants another rule; otherwise none.
- **N5 · MTC1 N2 still open: the Mac commands are proved one layer down.** Every MTC2 UI test mocks
  `measuringDrawingsGet` and `measuringStartOver`. The `measuring_start_over` command is covered through
  `MeasuringRuntime::start_over` (the command is one line). The drawings DTO was checked by reading the generated
  bindings: `drawing {path, sha, width, height}`, `lines[].a/b {x, y}`, compatible with `StepDrawing`. Destination: low;
  an `mt_tests` call of both commands when that file is next touched.
- **N6 · Keep as guide has no UI caller left.** The `illustrationKeepAsGuide` service export, its read-guard entry
  and the Rust command `illustration_keep_as_guide` stay, and nine workspace test mocks still list it. The book keeps the
  backend and its kept drawings (VA-D9), so this is correct for now. Destination: a tidy-up, if Keep as guide stays gone.
- **N7 · Strip card keys include the position.** `DimensionsStrip` keys cards `${view_id}:${shot}:${at}`. The position
  alone makes them unique, so a reorder of the cards remounts them (an open popover would close). This is harmless today
  because the list order is stable. Destination: low; `${view_id}:${shot}` (or `illustration_id`) if a reorder ever
  shows.
