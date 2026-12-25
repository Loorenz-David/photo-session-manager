---
plan: DS14_sequence_on_phone
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-25
actor: Claude Opus 5.6 (pipeline-reviewer)
---

# DS14_sequence_on_phone review r1

**Gate:** passed. The tracker read IMPLEMENTED, and checkpoint `db54656c` is in `git log`.

## Verified correct

- **Perimeter.** `git show --stat db54656c` lists 34 paths, equal to the handoff's declared files. The files outside the plan's list
  (`predict.ts`, `wire.rs`, the callers' tests, the deleted `cr34_list_step.test.tsx`) are declared and needed for the removal.
- **Checks I ran**, on the committed tree:

  | Command | Result |
  |---|---|
  | `npm run typecheck` | exit 0 |
  | `npx vitest run src/phone src/lib/query src/lib/measuring src/features/measuring` | 85 files, 688/688 |
  | `cargo test -p psm-testkit --test suite -- cr24_phone_start:: mg6_phone:: cr25_rule_units:: cr28_kept_views:: ds12_sequence::` | 83/83 |
  | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
  | `cargo fmt --all -- --check` | exit 0 |

  I did not re-run the full suites. The implementer's stamp stands: 105 failures, all in the known camera modules, which pass alone
  (158/158), and one `p33_split_grid` timing flake, 7/7 alone.
- **C1, C2.** `sessionAnswer` marks the start with its session, then `goOn` keeps the snapshot and opens the page on the answered run;
  the page does not ask to join it. `session` opens nothing more. The tests assert the start's exact body, the page shown, no
  `measuring/open`, and no set-fields step. C2(b) goes through the real New item sheet.
- **C3.** The page draws the Mac's list (`measuringProperties`) and adds nothing; which fields are in it is DS12's rule. Open session
  shows only on a `new_session` run with `empty_count` 0 and nothing blocking, the Mac's own condition. The tests check the exact
  labels, the `continue` and `done` requests, and that a tool run keeps Continue to measure.
- **C4.** `held` needs `origin === 'new_session'` and a non-empty `blocking`. The test walks grey with "Still needed: Depth" →
  enabled, and a tool run with the same missing value reads Done, enabled.
- **C5.** ‹ posts `leave` with the run and closes to the photos on both pages, with no `back`. In the refusal test the snapshot has
  nothing blocking, so the names shown can only come from the refusal. The real Mac's sentence is pinned by `ds12_c6b`.
- **C6.** The row follows the feed both ways. One tap sends one `sequence` with `dimensions_to_take` and a request id.
- **C7.** Tested over the real phone server with a measuring runtime: page, `new_session` run and active session; the existing
  session reused with counts unchanged; a remote item refused 409 `remote_item` with nothing switched and no run.
- **Re-derivations.** Each changed older test has its old and new outcome in the handoff, and MC-MT15 supports them. No remaining
  assertion was loosened. The deleted `cr34_list_step` tested only the component that went.
- **Assumptions.** None contradicts the intention. Assumption 1 (‹ leaves from every page) is MC-MT15's own sentence; its
  consequence is note 1.
- **H1–H8.** Hold. No shop write and no core change; the Open session gate stays in the service, and the phone only shows it.
- **Guide.** The three named files are updated and match the code.

## Findings

None blocking.

## Notes written to backlog

By reading; none was tried on a phone.
1. While a required dimension is missing, the phone has no way back to Properties.
2. Text typed on the card but not yet sent is not flushed by a grey Open session or by ‹. Whether iOS drops the focus first is unknown;
   the narrative asks the owner to try it.
3. The New item sheet's button still reads "Start shooting".
4. The phone's `fields` routes and the page's `back` action have no phone caller now, and one Rust comment is stale.
5. The phone parses the missing names out of a sentence, where the Mac reads `data.labels`.

**Lesson for the plans:** when a plan changes where a back button leads, it should say how the page behind it is reached afterwards.

**Probes:** none. No production or test file was edited. Files written: this handoff, the plan's Tracker line and Review log,
`docs/implementation/backlog.md`, and the narrative.

## ⚠ OWNER DECISIONS REQUIRED (0)

None.
