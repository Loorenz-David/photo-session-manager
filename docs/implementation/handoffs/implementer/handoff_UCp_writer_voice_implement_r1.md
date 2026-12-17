---
plan: UCp_writer_voice
role: implement
round: 1
state: DONE
date: 2026-12-17
actor: claude-opus-5.5 (pipeline-implementer)
---
# Handoff — UCp_writer_voice, implement r1

Gate: intention RATIFIED; `plans/UCo_check_and_points.md` Tracker APPROVED; UCp was NOT_STARTED → now IMPLEMENTED.

## What was built
- **Trusted research values are facts for the writer (UC29).** When the owner has switched a field to "Doesn't need my
  approval" (and research fills it), its research value is a fact the writer may state, at any confidence: the request
  marks it `fact: true` and the post-check accepts it (a trusted "1960s" lets the text say 1960). An untrusted, unchecked
  low value still stays out; a cleared one stays out even when trusted; trust on a field research does not fill has no
  effect.
- **"New facts since the texts were written · Write texts".** When a value the texts left out (it was there, but not a
  fact) becomes a fact, by acceptance or by trust, the writer block in AI review shows this line with a Write texts
  button; nothing rewrites by itself. It does not show while the writer is writing, before any texts were written, for a
  value typed later into an empty field, after the texts are written again, or once the trust is switched off again.
  With changed notes too, both lines show, each with its button. A trust switch now re-reads the writer status, so the
  line appears without reopening the item.
- **The publisher's voice (UC30).** The shipped instruction, English and Swedish, is the plan's new text, word for word:
  provenance first, the wood, its colours and the shapes that give it character, the restoration "by our team", one use
  sentence (for a single piece too); warm, precise, never hype; every safety rule kept. The title formulas gain "the
  detail is preferably a colour or a feature a buyer searches for". The previous texts are frozen as `_V2`.
