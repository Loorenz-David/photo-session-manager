---
plan: intention-10I
role: inventory
round: 1
date: 2026-12-11
---
# Mechanism inventory of 10I (Measuring tape: dimensions from a Bluetooth tape), round 1

Repository root: `/Users/davidloorenz/Desktop/Developer/Photo-Session-Manager-tape` (worktree, branch
`feature/measuring-tape`). Read `docs/process/flow.md` first (project rules), then your doctrine's gate:
`docs/intention/intention.md` must read RATIFIED and its 10I row RATIFIED (owner 2026-12-11, changelog D38–D39).

**The owner is asleep and the build runs unattended after you.** The orchestrator answers anything open from the book.
Expect **0 owner cards**: where the book leaves a mechanism open, decide the smallest option consistent with 10I, the
owner's design and the chapters it builds on, write it into the book as a contract, and list it under "resolved
contradictions / decisions for ratification" in the handoff. Raise a card only for a material change of product
semantics the book contradicts itself on; even then give your recommended answer so the orchestrator can apply it.

## Read
- `docs/intention/intention.md`, `book/01_objective_and_constraints.md`, `book/14_measurement_ledger.md` (always).
- **`book/10I_measuring_tape.md` in full** — the chapter under inventory (MC-MT1…MC-MT3, M-MT1…M-MT6, §The design,
  §Items from any source, §Device behaviour, §Scope, owner answers MT1–MT11).
- The owner's finished design (the screens to build; read the markup for layout, states and texts):
  `docs/intention/evidence/design/10I_measuring_mac.dc.html` (Mac popup) and `10I_measuring_phone.dc.html` (phone page).
- Device evidence: `docs/intention/evidence/reekon_t1m.md` (S1–S20). The vendor's SDK PDF is at
  `~/Downloads/REEKON BLE SDK - Rev 1.5 - October 2026.pdf` (read it to settle protocol details: service/characteristic
  UUIDs, opcodes, message layouts, the sync request; record facts with their page in the evidence doc; **never copy
  the PDF into the repo**).
- Chapters 10I builds on: `08D_dimension_illustrator.md` (the Dimension guide, its lines and field mapping, §5.1 the
  Dimensions list and its order, §19 list dimensions and the new count field), `08E` (Settings kit and shell),
  `05A` (MC-9 units, MC-30 if present), `05B`, `07` (publish: nothing reaches the shop outside a confirmed publish),
  `10J` (the phone page served by the Mac, its socket), `11` (E14: windows read through the TanStack Query client),
  `12`, and the template/property-rule chapters the Properties page draws its fields from (template sets: MT8).
- Code, to ground every contract (paths exist; read before writing a contract that touches them):
  `crates/core/src/services/{attributes,dimension_guide,property_rules,template_rules,templates,items,phone_view,settings,health}.rs`,
  `crates/core/src/domain/{attribute,dimension_guide,template}.rs`, `crates/core/src/ports/{events,clock,mod}.rs`,
  `crates/integrations/src/phone/` and `crates/integrations/src/lib.rs`, `crates/testkit/` (fakes, `TestApp`,
  `tests/suite/`), `apps/desktop/src-tauri/src/{lib.rs,state.rs,commands/}`, `apps/desktop/src-tauri/Info.plist` (if
  present) and `tauri.conf.json`, `apps/desktop/src/features/{form,settings,shell}/`, `apps/desktop/src/components/settings-kit/`,
  `apps/desktop/src/lib/query/`, `apps/desktop/src/phone/` (`PhoneApp.tsx`, `socket.ts`, `api.ts`, `state.ts`).
- Guide: `docs/guide/README.md`, `02_architecture.md`, `03_rules_and_principles.md`, `04_change_impact.md`.

## Inventory
Every load-bearing mechanism 10I relies on, ranked by silent-failure risk. At least:
1. **The run state machine (MC-MT2):** the acceptance predicate exactly; arming (what opens a run: the Mac popup's
   Dimensions page, the phone page, both; what closes it: Done, closing the popup, leaving the item, switching item,
   app quit); the review pause as a timer through the clock port (0.5 s; what a test advances); the quick second press;
   the move to the next step with no value (wrap-around or not); `at_done`; retake by choosing a step; typed values
   (Mac Type field, phone keypad) and how they enter the run (same write path, same undo); one run per process and the
   ordering of commands from Mac and phone; what each screen receives (a full run snapshot with a revision number vs
   deltas) so M-MT6 holds after a reconnect of the phone socket.
