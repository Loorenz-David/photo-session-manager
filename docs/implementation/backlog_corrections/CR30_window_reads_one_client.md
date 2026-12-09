# Backlog — CR30_window_reads_one_client

## Review r1 notes (opus, 2026-12-09)
- **The header's research pill for one session still listens for itself, and is not kept current while away**
  (pre-existing from CR29; `features/sessions/ResearchPill.tsx` `useResearchOverview`). For a number, it subscribes to
  `onSessionsChanged` at mount (QC3 says no screen subscribes for its data), and the bridge only follows
  `researchOverview(null)`. Open session S, leave, a research run of S finishes, open S again: the kept one-session
  overview shows (no `refetchOnMount`) with its old state until the next change of any session. Why it matters: a
  stale "Researching…" pill is user-visible. Fix: a bridge entry for kept `researchOverview(s)` keys on
  `research_changed {s}` / `session_rev {s}`, and drop the per-mount listener.
- **The read guard does not see re-exports.** `export { getForm } from '@/services/attributes'` (or `export *`) in a
  watched file passes `readsAround`, and a screen can then import the read from that file. Why it matters: a one-line
  way around QC8 that nobody would mean, but nothing refuses it. Fix: treat `ExportDeclaration` with a service
  `moduleSpecifier` like an `ImportDeclaration`.
- **CR29's covers note is still open.** `qk.covers()` is untouched by CR30, so a session's once-fetched shop cover
  still outlives a later list answer carrying another cover (CR29 backlog). CR29's other note (the header read
  `sessionRow` once in an effect) is resolved: `Header` now reads the key with `useWindowQuery`.
- **Two row interpretations the plan left open, declared in the handoff.** C1(c)'s "popover's label" is the header's
  publish label, and C9(b) uses Storage's own save (`setMinFreeGb`), not `saveSettings`. Both match the rows' intent;
  `saveSettings`' answer → `qk.settings()` is written but has no row of its own. Lesson for plans: name the command a
  row's input runs when two commands could fit.
