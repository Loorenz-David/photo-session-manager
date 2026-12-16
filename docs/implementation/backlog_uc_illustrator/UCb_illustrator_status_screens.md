# Backlog notes — UCb_illustrator_status_screens (reviewer, 2026-12-16)

- **2026-12-16 r1 · `cr18_c7c_an_app_that_does_not_quit_is_ended` is red on this Mac, not because of UCb.** The
  reviewer re-ran it alone: 9.6 s against its < 6 s limit (implementer: 10.7 s). UCb touches no Rust, no
  `tools/release/` file and nothing the test runs (`git diff --stat 7686a755 d45d9669 -- crates tools
  apps/desktop/src-tauri` is empty); UCa's review passed it on the same script. Likely cause: the installer's
  `pids_with_prefix` / `helper_pids` scan every `ps` line with three command substitutions each (two scans; about 930
  processes on this Mac today with several agent sessions open), so its run time grows with the process count. Why it
  matters: the full gate will keep reporting red while the Mac is busy; the release track could make the scan cheaper
  (one `ps` pass with no per-line subshells) or loosen the test's wall-clock bound.
- **2026-12-16 r1 · "Drawings ready" after a cancel.** `IllustratorToasts` follows QS.6 literally: a session seen
  `drawing`/`waiting` that is next seen in another state (not `failed`) or not listed gets the notice. If the owner
  cancels the only queued run, the session leaves `waiting` and the notice says "Drawings ready" although nothing was
  drawn. Matches the plan; worth a line in the book if the owner finds it misleading.
- **2026-12-16 r1 · an empty overview answer counts as "not listed".** `useResearchOverview` answers an empty map while
  research is not available; if an overview read answered empty mid-run (engine briefly unavailable), every session
  seen drawing or waiting would get "Drawings ready". Not observed; an empty answer after a non-empty one could be
  skipped by `IllustratorToasts` if it ever shows up.
