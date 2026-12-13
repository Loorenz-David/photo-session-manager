---
plan: intention-10I
role: inventory
round: 1
state: DONE
owner_cards: 0
date: 2026-12-12
actor: opus (mechanism-inventory; round 1 cut off by a usage limit after commit 9cb7b0da, finished in round 1b)
---
# Mechanism inventory of 10I, round 1: handoff

DONE. Gate passed: `intention.md` RATIFIED, 10I row RATIFIED 2026-12-11 (D38–D39). Every load-bearing mechanism of
10I now has a contract-grade definition in 10I §Inventory additions (MC-MT4…MC-MT14). Round 1b checked round 1's
work (9cb7b0da) against the prompt's mechanisms 1–11 and the code, closed 6 gaps and 1 contradiction (below), recorded
SDK facts S21–S33 with pages (and pages for S1–S20) plus 9 hardware probes (all UNPROBED), reworded M-MT1…M-MT6 so a
test can decide each, added M-MT7…M-MT9, registered all nine in chapter 14, wrote D40 and set the book-map row to
"inventory done". No delta is a material semantic change: the header stays RATIFIED. Nothing committed.

## ⚠ OWNER DECISIONS REQUIRED (0)
Nothing needs the owner before planning. The 15 inventory decisions in D40 are listed below for ratification on the
owner's next read; none changes the owner's design or answers MT1–MT11, and planning may proceed on them.

## Inventory (ranked by silent-failure risk)

| # | Mechanism | Risk (silent?) | Contract | Status |
|---|---|---|---|---|
| 1 | Acceptance of a reading (stored/live, before arming, page, phase, second press) | silent: a stray press or sync edits an item | MC-MT2 → MC-MT7 total table rows 1–11 | contract-grade |
| 2 | Sync window and duplicate memory | silent: memory burst fills steps | MC-MT4 (core service, 2 000 ms through `ManualClock`, 4 096 pairs/tape) | contract-grade |
| 3 | Reading → value (ceil µm→cm, value JSON per kind) | silent: wrong numbers in the shop | MC-MT3 → MC-MT10 | contract-grade (+ out-of-limits rule, 1b) |
| 4 | Write path, undo granularity | silent: two readings merged into one undo; ghost writes | MC-MT10 (own verbs "Measure/Type/Set"; `history::coalesces_into` merges only "Edit ") | contract-grade |
| 5 | Byte decoder (opcode 13 offsets, flags masks, opcode 4/14–24) | silent: lengths from the wrong bytes | MC-MT13 + evidence S12–S16, S24–S27, S32 | contract-grade; fixtures from SDK figures (rule 17) |
| 6 | List steps: count, entries, gaps, beyond-count | silent: wrong entry count or slot | MC-MT8 (+ count kept per visit, 1b) | contract-grade |
| 7 | Measuring order and its changes during a run | silent: steps from the wrong set | MC-MT7 (computed on entering Dimensions) | contract-grade |
| 8 | Run life: views, arming, joining, closing, one holder | silent: a forgotten run writes later | MC-MT6 (+ `item_changed`, 1b) | contract-grade |
| 9 | Two screens: snapshot, `rev`, run_id, request ids | silent: screens disagree | MC-MT11, MC-MT6 order of actions | contract-grade |
| 10 | Count field setting (storage, validation, sets) | silent-ish: list asks or counts wrong | MC-MT9 (+ bring-back and column-add note, 1b) | contract-grade |
| 11 | Properties fields by kind | visible | MC-MT12 (+ file path, 1b) | contract-grade |
| 12 | Tape status, reconnect policy, Health, Settings › Tape | visible (storms are crashy-visible) | MC-MT5 (+ Settings › Tape pick/forget, 1b) | contract-grade; timings UNPROBED (P6, P7) |
| 13 | Adapter: find, keyboard mode, connect sequence, MTU, Info.plist | visible (status) | MC-MT13 (+ exact keyboard-mode predicate, 1b) | contract-grade; P1–P3, P8 UNPROBED |
| 14 | Fake tape and dev seam (debug only) | release leak is visible on review | MC-MT14 | contract-grade |

## SDK facts (SDK = *REEKON BLE Connection Guide and SDK, Rev 1.5, October 2026*; printed page numbers)

