---
plan: uc_1217
role: plan
round: 3
state: DONE
date: 2026-12-17
actor: Claude Opus 5.5 (pipeline-planner, implementation-planner doctrine; orchestrated)
---
# Usage corrections 2026-12-17 (lane `uc_1217`), round 3 — plan for UC29–UC30 (`UCp_writer_voice`)

**Summary.** One more milestone, `UCp_writer_voice` (depends on `UCo_check_and_points`), in the units format of
`plans/UCk_cutout_second_look.md`: U1 trusted research values as writer facts and the "New facts" hint (UC29, 4
criteria, 18 rows), U2 the shipped instruction written again, the one-time upgrade to version 3, the "Use it / Keep mine"
offer and the superlatives in the banned words (UC30, 5 criteria, 21 rows). **The new instruction's full text (English
and Swedish) is in the plan** (§The new instruction), with a paragraph-by-paragraph note of what changed against today's
text for the reviewer to read against `08C` §7B. Master plan `master_plan_uc_1217.md` gains §4.7 (names, test homes),
§5B (what planning found), §6 **WV** (WV.1–WV.7), §7 D22–D29, §8 UCp re-derivations, §9 rows UC29–UC30, §10 sequencing,
§12 tracker row, §13 log r3. Gate: intention map RATIFIED; `book/08C_publication_writer.md` (RATIFIED) carries §7B (E47),
`book/08A_research_agent.md` (RATIFIED) §7B, changelog E47; the corrections list carries UC29–UC30 for milestone UCp.
UCn–UCo plans unchanged (UCn, built and APPROVED on `feature/uc-2026-12-17`, keeps the trust switches; UCp's tests do
not depend on it, its try-out does).

