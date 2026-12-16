---
plan: UCi_trusted_fields
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-16
actor: opus
---
# Review — UCi_trusted_fields, round 1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. 34 rows read at their boundaries; review-mode checks green; H1–H8
hold. One plan contradiction (C9(d)) for the orchestrator to fold; five notes in the lane backlog.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.

## Gate
Tracker read `IMPLEMENTED`; checkpoints `643118eb` (U1), `31033058` (U2), `5b95e1f8` (closing) present in `git log`.

## Verified correct
- **Perimeter.** `git diff --stat 643118eb^ 5b95e1f8` = the declared files of both units plus the disclosed deviations
  (`research/src/api.rs`, `api_impl.rs`; `integrations/src/trust.rs` in U1; `infra/sqlite/ensure.rs` index
  `research_feedback_key_at`; 26 UI fixtures). `STATUS_uc_review.md` and the prompts are runner commits. Nothing
  undeclared.
- **Checks (Review mode, once, sequential):** `cargo test -p psm-core mechanisms::` 319/0 · `-p psm-research --test
  engine uci_` 10/0 · `-p psm-testkit --test suite -- research::` 161/0 · `-p psm-desktop --lib uci_tests` 4/0. The
  implementer's closing stamp (build, full workspace incl. `cr32_query_plans` re-run, clippy, fmt, typecheck, UI 2358)
  stands.
- **C1 / WR.** `review::is_trusted` / `waits_for_review` are the §5 WR formula verbatim. Tests a–e assert exact
  booleans on the real function; e covers accepted/typed/cleared × trusted/not.
- **C2.** Serde default empty on both slots (`#[serde(default)]` structs); research validation = list of strings
  (D-R13); writer validation against `text_keys` with the value's own `condition_report_key` (D-R12), refusal names
  the key. Export/import go through `export_value`/`import_value`. `trust::trusted_keys` intersects with `fill_keys`
  and the five texts (C2(e)). The Research settings screen saves by spreading the read block, so a save from today's
  screen keeps `trusted_keys`.
- **C3.** `derived_counts` now filters the form snapshot's definitions through WR with `ResearchService::trusted()`
  (live). Tests: 1 / 0 / 3 with overview state — each fails if trust were ignored or stored.
- **C4 / TR.** One SQL per key: the latest 100 by `at DESC, id DESC` among the four check actions; `trusted` excluded.
  6/10, 0/100 (window direction discriminated), 0/0.
- **C5.** `AttributeValueDto::of(v, def, &trusted)` uses WR; `From<Value>` the untrusted rule; command test goes over
  IPC (`research_trust_records` → `[{country, 6, 10}]`). `form_get`, `attribute_values_get` pass live trust.
- **C6 / PT.** `partition` withholds a low row only when WR says it waits; trusted conflicts are caught by the earlier
  prior branch and stay pending; a writer text at `low` is not trusted and stays withheld.
- **C7.** `confirm` reads trust once and passes it to its own preview and to the in-transaction recheck; a trust change
  after the popover → `SuggestionsChanged`, no publish run, no shop mutation (asserted).
- **C8.** `accept_all_with` adds only `is_trusted` to the skip list; `accept_all` = `accept_all_with(default)`; the
  existing callers' suites are green; the command passes `SettingsTrust` (same reader the test uses).
- **C9(a–c).** `accept_trusted_title` runs inside the confirming transaction after the recheck and before
  `PublishItem.title` is taken; writes accepted row (prior dropped), one `Trusted` feedback row, `items.title`; no
  history call (test: undo depth unchanged, shop title "Teak stool"). Low title (Check: note) and untrusted title stay
  suggested. Real writer path checked: a title over an existing human/shop title carries a prior (conflict) or is
  refused, so auto-acceptance applies only where no title stood — consistent with 08A §7B.4.
- **C10.** HA1 write path untouched; trusted suggestion replaced by a later write; accepted value not overwritten.
- **One predicate.** Grep of production `AiStatus::Suggested`: remaining uses are action preconditions (accept, keep
  previous, title clear), the writer's never-re-raise `reviewed`, the write table (HA1), property rules — none is a
  count or list of what waits for review.
- **Hard constraints.** H1: trusted values leave only inside a confirmed publish (the recorded confirmation). H4: the
  title acceptance is in the confirmation's transaction. H7: core holds generic keys and a port only. H8: commands
  read settings via `SettingsTrust` and call services; the rule lives in core. No live service in the suite.
- **Assumptions 1–8:** none contradicts 08A §7B, 08B MC-A10 amended or 08C §7A.5. Reported to the owner in the
  narrative (6 details-only, 7 reset clears trust, title conflicts).
- **Guide** 01–04 updated with the predicate, port, settings keys and change-impact row.

## Findings
None blocking.

**Plan lesson (for the orchestrator, not a finding).** UCi·C9(d)'s clause "the conflict is listed in the popover's
conflicts" contradicts WC4.8 and two must-stay-green rows in the same plan (`partition` skips every title). The test
asserts the rest of the row plus `waits_for_review == true`. Amend the row to "listed for review". Lesson: a criterion
that touches `product.title` in `partition` must be checked against WC4.8 at planning time.

## Notes written to backlog
`docs/implementation/backlog_uc_review/UCi_trusted_fields.md` (pointer line in `docs/implementation/backlog.md`):
- N1 C9(d) popover clause vs WC4.8 → orchestrator row amendment.
- N2 a `product.title` trust change between popover and Confirm is not refused (titles are in neither `n_withheld`
  nor conflict keys) → UCj / PT amendment.
- N3 the window's lists, badge and Accept-all keys keep their own rule until UCj → UCj must switch all three.
- N4 Reset research settings empties `research.trusted_keys` → UCj / owner.
- N5 a trusted title accepted at Confirm has no undo step and stays if the run fails (by contract) → narrative.

## Carry-forward
| Note | Destination |
|---|---|
| N1 | orchestrator (plan row wording) |
| N2, N3, N4 | UCj_trusted_fields UI phase |
| N5 | narrative only |

## Write perimeter (this session)
`docs/implementation/plans/UCi_trusted_fields.md` (Tracker line, Review log entry),
`docs/implementation/backlog.md` (one line), `docs/implementation/backlog_uc_review/UCi_trusted_fields.md` (new),
`docs/implementation/narratives/UCi_trusted_fields.md`, this handoff. No production or test file touched; no probes
(flow §4); no commits.
