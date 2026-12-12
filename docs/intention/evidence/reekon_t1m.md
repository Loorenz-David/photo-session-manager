# REEKON T1M Utility — source evidence

Started 2026-11-21 by the shaper for chapter `book/10I_measuring_tape.md`. Holds only verified facts with their
source and date. Nothing here is a protocol fact until the vendor's BLE guide/SDK (v1.5, October 2026, by request
from dev@reekon.tools) is received and its terms allow recording it (10I card MT5). *2026-12-11: SDK received, and
REEKON allows publishing the adapter (owner, card MT5): protocol facts are recorded below with their figure. The PDF
itself is REEKON's document and is not committed; it stays with the owner.*

## Status
| Item | State |
|---|---|
| Hardware (T1M Utility, metric) | in the owner's hands (2026-12-11); firmware version to record |
| BLE Connection Guide and SDK, Rev 1.5, October 2026 | received 2026-12-11 (20 pages; describes T1M firmware V1.5.0) |
| Licence / redistribution terms | REEKON allows publishing the adapter (owner, 2026-12-11); logos and product images need separate permission (SDK p.3) |

## Facts from the vendor's public pages (fetched 2026-11-21)
Product page `https://reekon.tools/products/t1m-utility-digital-tape-measure-tool`; Bluetooth page
`https://reekon.tools/pages/bluetooth-measuring-tools`.

| # | Fact | Source |
|---|---|---|
| F1 | A measurement is saved "with a single button press"; continuous streaming is not described. | product page |
| F2 | Bluetooth sharing to the vendor's REEKON ROCK and BOLDR apps; "Keyboard Emulation Mode"; "open software and connection options". | product page |
| F3 | Bluetooth 5.0. | product page |
| F4 | Accuracy "beyond 1/32 in" (0.5 mm in the FAQ). Display resolution not stated. | product page |
| F5 | Displays English and metric units; blades in English, metric or split units. | product page |
| F6 | "1000+ Measurement Memory" on the device (relevant to MC-MT1 `origin`: stored readings may be synced). | product page |
| F7 | Battery 150 h+ (FAQ: >100 h continual use), USB-C rechargeable; "Automatic Sleep Mode", timeout not stated. | product page |
| F8 | Keyboard mode types a measurement into any text field and can auto-advance spreadsheet cells; the exact typed string (unit suffix, Enter/Tab) is not stated. | Bluetooth page |
| F9 | An SDK/API/MCP access route exists and is linked from the Bluetooth page. | Bluetooth page |

The support articles cited by the owner's draft (BLE Connection Guide and SDK; "Is the T1M Bluetooth connected?")
returned HTTP 403 to automated fetching on 2026-11-21; read them in a browser and record facts here.

## Facts from the SDK (Rev 1.5, October 2026; read 2026-12-11)
Every number is little-endian. "Measurement" is REEKON's word for a 10I reading.