Counts (computed from the plan file): 1 milestone, 2 units, 9 criteria (4 + 5), 39 rows (18 + 21); frontmatter
`difficulty: normal`, `projection: no`, no implementer line, `depends_on: UCo_check_and_points`. Above 8 criteria per
milestone for the lane's recorded reason (master plan §3); every unit ≤ 8.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing new needs the owner. Every point below sits inside the owner's decisions of E47 (listed in the r3 prompt) as a
mechanism contract or a delegated choice (D22–D29, each one sentence in the narrative's "Choices made for you"). One
**earlier** card stays open and is not re-raised: UCh owner card 1 (2026-12-16, the Santos rosewood example's ", adding"
/ ", bringing" against the post-check's `, <-ing>` pattern); see the third finding.

## Findings for the coordinator (technical)
- **The unedited owner needs no upgrade step (§5B).** His stored instruction is the shipped default (`text: None`;
  evidence §6), so replacing `INSTRUCTION_EN`/`_SV` reaches him directly. WV.5's version-3 step serves a stored copy equal
  to any earlier shipped text (`_V0`, `_V1`, the new `_V2`) and marks an edited one for the offer (`Instruction.
  newer_shipped`). "Use it" is the existing **Reset to default** command (it already keeps the replaced text among the
  earlier versions); "Keep mine" is one new command `writer_instruction_keep` (D25: without it the offer could never be
  dismissed by an owner who keeps his edit; the book names only "Use it").
- **One change reaches request and post-check (§5B).** `writer_input` sets each field's `fact`; `check_context` builds
  the post-check's facts from those flags, so WV.1 (`is_fact(decision, trusted)`, trust = `research.trusted_keys ∩
  fill_keys` from the live slot) is the whole of UC29's facts half. The review predicate's writer half is not reused
  (it concerns the writer's own texts). A trusted conflict counts as a fact (D22; medium/high conflicts already are).
- **UCh owner card 1 still open, and UCp raises its stakes.** The new voice asks for exactly the owner's style; example C
  ("…, adding 52 cm…", "…, bringing out the … grain") already trips WC5.5's `, <-ing>` pattern (pinned by `uch_c6c`), and
  the model will write such sentences more often now, each costing one rewrite or a "Check:" note. UCp changes neither
  the examples nor the pattern list, so it builds the same whichever way the card is answered; if the owner answers
  "adjust" or asks to drop `adding`/`bringing` from the participles, that is a small follow-up (`defaults.rs` example C
  or `postcheck.rs` `PARTICIPLES`, plus `uch_c6c`). Relay the existing card with this milestone's narrative if useful.
- **Two readings of the book the reviewer should check.** (1) D26: the instruction lets the photo note give colours
  (§7B.2 asks for the upholstery's colour; §7A.2 had limited the note to "what the piece is and its main features"). (2)
  D27: "how much the leaves add" may be said (§7B.2 "how leaves extend it", the owner's "adding 52 cm"; A29 had
  "measurements rarely"). Both are in the plan's change note.
- **"Perfect" was half-banned already** (`perfect for`, `perfekt för`): the new words replace those two phrases so one
  sentence gives one hit (`w2_c6b` stays green). Lists 44 → 62 words, 22 → 21 phrases (§4.7).
- **The hint needs a refresh path.** A trust switch emits no session event; WV.3 adds `['writer', 'status']` to UCj's
  `trustChanged()` (`reads.ts`). Row UCp·C4(d) asserts the kept key is invalidated.
- **Fixture grounding (rule 17).** No row depends on an external shape: the model is the research harness's `FakeModel`
  (scripted texts), the trust and rows are our own. One post-check subtlety is grounded in code: a year written "1960s" is
  never checked (`four_digit_runs`, `postcheck.rs` ~573), so C2 uses a bare "1960".
- **The texts were checked mechanically** against every existing guard that binds the shipped instruction
  (`cr17_c15a`, `uch_c1d`, `uch_c6d`, `uch_c6e`) and against C5(a)–(c)'s strings (planner script
  `/tmp/ucp_check/check.py` over the plan and `defaults.rs`; all pass; EN 1 222 words, SV 1 122, today's EN 1 076).
- **The owner's 12-17 data** (read only, `~/Downloads/session_manager-20261217-140931.db`): T1 (330) and Sd2 (321) hold
  country, years and wood as `ai`/`low`/`suggested`; Chd1 (322) has no country, years low, wood medium. The try-out uses
  them with the three trust switches on.
- **Re-derivations** (master plan §8, UCp): five `config.rs` tests (version 2 → 3), `uch_c5c` (counts), compile-only
  `new_facts: false` / `newer_shipped: false` in window fixtures; listed to stay green: the `defaults.rs` guards,
  `uch_c6c`, `uch_c2a`–`c2c`, `w2_writer_writes`, `uch_writer_note`, `w4_*`.
- **Master plan edits outside the listed sections** (small, additive, for consistency): the title (v3), the header r3
  line, §2 (book §7B/E47; earlier names; the UCp plan), §3 (the chain and UCp's frontmatter line).
- **Projection:** not planned (the prompt fixes `projection: no`). If the coordinator wants one anyway, the risk is WV.2
  (the shared run selection with NC) and WV.5 (the upgrade's interplay with UCh's WU).

## Files written (write perimeter: documents only; no code, no book, no commit; no archgraph in this repo)
- `docs/implementation/plans/UCp_writer_voice.md` (new)
- `docs/implementation/narratives/UCp_writer_voice.md` (new, draft)
- `docs/implementation/master_plan_uc_1217.md` (edited: title, header, §2, §3, new §4.7, new §5B, §6 WV, §7 D22–D29,
  §8 UCp, §9 two rows, §10, §12 one row, §13 one line)
- `docs/implementation/phases_uc_1217.txt` (edited: one header comment line, `UCp_writer_voice` appended)
- `docs/implementation/STATUS_uc_1217.md` (edited: one "Where things stand" entry, the UCp row)
- `docs/implementation/handoffs/reviewer/handoff_uc_1217_plan_r3.md` (this file)
Scratch outside the repo (not part of the lane): `/tmp/ucp_check/` (`check.py` and the section drafts pasted into the
master plan). Read only, outside the repo: `~/Downloads/session_manager-20261217-140931.db`.
Not touched: the build worktree `../Photo-Session-Manager-uc2`, the UCn/UCk/UCl/UCm/UCo plans, other roles' prompts and
handoffs (`prompts/reviewer/uc_1217_plan_r3.md` was already untracked when the session began), the book,
`docs/implementation/corrections_2026-12-17.md`.
