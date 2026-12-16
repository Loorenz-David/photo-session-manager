---
plan: UCh_writer_plain_words
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: OWNER_DECISIONS_PENDING
date: 2026-12-16
actor: opus (pipeline-reviewer)
---
# Review: UCh_writer_plain_words, round 1

**Summary.** All 11 criteria / 39 rows hold at their boundaries except one row the plan itself makes impossible: C6(c)
("every shipped example passes the post-check") collides with C6(a) ("the owner's texts verbatim"), because the owner's
Santos rosewood text uses the `, <-ing>` construction the post-check flags. The implementer kept the text verbatim and
pinned the one hit in the test, citing an owner card that was never written. No production defect; the open choice is
the owner's (card 1). Verdict APPROVED_WITH_NOTES.

## ⚠ OWNER DECISIONS REQUIRED (1)

**Card 1 — Your Santos rosewood text as a writer example: keep it word for word, or adjust two phrases?**
- **Question:** Should the third style example stay exactly as you wrote it, or lose its two ", adding…" / ", bringing…"
  phrases?
- **Story:** The writer copies the style of your three shop texts. Your rosewood table text says "…one at each end,
  adding 52 cm on each side…" and "…by our team, bringing out the deep, striped grain…". The writer's own checker flags
  that comma-plus-"-ing" shape as AI-sounding and rewrites it. So the example teaches a habit the checker then punishes:
  some descriptions get an extra rewrite (a small extra model cost) or a "Check:" note.
- **Branches:** *Keep verbatim* → nothing changes; the occasional extra rewrite stays. *Adjust* → the example becomes
  "…one at each end, and add 52 cm on each side…" / "…by our team, which brings out…"; the checker and the examples
  agree. *Allow the shape* → the checker stops flagging ", adding"-type phrases everywhere.
- **Recommendation:** Adjust the two phrases: one small edit keeps your voice and makes example and checker agree.
- **On silence:** the text stays verbatim as shipped now; nothing else waits on it.
- **Trace:** plan UCh rows C6(a), C6(c); book 08C §7A.2; `EXAMPLES_EN[2]`, `EXAMPLES_SV[2]`; post-check pattern rule.

## Verified correct

**Gate.** Tracker read `IMPLEMENTED`; checkpoints `14627e30` (U1), `bcad94b3` (U2), `617a8444` (U3 partial, first
session), `c0a6adcf` (U3), `e326cf8c` (closing) are in `git log`.

**Perimeter.** `git diff --stat 14627e30^ e326cf8c` = 39 paths, exactly the handoff's declared files plus the tracker,
the handoff and the runner's state file. Nothing extra, nothing missing. (`lib.rs`'s `GuideSaved` arm predates this
phase; this phase's `lib.rs` change is the `w4_c1a` re-derivation only.)

**Checks** (plan Review mode, once each, foreground, one at a time):
| Command | Result |
|---|---|
| `cargo test -p psm-research --lib writer::` | 122 passed |
| `cargo test -p psm-research --test engine` | 713 passed |
| `cargo test -p psm-testkit --test suite -- research::` | 151 passed |
| `cd apps/desktop && npx vitest run src/features/form` | 173 passed |
The implementer's closing stamp stands (build, workspace 4734 + 4 re-derived, clippy, fmt, typecheck, npm test 2358).

**Review-mode read checks.**
- `INSTRUCTION_EN_V1`/`INSTRUCTION_SV_V1` are source-identical to `bbd5adc9`'s `INSTRUCTION_EN`/`INSTRUCTION_SV`
  (concat bodies compared); `_V0` copies unchanged.
- The shipped `INSTRUCTION_EN`/`_SV` hold no length number (C1(d)'s regex re-run on the decoded texts: no match; the
  only digits are "1900-talet").
- `EXAMPLES_EN` descriptions equal the evidence's stool, bookshelf and Santos texts, verbatim, in order.
- No owner-edited instruction is rewritten: `follow_shipped` clears only a text equal (trailing whitespace trimmed) to
  a frozen shipped text; C3(d) proves an own text kept.

**Rows, by reading the code and its test.**
- **C1–C2 (WL, D-R8).** `lengths_text` builds every number from `Lengths`, English and Swedish, with the never-fill
  sentence; `instructions_text` = instruction + `lengths_text` + switches for shipped and edited instructions alike;
  C2(c) asserts the request says "50 to 90 words" and the post-check hit reads `95 words (50 to 90)`.
- **C3 (WU).** Steps 1–5 each independent; version-0 slots get WR3 then WU; a slot at 2 is untouched. Tests cover each
  branch with the counter-case (C3(b)/(c)).
