---
plan: CR20_split_reframe_and_set_photos
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-06
actor: opus
---
# CR20 — Split reframe, and a set's own photos — review r1

Verdict **APPROVED_WITH_NOTES**. First review of the milestone (2 units, 10 criteria, 28 rows). Gate held: tracker
`IMPLEMENTED`, checkpoints `2b7439ef` (U1), `dab30954` (U2) and closing `d49bbf95` in `git log`; tree clean at `2a673a64`.
No blocking finding (B1–B4). Six notes, all to the backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Verified correct
- **Perimeter.** `git diff --stat 2b7439ef^ dab30954` = 30 paths, equal to the handoff's declared files (U1 + U2,
  including the construction-only TS fixtures and `p01_storage_identity.rs`). No extra or missing path.
- **Checks (plan Review mode, once each, clean tree `2a673a64`).**
  `cargo test -p psm-testkit --test suite -- cr20_split_reframe:: cr20_set_photos::` → 24 passed, 0 failed.
  `cd apps/desktop && npx vitest run src/features/settings` → 39 files / 218 tests passed.
  The implementer's closing stamp on `dab30954` (npm build, `cargo test --workspace` 1959 suite, clippy, fmt, sidecar 5/5,
  typecheck, npm test 214/1561) stands: the closing commit changed docs only.
- **FR2 (`adopt_frame_tx`).** Every `ok` branch that writes `frame_w/frame_h` writes a rect valid on the new frame: first
  frame (`fitted` after `first_rect` / pending zoom), P58 provisional (`fitted` in place of bare `refit_rect`), P58
  turned default (`default_rect` on the new frame), compatible master (new rect `UPDATE`). `fitted` returns the values
  unchanged when `validate` is Ok, so a valid rect stays bit-identical (C1(c)). The `needs_review` branch keeps its rect
  (Assumption 1), consistent with 10D MC-27 ("old rect mapped proportionally for confirmation … nothing is cropped
  silently"); the Mac editor enters such a photo re-fitted.
- **FR3.** `carry` fits held values to the photo's stored frame inside its transaction and carries unfitted only when no
  frame exists (FR2 fits at the first frame). QF4 (d) fits to the photo's frame before `set_at_revision`; reset unchanged.
- **FR4.** `repair_compositions`: `state='ok'`, known frame and rect, failing `validate` → `x,y,w,h` only, one transaction;
  called after `backfill_compositions` at App build; `composition.repaired count=<n>` only when n ≥ 1.
- **OP2.** `entry_container` is the only place a set's `example_file`/`name`/`description` enters a container; the rules
  view reads the change row only for `own_*` flags. Every reader presents `example_path` from `example_file` (Assumption 4
  verified at commands/templates.rs:231, template_rules.rs:279, template_comparisons.rs:73, templates.rs:38).
- **OP3/OP4.** `rule_shot_set` keeps the three stored values (`change_of(…, stored)`); `kept` counts them; an empty row is
  dropped. Copies are removed on reset, second replace (old after commit; the new copy on failure), `rule_delete` and
  type-container removal (port returns every orphaned file). No other code path rewrites `rule.changes`.
- **OP5.** Type card in a set: name/description write the set's own via `templateRuleTypeLabelSet`, keeping the other
  field's own value; placeholders are the Original's; "Use the Original's photo" only while `own_example` and not left
  out; add tile "Add shot to {display_name}".
- **Rows.** All 28 rows have one test at the boundary the row names, asserting the exact outcome, and each fails on a
  wrong outcome. U1: recorded red baseline (10 of 12 red before the fix; the two green rows are the "valid stays
  untouched" rows C1(c), C5(b)). U2 by reading: C6(a)/C8(b) compare served bytes of differently coloured sources, C8 rows
  assert file absence, C9(a) drops the columns first, C10 asserts the exact command arguments. C2(a) calls `carry`
  directly (Assumption 2, verified: `exposure_observed` creates the exposure and carries in one call). C6(b) asserts
  `example_file` of the core view the command presents.
- **Assumptions 1–7.** None contradicts the intention; reported to the owner in the narrative.
- **H1–H8.** No external write, no RAW touched, no new pixel work (example copies use the existing `copy_example`),
  steps idempotent (C5(c): second start repairs nothing), no device/platform names in core, Tauri commands thin.
- **Guide (flow §7A).** `02_architecture.md`, `04_change_impact.md`, `05_working.md` updated for FR and OP.

## Findings
None blocking.

## Notes written to backlog
To `docs/implementation/backlog_corrections/CR20_split_reframe_and_set_photos.md` (the plan's named location):
- N1 (plan) C2(a)'s late-match carry of a held framing cannot happen through a public path; the late-match carry is
  effectively dead for revision ≥ 1.
- N2 (plan) `master_plan_corrections.md` §6 v12 says the Original's tile reads "Add shot"; plan C10(d) and code say
  "Add container".
- N3 The description button on a set's type card reads "filled" whenever the Original has a description.
- N4 Typing the Original's exact name into a set's name field stores it as the set's own ("Changed").
- N5 (process) U2 has no red baseline; the tests discriminate by reading.
- N6 (plan lessons) U1's command stem `cr16_framing_on_the_quick_picture::` does not exist (`cr16_quick_framing::`);
  "earlier tests changed: none" missed `cr9_c9c`, which RE4 v12 necessarily changes.

## Lessons for the plans
- Derive test stems from `crates/testkit/tests/suite/main.rs`, never from memory (N6).
- When an amendment replaces an earlier UI rule (RE4 → OP5), list the earlier test asserting the old rule under
  "Earlier tests expected to change" (N6).
- A row's input should be producible through a public path; check the call order (N1).

## Write perimeter
- `docs/implementation/plans/CR20_split_reframe_and_set_photos.md` (Tracker line → APPROVED; Review log entry).
- `docs/implementation/backlog_corrections/CR20_split_reframe_and_set_photos.md` (new).
- `docs/implementation/narratives/CR20_split_reframe_and_set_photos.md` (new).
- This handoff.
- No production or test file edited; no probes; nothing committed (the runner commits).