- **Upgrade and offer.** A stored instruction equal to any earlier shipped text follows the new one once; an edited one
  is kept and Settings › Writer shows "A new shipped instruction is available · Use it · Keep mine". Use it is Reset to
  default (the owner's text kept among the earlier versions); Keep mine keeps the text and hides the line. The offer
  never travels in an exported file.
- **Superlatives are banned words.** gorgeous, perfect, perfectly, amazing, breathtaking, spectacular, magnificent,
  superb, flawless, finest, masterpiece, underbar, underbart, magnifik, perfekt, perfekta, makalös, vackraste, and the
  phrase "most beautiful"; "perfect for" / "perfekt för" are now covered by the words (one hit, not two).

## Tests → criterion rows
| Row | Test |
|---|---|
| C1(a) | `crates/research/tests/engine/ucp_writer_voice.rs` `ucp_c1a_a_trusted_low_value_is_a_fact` |
| C1(b) | `ucp_c1b_an_untrusted_low_value_is_no_fact` |
| C1(c) | `ucp_c1c_trust_without_the_fill_key_has_no_effect` |
| C1(d) | `ucp_c1d_a_cleared_trusted_value_stays_out` |
| C1(e) | `ucp_c1e_an_untrusted_medium_value_is_a_fact` |
| C1(f) | `crates/research/src/writer/input.rs` `ucp_c1f_is_fact_for_every_decision_with_and_without_trust` (12 variants × 2) |
| C2(a) | `ucp_c2a_the_post_check_accepts_a_trusted_year` |
| C2(b) | `ucp_c2b_an_untrusted_low_year_is_still_a_hit` |
| C3(a–f) | `ucp_c3a_…`, `ucp_c3b_…`, `ucp_c3c_…`, `ucp_c3d_…`, `ucp_c3e_…`, `ucp_c3f_…` |
| C4(a–d) | `apps/desktop/src/features/form/__tests__/ucp_new_facts_hint.test.tsx` `ucp_c4a_…`–`ucp_c4d_…` |
| C5(a) | `crates/research/src/writer/defaults.rs` `ucp_c5a_the_english_instruction_holds_the_publishers_voice` |
| C5(b) | `ucp_c5b_the_english_instruction_lifts_the_four_bans` |
| C5(c) | `ucp_c5c_the_swedish_instruction_holds_the_same_in_swedish` |
| C5(d) | existing `cr17_c15a_…`, `uch_c1d_…`, `uch_c6d_…`, `uch_c6e_…`, unchanged and green |
| C5(e) | `ucp_c5e_the_title_formulas_hold_the_detail_line` |
| C6(a–d) | `ucp_writer_voice.rs` `ucp_c6a_…`–`ucp_c6d_…` |
| C7(a–d) | `crates/research/src/writer/config.rs` `ucp_c7a_…`–`ucp_c7d_…` |
| C8(a) | `config.rs` `ucp_c8a_a_save_keeps_the_offer_use_it_and_keep_mine_end_it` |
| C8(b) | `config.rs` `ucp_c8b_the_offer_never_travels_with_export_and_import` |
| C8(c) | `apps/desktop/src-tauri/src/lib.rs` `ucp_c8c_keep_mine_hides_the_offer` |
| C8(d–e) | `apps/desktop/src/features/settings/__tests__/ucp_instruction_offer.test.tsx` `ucp_c8d_…` (×2), `ucp_c8e_…` |
| C9(a) | `crates/research/src/writer/postcheck.rs` `ucp_c9a_each_superlative_is_a_hit_naming_it` |
| C9(b) | `ucp_c9b_one_hit_for_the_old_perfect_phrases_and_in_any_case` |
| C9(c) | existing `uch_c6c_every_shipped_example_passes_its_own_post_check`, unchanged and green |

## Assumptions
- A1 The delegated helper: a free `written_input(conn, runs)` (NC's run selection) and a private
  `since_written(item_id, runs) -> (note_changed, new_facts)` that reads both in one transaction.
- A2 `Instruction.newer_shipped` is `#[serde(default)]` at struct level and skipped from the stored slot when false.
- A3 The offer line sits below the "Instruction (<language>)" label; Use it is an `outline` button, Keep mine `ghost`,
  both small and disabled while another instruction action runs; no new colour.
- A4 `keep_instruction` on a language with no stored entry does nothing (it creates none).
- A5 The version-3 step marks `newer_shipped` for every stored language whose text is still the owner's (WV.5 "each
  language"), not only English and Swedish.
- A6 C9(a) also asserts the phrase "most beautiful" (one hit, same detail form) beside the 18 words.
- A7 In the engine tests "the photographer accepts ERA" is the stored row at `ai` + `accepted` (the state `decision`
  reads); "types 1960s" is a `human` row.
- A8 The tracker actor is written `opus` (the session's real model), as the previous UCo close did; the prompt template
  says `codex`.

## Deviations
None from the plan. Declared re-derivations (master plan §8 UCp), exactly:
- `config.rs` `w2_c1a_the_defaults_are_the_master_plans_list` `"defaults_version": 2` → `3`;
  `cr17_c14a_missing_in_text_is_a_note_by_default` `== 2` → `== 3`; `cr17_c14b_…`, `uch_c3a_…`, `uch_c3e_…`
  `read.defaults_version` 2 → 3 (all other assertions unchanged; `uch_c3e` still keeps 60/120/45).
- `postcheck.rs` `uch_c5c_the_lists_hold_44_words_and_22_phrases` → `uch_c5c_the_lists_hold_62_words_and_21_phrases`
  (44/22 → 62/21). `w2_c6b_…` unchanged and green.
- Compile-only: three `Instruction { … }` literals in `config.rs` tests and Tauri `settings_of` gain
  `newer_shipped: false`; `new_facts: false` in the `WriterStatus` fixtures of `a24_writer_visibility`,
  `cr3_mentions_ui`, `uch_note_hint`, `w3_writer_panel`, `w3_writer_review`, `w5_carried` (form) and
  `w3_writer_triggers` (sessions); `newer_shipped: false` in the instruction fixtures of `cr34_ai_filters`,
  `ucj_trust_switches`, `w4_writer_settings`.
- Must-stay-green list checked: `uch_writer` 9/9 (`uch_c2b`/`c2c` upgraded on read, same outcome), `w2_writer_writes`
  20/20, `uch_writer_note` 5/5, `w4_writer_settings.test.tsx`, `w4_c3a_…`. No other test changed outcome.

## Files changed
Declared write perimeter (all within the plan's U1/U2 Files):
- U1: `crates/research/src/writer/{input.rs, api.rs}`, `crates/research/tests/engine/{main.rs, ucp_writer_voice.rs (new)}`,
  `apps/desktop/src-tauri/src/commands/writer.rs`, `apps/desktop/src/services/bindings.ts`,
  `apps/desktop/src/features/form/{WriterBlock.tsx, writerWords.ts}`, `apps/desktop/src/lib/query/reads.ts`,
  `apps/desktop/src/features/form/__tests__/{ucp_new_facts_hint.test.tsx (new), a24_writer_visibility.test.tsx,
  cr3_mentions_ui.test.tsx, uch_note_hint.test.tsx, w3_writer_panel.test.tsx, w3_writer_review.test.tsx,
  w5_carried.test.tsx}`, `apps/desktop/src/features/sessions/__tests__/w3_writer_triggers.test.tsx`,
  `docs/guide/{01_product.md, 02_architecture.md, 04_change_impact.md}`.
- U2: `crates/research/src/writer/{defaults.rs, config.rs, postcheck.rs}`, `crates/research/tests/engine/ucp_writer_voice.rs`,
  `apps/desktop/src-tauri/src/{commands/writer.rs, lib.rs}`, `apps/desktop/src/services/{writer.ts, bindings.ts}`,
  `apps/desktop/src/lib/query/readGuard.ts`, `apps/desktop/src/features/settings/WriterInstruction.tsx`,
  `apps/desktop/src/features/settings/__tests__/{ucp_instruction_offer.test.tsx (new), cr34_ai_filters.test.tsx,
  ucj_trust_switches.test.tsx, w4_writer_settings.test.tsx}`, `docs/guide/{01_product.md, 02_architecture.md,
  04_change_impact.md}`.
- Close: `docs/implementation/plans/UCp_writer_voice.md` (Tracker line, Review log), this handoff.
No archgraph or other tool-recorded state. No mutation-probe files (flow.md: no mutation regime).

## Checkpoint SHA
- U1: `f0202d29` — CHECKPOINT (not approved): UCp U1
- U2: `160827f9` — CHECKPOINT (not approved): UCp U2
- Close: the commit after these (plan Tracker + Review log + this handoff).

## Stamp
| Command | Result |
|---|---|
| `cd apps/desktop && npm run build` | ✓ built |
| `cargo test --workspace --no-fail-fast` | all green except `psm-testkit --test suite` 2842 passed, 3 failed: `ucn_settings_log::ucn_c4a/b/c` panicked in `testkit/src/isolation.rs:32` "start the isolated test process: Bad file descriptor" (the child-process spawn, after the shell moved the long run to the background; the same flake the UCo close recorded). Re-run alone in the foreground: `cargo test -p psm-testkit --test suite ucn_settings_log::` 3/3 ok. Research engine 803, desktop 173, research lib 360 ok. |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `cd apps/desktop && npm run typecheck` | clean |
| `npm test` | 351 files, 2457 tests passed |

## Manual try-out
The prose itself needs the dev Mac with an OpenAI key (plan §Manual try-out). Short version:
1. Settings › Research: switch **Doesn't need my approval** on for Country, Years and Wood.
2. Open an item whose texts were written while those values were unchecked low suggestions (on the 12-17 data:
   T1-171226, Sd2-171226). AI review shows "New facts since the texts were written · Write texts". Press **Write
   texts**: the description should open with a provenance sentence ("Made in Denmark during the 1960-1970s."), name the
   teak and a colour, and end with one sentence on what it is good for; no "stunning", "gorgeous" or "perfect".
3. Switch the trust off again: the line goes away without reopening the item.
4. Settings › Writer › **Preview what is sent**: the instruction says "The shop's own texts in the examples below are the
   voice to follow".
5. With an edited instruction (yours): Settings › Writer shows "A new shipped instruction is available · Use it · Keep
   mine". **Use it** puts the new one in place and keeps yours under Earlier versions; **Keep mine** hides the line.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
