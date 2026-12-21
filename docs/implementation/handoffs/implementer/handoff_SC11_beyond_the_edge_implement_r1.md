---
plan: SC11_beyond_the_edge
role: implement
round: 1
state: BLOCKED
date: 2026-12-21
actor: codex
---

# SC11 implement r1 — blocked by plan perimeter and test contract

## ⚠ OWNER DECISIONS REQUIRED (0)
None. The coordinator can amend the plan's file perimeter and test instruction from the code evidence below.

## What was built
Framing validation can now accept a named allowance past each side of the turned frame. The pure allowance rule caps each margin by registered plate coverage or the 15% continuation minimum; clean-up off and perspective produce zero. The shared geometry cases cover negative origins, edge refusals, turns and straighten. The Rust pixel rule already returns negative coordinates; a case now proves it. The TypeScript geometry function understands the same allowance in its input while its old two-argument calls still use zero.

The saved photo's current allowance, outside pixels, composition view and needs-review transitions are **not built**. The phase must not be approved on this checkpoint.

## Tests → criterion rows
| Row | Test and result | Status |
|---|---|---|
| C1 (seven inputs) | `studio_cleanup::sc11_allowance_tests::sc11_c1a`…`g` | Passes at the unit boundary. |
| C2(a) | `composition::tests::c1c_validate` on the unchanged old rows | Passes. |
| C2(b) | `composition::tests::sc11_c2b_allowance_rows` on new shared cases | Passes at unit boundary; case file operation is separate pending C7 plan repair. |
| C3 pixel rule only | `composition::tests::sc11_c3_negative_pixel_origin` | Passes; the output render and audit rows C3(a)–(d) are uncovered. |
| C4–C6 | none | Uncovered. |
| C7(a) | Existing `geometry.test.ts` | Passes on its original 49 cases; it does not read the new allowance rows, so C7(a) is uncovered. |

## Assumptions
- `Allowance` is four finite fractions of the turned frame. A side with no named margin has zero. The shared case file puts the allowance inside `input.values` so the existing TypeScript call can read it without a third argument.
- With no registered wide plate, coverage is zero and the 15% continuation floor applies. Coverage from a registered plate still needs its analysis image extents.

## Deviations
- Compiler-required calls of the new `validate(values, frame, allowance)` signature touched `mechanisms/template.rs`, `services/history.rs`, `services/quick_framing.rs`, `infra/sqlite/store.rs` and `research/illustrator/place.rs`; each passes zero. They add no behavior.
- The plan's unchanged TypeScript case-file test cannot exercise new rows. It hardcodes 13 `validate` cases and five pixel/split cases, and always calls `validate(i.values, i.frame)`. Adding one new `pixel_rect` case first produced `expected 6 to be 5`. The new rows use `allowance_validate` and `allowance_pixel_rect` until a plan amendment permits updating that test.
- To finish C3, the studio stage must change in `crates/integrations/src/develop/mod.rs`, absent from the file perimeter. To finish C4 transactionally, `StoreTx` needs a way to mark `needs_review` and its SQLite implementation; `crates/core/src/ports/store.rs` is absent, and the listed SQLite edit is only a compiler-required signature edit. Calculating plate coverage also requires recording the analysis extents with registration, beyond the listed files. These are implementation scope changes, not construction edits. The implementer stopped at the scope fence.
- The SC11 tracker remains NOT_STARTED. No full closing gate was run.

## Files changed
`apps/desktop/src/features/compose/geometry.ts`; `crates/core/src/domain/composition.rs`; `crates/core/src/mechanisms/composition.rs`; `crates/core/src/mechanisms/composition_cases.json`; `crates/core/src/mechanisms/studio_cleanup.rs`; `crates/core/src/mechanisms/template.rs`; `crates/core/src/services/composition.rs`; `crates/core/src/services/history.rs`; `crates/core/src/services/quick_framing.rs`; `crates/infra/src/sqlite/store.rs`; `crates/research/src/illustrator/place.rs`; `docs/implementation/plans/SC11_beyond_the_edge.md`; this handoff. No mutation probes.

## Checkpoint SHA
The single `CHECKPOINT (not approved):` commit containing this handoff (self-reference; exact SHA is in the runner's commit record).

## Stamp
| Command | Result |
|---|---|
| `cargo test -p psm-core sc11_ --lib` | 9 passed |
| `cargo test -p psm-core composition --lib` | 14 passed |
| `cd apps/desktop && npx vitest run src/features/compose/__tests__/geometry.test.ts` | 49 passed |
| `cargo check -p psm-research` | passed |
| `cargo check -p psm-testkit` | passed |
| `cargo check -p psm-desktop` | passed |
| `cd apps/desktop && npm run typecheck` | passed |
| `cargo fmt --all -- --check` | passed |
| Full closing gate | not run; blocked before C3–C7 integration |

## Manual try-out
Run `cargo test -p psm-core sc11_ --lib` and `cargo test -p psm-core composition --lib`. These prove the partial allowance and validation logic. There is no app-visible beyond-the-edge workflow in this checkpoint.
