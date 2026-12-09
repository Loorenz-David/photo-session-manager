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

## Re-review r2 notes (opus, 2026-12-09)
- **A template write answered after switching away and back again stays out of the editor until the type is picked
  again** (pre-existing: the lane's `alive` guard predates CR30). Confirmed with a scratch probe, since deleted:
  1. Pick Armchairs and press "Add without a photo" while `addContainer` is pending.
  2. Pick Tables, then Armchairs again, then let the answer arrive.
  3. Result: `qk.template('Armchairs')` = [1,2,3,4], which is correct, but the editor still shows [1,2,3].
  Picking the type again shows the container. The old lane is dead (`alive = false`, the lane is per `templateId`), so
  its answer is kept but not shown. Before CR30, a fresh read on the return could equally predate the write. Why it
  matters: brief and it heals itself, but it is a moment of "my container vanished". Fix: the editor's stored template
  could follow `qk.template(itemType)` with `useWindowQuery`, instead of `setTemplate` at each write site.
- **Other spellings of a template's type are not refreshed by its writes.** `keepTemplate` writes the template's own
  `item_type` and the picked spelling. A third spelling kept elsewhere stays as it was, for example Dimensions or the
  Compare picker reading `qk.template('armchairs')` while the editor writes 'Armchairs'. This was declared by fix r2,
  and the same was true in r1. Why it matters: only shop types whose spelling differs from the template's. Fix: key
  `qk.template` by `type_key` (trimmed, lower case), as the service compares types.
- **`p33_split_grid` C4(d) still flakes under the full UI run** (failed 1 of the 5 full runs in this review). It has
  been known since P33/P37 (STATUS 2026-11-05) and is not attributable to CR30.
