# Backlog — CR32_database_stays_fast

## Review r1 notes (opus, 2026-12-09)
- **`item_sessions` is `ALLOWED` as the Pricing panel's list, but it also feeds `counts()` and `session_badges()`.**
  `ConversationsService::visible()` reads every item (with an indexed latest-session subquery) for the panel's list,
  its counts and the per-session badges, so it runs whenever those views are read, not only when the list is shown.
  Why it matters: the reason understates the use. It is cheap at a year's size (3,000 items, the subquery uses
  `sessions_item`) and the badges need every conversation anyway, so this is no blocker. If the badges are read often,
  look up sessions only for the conversations' SKUs.
- **`calls(None)` in the MC-A11 purge is `ALLOWED` as `Start`, but it runs at most hourly while the app runs.** It runs
  only when a record expired, and `research_calls` is bounded by `record_days`, so it does not grow with the year. Why it
  matters: the kind is inaccurate, and DB1 (g) has no kind for a bounded hourly background read. Either fix the reason
  or read only the calls that reference the expired calls' images.
- **`npm test` `p33_split_grid` C4(d) failed once in the closing gate's full parallel run** (implement r1, deviation 4).
  It passed 3 times out of 3 when run alone, and CR32 touched no frontend file. Why it matters: a flaky frontend test
  makes a future closing gate red for no reason. Watch for it again.
- **Lesson for plans: one `ALLOWED` entry is one statement text, and a statement can serve several functions and
  callers.** `all_runs(None)` is the export's legitimate Report and the illustrator's during-work read (review r1 B1).
  When a plan asks the reviewer to check each entry's kind and reason, it should ask for the reason to hold for every
  caller of the function that holds the statement: `grep` the function, not the statement.

## Re-review r2 notes (opus, 2026-12-09)
- **The illustrator backlog item "the trigger reads every illustrate run app-wide on each scan" is now resolved.**
  `backlog_illustrator/ID2_guide_runs_strip.md` (2026-12-07 r2) asked for a narrower read than
  `illustrate_runs(conn, None)`. CR32's fix replaced it with `illustrate_runs_of_item` (indexed by
  `research_runs_item`). Why it matters: the orchestrator can close that item, so no later phase does the work again.
