# UCp_writer_voice — notes

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

## Reviewer (r1, 2026-12-17, opus)

- **R1 — D22 (a trusted conflict is a fact) has no row of its own.** `is_fact` never reads the conflict state, so it holds
  by construction and C1(f) covers every `Decision`; recorded so the trace stays honest if `is_fact` ever learns about
  conflicts. → none (record only).
- **R2 — C4(c) does not assert the order of the two lines** (WV.3 says the "New facts" line comes after "Notes changed").
  The code renders it after; a reorder would not be caught. Cosmetic, no wrong outcome. → none unless the order matters
  to the owner.
- **R3 — the version-3 upgrade runs in memory on every read until the next save** (WV.5, by design, as WR3/WU). An owner
  with an edited instruction who never touches Settings › Writer keeps a stored slot at version 2 forever; harmless, but
  the next instruction (version 4) must keep the `< 3` step's follow list in `from_slot` (guide 04 records it). → the next
  shipped-instruction change.
- **R4 — the new voice invites `, <-ing>` sentences that cost a rewrite** (the plan's Hazard; owner card UCh-1 still open).
  Watch the rewrite rate in the try-out. → the UCh-1 answer.
- **R5 — process: the implementer prompt template names the tracker actor `codex`** while the lane runs on Opus (handoff
  A8). → orchestrator (template).
