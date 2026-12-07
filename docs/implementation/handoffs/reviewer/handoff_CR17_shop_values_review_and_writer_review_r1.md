---
plan: CR17_shop_values_review_and_writer
role: review
round: 1
verdict: APPROVED_WITH_NOTES
state: DONE
date: 2026-12-01
actor: opus
---
# CR17 — The shop's values, the instant review page and the publisher's rules — review r1

**Verdict: APPROVED_WITH_NOTES.** No B1–B4 finding. Six notes, none blocking.

## Gate
- Tracker line read `IMPLEMENTED (2026-12-01, codex)`; checkpoints `91b468dc` (U1), `5619be0f` (U2), `c8f2d2a1` (U3),
  `6254e989` (U4), `87d89dad` (U5), `ab959067` (close) all in `git log`. Gate passed.

## Verified correct
- **Perimeter.** For each checkpoint, `git show --stat` matches the handoff's declared files, deviations included
  (`integrations/src/lib.rs`, `testkit/src/fake_commerce.rs`, `commands/writer.rs`, desktop `lib.rs` w4_tests, six
  dialog tests, `r8_shop_facts.rs`, `w2_safeguard.rs`). No path is extra or missing. The plan expected an `items.rs`
  refresh edit; it was delegated to `item_pick::refresh` (a recorded delegated choice).
- **Checks (Review mode, run once each, one at a time):**
  - suite `cr17_shop_values:: p12_shopify_adapter::`: 90 passed.
  - engine `cr17_shop_read:: cr17_writer_rules::`: 6 passed. The plan's form without `--` is rejected by cargo, so I
    ran it with `--`.
  - research lib `writer::`: 99 passed.
  - Vitest form/sessions/settings: 77 files, 438 tests passed.
  - `npm run typecheck`: clean.
  - The implementer's full closing-gate stamp stands.
- **SH1** `item_pick::{adopt, refresh}`:
  - The shop read is best effort: its result is logged and never returned as an error.
  - The integration comes from `settings.integration.kind`, as the form command does it.
  - The commands stay thin (H8).
  - C1(a)–(d) observe the stored row, `item.shop_read`, the absence of any shop mutation, and `session_view.rule_name`.
    Each would fail without the read.
- **SH2** `apply_remote`:
  - Only row 7 changes: a live `Ai` `Suggested` row whose prior is none, `Default` or `Integration`, with a non-empty
    shop value. It gets `ai_prior` = {shop value in stored form, valid, integration, no review}, written only when it
    differs (H4).
  - Rows 4–6 and 8 are untouched, and an empty shop value leaves rows 4–8 unchanged.
  - C2(a)–(h) assert the whole row where the plan row says "unchanged".
  - It is the only place a shop value meets a stored row: the pick, the form read and research's re-read all go through
    `read_integration_values`. Barcode search stores nothing.
- **PR2 v9.** A `Suggested` row's property is its valid prior's value. C3(a) fails without this, and it also checks
  that accepting "4" drops the set.
- **SH4.** `shop_read` runs at the top of `start`, before the snapshots, for every trigger, and does nothing without a
  shop. C4(a)–(c) observe the form snapshot, the log line and the `ai_prior` of the MC-A1 write.
- **SH5:**
  - `search_local` matches a barcode substring.
  - `item_find` sends the barcode `VariantSearch` after the SKU request and keeps a variant only on an exact barcode
    match after NFC. An error in that request loses only the barcode hits.
  - The dialog's texts match §6 v9.
  - C5–C7 cover each of these.
- **IR1–IR4:**
  - Every listed action goes through `decide`: the tab's buttons, the conflict pair, Accept all (tab and research
    panel), and the popover's accept and clear.
  - The shown form is `predictForm(stored, pending)`. The list, counts, fields and checked state all read it.
  - Calls run one at a time on the form's queue, with one `getForm` when the last call finishes.
  - A refusal drops only its own decision, with the toast "<failure>: <message>".
  - Next to review and closing never await the queue.
  - C8–C10 hold the calls with unresolved promises and assert the result at once.