- **C4 (D-R7).** `length` relaxes only the description's minimum; maximum and every other text's bounds unchanged;
  C4(b) proves one write call and the 25-word text stored as written.
- **C5.** 11 words, 4 phrases appended; each test asserts exactly one `Banned` hit naming the word; counts 44/22.
- **C6.** See card 1 for C6(c). C6(a)/(b)/(d)/(e) assert exact texts and counts; the Swedish instruction carries no
  English C6(d) sentence.
- **C7–C8 (NA, D-R10, D-R11).** N1–N4 sit after rule 5a and before the cap, so a dropped question is neither stored
  nor in `dropped_questions` (C7(f)); N2/N3 apply in `Ask` mode only, so a note-mode finding stays (C7(b)); the
  quantity question passes all four (C7(e), C8(a)). `measurement_keys` comes from `DimensionGuideService::get` keyed by
  `items.item_type`, the same key `for_session` uses, so C8(a)'s harness matches production; C8(b) proves an unguided
  type asks.
- **C9.** Built-in `local.writer_note` (Details, textarea, label "Notes for the publisher") appended via
  `ALWAYS_PRESENT`; publish sends no `local.*` key (C9(b) checks attribute writes, products, values, descriptions, SEO,
  tags for the key and for "Mogensen"); `never_written` blocks it and the research run's step records "not researched".
- **C10.** `owner_note` trimmed and present only when non-blank; `visible_of` excludes the key; `check_context` adds the
  note to the facts. C10(c) runs a control without the note (Names hit present) so it fails if the facts wiring breaks.
- **C11.** `note_changed` per NC (newest write run with a `written`/`unchanged` write; trimmed compare; never-run or
  wrote-nothing → false). C11(a) goes false → true → false (spaces); C11(b) proves no run queued. The Mac hint shows
  only when `note_changed` and not busy, its button calls `writerRequest(session, 'write_texts')` once; the status is
  re-read on `session_rev`, the path a saved value already takes.

**Assumptions** (handoff): none contradicts 08C §7A. "Unchanged counts as written" matches how the run counts writes;
the hint hidden while writing is the smallest option; the note in `note_fields`/the rule-field list sends key and label
only (note N5); the phone needs no code (no attribute form there).

**Hard constraints.** H1 (the note never reaches the shop), H7 (`local.writer_note` is not platform-specific, as
`local.restoration`), H8 (logic in the research service; command/DTO pass-through) hold; H2–H6 untouched. No live
service in any test (scripted model, fake shop).

**Guide.** `01_product`, `02_architecture`, `03_rules_and_principles`, `04_change_impact` updated as the plan lists.

## Findings

No blocking finding (B1–B4).
- **UCh-R1-P1 (route: plan; not blocking; owner card 1).** C6(c) "no hit" and C6(a) "verbatim" cannot both hold for
  example C. The test pins the actual outcome (one `, <-ing>` Pattern hit on C's description) with a comment citing
  "handoff card 1", but neither the lost first session nor the resumed handoff carries a card, and the resumed handoff
  states "Each example passes its own check". Correction after the owner answers: either edit `EXAMPLES_EN[2]`
  (and `EXAMPLES_SV[2]` if wanted) and drop the exception in `uch_c6c`, or amend C6(c) to name the exception. Files:
  `crates/research/src/writer/defaults.rs`, `crates/research/src/writer/postcheck.rs` (test only).

## Notes written to backlog
`docs/implementation/backlog_uc_review/UCh_writer_plain_words.md` (one line in `backlog.md`):
N1 the C6(c) exception above · N2 the title formula switch still types "70 characters" · N3 N3's "written this run"
exception is unrecorded in NA · N4 measurement keys ignore a session rule set's extra dimensions · N5 the note in the
photo-note stage's `note_fields` (key and label only).

## Lessons for the plans
- A row that pins a verbatim owner text and a row that requires it to pass a rule must be checked together at planning
  time (here one grep of the post-check's participle list against the evidence texts).
- A resumed implement session should search the first session's commits for cards it meant to raise (`git log -p` for
  "card") and carry them into its handoff.

## Write perimeter of this review
`docs/implementation/handoffs/reviewer/handoff_UCh_writer_plain_words_review_r1.md` (this file),
`docs/implementation/narratives/UCh_writer_plain_words.md` (rewritten from the planner's draft),
`docs/implementation/plans/UCh_writer_plain_words.md` (Tracker line, Review log entry),
`docs/implementation/backlog_uc_review/UCh_writer_plain_words.md` (new), `docs/implementation/backlog.md` (one line).
No production or test file touched; no probes (flow.md: no mutation regime); scratch copies only in `/tmp/uchrev`.
No commits.
