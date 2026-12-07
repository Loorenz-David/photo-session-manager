# Backlog: CR1_quick_fixes (reviewer notes; none of them blocks)

- **CR1 reviewer r1 (note): spending of a deleted session drops out of every total.**
  - `spending::report` skips a ledger row whose run no longer exists (`let Some(run) = by_run.get(..) else continue`).
    Deleting a session deletes its `research_runs` (`crates/infra/src/sqlite/session_delete.rs`), so its ledger rows
    stay in `research_call_costs` but no longer count in Today, This month or Total. SP4 says a row belongs to
    "total always"; SP4 also says `today.total` equals MC-A8's day spend over the same calls, and that day spend also
    loses a deleted session's calls. §5 did not foresee this case, so the two sentences disagree here.
  - Why it matters: "Total" is meant to be what the AI has cost for good. After deleting a researched session the
    owner sees a lower total than was really spent. The plan should decide: keep the run's trigger on the ledger
    row (so source still works without the run), or state that deleted sessions leave the report. Route: plan.
- **CR1 reviewer r1 (note): C7(a) re-derives the day cap's sum instead of calling it.**
  - The row says `today.total` equals `day_spend` over `research_calls`. The test sums `store::call_costs` with its
    own local-date filter instead of calling `rules::cost::day_spend` / `runs.rs::today_spend`. Its exact value
    (1 500) is right, so the row is proven; but a drift of the real day-cap function (for example to UTC) would not
    show here.
  - Why it matters: low. The day cap and the report could disagree without a red test.
- **CR1 reviewer r1 (note): the publish label read in `usePublish` has no row test, and an old answer can land late.**
  - `usePublish` now takes the open session's label from `sessionRow`, but every header test mocks `usePublish`
    whole, so no test observes that switch. Also the `sessionRow` promise is not guarded against a session change:
    switching sessions quickly could let the previous session's answer set the label (the full-list read had the same
    shape before).
  - Why it matters: a publish progress bar could show briefly for the wrong session. Rare.
- **CR1 reviewer r1 (note): the header slots' ellipsis does not reach the button text.**
  - `.header-slot-arrange` / `.header-slot-output` set `overflow: hidden; text-overflow: ellipsis` on the slot, but the
    text is inside a child button, so a too-long label is cut, not ended with "…" (HD2: "text truncates with an
    ellipsis"). With 230 px, "Next to review (99 left)" fits in the design's button size, so nothing shows today.
  - Why it matters: cosmetic; only matters if a label ever grows.
- **CR1 reviewer r1 (note): handoff perimeter list incomplete for U1–U3.**
  - The handoff's Deviations lists the continuation's out-of-list files, but not the earlier units': U1
    `p15_publish_ui.test.tsx` (mock gains `sessionRow`); U2 fixture files `p32_reframe`, `r11_publish_research`,
    `r6_research_publish`, `a19_review_queue`, `w3_writer_triggers`, `h4_capture_target` (preview items gain
    `name`/`sku`, mocks gain `sessionRow`); U3 `t1_settings_drawer.test.tsx` (nav list gains "AI spending"),
    `crates/infra/src/sqlite/store.rs` (three borrow fixes) and `suite/main.rs` (mod order). Every one is allowed by
    the perimeter rule (§3 (a)/(b)); each was read and changes no behavioural assertion.
  - Why it matters: the next perimeter check has to reconstruct these from `git show`.
- **CR1 reviewer r1 (note): the single-form "opens on Details" check went with the batch test.**
  - The removed p67 test `C4(a)` also asserted that a single `FormDialog` opens on the Details step. The plan listed
    the test for removal (it rendered `BatchQueue`), so this is as planned, but that half of the rule is now
    untested.
  - Why it matters: low; a regression in the single form's first step would go unseen.
- **CR1 reviewer r1 (note): stale comment.** `useSessionIdentity`'s doc comment in `Header.tsx` still says "read from
  the sessions list".
