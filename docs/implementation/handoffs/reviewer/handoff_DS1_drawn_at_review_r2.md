---
plan: DS1_drawn_at
role: review
round: 2
verdict: APPROVED
state: DONE
date: 2026-12-24
actor: opus
---

# DS1_drawn_at re-review, round 2

**Gate.** Before this session the tracker read `IMPLEMENTED` with a fix note, and fix checkpoint `0b294d24` exists. The
gate passed.

**Review history.** Round 1 checked all 12 criterion rows (C1–C8 with their sub-rows), the commands, the read-guard, the
assumptions and H1–H8, and found them correct. Its one blocking finding was B4-1: three older test files were red
because of DS1. Those settled areas were not checked again in this round.

## Perimeter check
`git show --stat 0b294d24`:
- `crates/testkit/tests/suite/p01_storage_identity.rs`: allowed by B4-1.
- `crates/testkit/tests/suite/illustrator/id2_guide.rs`: allowed by B4-1.
- `crates/testkit/tests/suite/cr32_query_plans.rs`: allowed by B4-1.
- `docs/implementation/plans/DS1_drawn_at.md`: tracker line and Review log entry only.
- `docs/implementation/handoffs/implementer/handoff_DS1_drawn_at_fix_r2.md`: the fix handoff.

No production file changed. B4-1 allowed `guide.rs` only for the fixed-statements route, and that route was not used.
No file falls outside the perimeter.

## Findings resolved
- **B4-1: resolved as the correction said.**
  - `p01_storage_identity::c1a`: `drawn_at` is now in all three tables' lists. In the two view tables it follows
    `detail_of`. In set changes it sits after `spec` and before `count_key`/`count_changed`. That matches the
    real order: the ensure step runs before the tape step adds the two count columns. Each entry has a DS1 comment.
  - `illustrator::id2_guide::id2_c1a`: the views list has `drawn_at` as its last column, with a DS1 comment.
  - `cr32_query_plans`: both rename statements are listed with a reason. I checked the reason against
    `crates/infra/src/sqlite/guide.rs:453–494`. `{table}` iterates over a literal three-element array, and `{scope}`
    comes from a closed `match` on `(set_id, table)` that returns string literals. Every bound value is a `?` parameter.
    The listing is sound, and no caller input reaches the SQL text.
  - The re-derived expectations (old → new) are stated in the fix's Review log entry, as master §4.4 asks.

**Checks run (each once, one cargo command at a time):**
- `cargo test -p psm-testkit --test suite -- p01_storage_identity:: illustrator::id2_guide:: cr32_query_plans:: sheet:: illustrator::ic2_sets::`:
  89 passed, 0 failed. This adds `ic2_sets` to the fix's own run.
- `cargo clippy -p psm-testkit --all-targets -- -D warnings`: clean.
- `cargo fmt --all -- --check`: clean.
- `npm run typecheck` (apps/desktop): clean.

I did not run the full suite. Only test files changed, and round 1 named every module DS1 broke. All of those modules
are green above.

## Triage
No blocking item remains, so there is nothing to triage.

| Item | Class | Disposition |
|---|---|---|
| none | — | — |

## Remaining findings
None blocking. I made one minor observation and did not log it as a finding. The fix placed its Review log entry above
`implement r1` instead of at the end. This affects only the order of the entries; their content is correct.

The six round 1 notes are already in `docs/implementation/backlog.md` under "DS1_drawn_at reviewer r1" and stand
unchanged. Their carry-forward:

| Note | Destination |
|---|---|
| 1 `.expect` on stored `drawn_at` JSON | backlog (DS2 or any phase touching `guide.rs` reads) |
| 2 PC-3 check written three times | DS2 / DS6 / DS12 (whichever first adds a fourth caller) |
| 3 leftover "Changed" mark after set restore order | DS2 (shows the mark) |
| 4 C5/C6 fixtures vs shared `sheet/fixtures.rs` | DS3 or DS6 |
| 5 `set_restore` drops set Drawn at | recorded in narrative (done) |
| 6 H7 `"shopify"` in core loader | second commerce adapter |

## Probe declaration
I edited no production or test file. My writes are:
- the plan's tracker line and a new Review log entry;
- `docs/implementation/narratives/DS1_drawn_at.md`;
- this handoff.

Scratch output is in `/tmp/ds1_r2_*.txt`. No state outside the test temp dirs changed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
