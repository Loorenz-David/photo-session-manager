# 10I — Measuring tape (dimensions from a Bluetooth tape)

**Status: RATIFIED 2026-12-11 (owner; changelog D38), inventory done 2026-12-12 (D40), not planned.** Shaped 2026-11-21, parked 2026-11-23,
resumed 2026-12-11 with the tape and REEKON's SDK in hand (changelog D1, D2, D34–D38). Owner cards MT1–MT11 answered
2026-12-11; the owner's design for the Mac and the phone is in (§The design, D37). Mechanism inventory 2026-12-11/12:
contracts MC-MT4…MC-MT14 in §Inventory additions (where they are more exact than an earlier paragraph of this chapter,
they win); ledger rows M-MT1…M-MT9 registered in chapter 14 (§Measurement ledger entries). Next: planning. Source: the owner's draft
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
| Adapter (`psm-integrations`, e.g. `measuring/reekon/`) | scanning, connect, service check, subscription, the sync request, message decoding, disconnect detection, reconnect with backoff, device identity, battery, status (MC-MT5, MC-MT13) | which item is open, which step is active |
| Tape port + service (`psm-core`) | turning adapter output into MC-MT1 readings, **including the duplicate memory and the sync window** (moved here from the adapter by the inventory, MC-MT4, so the fake tape exercises them on the production path); status; the event to the UI | REEKON, BLE, message layouts |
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
   its name, its value large, its hint), the others as even rows with their stored value (§The design); and the item's illustration (or the guide's reference drawing; → D46: the view's example drawing) with the current dimension's line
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
  changes the next run, not this one. No per-run switch in the panel. *(Inventory, MC-MT7: "armed" here means the
  moment the run enters Dimensions — Continue to measure — so a Shape chosen on the Properties page of the same popup
  applies to the Dimensions that follow; a change made elsewhere while Dimensions is shown applies after Back and
  Continue, or to the next run.)*