| Fact | SDK page | Recorded |
|---|---|---|
| Active scan; manufacturer data 0x0DF4 + device_type + device_id LE; battery service data | Fig. 1, p.6 | evidence S2 |
| device_type 2/3 = T1M 16/25 ft | Fig. 2, p.6 | S3 |
| device_id permanent, 16 hex MSB first = Serial Number on T1M | p.6, Fig. 3 p.7 | S4, S21 |
| Keyboard mode: HID 0x1812 or name " [HID]"; no scan response; Appearance 0x03C1; name 16 bytes padded | p.5 step 2, Fig. 1 p.6 | S5, S28 |
| One app at a time; ~3 min advertising after use; sleep keeps the connection (T1M) | p.5 step 3, Fig. 8 p.9–10 | S6, S19 |
| Sync/State service and characteristic UUIDs; Protocol Version 3 | Fig. 3, p.7 | S7, S8, S22 |
| Device Information: Firmware Revision string, PnP ID | Fig. 3, p.7 | S21 |
| MTU ≥ 45 for T1M; iOS automatic, macOS not stated | p.5 step 5, Fig. 8 p.9 | S10, S29 |
| Comm message layout; one message per write/notification | Fig. 4 p.8, p.7 | S12, S25 |
| Opcodes; unsupported → ATT 0x06, write with response | Fig. 5, p.8 | S13, S23 |
| Request Unsynced bytes `05 00 00 00 00 00 00 00` | Fig. 4–5 p.8, Example 3 p.15 | S24 |
| Legacy (4) then item (13) with the same uuid; keep the item | p.9 | S14 |
| Item header and tape item offsets; unlisted bytes 0 | Fig. 9–10 p.10, Fig. 11 p.11 | S15, S26 |
| Item flags vs legacy flags (different masks) | Fig. 7 p.9, Fig. 18 p.12 | S16, S27 |
| position_um final | p.13 | S17 |
| Sync: no end marker (~2 s), first request after power-on sends all, repeats possible, no live/stored mark on T1M | p.9 | S18 |
| Live Measurement < 4 bytes = none, poll 200 ms | Fig. 3 p.7, Example 6 p.17 | S30 |
| Library strips company ID; ≥ 9 bytes; id reversal | Example 2, p.14 | S31 |
| Item size check (tape 34) | Examples 4–5, p.15–16 | S32 |
| Connect order | Example 3, p.15 | S33 |

btleplug 0.13.5 facts (not SDK) were re-checked in `~/.cargo/registry`: company ID stripped
(`corebluetooth/central_delegate.rs` ~452–465), `PermissionDenied` on denied authorization (`internal.rs` ~2015–2025),
MTU = `maximumWriteValueLength + 3` (`internal.rs` ~52–66). Recorded in MC-MT13.

## Probes (all UNPROBED; no Bluetooth scan was started)

| # | Fact | How to check | Recorded |
|---|---|---|---|
| P1 | Firmware of the owner's tape (≥ V1.5.0) | Firmware Revision read at connect (log) | evidence §Probes |
| P2 | macOS MTU (≥ 45) | `tape.mtu` log; 20 presses all arrive | §Probes |
| P3 | Live items without Request Unsynced | debug build with the request disabled, 5 presses | §Probes |
| P4 | Sync burst after power-on fills nothing; duration | 50 saved readings, power-cycle, connect on Dimensions | §Probes |
| P5 | 100 presses = 100 readings = display | count log vs display | §Probes |
| P6 | Sleep keeps the connection; press wakes | 5 min idle then press | §Probes |
| P7 | Reconnect after out-of-range / power-off within policy | timed walk-out and power cycle | §Probes |
| P8 | Privacy prompt on ad-hoc re-signed build | re-signed install after granting | §Probes |
| P9 | Accuracy vs metric tape | 10 lengths 10–250 cm | §Probes |

