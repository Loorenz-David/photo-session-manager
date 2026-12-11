# Backlog — CR29_screens_kept_in_the_window

## Review r1 notes (opus, 2026-12-09)
- **`p66_approve_on_arrival_ui` C3(a) fails in the first two minutes after local midnight** (pre-existing, not CR29). It
  builds sessions created `now − 2 min` / `now − 3 min` and expects the "Today" time filter to keep them; between 00:00
  and 00:03 local those are yesterday. Reproduced at 00:00:20 CET (red) and green under `TZ=Asia/Tokyo` on the same tree.
  Why it matters: a red closing gate run near midnight looks like a B4. Fix: fake the clock (`vi.setSystemTime` at noon)
  in that test.
- **The covers map lives for the whole run.** `qk.covers()` (written by the bridge on `picture_ready` kind `cover`) now
  outlives the page, and `SessionRow` prefers it over `row.cover_preview_path`. A session whose cover was fetched once
  keeps that path until a reload, even when a later list answer carries a different local cover (e.g. a shop session
  brought back). Before CR29 the same held only while the page stayed mounted. Why it matters: an edge case (the message
  only fires for shop-side covers fetched after an answer), but a stale picture is user-visible. Fix when CR30 touches
  the bridge: drop a session's map entry when a `sessionsPage` answer carries its cover.
- **Two outcome-equivalent departures from the plan's mechanism wording** (both in the handoff's Assumptions, rows green):
  `illustrationsCache` keeps its own in-flight map and latest-read counter instead of sharing through `fetchQuery`
  (task 8); the bridge's `illustrations_changed` entry invalidates with `refetchType: 'none'` and re-reads through
  `refreshIllustrations` only while observed (QC3 says `refetchType: 'active'`). Why it matters: CR30 adds bridge
  entries; whoever reads QC3's table should know this one routes through the cache module, not the query function.
- **C10(d)'s research sub-check is weak.** `getByRole('button', { name: /Research/ })` would pass with no kept research
  status; the AI review region's full-text equality carries the row. Why it matters: little; noted so the next edit
  of that test does not lean on the button.
- **The header reads `qk.sessionRow(s)` once in an effect** (`getQueryData`, not a subscription), as it read
  `rememberedRow` before. Why it matters: a row written after the header mounted is not shown until the session's own
  row arrives; unchanged behaviour, but CR30's "every read through the client" should make it a `useWindowQuery`.
- **Plan perimeter.** U1 edited `WorkspacePage.tsx` and `SessionsPage.tsx` outside its file list (they read the removed
  `rememberedView` / `rememberRows`); declared in the handoff. Lesson for plans: a task that removes an export lists
  every importer of it in the unit's Files.