- An item type with no guide has no measuring order: the tape button says "No dimensions set for <type>" and links
  to Settings › Dimensions. (The draft's "default Height → Width → Depth" is dropped: the guide is the one home.)
- A step whose field disappears from the schema (deleted in Shopify) is shown as unavailable and skipped, never
  written.
- Required/optional affects only the display and the note under Done ("Seat height not measured"). **Done is
  never blocked** by a missing step, matching "the form never blocks publishing" (chapter 08). Shaper decision.

## Writing the values (fits MC-9, no competing persistence)
- **Rounding (owner 2026-12-12 after the hardware check, D44; replaces card MT2's "always up"): whole centimetres,
  to the nearest** — on what the tape's display shows (whole millimetres), a millimetre digit of 0–4 rounds down and
  5–9 rounds up: 60.4 cm → 60, 60.5 cm → 61. The fractions of a millimetre the tape sends beyond its display never
  count: 600.06 mm (display 600) is 60 (D43). MC-MT3.
- **Shaper decision:** this rounding applies to **tape readings** only. A value the photographer types (in the panel or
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

### Time in Manager (09D, owner 2026-12-12, changelog D41)
Measuring is work on the item: with the Manager integration on, every live tape press (filling a step or not), every
typed or measured value, the count answer, and opening the form from the phone count as the photographer's activity
for Manager's idle rule, through the one central activity signal of 09D MC-MG9 §1 (d). Nothing in the run changes;
the run never calls Manager itself.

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
  tape in REEKON's app") and read the Protocol Version (3 on the T1M); the SDK describes T1M firmware V1.5.0; the
  minimum is **V1.4.11**, the owner's tape, which behaved as the SDK describes in the hardware check (D45).
- **Subscribe** to notifications on the Comm characteristic. The tape sends each new reading the moment it is saved.
  **The saved readings are not requested** (owner 2026-12-12, D45: "the memory is something I will not use at all";
  the hardware check showed live presses arrive without the request, and with it the tape resent its whole memory,
  ~270 readings and ~7 s of loading, on every connection).
- **Decode** only tape items (opcode 13); drop the legacy message (opcode 4) that precedes each item with the same
  id; ignore every opcode not recognised (the SDK says newer firmware adds opcodes). The length is `position_um`,
  integer micrometres, "the value the tool showed". Relative, center and measure-from-back modes are already applied
  by the tape; the reading carries them as flags so the panel can show them. Shaper decision: a reading taken in
  relative or center mode is accepted and labelled in the panel; a negative length is refused with a note.
- **Live vs stored (MC-MT1 `origin`):** no message marks a reading as live on the T1M, and no message ends a sync
  ("finished when nothing has arrived for about 2 seconds"; the first request after the tape powers on sends **every**
  saved reading, up to 1000+). Therefore: every reading that arrives from subscribing until 2 s pass with nothing
  arriving is **stored**; the status shows `syncing` during that window; after it, a reading whose id was never seen
  is **live**. A press during the sync window fills nothing and the panel says "Tape memory still loading" (→ D46: no window for the T1M). Whether
  the tape sends live readings without the sync request at all (which would remove the window) is checked on the
  hardware (M-MT5). *(Inventory, MC-MT13: the adapter keeps the request either way; dropping it after the probe is a
  later owner choice.)*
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

## Mechanism contracts (deepened by the mechanism inventory 2026-12-11: §Inventory additions, MC-MT4…MC-MT14)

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
- *Deepened by MC-MT4 (where origin and the duplicate memory are decided, exact window arithmetic, memory bound) and
  MC-MT13 (the bytes).*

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
- *Deepened by MC-MT6 (what opens and closes a run), MC-MT7 (the order's snapshot moment, the next-empty rule, the
  total acceptance table, the review pause through the clock), MC-MT8 (list steps) and MC-MT11 (what each screen
  receives). The `ready` flag of a step is replaced there by one rule: in phase `ready` the current step (entry) is
  ready by construction, so "step already filled" is not a reason a reading can meet.*

### MC-MT3 — Reading to field value
- **Decimal field (a guide length, cm) and each entry of a list of decimals:** the length rounded to the whole
  millimetre the display shows (half up), then to the nearest whole centimetre: `mm = (length_um + 500) / 1 000`,
  `cm = (mm + 5) / 10` (D43, D44; was `ceil(length_um / 10 000)`, which made 600 062 µm 61 cm) whole centimetres, written as a decimal string without decimals (`"121"`). Exact integer arithmetic; never a float.
- **Legacy Dimension field:** the same whole-centimetre number with unit `cm` (unit lengths as the commerce adapter
  declares them, 05A MC-9 and 08D MC-DI1).
- Text fields are never targets (card MT1).
- *Deepened by MC-MT10 (the exact JSON each kind receives, the write call, undo, typed values).*

## Inventory additions (mechanism inventory 2026-12-11, changelog D40)

Written by the mechanism inventory against the code on `feature/measuring-tape` at `99064f32`. Nothing here changes
what the photographer sees in the owner's design or answers MT1–MT11; it fixes the mechanisms the chapter left to an
implementer. Decisions the inventory took where the chapter was silent or two paragraphs disagreed are marked
**(inventory decision)** and listed for ratification in D40. Names of types and functions are the planner's to register;
where an existing code path is meant, it is named with its file.

### MC-MT4 — Tape port, tape service and the reading pipeline
- **Port (core trait, no device words).** Commands: `use_device(device_id: Option<String>)` (connect to and keep the
  chosen tape; `None` = forget: disconnect, stop scanning), `scan(on: bool)` (candidate tapes for Settings › Tape),
  `reconnect()` (the menu's Reconnect tape: MC-MT5's fast phase at once). Events, delivered in order on one channel:
  `Candidate {device_id, name, model, battery: Option<u8>, keyboard_mode: bool}` · `Status(TapeStatus)` (MC-MT5) ·
  `Battery(u8)` · `SyncRequested` (the adapter has subscribed and asked for stored readings) · `Item {device_id,
  tape_uuid: u32, length_um: i64, flags: {relative, center, from_back}}` · `Malformed {detail}`. Declared capability
  `marks_origin: bool` (REEKON T1M: `false`). The adapter decides nothing about live/stored or repeats.
- **Tape service (core, one per process, MC-MT6 holder).** For each `Item` it stamps `received_at = (clock.mono(),
  clock.now_ms())` at the moment it takes the event, then, in this order (first match wins):
  1. `length_um < 0` → no reading; log `tape.refused` (device, uuid, length); a run that is open gets the notice
     `negative` (MC-MT7). 
  2. `(device_id, tape_uuid)` is in the duplicate memory → dropped silently (log at debug).
  3. otherwise the pair enters the memory and a reading `{device_id, reading_id: "<device_id>:<uuid as 8 lowercase hex
     digits>", length_um, modes, received_at, origin}` goes to the measuring service, `origin` as below.
- **Origin (sync window, `marks_origin = false`).** A `SyncRequested` opens the window at its `mono`; every `Item`
  received while the window is open (repeats and refused ones included) moves its end to `item.mono + 2000 ms`; the
  window closes at the first instant `now ≥ end` (end = `SyncRequested.mono + 2000` when nothing arrives). An item with
  `received_at.mono < end` is `stored`; one at `≥ end` (window closed) is `live`. Exact integers of milliseconds through
  the clock port; a test advances `ManualClock` by 1999 (still stored) and by 2000 (live). While the window is open the
  status is `syncing`; its close is applied by the service's `advance(now)` (called on every event and by one wake the
  shell schedules at `end`), which sets `connected`. A `capable` adapter (`marks_origin = true`, none yet) would send the
  origin itself and no window is kept.
- **Duplicate memory.** Per device, the last **4 096** pairs in arrival order (the oldest leaves first), in memory,
  kept across disconnects and reconnects for the life of the process, never persisted and not cleared by `use_device`
  of the same tape. Not persisting is safe: after an app start every resent stored reading arrives inside the first
  sync window and is `stored` anyway **(inventory decision)**.
- **Malformed.** `Malformed` and decode failures (MC-MT13) produce no reading, the log line `tape.malformed` (opcode,
  data length, at most 64 bytes in hex) and the tape state's `note` "A tape message could not be read" until the next
  good item; never a guess, never a run notice.
- **Why here (inventory decision, amends the layer table):** the duplicate memory and the sync window are generic (a
  tape that resends its memory on subscribe) and live in the core service, so M-MT1 is proven with the fake tape on the
  production path; the adapter only reports.

### MC-MT5 — Tape status, reconnecting, texts and Health
- **Status values** (one at a time, the whole state is sent on every change: `{status, reason?, battery?, name?,
  device_id?, note?}`): `disconnected{reason: not_chosen | away}`, `connecting`, `syncing`, `connected`,
  `reconnecting`, `needs_action{reason}`. Texts (the three-dot menu, the Mac and the phone alike; the mark on the
  three-dot button shows for `needs_action` only):

  | Status / reason | Text |
  |---|---|
  | disconnected · not_chosen | No tape chosen — pick one in Settings › Tape |
  | disconnected · away | Tape away — press its button, or Reconnect tape |
  | connecting | Connecting… |
  | syncing | Loading tape memory… |
  | connected | Connected (the design's "· also open on the phone" when a phone views the run, MC-MT6) |
  | reconnecting | Reconnecting… |
  | needs_action · bluetooth_off | Turn Bluetooth on |
  | needs_action · bluetooth_denied | Allow Bluetooth for Session Manager in System Settings › Privacy & Security › Bluetooth |
  | needs_action · keyboard_mode | Switch the tape to APP in its Bluetooth menu |
  | needs_action · update_needed | Update the tape in REEKON's app (no Sync service, firmware below V1.4.11) |
  | needs_action · protocol | This tape's software is newer than this app understands (Protocol Version ≠ 3) |
  | needs_action · not_found | Not found — is another app connected? |
  | needs_action · connect_failed | The tape would not connect — turn it off and on |
- **Sleep is not a disconnect.** The T1M keeps the connection while asleep (S19): the status stays `connected`; nothing
  is done. Only the platform's disconnect event moves to `reconnecting`.
- **Reconnecting (bounded, inventory decision).** After a disconnect, or on Reconnect tape: a **fast phase** of at most
  60 s scanning for the chosen device_id (service filter Battery 0x180F, which the tape advertises); at first sight it
  connects (10 s timeout per attempt); failed attempts are retried after 1, 2, 4, 8 s (5 attempts in all: the first
  at sight and 4 retries; M-MT4 decides, D42), then `needs_action · connect_failed`. No attempt starts at or after the
  phase's 60 s; a phase that saw the tape and ends unconnected ends in `connect_failed`; one that saw only a
  keyboard-mode advertiser ends in `keyboard_mode`. Slow-phase scans start at the fast phase's end + k × 60 s (k ≥ 1).
  A first-time "Don't Allow" of the Bluetooth prompt is reported by macOS as an unknown state, so the status shows
  `bluetooth_denied` only after the app restarts (known limitation; observed in the hardware check, probe P8). A fast phase that never sees the tape ends in `needs_action · not_found` when the
  tape was never seen since the app started, else `disconnected · away`; then a **slow phase**: one 10 s scan every
  60 s for as long as the tape is chosen (the tape advertises ~3 min after a press or power-on, S6/S19, so a returning
  tape is found within a minute). Reconnect tape restarts the fast phase at once. While a keyboard-mode advertiser
  (MC-MT13) is seen during a phase, the status is `needs_action · keyboard_mode`. The timings are a pure policy over the
  clock port (unit-tested input → output); the real values are confirmed on the hardware (UNPROBED, M-MT5).
- **Bluetooth state:** btleplug's `Error::PermissionDenied` at adapter creation → `bluetooth_denied`; central state
  `PoweredOff` → `bluetooth_off`; back to `PoweredOn` → the fast phase.
- **Health:** one entry, code `tape`, sentence "Measuring tape: <text>", set while the status is `needs_action`, cleared
  on any other status and when no tape is chosen (`HealthService::set` / `clear`, as the camera does).
- **Battery:** the scan response's Service Data (0x180F) while scanning, then Battery Level (0x2A19, read once and
  notified); shown as "82%"; unknown → not shown.
- **Settings › Tape (pick / forget; inventory round 1b):** the page calls `scan(true)` while it is shown and
  `scan(false)` when it is left. It shows the chosen tape first (name, model, its status text, battery) with
  **Forget**, then the candidates (name; model "T1M 16 ft" / "T1M 25 ft" from `device_type` 2 / 3; battery), each with
  **Use this tape**; a keyboard-mode advertiser is listed as "In keyboard mode — switch it to APP" and cannot be chosen.
  Use this tape saves `tape: {device_id, name}` (MC-MT9) and calls `use_device(Some(id))`; Forget saves `{null, null}`
  and calls `use_device(None)`: status `disconnected · not_chosen`, Health entry cleared. A chosen tape that is
  connected does not advertise (S6), so it is never also listed as a candidate. Choosing another tape replaces the
  first (one tape at a time).

### MC-MT6 — The run's life: views, arming, closing, one holder per process
- **Views.** A run exists only while at least one screen views it: the **Mac** (the popup open) and each **phone**
  (by pairing id) on the Fill item properties page. Attach: opening the popup (the tape button) or the phone page.
  Detach: the popup's × or the phone leaving the page; a phone whose pairing has had **no open socket for 60 s**
  (clock port) is detached (a Wi-Fi blip shorter than that keeps it; a killed phone app cannot leave a run armed);
  the Mac window, when it loads, detaches a Mac view left by an earlier load **(inventory decision)**.
- **Arming and joining.** Attaching for the active session's item when a run of that item exists joins it (same
  page, step and values). With no run, a new run is armed: `run_id` (process counter), `session_id`, `item_id`,
  `armed_at = received_at`-clock now; its page is **Properties** when MC-MT12 gives it at least one field, otherwise
  **Dimensions** (the order computed at once, MC-MT7). Attaching for another item closes the old run (`rearmed`) and
  arms a new one. A session with no item (Unassigned) cannot arm.
  *Note 2026-12-24 (E50): New session arms a run after the session is active, with an `origin`, or arms none when both
  pages are filled (MC-MT15); when Properties is needed: MC-MT16.*
- **Closing** (the run becomes `closed`, the holder empties, the snapshot says why so every view leaves):
  `done` (Done on either screen; the Mac popup closes, the phone goes to the session's photos) · `views_left` (the last
  view detached) · `session_switched` (the active session changed, from the Mac or the phone, 10J LV-D26) ·
  `rearmed` · `item_changed` (checked on every `SessionChanged` of the run's session: the session's item is no longer
  `item_id`, or the item is gone; a run never writes to an item its session no longer holds) **(inventory decision,
  round 1b)** · app quit (no snapshot; the run is in memory only). Readings already written stay (no Cancel).
- **One holder per process, carried across App rebuilds.** The run holder and the tape service are created once at
  startup, outside `App`, and survive a settings save that rebuilds the App (`AppState::settings_set` →
  `App::apply_settings` `Runtime`), as `camera_runtime` does; each command and reading runs against the App's
  **current** handles (store, clock, history, integration). The tape setting itself is a simple change (MC-MT9 note).
- **Order of actions.** One lock serialises readings, Mac commands and phone actions; arrival order is lock order.
  Every action names its `run_id`; an action for a run that is not the current one is refused `run_changed` (the
  phone: 409) and changes nothing. Phone actions carry their request id (10J RQ1): a resent id gets the first answer
  and is never applied twice.

### MC-MT7 — Steps, order, the next empty step, the pause and the total acceptance table
*Note 2026-12-24 (E50): "kept fixed while Dimensions is shown" no longer holds. Steps and their order: MC-MT17 (addressed by
attribute key); the live set, next empty beyond "forward only" and the pause after a list change: MC-MT18; Done on a New
session run: MC-MT19. The acceptance table is otherwise unchanged.*
- **The order is computed when the run enters Dimensions** (arming straight to Dimensions, or Continue to measure;
  again after Back then Continue) from the session's effective guide (`DimensionGuideService::for_session`: the
  guide of the set in use, 08D §16 item 6) and kept fixed while Dimensions is shown **(inventory decision: reconciles
  "snapshot at arming" with the Properties → Dimensions sequence)**. Values are never kept in the run: each snapshot
  reads them from the item, so a value changed elsewhere (the Mac form, undo) shows at once without changing the step.
