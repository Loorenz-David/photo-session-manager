# Backlog — IC3_simple_colours (reviewer notes; none blocks)

- **2026-12-07 r1 · an older drawing re-snapped by a line or value redraw keeps grey handles.**
  - The old metal grey [158, 150, 141] now snaps to the OUTLINE/WOOD blend [149, 142, 135] (the plan intends this,
    and the snap unit test pins it).
  - So an E9 drawing that is only re-snapped (line edit, value change) shows mid-grey handles, not cream with an
    outline. Only a full Redraw gives the E10 look.
  - Why it matters: the owner may read a re-snapped sideboard as "the change did not work". The narrative says so.
- **2026-12-07 r1 · drawer, door and leg counting has no evidence yet.**
  - v4 asks the model to count drawers, doors and legs. That is a request to the model; no test or live probe shows it
    fixes the owner's five-drawer sideboard (the fixtures are other pieces and were judged faithful before and after).
  - Why it matters: if the count is still wrong, the next step is a check-side fix (the drawing check naming a
    missing drawer), not more prompt text.
- **2026-12-07 r1 · the plan's unit command lacks `--`.**
  - `cargo test -p psm-research --test engine ic1_style:: ic3 id2_calls::` passes extra filters to cargo, not the
    harness; the implementer ran it with `--` before the filters.
  - Why it matters: plans written by the orchestrator should use `--test engine -- <filters>` when they list several
    filters, so the next implementer does not stall on it.
