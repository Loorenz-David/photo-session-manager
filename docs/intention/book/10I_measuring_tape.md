# 10I — Measuring tape (dimensions from a Bluetooth tape)

**Status: RATIFIED 2026-12-11 (owner; changelog D38), not planned.** Shaped 2026-11-21, parked 2026-11-23,
resumed 2026-12-11 with the tape and REEKON's SDK in hand (changelog D1, D2, D34–D38). Owner cards MT1–MT11 answered
2026-12-11; the owner's design for the Mac and the phone is in (§The design, D37). Next: the mechanism inventory. Source: the owner's draft
`docs/intention/messuring-tape-implementation/SESSION_MANAGER_REEKON_T1M_INTENTION.md` (raw input, unchanged).
Evidence: `evidence/reekon_t1m.md` (protocol facts from *REEKON BLE Connection Guide and SDK, Rev 1.5, October 2026*).
Works on the `feature/measuring-tape` branch.

## Why
Measuring furniture is part of the photographer's job at the shoot. Today each dimension is read off a tape and
typed into the product form. A Bluetooth tape (first device: REEKON T1M Utility, metric, in hand) lets the
photographer press the tape's button and have the reading land in the right field of the item being shot, without
typing, and without a stray press ever changing an item. The phone, already in hand while treating an item, shows
and drives the same measuring (owner 2026-12-11: "it is practical to use the phone for treating an item").

## Vocabulary ("measurement" is taken)
In this book **M-n** and "measurement" mean the measurement ledger (chapter 14). This chapter therefore uses:

| Term | Meaning |
|---|---|
| **Tape** | A measuring device integration. Core knows only "tape"; the brand lives in its adapter (H7). |
| **Reading** | One deliberate capture from the tape (one press of its save button): a length, a time, a device. MC-MT1. REEKON calls it a "measurement"; the adapter translates. |
| **Measuring order** | The ordered dimensions of an item type: the **Dimension guide**'s order (08D §4). No order of its own. |
| **Step** | One dimension of the measuring order during a run: the field it fills, its label, required or optional. A step on a list field has **entries**. |
| **Measuring run** | One measuring of one item: armed state, current step, review pause. MC-MT2. |
| **Review pause** | The short time after a reading during which the value stays on screen before the run moves on. |

## The integration family
A tape is a fourth integration family beside camera, editing and commerce (R22/R23 pattern): **tape service →
tape port (core trait) → device adapter with declared capabilities**. One adapter in this chapter: REEKON T1M over
Bluetooth Low Energy. Nothing REEKON-, BLE- or UUID-specific enters `psm-core` or core tables (H7). The tape is
optional: with no tape configured, or none connected, everything else works and the dimension fields are typed by
hand as today (same spirit as H6). The tape connects to the **Mac**; the phone never talks to it (the phone page is a
web page served by the Mac, 10J; it shows the run the Mac holds).

Layers, mapped to this repo (`docs/guide/02_architecture.md`):

| Layer | Owns | Must not know |
|---|---|---|
| Adapter (`psm-integrations`, e.g. `measuring/reekon/`) | scanning, connect, service check, subscription, the sync request, message decoding, duplicate and sync-window bookkeeping, disconnect detection, reconnect with backoff, device identity, battery, status | which item is open, which step is active |
| Tape port + service (`psm-core`) | turning adapter output into MC-MT1 readings; status; the event to the UI | REEKON, BLE, message layouts |
| Measuring service (`psm-core`, application service) | MC-MT2: the run, its item, measuring order, current step, review pause, quick second press, retake, done; the **only** place a reading becomes a value | Tauri, React, the device, which screen asked |
| Tauri commands/events (`psm-desktop`) and the phone API (embedded server, 10J) | thin calls into the measuring service; events for status, readings accepted/ignored, run state | any rule |
| UI (`apps/desktop/src/features/…`, the phone entry) | the tape button, the measuring panel (desktop), the measuring page (phone), status display, typed entry | any rule |

