---
plan: NE19_chart_card
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-21
actor: opus
---
# NE19_chart_card — review r1

Gate: the Tracker line read `IMPLEMENTED`, and checkpoint `568e2edf` is in `git log` on `feature/native-development`. Passed.
Review history: this is the first round, so nothing was settled before it.

## Verified correct
- **Perimeter.** `git show --stat 568e2edf` lists 21 paths. They equal the handoff's declared files: the plan's UI files, the
  declared additive backend deviations (`commands/looks.rs`, `domain/develop.rs`, `mechanisms/chart.rs`,
  `services/develop.rs`, `sqlite/develop.rs`, regenerated `bindings.ts`), the `created_at: None` literals the compiler required
  (`readiness.rs` test helper and five `native/` suite files), the NE11 card assertion, two guide files, and the plan. Nothing is
  missing and nothing is extra. The deviations are needed by C1(a) ("with its date") and C3(b) ("reference | measured"). They
  only add data and are disclosed.
- **Checks (reviewer run).** vitest `ne19_baseline_card`, `ne19_chart_dialog` and `ne11_looks_list`: 16/16. `npm run typecheck`:
  ok. `cargo test -p psm-testkit --test suite native::`: 162 passed. `cargo test -p psm-core --lib`: 374 passed. `cargo clippy
  --workspace --all-targets -- -D warnings`: ok. `cargo fmt --all -- --check`: ok. The implementer's full-suite stamp stands:
  the 36 known child-process failures from the background run were re-run in the foreground and passed, and none are in
  modules this diff touches.
- **C1(a).** `baselineLine` gives "Calibrated <medium date> · ΔE mean x.x · max y.y". It gives "Not calibrated" when ΔE is null.
  `created_at` is in ms: `put_baseline` writes it from `clock.now_ms()` and returns it, and `baseline_read` selects it. One button
  per card matches the design board (`10K_looks.dc.html` l.48). The test asserts the exact line for both rows, the button and the
  note, and also covers the case with no baselines at all.
- **C2(a).** A choice is enabled iff `develop_get(...).source === 'native'`. A Capture One photo is disabled and shows "Develop it
  natively first". The test checks all three photos and confirms that clicking the disabled one opens no stage.
- **C2(b).** `patchSquares` interpolates bilinearly over the corners `a,b,c,d` = patch 1, 6, 24, 19. This is the same convention
  as `mechanisms/chart.rs::patch_centres`. The window is 0.3…0.7 of each cell in a 4 × 6 grid. The test works out all 96 square
  corners independently from the book's formula, at the start, after placing, and after one more drag, so it would fail on a
  wrong grid, window, order or a stale overlay.
- **C2(c).** The preview is the source frame without the perspective warp, which NE16 applies only to outputs. So fractions of
  the drawn box are fractions of the source frame. The test places a chart turned a quarter and asserts one call with photo 102,
  the four fractions in placed order to 1e-9, and edition `'2014'`.
- **C3(a).** "Within" requires mean ≤ 2.0 **and** max ≤ 4.0. Save is enabled either way. The tests cover 1.4/3.2 → within,
  2.6/5.0 → above, and 1.2/4.3 (max over the limit on its own) → above.
- **C3(b).** There are 24 `li` elements in chart order with names. ΔE is shown with `toFixed(1)`, and the test checks each value
  with a per-patch regex. The swatches are linear sRGB encoded to 8-bit sRGB, and the test checks exact rgb strings for the
  reference and measured swatches. `corrected` = `M·(scale·sample)`, the same quantity `evaluate` scores.
- **C4(a).** `chartConfirm('tok-77')` is called exactly once. The dialog closes, the toast text is verbatim, and the card row
  re-renders through `qk.baselines()`.
- **C4(b).** After Place again, a fresh Measure and Cancel, there are no `chartConfirm` calls and no toast.
- **C5(a).** A `ServiceError` with code `perspective_invalid` (whose message differs from the UI text) produces the exact
  sentence in `role=alert`, with the handles and squares shown again and no patches. This proves the code → text mapping.
- **Recipe safety.** `resolve` builds `ResolvedBaseline` from the matrix, LUT digest and tone curve only. `created_at` can never
  move a recipe hash or render key.
- **Hard constraints.** H1: the only write is the person's explicit Save. H2: no RAW is touched. H3: pixel work stays in the
  engine. H4: the confirm is still NE18's single put. H5 and H6 are not affected. H7: no platform concept was added to core
  (`camera_key` already existed), and the grep for `objc2_core_image|objc2_vision|CIRAW|VNGenerate` in core/infra/
  integrations/src-tauri is clean. H8: the DTO conversions are thin. No new `services/*.ts` export was added, so the read guard
  is unchanged. No secrets and no live services.
- **Assumptions.** I read all nine. None contradicts the intention. Two are delegated choices (edition hidden, swatch
  rendering). The single card button follows the design board. The others are presentation, and the narrative lists them for
  the owner.
- **Guide.** `01_product.md` and `02_architecture.md` describe the card, the dialog, and the two new fields.

## Findings
None blocking.

## Notes written to backlog
1. Only the dialog refreshes the card's baselines. The bridge's `looks_changed` does not re-read `qk.baselines()`, so another
   writer would leave the card stale. Routed to SC7/SC8.
2. If the person cancels while it says "Measuring…" and quickly reopens the dialog, the late `chartMeasure` answer lands on the
   new dialog's step. A request id or an `open` guard would drop it. Routed to SC8.

Carried forward from NE18's projection (N1, re-measuring with the new baseline): it cannot be done from the card, because
Measure always develops without a baseline. It remains the orchestrator's item, to be met by class-C `develop_check` or a
later tool. It is listed under "Not yet" in the narrative.

## Lessons for the plans
- C1(a) said "one camera without a baseline", but `baselines_list` only lists cameras that have a revision. A plan row should
  name the read it relies on, or ask for the read to change.
- The plan's Files list was UI-only, but C1(a) and C3(b) needed data the NE18 boundary did not return. A screen phase's rows
  should be checked against the DTOs of the phase it depends on when the plan is written.

## Probe declaration
I made no production edits and ran no mutation probes (flow.md §4). Files written: this handoff,
`docs/implementation/plans/NE19_chart_card.md` (Tracker line and Review log), `docs/implementation/backlog.md` (one appended
entry), and `docs/implementation/narratives/NE19_chart_card.md`.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