- **Steps.** One step per guide dimension, in guide order; a list dimension (`decimal_list`) is one step with entries.
  A step is **unavailable** (shown dimmed with its reason, never current, never written) when its dimension is
  `field_missing`, its field is not an active definition of the item, its kind is not `decimal`, `decimal_list` or
  `dimension`, or (a Dimension field) its definition's units exist and lack `cm`.
- **"Has a value"** (what auto-advance skips): a single step whose stored row is live and `valid`; a list step whose
  count is known and whose valid stored list holds at least that many entries (MC-MT8). An invalid stored value counts
  as empty.
- **Next empty after position p** (forward only, no wrap; the design's rule): first the later missing entries of p's
  own list step (MC-MT8), then the first later available step without a value (a list step with an unknown count
  counts as without a value). None → `at_done`. On entering Dimensions the position is the first available step
  without a value from the top, or `at_done`.
- **Phases:** `ready(p, ready_since)` · `reviewing(p, until)` · `asking_count(step)` (MC-MT8) · `at_done`. Entering a
  step without a value that is a list step of unknown count gives `asking_count`, otherwise `ready`.
- **The review pause** is `until = reading.received_at.mono + 500 ms`. Time-driven moves are applied by
  `advance(now)`: at the start of every reading and command, and by one wake the shell schedules at `until`; at
  `now ≥ until` the run moves to next-empty(p). No timer port is added; a test advances `ManualClock` by 499 (still
  reviewing) and 500 (moved).
- **Acceptance of a reading — total, first matching row wins** (after `advance(now)`):

  | # | Condition | Outcome | Notice to the screens (shown ~1.6 s where the value would appear) |
  |---|---|---|---|
  | 1 | no run | ignored, logged `tape.no_run` | none (no screen is open) |
  | 2 | `origin = stored` | ignored | `syncing`: "Tape memory still loading" |
  | 3 | `received_at.mono < armed_at` | ignored, logged | none |
  | 4 | page = Properties | ignored | `properties`: "Continue to measure first" |
  | 5 | `asking_count` | ignored | `count_needed`: "How many <label>? Enter the number first" |
  | 6 | `at_done` | ignored | `at_done`: "Choose a dimension to measure it again" |
  | 7 | `reviewing(p)`, next-empty(p) is none | the pause ends, `at_done`, nothing written | `nothing_left`: "Nothing left to measure" |
  | 8 | `reviewing(p)`, next-empty(p) is a list step of unknown count | the pause ends, the run moves there (`asking_count`), nothing written | `count_needed` |
  | 9 | `reviewing(p)`, next-empty(p) = q | written to q (MC-MT10); `reviewing(q, until)` | none |
  | 10 | `ready(p)` and `received_at.mono < ready_since` | ignored, logged | none |
  | 11 | `ready(p)` | written to p (MC-MT10); `reviewing(p, until)` | none |
  A write that fails (the field vanished, a store error) leaves the run where it was, marks the step unavailable when
  the field is gone and moves on to next-empty(p); notice `write_failed`: "<label> could not be saved". A negative
  length (MC-MT4) gives notice `negative`: "A negative length is not used".
- **Choosing** a step (entry) q, from any phase: `ready(q, now)` (or `asking_count` for a list step of unknown count);
  this is Retake, nothing is written. Choosing a list entry beyond the first missing one chooses the first missing one
  (no gaps, MC-MT8).
- **Typed values** (the Mac card's Type field, the phone keypad) name their step (entry) q: the service chooses q, then
  handles the typed value as row 11 with the typed number instead of a reading (written as typed, never rounded,
  MC-MT10) — same write path, same undo, same pause. A text that is not a number ≥ 0 (comma or dot as decimal sign)
  is refused `invalid_number` and nothing changes.
- **Done** (any phase) closes the run (MC-MT6); its note counts the available steps (entries count once per step)
  without a value: "<n> not measured · next: session photos" (phone) / "<n> not measured" (Mac), as the design writes.
- **Undo while a run is open** (⌘Z on the Mac) restores the field as MC-30 says; the run does not move; the step shows
  empty and is not revisited by itself.

### MC-MT8 — List steps and their count
*Note 2026-12-24 (E50): kept answers belong to the attribute key and survive the step being hidden (MC-MT17, MC-MT18).*
- **The count** of a list step is read when the step becomes current (entering it, choosing it, or as a target of the
  second press): the value of its count field (MC-MT9) in the set in use when it is a valid whole number ≥ 0. A count
  field that is empty, invalid or negative, or a list dimension with no count field, makes the count **unknown**.
  **The current step keeps the count it read** (or the answer to the question) until it stops being current: a count
  field changed elsewhere meanwhile (the Mac form) shows in Properties and applies the next time the step becomes
  current; for a step that is not current, "has a value" (MC-MT7) reads the count field at that moment **(inventory
  decision, round 1b: one count per visit, so the entries in front of the photographer never shift under a press)**.
- **Asking** (`asking_count`): "How many <label>?" with a whole-number field (− / +), prefilled with the stored list's
  length when it is above 0. The answer is a whole number 0…99 (and within the count field's own min/max when its
  definition has them); it is written to the count field when there is one (MC-MT10, label "Set <count label>"), else
  kept by the run for this step until the run closes (→ D46: after the stored list's length, kept per step). Then: count 0, or a stored list already that long → the step
  has a value and the run moves to next-empty; else `ready` on the first missing entry.
- **Entries are contiguous (no gaps).** With stored valid list `L` (length `|L|`) and count `n`: entries `1…n` are
  the step's targets; entry `i` is **missing** when `i > |L|`; the first missing entry is `|L| + 1`. Writing entry `i`
  stores `L` with element `i` replaced when `i ≤ |L|`, or appended when `i = |L| + 1`; a larger `i` is never written
  (the `decimal_list` value cannot hold a gap, `mechanisms/values.rs` `decimal_list`). Stored entries beyond `n` are
  shown after the targets, marked "beyond the count", never written or removed by the run (removed only in the form).
- **The second press inside a list** fills the next missing entry (`|L| + 1` when it is `≤ n`), else the next empty
  step.
- **One entry, one undo step:** the step's before/after is the whole list (MC-MT10), so undo restores the list as it
  was before that entry.

### MC-MT9 — The count field setting (08D §5.1)
*Note 2026-12-24 (E50): the count field's value is now also read by the drawing sheet: a valid 0 makes the list 0 cm and filled
(08D MC-DI6).*
- **Stored** as `count_key TEXT NULL` on the guide's dimension rows (`dimension_guide_dimensions`, and
  `dimension_guide_set_dimensions` for a dimension a set adds) and, for a set's change of an Original dimension's count
  field, on its `dimension_guide_set_changes` row (`count_key TEXT NULL` + `count_changed INTEGER NOT NULL DEFAULT 0`:
  `count_changed = 1` with `NULL` = "none in this set"). New columns, default "none"/"follows the Original"; no applied
  migration is rewritten. The effective guide (`effective` of `mechanisms` used by `DimensionGuideService`) carries
  the dimension's `count_key` after the set's difference; a set's change is marked `changed` like other differences.
  A dimension a set leaves out has no count in that set; bringing an Original dimension back deletes the set's row for
  it (as today, `crates/infra/src/sqlite/guide.rs`), its count change included. The columns are added the way
  `crates/infra/src/sqlite/ensure.rs` adds columns (`has_column` + `ALTER TABLE … ADD COLUMN`) or by a new numbered
  migration; the planner chooses, the effect is the contract.
- **Valid** only on a dimension whose field is `decimal_list`, and only a key of a field of core type `integer` in the
  item type's form (the active definitions the form shows); anything else is refused with a reason and nothing is
  saved. Changing a dimension's field to a non-list clears its count field in the Original and every set in the same
  transaction. A count key whose definition later disappears is treated as "no count field" (the step asks) and shown
  as missing in Settings.
- **Settings › Dimensions › Measurements** shows, for a list dimension only, "Count field" as a quiet select (settings
  kit `FieldSelect`): None, then the item type's whole-number fields; saved at once (08D §5.1 "every change saves
  immediately"); in a set, the set switcher's rules apply (change, marked; bring back).
- **The tape setting** (chosen device) is the settings slot `tape: {device_id: string|null, name: string|null}` in
  `settings.json`, added to the simple keys of `SettingsSetContext::prepare` so saving it never rebuilds the App; the
  tape runtime is told the new device_id (`use_device`).

### MC-MT10 — Writing a value (MC-MT3 made exact)
- **Value forms (exact JSON handed to the attribute service):** a reading of `length_um ≥ 0` gives
  `cm = ((length_um + 500) / 1 000 + 5) / 10` in integer arithmetic (`i64`; 1 203 500 µm → 120; 1 205 000 → 121;
  1 200 000 → 120; 600 062 → 60; 0 → 0; D43, D44).
  `decimal` field → `"121"` (JSON string); `decimal_list` → the whole list as JSON strings with entry `i` set
  (MC-MT8); `dimension` field → `{"value": "121", "unit": "cm"}`. A typed value is the person's number normalised as the
  form does (comma → dot) and canonicalised by MC-9 (`"45.5"`), never rounded; for a Dimension field with unit `cm`.
- **The call:** the attribute write path of `AttributesService::set_value` (`crates/core/src/services/attributes.rs`)
  with `Provenance::Human`, through `with_history` so it is one step of the run's session history (MC-30), followed by
  the same change notice the Mac form's write makes (`kept.item_changed(item_id)` after
  `commands/attributes.rs::attribute_values_set`). **Undo labels and coalescing (inventory finding):** `set_value`
  labels its step "Edit <label>" and `history::coalesces_into` merges consecutive "Edit " steps of one key — two list
  entries, or a retake right after a reading, would become **one** undo step. The run therefore writes through the
  same path with its own verb — "Measure <label>" (a reading), "Type <label>" (a typed value), "Set <count label>"
  (the count answer) — which never coalesces (only "Edit " steps do); the planner names the variant. A value equal to
  the stored one writes nothing and records no step (M16); the run still moves on as if written.
- **A value outside the field's limits** (the definition's `min`/`max`; `set_value` then stores it verbatim with
  `valid = false`, MC-9, as typing would) is kept, the step counts as empty (MC-MT7 "has a value"), the run moves on as
  after any write, and the screens get the notice `out_of_limits`: "<label>: <value> is outside the field's limits"
  **(inventory decision, round 1b: never a silent invalid value)**.
