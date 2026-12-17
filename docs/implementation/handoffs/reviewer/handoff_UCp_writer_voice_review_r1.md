---
plan: UCp_writer_voice
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-17
actor: opus
---
# Handoff — UCp_writer_voice, review r1

Gate: tracker read `IMPLEMENTED`; checkpoints `f0202d29` (U1), `160827f9` (U2) and close `32cdce7d` exist in `git log`.
Process authority: `docs/process/flow.md` (no mutation probes; blocking only B1–B4). No production file was edited, not even
temporarily; no probe files.

## Verified correct
- **Perimeter.** `git diff --stat f0202d29^ 160827f9` = 31 files, exactly U1 + U2 **Files** plus the compile-only fixtures
  §8 names (seven `WriterStatus` fixtures, three instruction fixtures). Close commit = plan + implementer handoff only.
- **WV.1 (C1, C2).** `input::is_fact(decision, trusted)`: `Empty`/`Dismissed` false, `Unchecked(Some(Low))` = `trusted`,
  all else true; its only caller passes `trust::trusted_keys(&self.settings(), settings).research.contains(key)` (trust ∩
  fill keys, live research slot). The input's `decision` code is unchanged; `check_context` (fact flags) unchanged, so the
  post-check follows. Tests: C1(a–e) read the run's stored `input_snapshot`; C1(f) enumerates all 12 variants × 2; C2(a)
  and C2(b) run the same scripted answer with and without trust (no `years` hit vs exactly one, exact detail).
- **WV.2 (C3).** `written_input` is NC's selection moved verbatim; `since_written` reads both hints in one transaction with
  the live trust, skips entries with `fact != false` or `value: null` (D23), and evaluates `is_fact(note::decision(row,
  feedback), trusted)` on current state. NC unchanged (`uch_writer_note` 5/5). C3(a–f) each drive a real transition through
  `WriterApi::status`.
- **WV.3 (C4).** The line shows only when not queued/running, after "Notes changed"; its button runs the existing
  `writeTexts` (`writerRequest(sessionId, 'write_texts')`). `trustChanged()` adds `['writer','status']`; C4(d) observes the
  real query client's invalidation.
- **WV.4 (C5, C6).** Reviewer script: `INSTRUCTION_EN_V2` / `_SV_V2` source bodies are byte-identical to the base's
  (`f0202d29^`) `INSTRUCTION_EN` / `_SV`; the new `INSTRUCTION_EN` (7296 chars) / `_SV` (7231) equal the plan's code
  blocks joined by `"\n\n"`. Title formulas carry the detail line. C5(d)'s four existing guards green unchanged. C6(a–d)
  assert the real request's instruction prefix.
- **WV.5 (C7).** `from_slot`: `< 1` step, `< 2` step (lengths and `_V1`, now properly guarded so a version-2 slot keeps
  60/120/45), then follow `_V0`/`_V1`/`_V2` (trimmed), mark each remaining `Some` text `newer_shipped`, set 3; a slot at 3
  is read as stored.
- **WV.6 (C8).** `saved_over` takes the flag from the stored slot only, false when the text is `None`;
  `reset_instruction` clears it and keeps the old text as the newest version; `keep_instruction` clears only the flag;
  export/import clear it; `settings_of` ignores the DTO flag. `writer_instruction_keep` mirrors `writer_instruction_reset`
  (language check, `stored`, `keep_instruction`, `save_slot`; thin, H8), registered in `collect_commands!` and the test
  handler list; `bindings.ts` clean after `export_bindings`. C8(c) exercises the real command incl. refusal with the slot
  unchanged; C8(d–e) the offer DOM and calls.
- **WV.7 (C9).** 18 words appended, `perfect for`/`perfekt för` removed, `most beautiful` appended: 62 / 21, exactly §4.7.
- **Re-derivations** exactly master plan §8 UCp; no other test changed outcome.
- **Assumptions A1–A8** all inside the plan's delegated choices or the book (none contradicts 08C §7B); told to the owner
  in the narrative.
- **H1–H8** hold: no external write, no RAW, logic in `psm-research`, Tauri command thin, no platform concept in core.
- **Checks (reviewer run, tree `32cdce7d`, one cargo command at a time):** `cargo test -p psm-research --lib writer::` 135
  ok; `--test engine` `ucp_writer_voice::` `uch_writer::` `w2_writer_writes::` `w2_writer_run::` `uci_trust::` 75 ok;
  `psm-testkit --test suite research::uch_writer_note::` 5 ok; `psm-desktop` `ucp_c8c…` + `w4_` + `export_bindings` 12
  ok, tree clean after; `cargo fmt --check` clean; `cargo clippy --workspace --all-targets -D warnings` clean; vitest on the
  9 touched form/sessions files + all of `features/settings/__tests__/` 76 files / 465 tests ok; `npm run typecheck`
  clean. The implementer's full-suite stamp stands (same code tree; the close commit is docs only; its `ucn_settings_log`
  spawn flake was re-run green alone).

## Findings
None blocking (no B1–B4).

## Notes written to backlog
`docs/implementation/backlog_uc_1217/UCp_writer_voice.md`: R1 D22 (trusted conflict is a fact) holds by construction, no
row of its own; R2 C4(c) does not assert the order of the two lines; R3 the version-3 step runs in memory until the next
save, so a future version 4 must keep it; R4 the new voice invites the `, <-ing>` rewrite (owner card UCh-1); R5 the
implementer prompt template names the actor `codex`.

## Lessons for the plans
- A contract decision with no row (D22) should either get a row or be marked "by construction" in the plan, so the
  reviewer need not re-derive it.
- "After (the other line)" in a contract is an observable order; if it matters, the row should say so.

## Write perimeter (this session)
`docs/implementation/plans/UCp_writer_voice.md` (Tracker line, Review log entry),
`docs/implementation/narratives/UCp_writer_voice.md` (completed from the planner's draft),
`docs/implementation/backlog_uc_1217/UCp_writer_voice.md` (new), this handoff. No code, no tool-recorded state.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