| # | Fact | SDK |
|---|---|---|
| S1 | Four steps: find (advertising), connect (no pairing), get saved measurements, get new ones as they are saved. | p.5 How It Works |
| S2 | Scan **actively**: REEKON data is in the scan response. Manufacturer data (AD 0xFF, 11 bytes): company ID `0x0DF4` (sent `F4 0D`), device_type (1 byte), device_id (8 bytes, little-endian). Service Data (AD 0x16): `0F 18` then battery percent. | Fig. 1, p.6 |
| S3 | device_type: 0 unknown, 1 T1, **2 T1M 16 ft, 3 T1M 25 ft**, 4 reserved, 5 T1R. | Fig. 2, p.6 |
| S4 | device_id is permanent and unique; written as 16 lowercase hex digits, most significant byte first, it equals the Serial Number (0x2A25) on the T1M. Use it to recognise a tool: the Bluetooth address can change. | p.6 (below Fig. 1) |
| S5 | **Keyboard mode:** the tool advertises the HID service `0x1812` (or its name ends in " [HID]"), sends nothing to apps, and the T1M sends no scan response. The user switches back to APP in the tool's Bluetooth menu. | p.5 step 2, Fig. 1 (p.6) |
| S6 | One app at a time; the tool stops advertising while connected. It advertises only while awake; any button press wakes it. | p.5 step 3 |
| S7 | Sync Service `43744f76-de4d-4b05-a14a-0c133a785d8e`: Comm `6f0b2d1e-99e2-4ef4-bfab-70a5f3890f32` (write, notify); Protocol Version `2731f0a6-c56c-4da8-85bd-a586145ad952` (read, uint32: 3 on the T1M). No Sync Service = old firmware or recovery mode. | Fig. 3 (p.7), p.5 step 4 |
| S8 | State Service `7ad09b02-1f68-4c68-922f-a063dfdb7912`: Live Measurement `0d689f63-fdf9-4f0f-8522-736d4723ad2f` (read, int32 µm, empty when no valid reading; not notified: poll, e.g. every 200 ms); Device Name `0d689f65-fdf9-4f0f-8522-736d4723ad2f` (read, write). Other State characteristics, the firmware-update service, Find My and HID are for REEKON only: do not read or write them (some force pairing). | Fig. 3 (p.7) |
| S9 | Battery 0x180F / Battery Level 0x2A19 (read, notify). Device Information 0x180A incl. Firmware Revision 0x2A26. | Fig. 3 (p.7) |
| S10 | MTU: a measurement arrives only if its whole message fits; at least **45 bytes for the T1M**. iOS raises it automatically (macOS: to observe). | p.5 step 5, Fig. 8 (p.9) |
| S11 | Subscribe by writing `0x0001` to Comm's configuration descriptor; never enable indications. | p.6 step 7 (the list continues on p.6) |
| S12 | Comm message: opcode (uint32), data_len (uint32), data. One message per write or notification. Ignore unknown opcodes. | Fig. 4 (p.8), Opcodes (p.7) |
| S13 | Opcodes: 0 NOP; 1, 2 Start/Cancel Update (internal, Start Update **erases** the saved measurements); 3 Locate (unsupported); 4 Legacy Measurement (tool); **5 Request Unsynced** (app); 7 Request All (app); 9 unsupported; 11 Set Laser (no effect on T1M); 12 Tare Black Box (internal); **13–24 measurement item** (tool). Unsupported opcode → ATT error 0x06. | Fig. 5 (p.8) |
| S14 | T1M sends each saved measurement as a Legacy Measurement (4) **then** a tape item (13) with the same uuid: keep the item, drop the legacy one. Firmware older than V1.3.1 sends only opcode 4. The T1M sends only tape items. | p.9 Measurement Sync, Fig. 8 (p.9) |
| S15 | Item header: type (uint8, opcode − 12), uuid (uint32 at 1), group_number (uint8 at 5), item_number (uint16 at 6). Tape item (34 bytes): position_um (int32 at 8, the value the tool showed, with measuring reference, relative zero and center mode applied), rel_zero_um (int32 at 12), flags (uint16 at 16), offset_um (int32 at 18). | Fig. 10 (p.10), Fig. 11 (p.11) |
| S16 | Item flags: 0x0001 REL, 0x0002 CENTER (half the measured distance), 0x0004 MEASURE BACK (body length included), 0x0008/0x0010/0x0040/0x0080 T1R only. | Fig. 18 (p.12) |
| S17 | "position_um is final": show it as is. Lengths in µm (÷1000 for mm). | p.13 |
| S18 | **Sync:** each saved measurement is sent live the moment it is saved, and on request (5: unsynced, 7: all). About one per connection interval. **No message ends a sync**: finished after ~2 s with nothing. On the T1M the first request after power-on sends **every** saved measurement; later requests send those saved since. The same measurement can arrive more than once: identify it by device_id + uuid. Deleting on the tool is not reported. The SYNC flag exists only on the T1's legacy message: **the T1M does not mark live vs synced.** | p.9 Measurement Sync |
| S19 | ~3 min after its last use the T1M **stops advertising but keeps the connection up** (the T1 disconnects). | Fig. 8 (p.10) |
| S20 | Examples are TypeScript with react-native-ble-manager (REEKON's own app); reference only. | p.13–17 |
| S21 | Device Information (0x180A): Manufacturer Name 0x2A29 "REEKON Tools"; Model Number 0x2A24 = device_type as text; **Serial Number 0x2A25 = device_id as 16 hex digits on the T1M** (T1: the encoder chip's ID; its device_id is in Software Revision 0x2A28); **Firmware Revision 0x2A26** a string such as "V1.1.7"; PnP ID 0x2A50: vendor 0x0DF4, product 2 = T1M. | Fig. 3, p.7 |
| S22 | Protocol Version "goes up only for a change that would break older apps"; new opcodes are added at the end of the table and do **not** change it. | Fig. 3 (p.7), p.8 under Fig. 5 |
| S23 | A tool answers an opcode it does not support with ATT error 0x06 (Request Not Supported); "use write with response to see the error". | p.8 under Fig. 5 |
| S24 | Request Unsynced (5) carries no data: the whole message is `05 00 00 00 00 00 00 00` (opcode 5, data_len 0, little-endian). Request All (7) re-sends every saved measurement. Opcodes 6, 8, 10 are responses, not used; 9 and 3 unsupported. | Fig. 4, Fig. 5 (p.8); Example 3 `writeOpcode` (p.15) |
| S25 | "A message always fits in one write or one notification." | p.7 Opcodes |
| S26 | Item: an 8-byte header then type-specific fields; offsets count from the first byte after data_len; bytes a figure does not list are 0 ("read the fields for the item's type and ignore the rest"). Header: type (uint8, = opcode − 12; tape = 1) @0, uuid (uint32, "a random number chosen when the measurement was saved") @1, group_number (uint8) @5, item_number (uint16) @6. T1M items are 34 bytes and only tape items. | p.10 Measurement Items, Fig. 9, Fig. 10 (p.10) |
| S27 | **Flag masks differ between the two messages.** Legacy (opcode 4, flags uint32 @4): SYNC 0x0001 (T1 only), REL 0x0002, MEASURE BACK 0x0004, CENTER 0x0008, MARKING LASER 0x0080. Item (flags uint16 @16): REL 0x0001, CENTER 0x0002, MEASURE BACK 0x0004, then T1R-only bits. | Fig. 6 (p.8), Fig. 7 (p.9), Fig. 18 (p.12) |
| S28 | Advertising packet (not the scan response): Flags 0x06; Complete Local Name, always 16 bytes of UTF-8 padded with `0x00` (trim them), default "REEKON T1M", user-changeable; Appearance 0x0000 in App mode, 0x03C1 (keyboard) in Keyboard mode; 16-bit Service UUIDs: Battery 0x180F, Keyboard mode adds HID 0x1812. | Fig. 1, p.6 |
| S29 | Smallest MTU per tool: T1 35, **T1M 45**, T1R 85; on Android request 498; "iOS raises it automatically" (macOS not stated). | p.5 step 5, Fig. 8 (p.9) |
| S30 | Live Measurement: int32 µm "as the screen shows it", empty when there is no valid reading; a read of fewer than 4 bytes means no value. Poll, e.g. every 200 ms. | Fig. 3 (p.7), Example 6 (p.17) |
| S31 | REEKON's own parser: the BLE library keys manufacturer data by company ID and **leaves the ID out of the bytes**; skip when fewer than 9 bytes; `deviceType = bytes[0]`; `deviceId = bytes[1..9]` reversed, each byte as 2 lowercase hex digits; battery = Service Data `180f` byte 0. | Example 2, p.14 |
| S32 | REEKON's item parser: needs at least the type's size (tape 34) or returns nothing ("a newer type, or too short"); tape fields position_um i32 @8, rel_zero_um i32 @12, flags u16 @16, offset_um i32 @18. Legacy parser needs 24 bytes. | Example 4 (p.15), Example 5 (p.16) |
| S33 | REEKON's connect order: connect → discover services → no Sync Service = "needs a firmware update" → (Android: MTU 498) → read Protocol Version → start notifications on Comm → write Request Unsynced. | Example 3, p.15 |

Page numbers are the PDF's printed page numbers (bottom right of each page). Facts S21–S33 added by the mechanism
inventory 2026-12-12 (changelog D40); pages added to S1–S20 the same day.

## Probes (UNPROBED — hardware facts the inventory could not check; the content of M-MT5)
No Bluetooth scan was started by the inventory (a macOS privacy prompt would have blocked the unattended night).
Each probe is run on the work Mac with the real T1M and a debug build logging `tape.*` lines; record the result here
with the date, the tape's Firmware Revision and the app build.

| # | Fact to establish | How to check | Contract that uses it |
|---|---|---|---|
| P1 | Firmware version of the owner's tape (minimum V1.5.0) | Read Firmware Revision 0x2A26 at connect (logged); below V1.5.0 the status is `update_needed` | MC-MT13 connect sequence |
| P2 | The MTU macOS negotiates (≥ 45 needed) | The `tape.mtu` log line after discovery; then 20 presses all arrive | MC-MT13 |
| P3 | Whether live items arrive **without** Request Unsynced | A debug build with the request disabled: press 5 times; count items | MC-MT13 (keep the request either way; dropping it is an owner choice) |
| P4 | Sync burst after power-on fills nothing; its duration | Save 50 readings on the tape unconnected, power-cycle, connect with the Dimensions page open: 0 writes, the status shows `syncing` until 2 s after the last item | MC-MT4 window |
| P5 | 100 presses → 100 readings equal to the display | 100 presses with the Dimensions page open on a 100-step scratch guide or by retaking; compare the log with the display | M-MT5 |
| P6 | Sleep keeps the connection; a press wakes it | Leave 5 min idle (no disconnect event logged), then press: the reading arrives | MC-MT5 sleep rule |
| P7 | Out of range / power-off → back: reconnect within the policy | Walk out of range 2 min, return; power off 2 min, on; time to `connected` | MC-MT5 reconnect phases |
| P8 | Bluetooth privacy prompt on an ad-hoc re-signed build; a first-time "Don't Allow" | Install a re-signed build after granting the earlier one; note whether macOS asks again. Also deny once: expected status `not_found` until the app restarts, then `bluetooth_denied` (btleplug maps `Unauthorized` to `Unknown`) | MC-MT13 macOS |
| P9 | Accuracy against a conventional metric tape | 10 lengths 10–250 cm; the stored cm is the tape's mm rounded up | M-MT5 |

### Results — hardware check with the owner's T1M, 2026-12-12 (this Mac; `psm-tape-check` and the dev app)
Logs kept locally in the tape worktree's `.pipeline/hw/` (not committed: they hold the tape's saved readings).

| # | Result | Seen |
|---|---|---|
| P1 | **V1.4.11** (below the SDK's V1.5.0; REEKON's app would not update it). Minimum lowered to V1.4.11 (D45). Device name "TakiyaCollie", T1M 16 ft, protocol **3**, serial = device_id (lowercase hex) | `tape … firmware V1.4.11 protocol 3 mtu 498` |
| P2 | **MTU 498** on macOS (≥ 45 needed); every item decoded, 0 malformed | `tape.mtu 498` |
| P3 | **Live items arrive without Request Unsynced**: 5 presses → 5 live readings within ~1 s each, nothing else sent. With the request, the tape resent its whole memory (248 then ~270 readings, ~7 s of `syncing`) on **every** connection, never marking them synced. → the request is dropped (D45) | `--no-request` run 15:56; earlier runs |
| P4 | With the request: every saved reading arrived `stored`, a second copy of each as a repeat; 0 written. A press made right after power-on arrived inside the window as `stored` (fills nothing, by design). Moot since D45 | runs 15:31, 15:52 |
| P5 | 21 + 5 + 1 presses → exactly that many live readings, no loss, no repeat (100-press run not done; owner judged enough). Display vs sent: the tape sends µm beyond its whole-mm display (600 062 µm while 600 mm shown) → rounding fixed (D43, D44). One press read "13.10" by the owner vs 131 841 µm sent — unconfirmed | run 15:33–15:48 |
| P6 | **Sleep keeps the connection**: 7 min idle, no status change, the next press arrived | 15:38 → 15:45:42 |
| P7 | **Power-off → on**: `Reconnecting…` at once, `Tape away` after 60 s, found at the next minute's scan, `Connected` ~10 s later. Owner repeated it in the app: reconnected; a quick press in the first seconds showed "Tape memory still loading" (the 2 s window), the next one measured | 15:50–15:52; app |
| P8 | Not yet: checked when the first release build is installed (first grant on the dev build: Terminal / the dev app asked once, allowed) | — |
| P9 | 21 known lengths (70 … 5 cm by 5, 6 … 0 by 1) all within ±0.5 mm of the mark (largest 0.42 mm); with D43/D44 rounding all 21 give the intended cm | run 15:33 |

In the app (owner, 2026-12-12): Mac popup and phone page measured with the real tape and worked; corrections listed
separately.

## Open questions (answered from the SDK 2026-12-11; what remains is checked on the hardware)
| # | Question | Answer |
|---|---|---|
| Q1 | How a press arrives | Notification on Comm (S12, S18). |
| Q2 | UUIDs, layout, units, endianness | S7, S8, S12, S15; µm; little-endian. |
| Q3 | One event per press? id? | One item per saved measurement (plus the legacy twin), uuid per measurement (S14, S15, S18). |
| Q4 | Stored sync marked? | **Not marked on the T1M** (S18) → 10I sync-window rule. Hardware: does the tape send live items without request 5? |
| Q5 | Sleep, wake, power-off | S6, S19; reconnect behaviour after power-off: hardware. |
| Q6 | Pairing, firmware, exclusivity | No pairing (S1); firmware ≥ V1.5.0 described (p.5); one app at a time (S6). |
| Q7 | macOS without the vendor app | Nothing in the SDK requires it; hardware confirms (incl. MTU ≥ 45, S10). |
| Q8 | Licence | Owner 2026-12-11: allowed (card MT5). |
| Q9 | Keyboard-mode output | Moot: keyboard mode not used (card MT4); only detected (S5). |

## Open questions (historical, 2026-11-21)
| # | Question | Blocks |
|---|---|---|
| Q1 | How a press arrives: notification, indication, read, or command/response? | adapter design |
| Q2 | Service and characteristic UUIDs; packet layout, units, scale, endianness. | MC-MT1 decoding |
| Q3 | One event per press? Sequence number or id? | MC-MT1 `reading_id`, duplicate rule |
| Q4 | How stored memory is synced on connect, and whether synced readings are marked. | MC-MT1 `origin`, M-MT1 |
| Q5 | Connection behaviour on sleep, wake, power-off; who reconnects. | M-MT4 |
| Q6 | Bonding, pairing, authentication, firmware minimum, exclusive connection (does BOLDR on a phone block us?). | setup steps, status reasons |
| Q7 | Can a macOS CoreBluetooth client connect without the vendor app or cloud? | feasibility |
| Q8 | Licence, NDA, redistribution of the SDK and of protocol details in public source. | card MT5 |
| Q9 | Keyboard-mode output string (unit, decimal separator, terminator). | card MT4 |

## Hardware acceptance (M-MT5) — to record when the tape arrives
*The probes P1–P9 above are the checklist; record results there.*
Record the firmware version (Firmware Revision 0x2A26) first. 100 consecutive presses (count readings, compare each
with the display); a sync burst after power-on fills nothing; whether live items arrive without request 5; the MTU
macOS negotiates; comparison against a conventional metric
tape on 10 lengths; sleep → wake; out of range → return; power-cycle; app restart; phone with BOLDR nearby. Record
observed counts and failures with date, firmware version and app build.
