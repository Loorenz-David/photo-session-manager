# UCg_tape_attends — reviewer notes (r1, 2026-12-16, opus)

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

- **N1 — Retry or Bluetooth coming back during a run emits "Reconnecting…" then "Searching" in one step.** The
  `Reconnect` and `PoweredOn` branches still set `phase_status = Reconnecting` and emit it, and the policy's
  `Status(Searching)` follows in the same `step` (Assumption 7; L13 covered only the `Disconnected` branch). The final
  status is right; a screen may flash "Reconnecting…" for one event. → owner's hardware check (10I §16 step 3); skip the
  `Reconnecting` emit while attending if it is seen.
- **N2 — the system is asked for an already-connected tape only when the attend phase begins** (run opens, Retry,
  disconnect, Bluetooth back on). A tape that macOS connects later, during a long wait, is only found by its advert,
  and a tape macOS holds connected does not advertise. This is AT.1 as written ("first asks"); the hardware check's step 4
  is the only evidence of how macOS behaves. → re-retrieve on each retry wait if the owner sees it.
- **N3 — process: the closing `cargo test --workspace` ran detached** (shell background, waited on). flow.md §4A says
  never in the background; the rule's reason (two cargo processes on the build lock) was respected — no other cargo ran.
  The implementer disclosed it. → orchestrator: allow a detached wait in §4A, or keep the foreground timeout in mind for
  the closing gate.