- **Nothing for the shop:** the write only stores the value (H1, chapter 07); a published session becomes dirty as any
  attribute edit does; no integration call is made.
- **A remote (archived, shop-only) item** takes the write as `set_value` allows today (10H).

### MC-MT11 — The run snapshot and how each screen receives it
*Note 2026-12-24 (E50): the snapshot gains `origin` and the blocking labels; position, `last_write` and the actions carry the
step's attribute key, and an unknown key is refused `step_gone` (MC-MT17, MC-MT19).*
- **One snapshot**, rebuilt from the run and the item after every change: `{rev, run: null | {run_id, session_id,
  item_id, header: {item_type, id_line}, page, phase, position: {step, entry?} | null, steps: [{index, dimension_id,
  key, label, hint, required, kind, available, reason?, value?, entries?: [{index, value?, beyond_count}], count?,
  count_key?}], empty_count, last_write?: {step, entry?, value, rev}, notice?: {id, code, text}, views: {mac, phones}},
  closed?: {run_id, why}}`. `value` is the display form in cm ("121", "45.5"); `last_write` drives the 60 ms-a-digit
  typing on the card and the drawing's line; `notice.id` lets a screen show each notice once.
- **`rev`** is one process-wide counter, seeded as 10J SY1 (`max(1, now_ms) × 1000` at startup), +1 per emitted
  snapshot; a screen keeps the snapshot with the highest `rev` and drops older ones. The snapshot is also rebuilt on any
  `SessionChanged` of the run's session (an outside write or an undo) and emitted only when its content changed.
