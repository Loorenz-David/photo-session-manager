# Backlog: MGCd_sku_box_follows_type (reviewer notes; none of them blocks)

- **MGCd reviewer r1 (note): a reopened Mac dialog asks once for the previous session's type.**
  - On the first render after `open` turns true, `itemType` still holds the last session's type (the open effect's
    reset lands one render later) and `debouncedType` equals it, so `settledType` is that type and the follow effect
    calls `nextSku(<old type>)` before the reset. The answer is dropped (the effect's cleanup runs on the next render),
    so the box is right (`''` is asked next and applied). Confirmed with a scratch test (reopen after a followed
    `Sofas` → calls `['Sofas'], ['']`; file deleted).
  - Why it matters: each proposal may ask the shop and Manager for up to 50 candidates (MGCc HS-3), and with a hanging
    Manager one call can take 15 s (MGCc note). It is wasted work, never a wrong box. Smallest fix if wanted: skip the
    follow on the render where the open reset has not run yet (for example, a ref set by the open effect), or reset the
    type when the dialog closes.
- **MGCd reviewer r1 (note): picking a Manager hit without a SKU keeps the box's previous value until its type answers.**
  - Assumption (2) of the implementer: the box is not cleared between the pick and the answer (≥ 250 ms settle plus the
    proposal). If the previous value was another hit's own SKU or a typed SKU and the photographer presses Create
    inside that window, that value is sent. The create-time checks still apply.
  - Why it matters: unlikely in use (the press must come within a fraction of a second), but it is the one way a stale
    SKU can be sent. Route: the owner's try-out; clearing the box on such a pick is a one-line change if it is ever seen.
- **MGCd reviewer r1 (note, planning lesson): registering a phone export always re-derives `cr31_c7c`.**
  - `cr30_read_guard.test.ts` asserts the exact `PHONE_CLASSES.ON_DEMAND` list, so any plan that adds a phone API export
    must list that test among its declared re-derivations. The implementer disclosed it as a deviation (one name added
    after `newItem`); nothing else in that test changed.
  - Why it matters: an undeclared re-derivation looks like a perimeter breach to the next reviewer. Route: planner
    checklist ("a new `phone/api.ts` export → declare `cr31_c7c`"; same for `CLASSES` and its test on the window side).
- **Carried from MGCc r1 (still open): a hanging Manager slows each proposal.** Now that the box follows the type, a
  Manager that accepts the connection and never answers makes each type change take up to 15 s to fill the box (the
  box keeps its value meanwhile, D37, and the photographer can type). Route unchanged: the owner's try-out, then a book
  fold-back to 05B if it is felt.
