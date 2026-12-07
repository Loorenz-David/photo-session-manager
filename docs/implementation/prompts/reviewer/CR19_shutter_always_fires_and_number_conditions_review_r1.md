---
plan: CR19_shutter_always_fires_and_number_conditions
role: review
round: 1
date: 2026-12-01
---
# Review phase CR19_shutter_always_fires_and_number_conditions (round 1)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections`. Read first: `docs/process/flow.md` (**it wins over your doctrine for
this project**: no mutation probes, no named-mutation audit, no tester ledger, the blocking rules in
its §5), `docs/implementation/master_plan.md`, `docs/intention/intention.md` with chapters 01, 14
and those the plan names, `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections/docs/implementation/plans/CR19_shutter_always_fires_and_number_conditions.md`, and the implementer handoff `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections/docs/implementation/handoffs/implementer/handoff_CR19_shutter_always_fires_and_number_conditions_implement_r1.md`.

**Gate.** Tracker shows CR19_shutter_always_fires_and_number_conditions `IMPLEMENTED`; the handoff's checkpoint SHA exists in `git log`.
Otherwise `STATE: BLOCKED`.

**Do this, in order.**
1. `git show --stat <checkpoint>`: the committed paths equal the declared files changed. Extra or
   missing paths are a finding. (A plan made of units has one checkpoint per unit: check the range
   `git diff --stat <first checkpoint>^ <last checkpoint>`, and read the units in order.)
2. Run the checks once, with the master plan's commands, as the plan's **Review mode** says (a
   plan with a **Closing gate** section names the exact commands; if the plan says nothing: this phase's test files (`cargo test -p psm-testkit --test suite <stem>::`), the test files of the crates and UI features the
   diff touches, clippy, fmt, typecheck; the implementer's full-suite stamp stands unless missing
   or contradicted). Red → B4. One cargo command at a time, never in the background, never piped
   into `head` (flow.md §4A).
3. For every criterion row: read the production code that makes it true, then its test. Decide
   two things: does the test observe the row's outcome at the row's boundary, and would it fail
   if the outcome were wrong? Judge by reading, and when in doubt by running that test with a
   changed input. **Never edit production code, not even temporarily.**
4. Read the handoff's Assumptions. One that contradicts the intention is B1. The others go into
   the narrative in plain words.
5. Walk hard constraints H1–H8 against the diff.
6. Anything else you notice is a **note**: append it to `docs/implementation/backlog.md`
   (phase, one line, why it matters). Notes never block.

**Blocking only for B1–B4 (flow.md §5).** Apply the over-engineering test before writing any
finding about a test. Never ask for mutation evidence, call-count assertions or more tests "for
confidence". Each blocking finding: id, `route: production`, what is wrong, the authority
(intention chapter, plan row or constraint), the correction in one or two sentences, the files
the fix may touch.

**Verdict:** `APPROVED`, `APPROVED_WITH_NOTES`, or `CHANGES_REQUESTED`.
- On approval: tracker row → `APPROVED` (date, actor `opus`), Review log entry (what you verified
  correct, notes), and the owner narrative at `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections/docs/implementation/narratives/CR19_shutter_always_fires_and_number_conditions.md` in exactly this shape, plain
  language, no ids, no paths except inside the steps:
  `# Phase CR19_shutter_always_fires_and_number_conditions: <title in plain words>` · **What you can do now** (2–6 sentences) · **Try it
  yourself** (numbered steps on this Mac; commands in a code block) · **Choices made for you**
  (each assumption in one sentence, and what to say to change it) · **Not yet** · **Needs you**
  (decision cards verbatim, or "Nothing").
- On CHANGES_REQUESTED: tracker row → `CHANGES_REQUESTED`, Review log entry, findings in the handoff.

**Handoff** at `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections/docs/implementation/handoffs/reviewer/handoff_CR19_shutter_always_fires_and_number_conditions_review_r1.md` with frontmatter `plan: CR19_shutter_always_fires_and_number_conditions`, `role: review`, `round: 1`,
`verdict: <verdict>`, `state`, `date`, `actor`; sections: **Verified correct** · **Findings** ·
**Notes written to backlog** · `⚠ OWNER DECISIONS REQUIRED (n)` (or none). Commit nothing; the
runner commits your files.

Final message, first line exactly:
`HANDOFF: /Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-corrections/docs/implementation/handoffs/reviewer/handoff_CR19_shutter_always_fires_and_number_conditions_review_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | VERDICT: <verdict> | OWNER_CARDS: <n>`