2. **The measuring order and its changes during a run:** the order comes from Settings › Dimensions (MT10) filtered by
   the item's guide/set (MT8 round/square sets); Properties may change the item type, a set-deciding property or a
   count while the run is open (the Mac shows Properties then Dimensions in one popup). Define exactly when the
   order/steps are recomputed, what happens to the current step and to values already written, and what a step whose
   field leaves the guide does. "Snapshot at arming" in MC-MT2 must be reconciled with this.
3. **List steps:** reading the count when the step becomes current; asking for it ("How many extensions?") and
   writing it to the count field; count 0; more stored entries than the count; how one entry is written into a
   `list.number_decimal` value (08D §19) when earlier entries are empty (gaps allowed or not; the stored shape);
   undo of one entry.
4. **The count field setting:** where a list dimension's count field is stored (08D §5.1 amendment), its default
   (none), validation (a whole-number field of the same item type), and how Settings › Dimensions edits it.
5. **Reading to value (MC-MT3):** exact integer ceil; the decimal-string shape the attribute service accepts for a
   decimal cm field and for a list entry; the legacy Dimension field with unit; which field kinds are targets.
6. **The write path:** `AttributeService::set_value` (or its real name) with provenance human, one undo step per
   reading, the events it already emits; that nothing is queued for the shop (07). Name the exact call.
7. **Properties page fields by kind (§Items from any source):** the exact derivation of which fields show (the
   template set rules' properties + count fields; the item type choice), how each kind is drawn, with no item type.
8. **Tape port and adapter boundary (MC-MT1):** the port trait's shape (commands: scan, pick, forget, connect;
   events: status, battery, readings); device_id; reading_id; dedupe memory (bounded? across reconnects and app
   restarts?); the sync window (2 s quiet, through the clock port); origin; malformed and negative readings; status
   values and their exact UI texts; reconnect backoff bounds; sleep vs disconnect.
9. **The REEKON BLE adapter:** settle from the SDK every protocol fact the adapter needs (UUIDs, opcodes 13/4, the
   item layout and endianness, the sync request bytes, protocol version read, battery, manufacturer data for company
   ID / device type / keyboard mode, device_id). Choose the Rust BLE library: evaluate `btleplug` (CoreBluetooth) —
   its version, macOS support, whether it exposes manufacturer data from scan responses, notifications, MTU — by
   reading its docs/source in `~/.cargo/registry` or with `cargo search`/`cargo info` (network allowed for crates.io
   metadata only). macOS: `NSBluetoothAlwaysUsageDescription` and where the Tauri app declares it; the privacy prompt
   for an ad-hoc signed build.
10. **The dev injection seam:** how a debug build injects readings into the running app (a debug-only command and/or
    a fake tape bound at startup), guaranteed absent from release builds.
11. **Health and Settings › Tape:** the Health entry's states; pick/forget; persistence of the chosen device_id.

For each risky one write a contract-grade definition **into 10I as "Inventory additions"** (new `MC-MT4…` as needed;
never renumber; never reopen product semantics; keep the owner's design and answers MT1–MT11 intact). Reword any
M-MT row a test could not decide, keeping its intent, and **register M-MT1…M-MT6 (and any new rows) in chapter 14**
(they were proposed "to enter chapter 14 on ratification" and are not there yet). Add a changelog entry to chapter 16
(next D-number: D40). Update the 10I row in `docs/intention/intention.md` to "inventory done".

## Probes
No hardware probe: the owner is asleep and nobody can press the tape. Mark every hardware fact (M-MT5, MTU, live
without sync, sleep timing) `UNPROBED` with the exact way to check it later; never fabricate a result. Do not start a
Bluetooth scan (a macOS permission prompt would block the night). Reading crates' sources and the SDK PDF is allowed.

## Handoff
At `docs/implementation/handoffs/reviewer/handoff_tape_inventory_r1.md` (frontmatter `plan: intention-10I`,
`role: inventory`, `round: 1`, `state`, `owner_cards`, `date`, `actor`): inventory table (mechanism / risk / contract
status), SDK facts table (fact / SDK page / where recorded), probes table (all UNPROBED with how), what you added to the
book, decisions taken for ratification (each in one plain sentence), `⚠ OWNER DECISIONS REQUIRED (n)` in the charter's
card format, each with your recommended answer. Commit nothing; the orchestrator commits.

Final message, first line exactly:
`HANDOFF: docs/implementation/handoffs/reviewer/handoff_tape_inventory_r1.md | STATE: <DONE|OWNER_DECISIONS_PENDING|BLOCKED> | OWNER_CARDS: <n>`