- **Mac:** a Tauri event `measuring_changed` carrying the whole snapshot, written into the window's query client key
  for the run (11 E14, the `bridge.ts` table: "written, the message is the whole state", like `camera_status_changed`);
  the tape's state likewise as `tape_changed` → its own key. **Phone:** the socket messages `{"type": "measuring",
  …snapshot}` and `{"type": "tape", …state}` (`phone/ws.rs`, appended to the bridge's events), `GET` of the snapshot
  and of the tape state on every socket (re)open and page open, the feature name `measuring` appended to `FEATURES`.
  Full snapshots, never deltas: a phone that missed messages is current after one read (M-MT6). D31 applies: a screen
  may show its predicted result at the tap; the next snapshot replaces it.

### MC-MT12 — The Properties page's fields
*Note 2026-12-24 (E50): measuring fields leave this page (MC-MT16). A change of set takes effect at once (MC-MT18).*
- **Which fields, in order:** (1) the session's set fields exactly as the phone's start step gets them
  (`session_actions::fields` in `crates/integrations/src/session_actions.rs`, SX10: the type's rule condition keys, in
  rule order, that the item's form has; `kind_of` and `set_field` below are in the same file), then
  (2) the count field of each list dimension of the session's effective guide, in guide order, not already in (1) and
  whose definition exists. With no item type: only the item type choice (the list and write of the Mac form's item type
  picker, `ItemsService::set_type`); Dimensions says "No dimensions set for this item".
- **Drawn by kind** (`session_actions::kind_of`): `choice` and `boolean` → dropdown (Yes / No); `integer` → whole
  number with − / + (a count field never below 0); `decimal` → number (with "cm" when it is a guide length); `text`,
  `choices`, `decimal_list`, `other` → as the phone's start step draws them. Empty is allowed everywhere; nothing is
  required to Continue.
- **Written** through the start step's path (`session_actions::set_field`, provenance human, the form's "Edit"
  coalescing, `kept.item_changed`), extended to accept the count keys of (2); a key outside (1) ∪ (2) stays
  `invalid_value`. A change re-chooses the set (10G §11 rule 4) and takes effect on Dimensions per MC-MT7.
- **Header:** item type, then the SKU; without a SKU the article number (`barcode`); never a supplier id.

### MC-MT13 — The REEKON T1M Bluetooth adapter (facts: `evidence/reekon_t1m.md` S1–S33)
- **Library:** `btleplug` **0.13.5** (CoreBluetooth backend, MIT/Apache-2.0/BSD-3; the version in `~/.cargo/registry`
  read for this inventory). It gives scan events with manufacturer data keyed by company ID **with the ID removed**
  (`corebluetooth/central_delegate.rs:452–465`), service data keyed by 128-bit UUID, `subscribe` (CoreBluetooth
  `setNotifyValue`, which writes the CCCD itself: S11's `0x0001` is done by the system), `notifications()`, `read`,
  `write(WithResponse)`, `mtu()` (derived from `maximumWriteValueLength + 3` after discovery,
  `corebluetooth/internal.rs:54–66, 569–576`), `Error::PermissionDenied` when Bluetooth is denied
  (`internal.rs:2019–2025`), and it scans with duplicates allowed (`internal.rs:1940–1958`). macOS scans actively by
  itself, so the scan response (REEKON's data) arrives.
- **Find:** a candidate is an advertiser whose manufacturer data for company `0x0DF4` has ≥ 9 bytes with
  `device_type` (byte 0) 2 or 3; `device_id` = bytes 1…8 reversed, as 16 lowercase hex digits; battery = Service Data
  `0x180F` byte 0 (S2, S31). **Keyboard mode** (S5, S28), exactly: an advertiser whose local name (trailing `0x00`
  trimmed) ends in " [HID]", or that advertises service `0x1812` **and** whose name starts with "REEKON" (the second
  condition keeps ordinary Bluetooth keyboards out; a renamed tape in keyboard mode without " [HID]" is simply not
  seen). The T1M sends no scan response then, so it has no device_id and cannot be matched to the chosen tape: it is
  listed in Settings › Tape as "In keyboard mode — switch it to APP", not selectable, and sets `keyboard_mode` per
  MC-MT5.
- **Connect sequence (each step's failure → the MC-MT5 status named):** connect (no pairing) → discover services →
  Sync service `43744f76-…` absent → `update_needed` → read Serial Number 0x2A25: ≠ device_id → disconnect, treat as
  not seen → read Firmware Revision 0x2A26 ("V1.5.0"): parsed below 1.4.11 → `update_needed` (D45), unparsable → logged,
  continue → read Protocol Version (uint32 LE) ≠ 3 → `protocol` → log `mtu()` (`tape.mtu`; below 45 is logged as a
  warning, not blocked: UNPROBED whether the value is the negotiated one) → subscribe to Battery Level and to Comm →
  emit `SyncRequested` (status `syncing`, MC-MT4: the 2 s window still opens, so anything the tape sends unasked right
  after subscribing is `stored`). **No Request Unsynced write** (owner 2026-12-12, D45, after probe P3 showed live
  items arrive without it; the hardware check's `--request-memory` still sends `05 00 00 00 00 00 00 00`).
- **Decode (pure function of the notification bytes, unit-tested with byte fixtures built from the SDK figures):**
  message = opcode u32 LE ‖ data_len u32 LE ‖ data; `len < 8` or `data_len ≠ len − 8` → `Malformed`. Opcode 4
  (legacy twin) → dropped (never a reading: the T1M follows it with item 13; firmware that sends only 4 is below the
  minimum). Opcode 13 → tape item: `data_len < 34` or `data[0] ≠ 1` → `Malformed`; else `uuid = u32 LE @1`,
  `position_um = i32 LE @8` (→ `length_um`), `flags = u16 LE @16` with **item** masks REL 0x0001, CENTER 0x0002,
  MEASURE BACK 0x0004 (the legacy message's masks differ: never use Fig. 7 here); bytes after 34 ignored. Opcodes 14–24
  (other item types, T1R only) and every other opcode → ignored (debug log), never `Malformed`.
- **Never written or read:** Start/Cancel Update (1, 2), Tare Black Box (12), Set Laser (11), Request All (7), the
  Device Name, the State service's other characteristics, the firmware service, Find My, HID. Live Measurement (only if
  cheap) is read every 200 ms only while a Dimensions page is shown and the tape is `connected`; `< 4` bytes = no
  value; a preview, never a reading.
- **Lazy Bluetooth:** the adapter creates the btleplug `Manager` only when a tape is chosen or Settings › Tape scans,
  never at start without a tape, so a photographer without a tape never sees the Bluetooth prompt; the test suite never
  creates one (flow §6A).
- **macOS:** `NSBluetoothAlwaysUsageDescription` ("Session Manager connects to your Bluetooth measuring tape to fill
  in dimensions.") added to `apps/desktop/src-tauri/Info.plist`; Tauri bundles that file and, in development builds,
  embeds it into the binary (`tauri-codegen` 2.7.6 `context.rs:283–326`, not in test builds). Whether an ad-hoc
  re-signed build asks again is UNPROBED (M-MT5).

### MC-MT14 — Fake tape and the development seam
- **Fake tape** (`psm-testkit`): implements the port; a test injects `Item`s (any uuid, length, flags, repeats),
  `SyncRequested`, `Status`, `Battery`, `Malformed`, keyboard-mode candidates; it records `use_device`, `scan` and
  `reconnect` calls. `TestApp` binds it with its `ManualClock`, so every M-MT row runs on the production tape service,
  run holder and write path.
- **Development seam (debug builds only):** with `PSM_DEV_TAPE=1` a debug build binds a development tape (the port,
  no Bluetooth) instead of the REEKON adapter, and a debug-only command `tape_dev_press {length_um, stored}` makes it emit
  one item (a new uuid each time; `stored` sends a `SyncRequested` first). Both are behind `#[cfg(debug_assertions)]`,
  registered in the command list only in debug builds, and the window shows the "press tape" button only when
  `import.meta.env.DEV`; a release build contains neither (checked by building `--release`; the reviewer reads the
  `cfg`).
- **Hardware facts not checkable tonight** are listed as probes in `evidence/reekon_t1m.md` §Probes (UNPROBED) and are
  the content of M-MT5.

## Development before the hardware tests
- A **fake tape** in `psm-testkit` implements the port: inject live and stored readings, repeats of one uuid, a sync
  burst of 1000, malformed items, keyboard mode, disconnect, reconnect, sleep. The automated suite never needs a tape
  or Bluetooth (flow §6A).
- A development-only way to inject readings into the running app (debug builds only), so the panel and the phone page
  can be tried before the adapter.
- Order of work: port + MC-MT1 + fake → MC-MT2 run with second press and lists + MC-MT3 writes → desktop panel and
  phone page (after the design handoff) → BLE adapter from the SDK → hardware acceptance on the work Mac (M-MT5).
- The tape and the SDK are both in hand, so the adapter is not blocked; no keyboard-mode bridge (card MT4).

## Measurement ledger entries (registered in chapter 14 by the inventory, D40)
Rows M-MT1…M-MT6 reworded by the inventory so a test on the production path (fake tape, `ManualClock`, the real tape
service, run holder and attribute write path; MC-MT14) can decide each one; their intent is unchanged. M-MT7…M-MT9
are new: the invariants of MC-MT6, MC-MT13 and MC-MT8/MC-MT9. Chapter 14 holds the same rows (the ledger is the
authority for IDs; this table is their origin).

