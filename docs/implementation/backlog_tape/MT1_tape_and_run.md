# MT1_tape_and_run — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · Two pumpers can swap two tape events (production).** `MeasuringRuntime::pump` pops an input, then takes the
  holder lock; `use_device` pumps on the command thread while the worker thread pumps too, so between one thread's pop
  and its lock the other can pop and process the next input first. Harmless with `NoTape`/`DevTape` (their events after
  `use_device` are order-free); it matters from MT5 on, when the REEKON adapter emits items from its own thread while a
  command pumps (MC-MT4 "delivered in order"). Destination: MT5 (pop under the holder lock, or only the worker pumps).
- **N2 · A snapshot change made before an error is not emitted.** `with_ctx` returns at `f(...)?` before it emits, so a
  command that changes the run and then fails (today: `type_value` after its `choose`) leaves the screens on an older
  snapshot until the next change; and the `choose` inside `type_value` bumps `rev` without emitting it (rev jumps by 2;
  MC-MT11 says +1 per emitted snapshot; harmless for "keep the highest rev"). Destination: the MT1 fix (same seam as
  B1-1) or MT2.
- **N3 · A typed value on a list step whose count is unknown writes without the count question.** `type_value` →
  `choose` lands in `asking_count`, then `write` writes anyway. MC-MT7 says a typed value is "handled as row 11", which
  presumes `ready`; the book does not say what typing during `asking_count` does. Plan lesson for MT2/MT4: decide whether
  the keypad is shown during the count question (the design suggests not). Destination: orchestrator (book wording) and
  MT2 plan.
- **N4 · A brand name in a core text.** `crates/core/src/mechanisms/tape.rs` `status_text` holds "Update the tape in
  REEKON's app" (MC-MT5's table, placed in core by `master_plan_tape.md` §4.2). It is a user sentence, not a device
  concept, so not H7; still, a second tape brand would have to edit core. Destination: MT5 (consider the adapter
  supplying the update wording) or leave.
- **N5 · Out-of-limits is checked only for Measure/Type (implementer deviation 1).** `set_value_as` marks a decimal
  outside the definition's `min`/`max` `valid = false` for the verbs `Measure` and `Type`; a form `Edit` of the same
  value stays `valid = true`. MC-MT10's premise ("set_value then stores it … with valid = false, MC-9, as typing would")
  is not true of the codebase. Destination: book fold-back (10I MC-MT10 / 05A MC-9), owner's call whether the form
  should check limits too.
- **N6 · Reading rows C1(a)–(d) read the harness's own copy of the tape service.** Readings are not exposed by the
  runtime, so the copy is the practical observation point; but C1(a)'s `received_at.wall_ms` is the harness sink's own
  stamp, not the runtime sink's. Unobservable downstream today (only `mono` is used), so a note.
- **N7 · Properties DTO conversion is proven only through the runtime.** C19(a)–(c) are asserted at `MeasuringRuntime`
  (implementer assumption 6); `measuring_properties` is covered at the command layer only on its error path (C20(a)).
  A dropped field in `MeasuringPropertiesDto` would pass. Destination: MT2 (the screen's first test that renders
  Properties from the command will cover it).
- **N8 · Process: two names for the reviewer's note file.** The review prompt says `docs/implementation/backlog.md`;
  the plan and `master_plan_tape.md` §3 say `backlog_tape/<id>.md`. This file follows the plan; `backlog.md` carries a
  one-line pointer as the other tracks do. Destination: the review prompt template of this track.
