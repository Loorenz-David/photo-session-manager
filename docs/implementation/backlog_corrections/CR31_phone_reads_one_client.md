# Backlog — CR31_phone_reads_one_client

## Review r1 notes (opus, 2026-12-09)
- **`keepNewerSession` never decides in a case the phone can reach.** Reads of `pk.session()` within one connection
  share one `fetchQuery` (TanStack dedupes a key in flight), and across a socket open the old read is cancelled by
  `forgetPhoneSession()` and its answer is dropped (assumption 2). So C1(b)'s rev-10-last is held by the cancellation,
  not by QC4's comparison. Why it matters: harmless today (the outcome is right and observed); a later change that
  stops removing the query (e.g. `resetQueries` instead) would rely on `keepNewerSession` with no test where it is the
  only cause. Nothing to do unless the forget changes.
- **`pk.shown()` is written during `PhoneApp`'s render** (`publishPhoneShown`, assumption 5). Safe only because nothing
  observes the key; the first `usePhoneQuery({ queryKey: pk.shown() })` would make it a React "update while rendering
  another component". Also, when the reducer's view becomes `undefined` the key keeps the last view. Why it matters: a
  trap for whoever adds the first direct reader. Fix then: write in a layout effect, or read it only through `PhoneApp`.
- **`pk.session()` is not advanced by an action's carried view.** `SessionSync.act` offers the answer's session to the
  reducer only; the kept view stays at the last read's revision until the next read. Nothing but `SessionSync` reads
  the key, so no screen sees it. Why it matters: QC9 (a) reads "the phone's session view is `pk.session()`"; if a
  screen ever reads the key directly it would lag behind the dock after each action. Fix then: write carried views
  through `keepNewerSession` in `SessionSync.act`'s path.
- **Process.** The implementer ran the full Rust suite twice in the closing gate (declared in its handoff); flow §4A
  budgets one.