The draft placed the run controller in the UI layer; it lives in a Rust service (H8, R24) so the Mac and the phone
drive the same run. The draft's module list is a responsibility map, not a layout; names go to the master plan
registry at planning.

## What the photographer gets
1. The tape can stay connected all day, whatever the app is doing. Its state (same family as the camera:
   `disconnected`, `connecting`, `syncing`, `connected`, `reconnecting`, `needs_action{reason}`) and battery are **not
   in the measuring screen's way** (owner design comment 2026-12-11): they live in the screen's **three-dot menu**
   (a drawer on the phone, a small menu on the Mac) with **Reconnect tape**, which makes the bounded reconnect try at
   once. The menu is the home for further options later. When the tape needs attention the three-dot button carries
   a small mark, and a press that is refused says why where the value would appear.
2. On the Mac, the product form and the Dimensions strip show a **tape button** (placement: the design). Pressing it
   opens the measuring panel for **this item** and arms a run. On the Mac the panel is a **popup** over the session
   (not the whole window; owner design comment 2026-12-11) with the same sequence as the phone: **Properties** (the
   fields that choose the set and the list counts, "Continue to measure") → **Dimensions** (the square drawing beside
   the list, Done at its end). Its header holds the item type with the SKU below, the back arrow (Dimensions →
   Properties), the three-dot menu and a close button; closing keeps every reading already written. On the phone, the item drawer's **Fill item
   properties** (10J LV-D17) shows the properties that choose the item's set and the measuring (§The phone).
3. The panel shows every step of the guide as one list ending in **Done**: the current step as a card ("**3 of 6**",
   its name, its value large, its hint), the others as even rows with their stored value (§The design); and the item's illustration (or the guide's reference drawing) with the current dimension's line
   highlighted (08D §8), in a **square** frame because the drawings are 1:1 (08D §20; owner design comment
   2026-12-11); the frame zooms to the area of the line being measured. The run starts at the **first step with no value**; steps that already have a value show it
   and are skipped by auto-advance.
4. A press on the tape **writes the current step's field at once** (owner design comment 2026-12-11: "placing the
   measurement is placing the measurement on the field"); the reading types itself in at once (about 60 ms a digit, never slowed) and
   stays for the **review pause**, a fixed **0.5 s** from the press (owner design comments 2026-12-11: "the typing
   shouldn't be slowed down, i meant the timing to move to the next dimension", then "instead of 0.8, 0.5"; not a
   setting), then the run advances to the next empty step. The
   pause has no visible timer: the reading **types itself into the field and onto the drawing's line** digit by digit
   (owner design comments 2026-12-11), with no explanation line under it ("no need of this extra explanation") and the focus moves on when the pause ends. Retaking is mostly done by choosing the row again ("if
   the user wants to tap again to retake it can go back on the interface easily"); a second press inside the 0.5 s
   goes to the next empty step (item 5).
5. **A second press during the review pause never waits for it:** the pause ends and the reading fills the **next
   empty step** (or the next empty entry of a list), the step the run was about to move to; with no empty step left
   it fills nothing. That is the owner's double tap ("I could double tap round tables for depth and width, or
   extensions which measure the same"), with no setting: the per-dimension Retake | Next rule of card MT3 is dropped
   (card MT9, owner 2026-12-11), because a retake is choosing the row (item 7).
6. **Lists** (extensions, drawers, shelves, modules: 08D §19, `decimal_list`) are measured one entry per press
   ("Extension 1", "Extension 2"…), in the order the parts' line counts them (left to right, top to bottom; 08D
   §19 rule 4). The number of entries is the list dimension's **count field** (card MT7): "the shooting template asks how many
   extensions, the user places two", so the Extensions step takes two readings and moves on. The count is usually
   given in Properties, but **every property may be empty** (owner 2026-12-11): an empty count is asked for when the
   list's step is reached ("How many extensions?", MC-MT2), never required before measuring.