| ID | Contract | Observable outcome | Defect family guarded |
|---|---|---|---|
| **M-MT1** | MC-MT1, MC-MT4, MC-MT7 rows 1–6, 10 | A reading changes no attribute value of any item when: no run is open; the run is on Properties, asking a count or at Done; the reading is `stored` (it arrived before the sync window closed: `ManualClock` +1999 ms after the last item → stored, +2000 → live); its `(device_id, uuid)` was seen before in this process; or it was received before arming or before the current step became ready. A run only ever writes the item it was armed for. | a stray press or a memory sync silently editing an item |
| **M-MT2** | MC-MT7 rows 7–11, choosing | A reading writes only the step (entry) the acceptance table names: in `ready(p)` it writes p; inside the review pause (`ManualClock` < 500 ms after the press) it writes next-empty(p), never p, and with nothing left it writes nothing; a step (entry) that holds a value is written by a reading only after it is chosen; choosing writes nothing. | a quick second press overwriting the wrong dimension |
| **M-MT3** | MC-MT3, MC-MT10, MC-30, 07 | Each written reading stores exactly `((length_um + 500) / 1 000 + 5) / 10` cm (the display's whole millimetre, then the nearest cm; D43, D44) in the step's mapped field in the form its kind takes (`"121"`; a list with entry i set; `{"value": "121", "unit": "cm"}`): 1 203 500 µm → 121, 1 200 000 → 120, 1 → 1, 0 → 0; typed values are stored as typed; provenance `human`; each reading, typed value or count answer is its own undo step ("Measure …", "Type …", "Set …", never merged), and undo restores the field's previous value; no integration call is made by any of it. | wrong field, wrong rounding, ghost writes, undo that swallows two readings |
| **M-MT4** | MC-MT5, MC-MT6 | Tape status changes (disconnect, sleep, reconnect, sync) and an App rebuild by a settings save leave the run's item, page, position and values unchanged; the reconnect policy, as a pure function over time, makes at most 5 connect attempts in a fast phase of at most 60 s and then at most one 10 s scan per 60 s; typed values are written with no tape chosen. | losing work when the tape sleeps; reconnect storms |
| **M-MT5** | MC-MT13 (hardware acceptance, operational; not a CI row) | Recorded on the work Mac with the real T1M (`evidence/reekon_t1m.md` §Probes P1–P9): 100 presses give exactly 100 readings, each equal to the tape's display rounded to the nearest cm (D44); a sync burst after power-on fills nothing; sleep/wake, out-of-range and power-cycle reconnect; the macOS MTU and live-without-sync observed. Decided by the owner's recorded result, never assumed. | a protocol reading that passes every fake-based test |
| **M-MT6** | MC-MT6, MC-MT11 | Every run change emits one full snapshot with a `rev` higher than every earlier one, and the Mac event and the phone socket carry the same snapshot; a phone that reopens its socket gets, by one `GET`, a snapshot equal to the Mac's latest; an action from either screen naming a run that is not current is refused (`run_changed`, 409) and changes nothing; a phone request id sent twice is applied once. | two screens disagreeing about the item |
| **M-MT7** | MC-MT6 | A run closes on Done, the last view leaving (a phone with no open socket for 60 s counts as left), a session switch, arming another item, or its session's item changing; after it closes, readings and actions naming it write nothing. | a forgotten armed run editing an item later |
| **M-MT8** | MC-MT13 (decode on SDK-derived fixtures, rule 17) | On byte fixtures built from the SDK's figures: a tape item (opcode 13) gives exactly its uuid, `position_um` (offset 8, signed) and flags (offset 16, item masks); opcode 4, opcodes 14–24 and unknown opcodes give no reading and no `Malformed`; a short or length-inconsistent message gives `Malformed` and no reading; REEKON manufacturer data (company ID removed) gives `device_type` and the device_id as 16 lowercase hex digits most significant byte first. | lengths read from the wrong bytes, the wrong tape recognised |
| **M-MT9** | MC-MT8, MC-MT9 | A list step's entries are 1…n for the count read when it became current; a reading appends at `|L| + 1` or replaces a chosen entry, never leaves a gap and never writes past n; entries beyond the count are kept; a count answer is written to the count field when there is one; the count field setting is accepted only on a `decimal_list` dimension and only with a whole-number field of the item type, and a set's count change applies only in that set. | a list measured with the wrong number of entries, or entries landing in the wrong place |

## Corrections after the hardware check (owner 2026-12-12, D46; supersede the sentences marked "→ D46")
The owner used the build with the real tape on the Mac and the phone. What changes:
1. **The measuring drawing is the view's example drawing** (08E MC-VA1), the one made on Settings › Views when the
   view's lines are set up. Owner: "the simple fact of making one on the view already makes it the preview one for that
   shooting template". Every step shows the example drawing of the view that holds its line (the example of the view's
   own shot, `dimension_guide_views.container_id`), with the lines placed on it exactly as the Views page places them
   (`lines_on_example`, every rule, the guide set the run uses). Neither the item's own illustration nor a "Keep as
   guide" reference drawing is shown any more; **Keep as guide is removed** (its button and dialog; kept reference
   drawings stay in the database and are still offered as a free example on Views, VA-D9). A view with no ready example
   drawing shows its name and "No drawing for this view yet — make one in Settings › Views".
2. **Fast:** each view's drawing is one file fetched once per run (all of the guide's views when the run opens, both
   screens); the current line is drawn **over** it by the screen (highlighted, the value at its side), not burnt into a
   new image per step. Moving between steps never empties the frame: the previous drawing stays until the next one is
   shown. A step whose dimension has no line on any view, and Done, show the first view's drawing unzoomed with no
   highlight (never an empty square).
3. **Zoom like the design** (10I_measuring_mac.dc.html, `renderVals`): the frame glides (0.6 s, eased) to a **context
   box** around the current line, scale `min(W/bw, H/bh) × 0.86`, at least 1 and at most 2.5. The box is the line's own
   box widened by 15 % of the line's length at each end and, across the line, at least 40 % of the line's length (and at
   least 20 % of the drawing's shorter side), centred on the line. The drawing keeps its own aspect inside the square
   frame (letterboxed); line points are fractions of the drawing and are mapped through the letterbox. A frame chosen by
   the owner per measurement is not built (later, if some drawings frame badly).
4. **A list step's count without a count field** (MC-MT8): the count is, in order, the count field's value; else the
   run's answer for that step, **kept per step for the whole run** (leaving the step and coming back never asks again);
   else the **length of the stored list** when it has entries (MTC1 round 1: the answer comes first, so "2" with one
   entry measured stays 2). A step not measured is marked on its row (Mac and phone), so "6 of 7"
   always shows which one is missing.
5. **No sync window** (MC-MT4, MC-MT5; after D45's probe P3 the tape sends nothing unasked): on connect the adapter
   reports `connected` directly; every reading after subscribing is live; "Tape memory still loading" and the status
   `syncing` are no longer shown for the T1M (the service keeps its window code for a future adapter that requests a
   memory: `SyncRequested` still opens it).
6. **The phone's typed value and count** (MC-MT11, MC-MT12): a typed value is sent when the field loses focus or another
   row is chosen (the phone's decimal keypad has no Return key), not only on Return; the count field has a visible
   **OK** that sends the shown number even when unchanged.
7. **Instant on the phone** (book D31, guide 05_working "How to make an action instant"): choosing a row, a typed value
   and a count answer show at once through one lane per run (`measuring:<run>`), folded over the kept snapshot and
   replaced by the answer; the Mac's own actions use the same lane.
8. **Start over** (owner 2026-12-12: "the user might have messed it up and wants to start fresh"). In the three-dot menu
   of the measuring screen (Mac popup and phone page), on the Dimensions page: "Start over…" asks "Clear all dimensions
   and start from the first? You can undo it." (Start over / Cancel). It clears the value of every dimension field of
   the run's guide (lists to empty) and the run's kept count answers, as **one** history step of the session (one undo
   puts every value back, MC-30), written like the run's other writes (provenance human, an edit for Manager's activity
   signal), and the run moves to the first step. Properties are not touched (a count field is a property). Disabled when
   no dimension has a value.
9. **The drawings follow the rule** (owner 2026-12-13). The run's guide is the item type's guide with the template rule
   the item's properties select now (08D sets: a rule can move a view to another shot, change or add lines and views),
   so the drawing of each view is that rule's example and its lines are that rule's. The run snapshot carries the rule
   in use (`rule_id`); both screens key the run's drawings by it, so a property changed on the Properties page that
   switches the rule shows that rule's drawings at once.
10. **No "Press tape" button** (owner 2026-12-13: "not useful at all"): the development build's dashed button in the
    drawing's corner is removed (MC-MT14's development tape stays for tests and `PSM_DEV_TAPE`).

## Corrections after a work day (owner 2026-12-16, E43; supersede the sentences they name)
Evidence `evidence/usage_2026-12-15.md` §Measuring and tape. Decided with the owner (2026-12-16, "yes" to each):
11. **Straight to Dimensions when the properties are filled** (amends MC-MT6, MC-MT12). A new run opens on Properties
    only when the item has no type or at least one **set field** (the fields the phone's start step fills, the type's
    rule condition keys) is empty: no value, null, blank text or an empty list (`false` and `0` are values). A value the
    AI suggested counts as filled. Count fields never force the Properties page (an empty count is asked at the list
    step, D39). Otherwise the run opens on Dimensions; "Back to properties" stays. Joining a run that exists keeps its
    page.
12. **The item's own drawing when it has one** (supersedes point 1's "Neither the item's own illustration … is shown").
    Per view: the session's own illustration of that view when it has a delivered drawing that is not removed or failed
    (any approval state), with its lines' ends as placed on it; else the view's example drawing as today. Views mix
    sources freely. The drawing layer is served without lines (the screens draw the current line over it, point 2), keyed
    by its content hash; framed drawings (08D §28.5) are served framed.