- **WR1–WR5:**
  - WR1: the 17 groups match §5 exactly. A label word without a group is itself a term in English and none in Swedish.
    The owner's own terms still replace the table.
  - WR3: `missing_in_text` defaults to `note`. `defaults_version` defaults to 0 when absent, and `from_slot` upgrades
    such a slot once (also on the tolerant path). A slot already at 1 is read as stored. The Settings → Writer save
    stores 1.
  - WR4: `answered_keys` is built from the keys and text_field of the item's answered rows. Rule 5a applies to
    ask-mode candidates only.
  - WR5: the §6 v9 paragraph is in both languages, the upholstery example is removed, and the old texts are frozen as
    `_V0`.
  - Tests C11–C15 cover each. I ran C13(b) once with its stored answer changed to `dismissed`: it failed (the question
    was kept). I then restored the file and verified it byte-identical by checksum.
- **TK1:**
  - The crop takes focus only while zoomed.
  - Step = max(1, round(px×100/room)), Shift = 10 px, clamped to 0–100. A key that moves nothing is not prevented.
  - The save fires after 300 ms through the drag's `onPosition` and carries the zoom draft. `onNudge` cancels the
    slider's pending save.
  - C16(a)–(e) observe the shown box and `setPresets`.
- **Hard constraints H1–H8:**
  - H1: reads only. C1(a) asserts that no shop mutation happened.
  - H6: everything still works with no shop configured.
  - H7: no new platform term in core.
  - H8: the commands stay thin.
  - No live service is used: the fixture is synthetic.
- **Assumptions 1–11.** I read each against book 09 (amendment), 08A §7, 08C §6–§7 and 10G §13. None contradicts the
  intention, and all are in the narrative in plain words.
- **Changed earlier tests.** Exactly the declared ones. Each is construction-only or cites WR3 as its reason.
- **Guide.** 01, 02, 03, 04 and 05 carry the CR17 rows, including the book-pending row for the barcode filter.

## Findings
None blocking (no B1–B4).

## Notes written to backlog
In `docs/implementation/backlog_corrections/CR17_shop_values_review_and_writer.md` (the location the plan names):
1. **Route plan, WR1 matching.** Short damage stems match inside common words and hide real misses: "ring" in
   "during", "restoring" and "renovering"; also "mark", "slag" and "lös". Proposed fix: match stems of four letters or
   fewer at a word start.
2. `item_find` sends one extra Shopify request on every search, titles included.
3. A variant that has a barcode but no SKU is not found by its barcode.
4. When a newer form read starts while the queue's read is in flight, the queue's read is dropped as stale. A decided
   suggestion can then show again until the newer read lands.
5. An arrow move made less than 0.3 s before the card unmounts is not saved (the slider behaves the same way).
6. Plan lessons:
   - C10(a) should name which of the two checked-state variants it expects.
   - The Review mode command needs `--`.
   - The tracker actor was written as `codex` although the session ran on Claude Opus.

## Lessons for the plans
- When a word table is matched by substring, check its short entries against everyday report vocabulary.
- A row on a screen that has two variants (A19's checked state) should name the variant it expects.
- Cargo test commands with several filters need `--` before the filters.

## Write perimeter (this session)
- `docs/implementation/plans/CR17_shop_values_review_and_writer.md`: the Tracker line and the Review log entry.
- `docs/implementation/backlog_corrections/CR17_shop_values_review_and_writer.md` (new).
- `docs/implementation/narratives/CR17_shop_values_review_and_writer.md` (new).
- This handoff.
- **Probe.** `crates/research/tests/engine/cr17_writer_rules.rs` was changed temporarily (one test input) and
  restored. Its checksum matches the committed file. No production file was touched, and no database or app state was
  changed. Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
None.
