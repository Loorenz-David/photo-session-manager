---
plan: CR30_window_reads_one_client
role: review
round: 2
date: 2026-12-09
---
# Re-review phase CR30_window_reads_one_client after fix 1 (round 2)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager`. Read first: `docs/process/flow.md` (wins over your doctrine),
`/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/docs/implementation/plans/CR30_window_reads_one_client.md`, the previous review handoff `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/docs/implementation/handoffs/reviewer/handoff_CR30_window_reads_one_client_review_r1.md`, the fix handoff `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/docs/implementation/handoffs/implementer/handoff_CR30_window_reads_one_client_fix_r2.md`,
and the intention chapters the findings cite.

**Gate.** Tracker shows CR30_window_reads_one_client `IMPLEMENTED` with a fix note; the fix checkpoint SHA exists.

**Delta-scoped.** 1. `git show --stat <fix checkpoint>`: only files the findings allowed changed;
anything else is a finding. 2. Run the test files the findings name (`cargo test -p psm-testkit --test suite <stem>::`), the tests of the crates the
fix touched, clippy, fmt and typecheck once, one cargo command at a time (flow.md §4A). 3. For each previous blocking
finding: resolved as its correction said, or a declared divergence that is sound? 4. Read the
changed seam adversarially; settled areas are not re-verified, but anything seen wrong in passing
is reported. Same rules as the first review: no mutation probes, no production edits, B1–B4 only.

**Triage (flow.md §5).** If blocking items remain, classify each: **MUST** (user-visible wrong
outcome, hard constraint H1–H8, red suite) or **DROP** (style, more tests, refactor, speculative
robustness, anything the over-engineering test rejects). Write the triage table in the handoff.
No MUST → verdict `APPROVED_WITH_NOTES`, dropped items to `docs/implementation/backlog.md`.
Any MUST → verdict `CHANGES_REQUESTED` listing only the MUST items; the orchestrator decides.

On approval: tracker → `APPROVED`, Review log entry, narrative at `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/docs/implementation/narratives/CR30_window_reads_one_client.md` (shape in the
first-review prompt; mention in "Choices made for you" what the fix changed, in plain words).

**Handoff** at `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/docs/implementation/handoffs/reviewer/handoff_CR30_window_reads_one_client_review_r2.md` (frontmatter `plan`, `role: review`, `round: 2`, `verdict`,
`state`, `date`, `actor`): **Perimeter check** · **Findings resolved** · **Triage** · **Remaining
findings** · `⚠ OWNER DECISIONS REQUIRED (n)`. Commit nothing.

Final message, first line exactly:
`HANDOFF: /Users/davidloorenz/Desktop/Developer/Photo-Session-Manager/docs/implementation/handoffs/reviewer/handoff_CR30_window_reads_one_client_review_r2.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | VERDICT: <verdict> | OWNER_CARDS: <n>`