13. **Drawings refresh within a run** on both screens: a drawing delivered, redrawn, framed or re-placed for the run's
    session, and an example or line set-up changed on Settings › Views, bump the run's `drawings_rev`; both screens key
    the run's drawings by run, rule and `drawings_rev`, through the run's existing change message (Mac event and phone
    socket alike). No restart, no reopen. Run ids never repeat across app restarts (seeded from the clock, like `rev`).
14. **The tape connects by itself while measuring** (amends MC-MT5, MC-MT13). While any measuring run is open (Mac popup
    or phone page) the tape adapter **attends**:
    - on the run's open, if not connected, it starts a fast phase at once (exactly what Retry does; nothing when
      connected or already searching);
    - it scans **continuously** (no 10 s-per-minute "away" pattern) and connects the moment the tape advertises; it
      never settles at "away" while attending, it keeps retrying with backoff (1, 2, 4, 8 s, then every 8 s);
    - it first asks the system for a tape it still holds connected (CoreBluetooth's retrieve-connected for the T1M's
      service) and connects to that directly;
    - every connect step and every disconnect has a timeout (10 s; a timeout is a failed attempt), so "Reconnecting…"
      can never hang;
    - after Bluetooth comes back on, and on Retry, it re-reads the adapter's power state instead of trusting the last
      event, and forgets stale peripheral handles;
    - the status while searching says what to do: "Searching — press the tape's button".
    When the last run closes it returns to today's slow phase.
15. **The Mac stays awake while measuring.** While any measuring run is open the app holds the idle-sleep assertion
    (the sleep-inhibitor port the camera uses), released when the last run closes; the owner accepts the battery cost
    (2026-12-16). The tape's own sleep is unchanged.
16. **Hardware check** (owner, with the tape): connect, leave the tape idle until it sleeps, close and reopen the
    measuring page, press the tape's button: connected within 5 s without Retry; same after the Mac slept; no
    "Reconnecting…" longer than 60 s without a press; 20 min of phone measuring with the Mac untouched: no disconnect.

## Dimensions when the session is created (owner 2026-12-24, E49; supersede the sentences they name)

**Why (owner).** Two things need the measurements before anything else runs:
- **Shooting-template sets based on dimensions** (10G §11, §16) remove manual reframing only if the set is known
  before the first shot.
- **The standard drawing sheet** (08D §32) is exact only when each view's size values are known.

So taking dimensions becomes part of creating a session: first the properties form, then the dimensions form with
its drawing. Decided with the owner (2026-12-24, "yes … with your recommendations"):

17. **New session continues into measuring.** On the Mac (the New session picker) and on the phone (its New session
    search), picking an item or creating one opens the session and, at once, the measuring sequence for its item:
    **Properties → Dimensions → the session**. On the Mac this is the measuring popup (§What the photographer gets,
    point 2); on the phone it is the existing page sequence.
    - Rule 11 (E43) applies to both pages: a page whose fields are all filled is skipped.
    - An item whose type has no guide and no set fields opens straight into the session, as today.
    - The last button reads **Open session** when the sequence was started by New session, and **Done** otherwise.
18. **Measuring fields leave the Properties page.**
    - The Properties page shows the item type, the set fields (the type's rule condition keys) and the count fields
      (MC-MT9).
    - It leaves out every field that is a dimension of the item type's Dimension guide, in any of its sets. A
      dimension used by a set condition (for example "Width greater than 180 cm") is filled on the Dimensions page,
      not on Properties.
    - Amends MC-MT12. The product form (D) still shows the dimension fields with the same stored value, editable
      there too (one value, one write path, MC-9).
19. **What sets depend on is measured first.**
    - The Dimensions list puts first the dimensions whose field appears in any condition of the item type's
      shooting-template sets, in the guide's order among themselves. The rest follow in the guide's order.
    - The run's next-empty rule and auto-advance follow this order.
    - Amends MT10 ("one order"): it is still one order, the guide's, with set dimensions moved to the top.
20. **The set is chosen again live.**
    - After every value written on either page, the set in use is chosen again (10G §11, narrowest wins).
    - If it changes, the Dimensions list and drawing change on the spot. Steps the new set adds appear in their place
      by point 19's order. Steps it leaves out are hidden and keep their values.
    - The current step stays if it is still in the list, otherwise the run moves to the next empty step.
    - Supersedes MC-MT7's snapshot at arming and the "changes the next run, not this one" sentence of §Measuring
      orders. The run's `drawings_rev` (E43 rule 13) is bumped on a set change.
21. **Required values before Open session.**
    - Required: every dimension used by a set condition, and every dimension giving a size of an exported view (its
      full-width or full-height line, 08D §32 point 2; since E51: its "Drawn at" fields, 08D §32B). They are marked required, whatever the guide says.
    - **Open session** stays disabled until they are filled, and its note names what is missing.
    - Other dimensions keep the guide's required/optional meaning and never block.
    - The popup's close button still opens the session (nothing traps the photographer). That session's header then
      shows **Dimensions to take**, which reopens the sequence, and the illustrator waits for the missing values (08D
      §32 point 4).
    - Amends "Done is never blocked" for the New session sequence only. Opening measuring from the tape button or
      the Dimensions strip keeps today's never-blocked Done.
22. **Values changed later.** A set field or dimension changed after shooting follows 10G §11 rule 3: shots not yet
    taken follow the new set, and placed photos keep their place and framing. Drawings recompose their lines and sheet
    with no model call (08D §6, §32 point 5).

## Contracts for dimensions when the session is created (mechanism inventory 2026-12-24, E50)

These make rules 17–22 exact and win over earlier sentences they name. **(inventory decision)** marks what is listed for
ratification at the end.

### MC-MT15 — The sequence New session starts
- **Where.** The Mac's New session window (`features/sessions/NewSessionDialog.tsx`) and the phone's Sessions screen when an
  **item** is picked or created. Opening an existing *session* from a list, moving photos to an item, and assigning the
  Unassigned photos do not start it.
- **Order.** (1) the session is created or opened and is the **active** session (MC-MT6 arms only for it); (2) for a shop
  item whose type has set conditions or a guide, the shop's values are read first, within the read's present time limit;
  on failure the stored values count; (3) the pages are decided; (4) the run is armed, or none is.
- Reading before deciding matters: today the phone reads some shop values in the background after its answer, and the
  photographer would be asked for a width the shop already has.
- **Origin.** The run keeps `origin: new_session | tool`. Attaching with `new_session` to a run of the same item raises it
  to `new_session`; nothing lowers it. The snapshot carries it, so both screens show the same last button: **Open
  session** or **Done**.
- **Pages, first match:** Properties when it is needed (MC-MT16) · Dimensions when at least one available step has no value ·
  otherwise no run: the session opens. "All filled" therefore means **every** available step, optional ones included; only
  the required ones block (MC-MT19).
- After Properties, Continue goes to Dimensions, or opens the session when no available step is empty. With no guide the
  last button of Properties is Open session.
- **The phone's** "Start shooting" step and the Mac window's own property fields are replaced by this sequence, so there is
  one place and one write path. Leaving with ‹ or × at any page opens the session (rule 21).
- An app restart during the sequence loses the run, never a value; "Dimensions to take" (MC-MT20) brings it back.

### MC-MT16 — What stays on Properties
- **Fields, in order:** item type; the type's rule condition keys (`rule_keys` order) that are not measuring fields; the
  count keys (MC-MT12 (2)).
- **Measuring field:** a key that is a dimension of the item type's guide in the Original **or in any set**, and whose step
  would be available (MC-MT7). A dimension the run cannot write (a text field, a missing definition) stays on Properties:
  otherwise it could be filled nowhere in the sequence **(inventory decision)**.
- **Properties is needed** when the item has no type, or a condition key that is **not** a measuring field is empty. An empty
  dimension no longer opens Properties; an empty count field never did (E43 rule 11 stands).
- `set` on this page refuses a measuring field as it refuses any key not listed. The phone's `fields` and `set_field` use
  the same list, so the two screens cannot differ.

### MC-MT17 — The Dimensions list: which steps, what order, how they are named
- **Steps** = the effective guide's dimensions ∪ every measuring field that is a condition key. The second part matters when
  the set in use leaves such a dimension out, or only another set has it: without a step the condition could never be
  filled **(inventory decision)**. Such a step shows the first view's drawing without a highlight.
- **One step per attribute key.** If the Original and a set both define the key, the effective guide's definition counts;
  for a key outside it, the Original's, then the first set in the template's order.
- **Order (total):** condition dimensions first; inside both parts the effective guide's order, then dimensions outside it
  by Original position, then set order, then position, then key.
- **A step is addressed by its attribute key**, no longer by its index: position, `last_write`, kept count answers,
  `choose`, `type`, `count` and their phone messages. The list can now change under a screen, and an index sent from the
  screen a moment earlier would write into another field. A key not in the list is refused `step_gone` (409) and writes
  nothing. A message with only an index is refused the same way. `index` stays in the snapshot for display.

### MC-MT18 — Choosing the set again while measuring
- **When.** After every change of an attribute value of the run's item, whoever made it (reading, typed value, count,
  property, undo, Start over, the product form), under the run's lock and before the next step is chosen.
