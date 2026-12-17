---
plan: uc_1217
role: plan
round: 3
date: 2026-12-17
---
# Plan Usage corrections 2026-12-17, round 3 — the publisher's voice written again (book 08C §7B; changelog E47)

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-uc2-plan` (a planning worktree on branch
`plan/uc-1217-r2`, from the lane `uc_1217`'s branch; the build runs meanwhile in `../Photo-Session-Manager-uc2`: do not
touch that worktree). Write documents only. Your files are copied into the lane afterwards.

## What to plan
One more milestone, **`UCp_writer_voice`** (rows UC29–UC30 of `docs/implementation/corrections_2026-12-17.md`), run after
`UCo_check_and_points` (`depends_on: UCo_check_and_points`). Rounds 1–2 planned UCn, UCk, UCl, UCm, UCo: do not change
those plans; UCn (already built on the lane branch: read `git log feature/uc-2026-12-17` and its plan) made the trust
switches stay, which UC29 relies on.

## Gate and read order
Gate: book `08C_publication_writer.md` §7B (and §7A, §6, §8, WC2 it builds on), `08A_research_agent.md` §7B, changelog
E47; evidence `docs/intention/evidence/usage_2026-12-17.md` §6 and `usage_2026-12-15.md` §Writer (the owner's four shop
texts). Then `master_plan_uc_1217.md` (whole), `master_plan_uc_review.md` (UCh: WR3-style upgrade, lengths, banned words,
the note hint; UCi: the predicate and `TrustedKeys`), `plans/UCh_writer_plain_words.md`, `plans/UCi_trusted_fields.md`,
`master_plan_writer.md` (WC2, the post-check). Process: `docs/process/flow.md` (§4, §4A, §10), guide `03`, `04`, `05`.
Code: `crates/research/src/writer/` (`defaults.rs`, `config.rs`, `input.rs`, `run.rs`, `postcheck.rs`, `safeguard.rs`),
`crates/research/src/trust.rs`, `rules/write_table.rs`, `apps/desktop/src/features/settings/WriterSection.tsx`,
`features/form/` (the writer block and its note hint).

Owner decisions already taken (do not reopen): rewrite the instruction from scratch rather than patch it; trusted research
values are writer facts at any confidence; untrusted unchecked low values stay out; nothing rewrites texts by itself (a
hint); the owner's four shop texts stay the style examples; the title keeps A29 (no country, decade, count or
measurements in the title); every safety rule of 08C §7A.2–3 stays (facts only, names, no hardware, nothing absent or
internal, remaining marks in the condition report, never-ask rules, extension words, quantity and set wording);
superlatives are banned; unedited stored instructions are upgraded once, edited ones get an offer. The new instruction's
**text** is part of the plan: write it out in full in the plan (English; and the Swedish with the same rules), so the
implementer copies it and the reviewer can read it against §7B. Tests cannot judge the model's prose: the behaviour tests
cover the facts rule, the request content (the instruction sent, the facts marked), the upgrade and the offer, the hint
and the banned words in the post-check; the prose itself is the Manual try-out, using the owner's four shop texts' facts
and the 12-17 items (T1-171226, Chd1-171226, Sd2-171226) with an OpenAI key on the dev Mac.

## Owner constraints
As round 1 (`prompts/reviewer/uc_1217_plan_r1.md` §Owner constraints). UCp: `difficulty: normal`, `projection: no`, no
implementer line (runner default).

## Write
- `docs/implementation/plans/UCp_writer_voice.md` in the format of `plans/UCk_cutout_second_look.md`.
- Append to `docs/implementation/master_plan_uc_1217.md`: §4.7 names, §6 a contract **WV**, §7/§8 additions, §9 rows
  UC29–UC30, §10 sequencing (UCp after UCo), §12 tracker row, §13 log line "r3".
- Append `UCp_writer_voice` to `docs/implementation/phases_uc_1217.txt`.
- `docs/implementation/narratives/UCp_writer_voice.md` (draft).
- `docs/implementation/STATUS_uc_1217.md`: the UCp row (NOT_STARTED).
- Handoff `docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r3.md` (frontmatter `plan`, `role`, `round: 3`,
  `state`, `date`, `actor`).

Every path or symbol you cite must exist or be marked new. Commit nothing. Change no code. Do not edit the book.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r3.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
