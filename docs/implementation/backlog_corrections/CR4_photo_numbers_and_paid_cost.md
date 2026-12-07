# Backlog: CR4_photo_numbers_and_paid_cost (reviewer notes; none of them blocks)

- **CR4 reviewer r1 (note): OpenAI's acceptance of `description` on strict-schema properties has not been seen live.**
  - U1 adds a `description` to three properties of the Observe and Condition output schemas: a read's `photos`,
    `marking_photos`, and a Condition note's `photo` (`adapters/openai/schema.rs`). As the plan's Notes say, no row
    sends a request to the provider (rule 9).
  - Why it matters: if the provider refused the schema, every Observe and Condition call would fail, and research
    would stop at "Look at photos" on the owner's first run. The provider's public contract shows `description` on
    strict properties, so the risk is low. The owner's try-out step 2 is the first live proof. Route: owner try-out (or
    a one-call probe in a later session); no code change expected.
- **CR4 reviewer r1 (note): after the backfill, nothing rebuilds a run's remainder.**
  - Before CR4, "Earlier runs" was worked out on every read from `research_runs.cost − Σ ledger(run)`. Now it comes
    only from the stage-less rows that the one-time backfill writes (SP1 v2 step 3; `cr1_c7d` now drops the ledger and
    re-ensures to reach that path). Invariant SP v2 (Σ rows of a run = its cost) holds only because every cost write
    goes through `store::record_call_cost` (the three gateway sites).
  - Why it matters: if a future path raised `research_runs.cost_micro_usd` without a ledger row, the research panel
    ("Cost …", read from the run) and Settings → AI spending would silently disagree, and the day limit would undercount.
    Guide `04_change_impact.md` (the research cost-write row) already names the rule, so no code change is needed now.
    Route: process (a planner or reviewer touching cost writes checks that row).
- **CR4 reviewer r1 (note, lesson for plans): two of the plan's expected values were not derived from its own fixture.**
  - C8(a), C8(c), C9(a) and C9(b) state totals of 3 500 / 3 570 and limits "0.0035" / "0.003501". The listed costs, and
    the plan's own sources (Research 2 500 + Writer 300 + Search window 200), sum to **3 000**. C8(c) says the
    returning call id is the **largest** of S's deleted call ids. Under SQLite's max(rowid)+1 rule, with K's call
    written first, it is the **smallest**. The implementer asserted the derived values (3 000 / 3 070, "0.003" /
    "0.003001", smallest) and disclosed them. The reviewer re-derived all of them, and each row's intent is unchanged.
  - Why it matters: an implementer who copied the plan's numbers would have written a red test, or bent the fixture to
    fit them. Route: planner: work out every expected total from the fixture's listed values before writing the row.