7. **The tape has one button that reaches the app: save.** The SDK reports only saved readings; the tape's other
   buttons (units, modes, menu) are not seen by the app, so the tape cannot send "next". Choosing a step and Done are on screen
   on the Mac panel and the phone page; from the tape, the only way on is a reading. Choosing a step in the list moves to it without changing anything; **Retake is
   choosing the step** (owner design comment 2026-12-11: "there is no need for retake button, the user moves to the
   measurement for re-taking"): the chosen step (or entry) is ready for one reading, which replaces its value. There is no Skip:
   choosing another step leaves this one as it is (owner: "if the user moves to the next dimension it already
   skipped the current one"). A value can always be typed instead of measured: on the Mac in the current
   card's **Type** field, on the phone by tapping the current card's value, which opens the phone's number keypad
   (card MT11).
8. **Done** at the end of the list ends the measuring and moves on: on the phone to the next page of the item's
   sequence (Properties → Dimensions → the session's photos, owner 2026-12-11), on the Mac back to the session. Done is
   never blocked; it says how many dimensions are still empty. There is no Save, Confirm or Cancel: what was measured
   is in the item already, and leaving any other way (back arrow, switching session, quitting) keeps it.
9. Disconnecting the tape (out of range, power-off, battery) keeps the run and its step; the panel says
   the tape is away and typed entry stays available; when the tape returns the run continues.
10. Nothing reaches Shopify until the photographer publishes as today (H1). The tape writes into the item exactly as
    typing would; publishing is unchanged.

## Measuring orders are the Dimension guide (08D)
- The measuring order of an item type (`items.item_type`) is its **Dimension guide**'s ordered dimensions (08D §4,
  §5.1): field, label, hint, required/optional, order. Settled by 08D E1 and confirmed by the owner 2026-12-11
  (card MT1). No order table, taxonomy or metafield schema of its own.
- **Which fields the tape fills (card MT1):** the field each guide dimension points at — a decimal field
  (`measurements.*`, read as centimetres, 08D §19), a list of decimals (`measurements.extensions`), or a legacy
  Dimension field while a guide still uses one. Text fields are never tape targets.
- **One order (card MT10, owner 2026-12-11: "for now only one order"):** there is no separate measuring order
  like a template's shooting order; the Dimensions list's order in Settings › Dimensions is the order.
- **What a list dimension gains** (08D §5.1, amended with this ratification; shown in Settings › Dimensions): its
  **count field**, a whole-number field of the item type (Extensions → Extensions Quantity; none by default) (card
  MT7). Nothing else per dimension (card MT9 dropped the second-press rule).
- **Sets (card MT8, owner 2026-12-11: "the user creates a shooting template for dining tables that have shape of
  rectangular and one for circle, they both shoot differently and the interface demands and reacts differently").**
  The guide already follows the template's sets (08D §16 item 6; 10G §11 narrowest wins): a set may add or leave out a
  dimension and now also **change its count field**, stored as differences like everything a
  set changes. The run uses the guide of the set in use when it is armed (snapshot), so changing Shape during a run
  changes the next run, not this one. No per-run switch in the panel.
- An item type with no guide has no measuring order: the tape button says "No dimensions set for <type>" and links
  to Settings › Dimensions. (The draft's "default Height → Width → Depth" is dropped: the guide is the one home.)
- A step whose field disappears from the schema (deleted in Shopify) is shown as unavailable and skipped, never
  written.
- Required/optional affects only the display and the note under Done ("Seat height not measured"). **Done is
  never blocked** by a missing step, matching "the form never blocks publishing" (chapter 08). Shaper decision.

## Writing the values (fits MC-9, no competing persistence)
- **Rounding (owner 2026-12-11, card MT2): whole centimetres, always up.** "10.25 cm rounds to 11 cm." A reading of
  1 203.5 mm is saved as 121; exactly 1 200.0 mm stays 120. MC-MT3.
- **Shaper decision:** rounding up applies to **tape readings** only. A value the photographer types (in the panel or
  the form) is kept as typed, as today. Open to the owner.
- **Each accepted reading is written at once** (owner design comment 2026-12-11) through the existing attribute write
  path (`AttributeService::set_value`, `crates/core/src/services/attributes.rs`) with provenance `human` (the
  photographer measured it deliberately). No new value table, nothing held back. A list step writes the whole list in
  entry order after each entry; its count field is written by the run only when the step asks for it (the list-step rule
  below).
- **Each written reading is one undo step** (05A MC-30): ⌘Z on the Mac puts back the field's previous value.
- The safety against stray presses is the armed run and the current step (MC-MT2), not a confirmation: with no open
  measuring screen, or on another item, a press writes nothing (M-MT1).
- Switching to another session (from the Mac or the phone, 10J LV-D26) or quitting ends the run; everything measured
  is already in the item; nothing is asked.
- A value change re-numbers the item's illustrations without a call (08D §6); a change in a list's number of entries
  asks the spots call again (08D §19 rule 4).

## The phone (owner 2026-12-11, card MT6 = in this build)
- The phone's **Fill item properties** page (10J LV-D17, an empty container today) gets two parts (owner 2026-12-11:
  "it will have a measuring page but it will also have the form fields for the other item properties needed to
  classify a product for a shooting template"):
  - **Properties:** the fields that choose the item's set, i.e. the fields the template's rule conditions use (the
    same list the phone's start step shows, 10J LV-D26 item 4), plus the count field of each list dimension of the
    guide in use. Editable at any time during the session; a change re-chooses the set as 10G §11 rule 4 says (shots
    not taken yet follow the new set). Written as typing on the Mac would be (provenance human, undoable).
  - **Measuring:** the guided list (current step large, the latest reading, the review pause; choosing a row
    measures it again), typed entry (tap the current value: number keypad, card MT11), **Done** at the end of the list, and the three-dot menu (tape status, battery,
    Reconnect tape).
  Layout: the owner's phone design. The rest of the item form stays on the Mac.
- There is **one run** per app process (MC-MT2). The Mac panel and the phone page are two views of it: an action on
  either has the same effect, and both show the same step and values at once (book 11 instant standard, D31; no
  polling). Arming from the phone when the Mac already holds a run for the same item joins it; for another item, the
  switch rule above applies.
- The phone follows the Mac's open session (10J LV-D18): the page measures that session's item.
- Other item properties on that page (the draft's "properties easier to fill phone in hand") are not part of this
  chapter.

## The design (owner, finished 2026-12-11)
Made in Claude (design canvas "Measuring tape — guided measuring"); copies of the two screens in
`evidence/design/10I_measuring_phone.dc.html` and `evidence/design/10I_measuring_mac.dc.html` (source, played on the
canvas; the layout authority for this chapter). Design comments folded in D36–D37.
- **One sequence, two steps:** Properties → Dimensions, the same on both screens; no step switch or tabs (owner: "the
  user is first on properties fields then it can move to the measurement"). The header shows the item type with the
  SKU / article number below it (long ids never wrap), the back arrow, and the three-dot menu.
- **Properties:** the set's choice fields as **dropdowns** and each list's count as a **whole-number field with − / +**
  (not below 0); "Continue to measure" goes to Dimensions. The Mac lays them in **two columns** ("use more of the
  horizontal space"); the phone uses the same fields full width, sized for touch (52 px tall, 17 px text so the phone
  never zooms; the phone's own picker opens). Dropdowns are the rule for choice fields whatever their number of options.
- **Dimensions:** the **square** drawing (1:1, zoomed to the line being measured, its view name in the corner) and the
  list. The current step is a card (n of N, name and part, value large, hint); the other steps are even rows (number,
  name, value) at one dimmed level; the list starts right under the drawing (phone) or beside it (Mac) and scrolls
  straight down to **Done**, with no blank space around it; it follows the current step only as far as the content
  goes and never moves while the person scrolls it. A reading types in at 60 ms a digit in the card and on the
  drawing's line; 0.5 s after the press the next empty step becomes the card. Choosing a row makes it the card.
- **Phone:** the Fill item properties page as above, the drawing on top and the list below it; the three-dot menu
  opens a drawer from the bottom with the tape's status, battery and Reconnect tape; tapping the current card's
  value opens the number keypad to type it (card MT11, not drawn yet); Done goes to the session's photos.
- **Mac:** a **popup** (about 1000 × 620) over the dimmed session, not the whole window; the drawing on the left and
  the list on the right; a close button (×) besides the back arrow and the three-dot menu (a small menu with the
  tape's status, battery and Reconnect tape); the current step's card has a **Type** field for a value in cm; Done
  (and ×) go back to the session, and Done's note says how many steps are still empty. The Mac design's line under
  the card ("Taken. Press again…") is **not** built: neither screen shows an explanation line (owner 2026-12-11).
- The canvas's "Demo · press tape" button stands in for the tape and is not part of the product. The phone design
  also offers a "one at a time" focus style (one step full screen) as a tweak; the build uses the list described
  above (the design's default).

## Items from any source (09D, built in parallel)
An item may come from the shop, from this Mac, or from Manager (09D: "In Manager" search; later Central Domain), and
the owner builds that in parallel (2026-12-11). This chapter does not depend on it, but the Properties and Dimensions
forms are built so that it needs no change here:
- **Origin-blind.** Both forms work on the item (`items` row + its attribute values through `AttributeService`) and
  its item type's template and guide, whatever `origin` and `item_links` say. Nothing reads Shopify, Manager or any
  other supplier to show, prefill or write a field; a value is written only by the photographer (typed or measured).
- **Every property may be empty** (owner 2026-12-11). An item picked from Manager arrives with SKU, article number
  (`barcode`) and perhaps a proposed item type, and no attribute values (09D §5; its upholstery is shown, never
  written). Empty set properties mean the template's base guide (10G §11); an empty count is asked when its step is
  reached; nothing in either step is required to continue, and Done is never blocked.
- **The fields come from the rules, not the source.** Properties lists the fields the item type's template rules
  use plus the count fields (§The phone), described by the attribute schema (field key, kind, choices), so a field
  is drawn by its kind: choices → dropdown, whole number → number with − / +, decimal → cm. A new source adds no
  field kinds and no per-source form.
- **No item type yet** (a Manager hit whose category matches no shop type): there is no template or guide, so
  Properties shows only the item type to choose, and Dimensions says "No dimensions set for this item" until one is
  chosen. Choosing the type uses the existing item-type write, as anywhere else.
- **Header:** item type, then the SKU; with no SKU the article number (barcode); never a supplier's own id.
- Later, a supplier offering values (for example Manager's upholstery or Central Domain properties) would be a
  separate, confirmed prefill; not in this chapter (09D lists it as a non-goal).

## Device behaviour (REEKON BLE SDK Rev 1.5; facts cited in `evidence/reekon_t1m.md`)
- **Find:** scan actively; keep devices whose scan-response manufacturer data carries REEKON's company ID and a
  T1M device type (16 ft or 25 ft). The photographer picks one in Settings › Tape; the app remembers its permanent
  **device_id** (never the Bluetooth address, which can change). User configuration, not a secret.
- **Keyboard mode is never used** (owner 2026-12-11: "it takes control over the device keyboard which is not
  comfortable"). A tape advertising in keyboard mode is shown as `needs_action`: "Switch the tape to APP in its
  Bluetooth menu".
- **Connect** without pairing. The tape accepts one app at a time and stops advertising while connected: if REEKON's
  phone app holds it, the Mac cannot find it; the status says so ("Not found — is another app connected?").
- **Check** that the Sync service is present (absent = old firmware or recovery mode → `needs_action`: "Update the
  tape in REEKON's app") and read the Protocol Version (3 on the T1M); the SDK describes T1M firmware V1.5.0, which
  becomes the minimum.
- **Subscribe** to notifications on the Comm characteristic, then **request unsynced measurements**. The tape sends
  its saved readings, then each new one the moment it is saved.
- **Decode** only tape items (opcode 13); drop the legacy message (opcode 4) that precedes each item with the same
  id; ignore every opcode not recognised (the SDK says newer firmware adds opcodes). The length is `position_um`,
  integer micrometres, "the value the tool showed". Relative, center and measure-from-back modes are already applied
  by the tape; the reading carries them as flags so the panel can show them. Shaper decision: a reading taken in
  relative or center mode is accepted and labelled in the panel; a negative length is refused with a note.
- **Live vs stored (MC-MT1 `origin`):** no message marks a reading as live on the T1M, and no message ends a sync
  ("finished when nothing has arrived for about 2 seconds"; the first request after the tape powers on sends **every**
  saved reading, up to 1000+). Therefore: every reading that arrives from subscribing until 2 s pass with nothing
  arriving is **stored**; the status shows `syncing` during that window; after it, a reading whose id was never seen
  is **live**. A press during the sync window fills nothing and the panel says "Tape memory still loading". Whether
  the tape sends live readings without the sync request at all (which would remove the window) is checked on the
  hardware (M-MT5); if it does, the adapter skips the request.
- **Duplicates:** a reading is identified by device_id + its uuid; the same reading can arrive more than once and
  repeats are ignored. Two presses with the same length are two readings (two uuids).
- **Sleep:** about 3 minutes after its last use the T1M stops advertising but keeps the connection up. A press wakes
  it. After power-off or out of range: reconnect when it advertises again, bounded backoff, no aggressive loop; after
  the limit the status says what to do.
- **Battery:** from the scan response and the Battery Level characteristic (notify); shown beside the status.
- **Message size:** a T1M item needs an MTU of at least 45 bytes; iOS raises it automatically and macOS is expected
  to as well (checked on the hardware, M-MT5).
- **Never used:** the firmware-update opcodes (Start Update erases the saved measurements), Tare Black Box, the
  State service's other characteristics, Find My, the HID service. The Device Name characteristic is not written.
- **Live blade value (only if cheap):** the State service's Live Measurement can be polled (~200 ms) to show what the
  blade reads before the press. It is a preview only, never a reading.
- macOS: the app needs `NSBluetoothAlwaysUsageDescription` in `apps/desktop/src-tauri/Info.plist` and the Bluetooth
  privacy permission. Risk to verify on the work Mac: an ad-hoc re-signed build may ask again, as the Keychain does
  (`docs/guide/04_change_impact.md`, fragile spots).
- Rust BLE stack: `btleplug` (CoreBluetooth backend) is the established library to evaluate first (owner preference
  for standard libraries); the SDK's examples are TypeScript for React Native and serve as the reference only.
- **Publishing the adapter (card MT5):** REEKON allows it (owner 2026-12-11, asked and answered). The adapter and its
  identifiers live in the public repo; the SDK PDF itself is not committed (it is REEKON's document; the evidence
  file cites its figures). REEKON's logos and product images are not used (they need separate permission).

## Mechanism contracts (to be deepened by the mechanism inventory)

### MC-MT1 — Tape reading
A reading the tape service hands to the measuring service:
`{ device_id: string (the tape's permanent id, 16 hex digits), reading_id: string (device_id + the tape's uuid for
that reading), length_um: integer (micrometres, ≥ 0, as the tape showed it), modes: {relative, center, from_back},
received_at: monotonic instant + wall time, origin: live | stored }`.
- Integers, never floats (MC-9 spirit). The tape's own unit is micrometres; no conversion happens in the adapter.
- `received_at` is stamped by the app when the message arrives, not by the device.
- `origin` follows the sync-window rule above; a reading whose `reading_id` was already seen is not handed on.
- An undecodable message, a too-short item or a negative length produces no reading, a log line and a status note,
  never a guess.

### MC-MT2 — Measuring run acceptance
One run at most per app process. State: `item_id` (fixed at arming), `order` (snapshot of the measuring order at
arming), `step` (index) and `entry` (index within a list step), per step
`{value?, ready: bool}` (per entry for a list step; `value` is the field's current value), `armed_at`, `phase ∈
{ready, reviewing(until, step, entry), at_done, closed}`.
A reading is **accepted** only when all hold: a run exists and is not closed; `origin = live`; `received_at ≥ armed_at`
(and ≥ the moment the current step became ready); and either (a) `phase = ready` and the current step (entry) is
ready, or (b) `phase = reviewing` (a quick second press, below). Otherwise it is **ignored**, the UI is told why (no
run · stored reading · tape memory loading · before arming · step already filled · at Done), and nothing changes.
- Accepting in `ready` **writes** the step's (entry's) field (§Writing the values), clears its `ready`, enters
  `reviewing` for the review pause, then moves to the next step (entry) with no value, or to `at_done` (Done in focus)
  when none is left.
- **Quick second press** (a reading accepted in `reviewing` of step s): the pause ends at once and the reading is
  handled as in `ready` for the step (entry) the run would move to, the next one with no value; it never changes s.
  With none left (`at_done` next) it fills nothing and the UI says so. Card MT9 (owner 2026-12-11).
- **List step:** its number of entries is the count field's value when the step becomes current (Properties may
  change it at any time before). A count field that is empty (or a
  list dimension with no count field) makes the step ask for the number first ("How many extensions?"); the answer
  is written to the count field, when there is one, at once. A count of 0 skips the step. Existing entries count
  as stored; more stored entries than the count are shown and kept until the photographer removes them (never
  dropped silently). Shaper decisions.
- Choosing a step (entry) sets `step`/`entry` to it, `ready` on it and phase `ready` (this is Retake; no separate
  button). There is no Skip. Done sets `closed`.
- Readings are never queued for a later step. Commands from the Mac and the phone go through the same service and are
  applied in arrival order.

### MC-MT3 — Reading to field value
- **Decimal field (a guide length, cm) and each entry of a list of decimals:** `ceil(length_um / 10 000)` whole
  centimetres, written as a decimal string without decimals (`"121"`). Exact integer arithmetic; never a float.
- **Legacy Dimension field:** the same whole-centimetre number with unit `cm` (unit lengths as the commerce adapter
  declares them, 05A MC-9 and 08D MC-DI1).
- Text fields are never targets (card MT1).

## Development before the hardware tests
- A **fake tape** in `psm-testkit` implements the port: inject live and stored readings, repeats of one uuid, a sync
  burst of 1000, malformed items, keyboard mode, disconnect, reconnect, sleep. The automated suite never needs a tape
  or Bluetooth (flow §6A).
- A development-only way to inject readings into the running app (debug builds only), so the panel and the phone page
  can be tried before the adapter.
- Order of work: port + MC-MT1 + fake → MC-MT2 run with second press and lists + MC-MT3 writes → desktop panel and
  phone page (after the design handoff) → BLE adapter from the SDK → hardware acceptance on the work Mac (M-MT5).
- The tape and the SDK are both in hand, so the adapter is not blocked; no keyboard-mode bridge (card MT4).

## Measurement ledger entries (proposed, enter chapter 14 on ratification)
| ID | Contract | Observable outcome | Defect family guarded |
|---|---|---|---|
| **M-MT1** | MC-MT1, MC-MT2 | With no armed run, or for a run on another item, a reading changes no attribute value of any item; a stored reading, one arriving in the sync window, a repeat of a seen reading id, or one received before arming never fills a step. | a stray press or a memory sync silently editing an item |
| **M-MT2** | MC-MT2 | A step (entry) that holds a value changes only after it is chosen again (the retake); a second press within a review pause fills only the next empty step (entry), never the step just taken; a reading while Done is in focus fills nothing. | a quick second press overwriting the wrong dimension |
| **M-MT3** | MC-MT2, MC-MT3, MC-30 | Each accepted reading writes exactly its step's mapped field, rounded up to whole centimetres (1 203.5 mm → 121, 1 200.0 mm → 120), lists in entry order with exactly the count's number of entries, provenance human, one undo step per reading; an ignored reading writes nothing; nothing reaches the shop outside a confirmed publish. | wrong field, wrong rounding, ghost writes |
| **M-MT4** | MC-MT1, MC-MT2 | A disconnect, sleep, reconnect or adapter restart during a run leaves its item, step and values unchanged; reconnect attempts are bounded; typed entry works with no tape. | losing work when the tape sleeps; reconnect storms |
| **M-MT5** | MC-MT1 (hardware acceptance, operational) | On the work Mac with the real T1M: 100 presses give exactly 100 readings, each equal to the tape's display; a sync burst after power-on fills nothing; sleep/wake, out-of-range and power-cycle reconnect; MTU and live-without-sync observed; results recorded, not assumed. | a protocol reading that passes every fake-based test |
| **M-MT6** | MC-MT2 | An action from the phone (choosing a step, typed value, Done, leaving) has the same effect as on the Mac; the Mac and the phone never show different steps or values of the run. | two screens disagreeing about the item |

## Scope
**Ships with this chapter:** tape port and service, fake tape, measuring through the Dimension guide with the
quick second press and list steps, the run writing each reading through the attribute write path, Done, the tape button and
desktop measuring panel, the phone's Fill item properties page (set properties and measuring), tape status and battery and a Health entry, Settings › Tape
(pick/forget the tape) and the list dimension's count field in Settings › Dimensions (settings kit,
08E), the REEKON T1M BLE adapter, hardware acceptance (M-MT5).
**Only if cheap:** the live blade value in the panel.
**Non-goals:** keyboard mode; inferring which dimension was measured; other REEKON tools (T1, T1R) and other brands
(the boundary is kept for them); the T1R's laser, level, area and volume items; REEKON's groups and labels;
the rest of the item form on the phone; replacing or redesigning the product form; cloud processing or the vendor's apps in the loop; writing to Shopify
outside a confirmed publish; Save/Confirm/Cancel and Skip (owner design comments 2026-12-11); a second-press rule per dimension or per
run (card MT9).

## Owner decisions (none open)

Answered 2026-12-11: **MT1** the guide's fields (decimal cm, lists, legacy Dimension) · **MT2** whole cm, always up ·
**MT3** second press per dimension: Retake or Next (superseded by MT9) · **MT4** no keyboard mode, SDK in hand · **MT5** REEKON allows
publishing the adapter · **MT6** the phone measures in this build, beside the set properties · **MT7** a list's
entries = its count field (the template's set question; it may be empty, then the step asks) · **MT8** round and square tables
are sets of one template; a set changes the guide's dimensions and count fields like any other difference · **MT9** no
second-press rule: a quick second press fills the next empty step · **MT10** one order, the Dimensions list's ·
**MT11** the phone types a value by tapping the current value (number keypad); and no explanation line on either
screen.

Shaper decisions open to the owner: typed values are not rounded up; no-count list asks "How many?" first; relative/center readings accepted and
labelled, negative refused.

Design comments folded in (owner, 2026-12-11, on the design canvas; the full design in §The design, D37): no Properties/Measure switch (a sequence:
Properties → Dimensions → the session's photos, the header's back arrow goes back); no Retake button (choosing the row
is the retake); no Save and no Skip (a reading is written at once, moving on leaves a step empty); Done at the end of
the list.