- **How.** The one resolver of 10G §11 rule 3, from stored values only. The answer depends on values alone, so it cannot
  swing back and forth. The set in use is read from it, not kept in the run.
- **What changes.** If the effective guide or its order differs, the steps are rebuilt. Steps that go keep their stored
  values and kept counts. `drawings_rev` rises once. The snapshot carries the new list, `rule_id` and position together.
- **Position.** The current key is still listed → it stays, with its phase and pause. Gone → next empty (below), counted
  from the place where it stood.
- **Next empty.** Forward from the current step as in MC-MT7. If there is none: the first empty available step from the top
  that either joined the list during this run after the position had passed its place, or is required and
  `origin = new_session`. Else `at_done`. So a step added above is reached, and one skipped on purpose does not return,
  unless it blocks Open session **(inventory decision)**.
  *(DS11 projection, 2026-12-25, orchestrator; for the owner's glance)* From a step reached that way, the next is its own
  list's missing entries, then only the other steps that joined above; choosing a row by hand returns to the forward rule. A
  step that was still ahead of the position and is now above it counts as joined. A joined step loses the mark when the run
  enters it going forward, when a row is chosen by hand from it, or when it leaves the list.
- **The quick second press.** After a reading, if the next target is not the step that was next before the set changed, the
  review pause ends, the run is `ready` on the new target, and its `ready_since` is 500 ms later. A press inside that time is
  ignored with the notice `steps_changed`: "The list changed — press again". The photographer pressed for a step that is no
  longer next **(inventory decision)**. If the next target is unchanged, rows 7–9 of MC-MT7 apply as today.
- **Start over** clears the steps listed at that moment, in one history step; hidden ones keep their values.

### MC-MT19 — Required values and Open session
- **Required keys** = every measuring field that is a condition key of the type's sets ∪ every field of every qualifying size
  line (MC-DI6, sum lines' members included) of the exported views of the effective guide that can be sized. Computed
  again with the list. A step is shown required when it is in this set or the guide says so.
- **Filled** is the illustrator's test (MC-DI6): a valid value, above 0 for a size; a list with its entries, or with a
  valid count of 0. One function serves both, so the gate never opens onto a drawing that then waits. A condition field
  that is no size may be 0.
- **Blocking** = required, not filled, step available. An unavailable step is named with its reason but does not block:
  nobody could fill it here.
- **The gate is in the service.** `done` on a `new_session` run with blocking keys is refused `values_missing` with their
  labels and changes nothing; the disabled button is only its picture. Note: "Still needed: <names>". On a `tool` run `done`
  is never refused; the guide's own required mark never blocks.
- **Closing** (× on the Mac, leaving on the phone) detaches as today and is never refused.

### MC-MT20 — "Dimensions to take"
- **Derived, never stored:** shown for a session that is not published, has an item whose type has a guide, and has at least
  one blocking key (MC-MT19). It disappears by itself however the value arrives.
- It therefore also shows on open sessions created before this build, whose drawings wait for the same values
  **(inventory decision)**.
- On the Mac's session header; on the phone on the row that opens the measuring page. Tapping it starts the sequence with
  `origin = new_session` on Dimensions.

### Resolved here, for the owner's ratification (E50)
- **R-12** A page is skipped only when all its fields are filled, optional ones too; count fields alone never open
  Properties (rule 17 against E43 rule 11).
- **R-13** A condition's dimension always has a step, even if the set in use leaves it out; one the tape page cannot write
  stays on Properties (rule 18 left both without a place).
- **R-14** A step that a new set adds above the current one is visited at the end, before Open session.
- **R-15** A quick second press just after the list changed is not used.
- **R-16** "Dimensions to take" shows on every unpublished session with required values missing.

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

Answered 2026-12-11: **MT1** the guide's fields (decimal cm, lists, legacy Dimension) · **MT2** whole cm, always up (superseded 2026-12-12 by D44: to the nearest cm on the display's millimetres) ·
**MT3** second press per dimension: Retake or Next (superseded by MT9) · **MT4** no keyboard mode, SDK in hand · **MT5** REEKON allows
publishing the adapter · **MT6** the phone measures in this build, beside the set properties · **MT7** a list's
entries = its count field (the template's set question; it may be empty, then the step asks) · **MT8** round and square tables
are sets of one template; a set changes the guide's dimensions and count fields like any other difference · **MT9** no
second-press rule: a quick second press fills the next empty step · **MT10** one order, the Dimensions list's ·
**MT11** the phone types a value by tapping the current value (number keypad); and no explanation line on either
screen.

Shaper decisions open to the owner: typed values are not rounded up; no-count list asks "How many?" first; relative/center readings accepted and
labelled, negative refused. Inventory decisions (marked **(inventory decision)** in §Inventory additions) are listed
for ratification in changelog D40; none changes what the owner's design shows.

Design comments folded in (owner, 2026-12-11, on the design canvas; the full design in §The design, D37): no Properties/Measure switch (a sequence:
Properties → Dimensions → the session's photos, the header's back arrow goes back); no Retake button (choosing the row
is the retake); no Save and no Skip (a reading is written at once, moving on leaves a step empty); Done at the end of
the list.
