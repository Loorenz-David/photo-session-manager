# ID2_guide_runs_strip — reviewer notes (never block; flow §5)

- **2026-12-07 r1 · Use other attempt keeps an earlier approval.** A `needs_check` drawing approved, then
  `illustration_use_other` swaps to the other attempt; the `place` run keeps `approved` (DI3.7 says only draw/correct
  clear it), so a drawing the photographer never approved becomes approved. Not reachable from 08D §7.1 (an approved
  card offers no Use other attempt) or from ID2's strip. Matters: HD2; ID3 must not offer it on an approved card, or the
  swap should clear approval (→ ID3 / owner).
- **2026-12-07 r1 · renders are never cleaned up.** `illustration_render` / `reference_render` write
  `<data>/illustrations/render/<sha>.webp` for each new highlight/numbers combination; nothing deletes them (session
  delete and retention remove only files a row names). Matters: ID3's line editor renders often; the folder grows
  without limit (→ ID3).
- **2026-12-07 r1 · a first run cannot be cancelled from the strip.** `illustration_cancel` takes an illustration id;
  a view's first run has no row yet (`illustration_id` null), so the strip shows no Cancel on that "Drawing…" card
  (08D §7.1: drawing → Cancel). Matters: the photographer cannot stop a run waiting behind research (→ ID3: cancel by
  session and view).
- **2026-12-07 r1 · the quiet timer is not restarted by a later change of the same photo.** `scan_session` keeps the
  earliest noted time (`or_insert`), so a second change during the wait does not push the run back (08D §6.1 "after
  `quiet_seconds` with no change to that photo"). Matters little at the 1 s default; more if the owner raises it.
- **2026-12-07 r1 · strip's needs-points words name the dimension, not the spot.** The simple strip shows
  "Show where <dimension label> goes"; the stored reason (08D §7.1) is "Show where "<spot name>" is". ID3 replaces the
  strip; use the stored reason there.
- **2026-12-07 r2 · the trigger reads every illustrate run app-wide on each scan.** The R1-1 fix loads
  `store::illustrate_runs(conn, None)` (all sessions, all states, ever) and JSON-parses each snapshot (a started run's
  is the whole config) for every scanned session on every runner turn. The history only grows. Photos belong to one
  session, so `illustrate_runs(conn, Some(session_id))` gives the same answer. Matters little now; more after months of
  sessions (→ ID3 or the next trigger change).
- **2026-12-07 r2 · agent guide row for illustrate runs.** `docs/guide/02_architecture.md` "Runs" says the trigger
  queues a run once the photo has its preview; it does not say a photo is auto-queued only once (after any run, ended
  or not, only Draw / Redraw / Send back / Use other attempt queue it). flow §7A (→ orchestrator, with the DI5.2 fold).