## What round 1b added or fixed (round 1's work kept)
1. **MC-MT6:** closing reason `item_changed` (the session's item changed or vanished while a run is open). Gap: the run
   kept `item_id` and would have written to an item the session no longer holds.
2. **MC-MT8:** the current list step keeps the count it read for the visit; other steps read the count field live.
   Gap: the snapshot re-read the count on every change, so entries could shift under a press.
3. **MC-MT10:** out-of-limits values. `AttributesService::set_value` stores a value outside `min`/`max` verbatim with
   `valid = false` (MC-9) instead of refusing it; the contract now keeps it, counts the step empty, moves on and shows
   notice `out_of_limits`. Gap: silent invalid value.
4. **MC-MT9:** a left-out dimension has no count in its set; bring-back deletes the set row including the count
   change (as `guide.rs` does today); columns added via `ensure.rs` `has_column`/`ALTER` or a new migration (the code
   uses both; planner's choice).
5. **MC-MT5:** Settings › Tape pick/forget behaviour (scan only while the page is shown, chosen tape first, Forget,
   keyboard-mode entries unselectable). Prompt item 11 was only partly covered.
6. **MC-MT12:** `session_actions` lives in `crates/integrations/src/session_actions.rs` (not `crates/core/src/services/`).
7. **MC-MT13:** exact keyboard-mode predicate (name ends " [HID]", or HID service and a "REEKON" name).
8. **Contradiction resolved:** §Device behaviour said the adapter skips the sync request if live items arrive without
   it; MC-MT13 keeps the request. MC-MT13 wins (the window filters stored readings either way); the paragraph now says so.
9. **Ledger:** §Measurement ledger entries rewritten: M-MT1…M-MT6 reworded with decidable thresholds (1999/2000 ms,
   499/500 ms, exact µm→cm cases, attempt bounds, `rev`/`run_changed`/request-id checks); M-MT7 run closing, M-MT8
   decoder on SDK-derived fixtures (rule 17: the planner must build fixtures from the figures and projection is
   mandatory for that phase), M-MT9 lists and count field. Header said M-MT1…M-MT8; it is nine.
10. **Evidence:** pages for S1–S20 (S12 corrected from p.6 to p.7–8), S21–S33, §Probes P1–P9.

Checked and found consistent with the code: `Clock::{now_ms, mono}` and `ManualClock` (testkit), `coalesces_into`
merging only "Edit " steps, `set_value`'s equal-value no-op, `DimensionGuideService::for_session`, the
`dimension_guide_set_*` tables, `decimal_list` canonical form, `kept.item_changed` after the form's write, `Info.plist`
present (no Bluetooth key yet).

## Decisions taken for ratification (D40 lists the same 15)
1. Duplicate memory and sync window live in the core tape service, not the adapter.
2. The duplicate memory is in memory only, never persisted.
3. "Snapshot at arming" means entering Dimensions, so a Shape chosen on Properties applies right after.
4. Next-empty is forward only; no wrap-around.
5. List entries are contiguous; entries beyond the count are kept, not written.
6. A count answer with no count field is held by the run until it closes.
7. The current list step keeps its count for the visit.
8. A phone with no open socket for 60 s leaves the run; a reloaded Mac window drops its old view.
9. A run closes when its session's item changes.
10. The run's writes use their own undo labels so readings never merge into one undo step.
11. A value outside the field's limits is kept invalid as typing would, and the screens say so.
12. Reconnect timings: 60 s fast phase, 5 attempts at 1–16 s back-off, then one 10 s scan per minute.
13. The adapter keeps the sync request whatever probe P3 shows.
14. Keyboard mode = " [HID]" name, or HID service with a "REEKON" name.
15. Firmware below V1.5.0 or Protocol Version ≠ 3 shows `needs_action`.

## Notes for the orchestrator
- `docs/implementation/prompts/reviewer/tape_plan_r1.md` (yours, from 9cb7b0da) has the placeholder `{{LAST_MC}}`:
  the value is **MC-MT14**; the ledger rows are **M-MT1…M-MT9**. I did not edit it (not my lane).
- The phase holding the decoder (M-MT8) carries externally-derived fixtures: projection is mandatory for it.
- M-MT5 is operational: no CI row; the hardware session records P1–P9 in the evidence doc.

## Write perimeter
Documents only (no code, no archgraph delta, no commit):
- `docs/intention/book/10I_measuring_tape.md` (round 1's uncommitted-then-WIP edits kept; round 1b edits listed above)
- `docs/intention/evidence/reekon_t1m.md`
- `docs/intention/book/14_measurement_ledger.md` (new section "Measuring tape", rows M-MT1…M-MT9)
- `docs/intention/book/16_changelog.md` (D40)
- `docs/intention/intention.md` (10I row)
- `docs/implementation/handoffs/reviewer/handoff_tape_inventory_r1.md` (this file)
Temporary, outside the repo: `/tmp/reekon_sdk_txt/sdk.txt` (text extract of the SDK PDF; not committed).
