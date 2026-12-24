# 16 — Shaping changelog

1. **2026-10-23 — Shaper.** First draft (single file) grounded on the Capture One 16.8.6 dictionary;
   official hook properties replace the undocumented `CO_CaptureDone`; milestones renamed S0–S8.
2. **2026-10-23 — Shaper.** `capture-one-mcp` not adopted; `approved` removed from image state;
   per-product capture folder proposed (D1); default group gallery.
3. **2026-10-23 — Owner.** uv runtime, FastAPI standard layout without the contract set, React +
   shadcn/ui, Node allowed, custom dev-app token, public repo.
4. **2026-10-24 — Owner (chat).** Review model: approve / condition / delete with undo; fast original
   preview then adjusted version with toggle; phone remote wanted.
5. **2026-10-24 — Owner (architecture memo).** Commercial direction; Tauri + Python sidecar;
   Items/Attributes/Photos/Sessions vocabulary; integration layer with capabilities; generic
   attribute schema; AI on the generic model; session completion independent of publishing;
   MVP scope, production architecture.
6. **2026-10-24 — Owner.** C1 public, C2 session per item, C3 schema now / agent later, C4 one
   transport, C5 Capture One only provider.
7. **2026-10-24 — Shaper.** Draft restructured into this book (map + chapters) at the owner's
   request so downstream sessions load only relevant chapters. Design handoff folded in:
   ready rule, status order, dirty state, undo timing, toggle, keyboard, field kinds, customize
   fields, batch publish, notifications, condition attribute = `custom.damage_report`.
   "Replace" flag retired in favour of the dirty-state re-publish (N1 opened). N2 and N3 opened.
   Measurement M7 (integration-free completion) added.
8. **2026-10-24 — Owner.** D1 yes; D2 mirror as an editing-provider capability, coloring likely
   not needed; N1 mirror; N2 exclude (yes to recommendation); N3 after the desktop MVP. D4 was
   misread as "Capture One retouch export" and is re-asked in plain words; the owner's real
   question (how the adjusted preview can be live, and reflect later edits) is answered in
   chapter 10 (adjusted hook + sidecar watcher, re-render through the preview recipe).
9. **2026-10-24 — Owner (second architecture memo).** Rust/Tauri replaces Python/FastAPI as the
   backend; Python optional; camera connectivity and editing software are integrations behind
   provider interfaces with capabilities; Shopify stays an optional commerce integration; layers
   frontend / core / services / integrations / infrastructure; Tauri commands thin; MVP
   integrations exactly Sony ZV-E10, Capture One, Shopify; validate packaging early.
10. **2026-10-24 — Shaper.** Memo folded in: chapters 01 (H3, H5, H7, H8), 02, 03, 04, 05, 06, 09,
    10 (renamed "Camera and editing providers"), 11, 12, 13, 14 (M2 → write-direction mirror),
    15 (R16–R25; R1, R2, R8, R10 superseded). Conflicts found and opened as cards: A1 (R8 "one
    transport" vs Tauri commands), A2 (camera provider vs Capture One owning the tether).
    `primary variant adjusted script` added to the hooks in use; VERIFY-8/9/10 added to the
    Capture One evidence. `.gitignore` and `CLAUDE.md` updated to the Rust stack.
11. **2026-10-24 — Owner.** A1 Tauri commands now, server later (R26). A2 camera through Capture
    One for the MVP; the physical camera link (USB or wireless) remains open and must not disturb
    the implementation (R27). D4 to be explained again.
12. **2026-10-24 — Owner.** D4 at publish (R28). Preview refresh rule: 15–20 s after the last edit
    in Capture One, overridden by the app window returning to the front (R29). Open-decision ledger
    empty; status set to READY_FOR_RATIFICATION and the ratification surface presented.
13. **2026-10-24 — Owner: RATIFIED.** David Loorenz approved the ratification surface presented
    2026-10-24 (outcome; measurements M1–M7 verbatim; scope ladder; D2 interpretation confirmed by
    approval; no open cards). Post-ratification changes follow the amendment path: contract-grade
    additions by the mechanism inventory, material semantic changes reopen the gate.
14. **2026-10-25 — Mechanism inventory (round 1).** Contract chapters added: 05A (MC-1…MC-9),
    07A (MC-10…MC-14), 10A (MC-15…MC-20); invariants M8–M27 registered in chapter 14; map rows
    added. Runtime probes against Capture One 16.8.6.25 recorded under VERIFY-1…10 in the
    evidence (VERIFY-11/12 added). Capture-dependent probes are UNPROBED: the camera did not
    release the shutter on any scripted capture. Contradictions resolved by contract, pending
    owner ratification (no product sentence changed): R-I1 session attribution by capture folder
    plus `_Unassigned` folder; R-I2 unreviewed position null, displayed after Main; R-I3 rows may
    move out of a published session; R-I4 photo links scoped by item; R-I5 media nobody confirmed
    removing makes `update` fail rather than be deleted; R-I6 photos deleted or moved after
    confirmation are skipped; R-I7 "Publish failed" label whenever the latest item failed;
    R-I8 attribute writes are a diff and never clear; R-I9 M3's condition clause is over the
    damage-report selection; R-I10 remote dedupe by upload filename only; R-I11 SKUs whose folder names collide ignoring
    case cannot coexist; R-I12 move/copy into a
    session already holding the RAW is refused; R-I13 dirty survives changes made during a
    publish; R-I14 a run sends the attribute values frozen at confirmation; R-I15 sidecar fallback only at startup and focus; R-I16 startup scan covers every
    per-SKU folder; R-I17 `date_time` metafields read-only. Open card I1 (retouch after
    publishing) in chapter 15. Status header unchanged: no material semantic change.
15. **2026-10-25 — Owner: I1 answered Yes** (relayed by the orchestrator). A Capture One retouch
    of a published photo makes the session dirty, and the next publish uploads a new revision and
    replaces the old media in the same gallery place (R30). Contract MC-21 and invariant M28 in
    new chapter 07B; pointers in 05A MC-6, 07 Dirty, 07A MC-11/MC-12, 10A MC-17; map row added.
    Owner decision, so the header stays RATIFIED. R-I1…R-I17 stand (owner informed, no objection).
16. **2026-10-25 — Owner: planner card 2 answered** (relayed by the orchestrator). SKU proposed
    from a prefix and editable before confirming; the owner added that a SKU must stay editable
    after the first picture lands, replacing chapter 05's "immutable once a photo exists" (R31).
    Contract MC-22 and invariant M29 in new chapter 05B: stored folder key frozen at the first
    photo, export under the current SKU, SKU/barcode diff-written to the shop at publish, shop
    clash check at create and edit. Pointers in 05, 05A MC-2/MC-8, 08; map row. Owner decision,
    header stays RATIFIED. Plans P01, P07, P09, P12, P14 and the master plan amended by the
    orchestrator.
17. **2026-10-26 — Grounding fold-back from the Shopify adapter projection** (orchestrator).
    07A: SHOPIFY-VERIFY-6 extended with a search-lag check, SHOPIFY-VERIFY-7 added (atomic create
    with SKU/barcode, identity write). MC-11 prepare notes that a non-atomic create or search lag
    requires a recovery lookup, to be contracted if the probe shows it. MC-13 writability also
    requires the definition's access to permit writes; SV-1 and SV-4 record access and media
    delete. 09: the type map pointer now names 07A MC-13. No product sentence changed; header
    stays RATIFIED.
18. **2026-10-26 — Owner: Shopify access, probe store, condition field** (relayed by the
    orchestrator). Owner's words: "im using a dev app … in the app i have the client key and the
    secrete"; "this is a test store, later upon completion we will use the real store, it should
    be more than enought to change the credentials and shop to make that change"; "the condition
    report images are uploaded to a specific metafield, that is set up on app settings, for now no
    interface, so we will set it up manually ( metafield key space )". New chapter 09A: MC-23
    (client credentials grant, token in memory only, refresh and one 401 retry, error messages,
    store switch by settings) and MC-24 (`integration.condition_photos_key`, initial
    `custom.damage_report`, the only `media_list` definition; misconfiguration shown in health and
    the damage report skipped), invariant M30, decision R32. Pointers in 07A MC-13 table and MC-14
    (and SHOPIFY-VERIFY-0 in its Grounding list), 09, 12, intention.md map. 05B MC-22 unchanged: when the shop
    holds the proposal, the proposal advances to the next free number (offered to the owner as
    "keep as written"; no change requested). Owner decisions, header stays RATIFIED.
19. **2026-10-26 — Tag merge base corrected** (orchestrator, from P14 review). 07A MC-13 Product
    tags: `base` is the app's own tag list at the last successful `update` (refreshed even when
    nothing is written), not the remote tags at the last read, which removed admin-added tags on
    the second publish and never propagated app removals. Realises the clause's stated purpose
    ("tags added in the Shopify admin are not lost"); option A of the P14 review card. R33.
20. **2026-10-26 — Ch04 S-G aligned with N2** (orchestrator, from P15 implement r1). S-G said the
    popover notes that unreviewed photos "will publish in Main"; the owner's decision N2 (R19) and
    ch07 §Publish exclude them ("n unreviewed photos will not be published"), and 05A MC-7 requires
    no unreviewed photo for `ready`. S-G's sentence is corrected; no behaviour changes.
21. **2026-10-26 — Capture root corrected** (orchestrator, from the owner's first real run, R4). 05A MC-2: the
    capture root is `canon(<document id>/Capture)`; the `capture` favourite is the current capture folder,
    not the root (evidence Correction 2026-10-26). R34. Plans P17/P18 added for the real-run findings.
22. **2026-10-29 — Owner: shape on arrival** (relayed by the orchestrator). Owner's words: "on the camera I'm
    choosing cropping 1:1 … the imported images because they are raw are brought without that 1:1 cropping
    … my end intention is 1:1"; choice "App sets Square". New chapter 10B: MC-25 (setting `crop_on_arrival`,
    default `Square`; once per new RAW whose crop is untouched, through the editing-provider lane; health on
    failure or unknown ratio; tiles in true proportions), invariant M31, decision R35. Chapter 10 "Basic
    layer" no longer names crop as a Next Capture Adjustment. Evidence: "Crop by script" (2026-10-29).
    Owner decision, header stays RATIFIED.
23. **2026-10-29 — 10B give-up limit** (orchestrator, from the P23 planner's card 1). MC-25 §Failures said "give up
    after the same limit" as MC-19, which has none. Fixed at 8 attempts (≈3 min of back-off), realising the
    clause's stated purpose (a visible health warning instead of silent retries); option A of the card.
24. **2026-11-03 — Owner: Capture One set up by the app** (relayed by the orchestrator). Owner's words: "what I'm
    looking for is Session Manager managing all that infrastructure and configuration so that the photographer
    only focuses on take picture, retouch if needed, upload"; choices "its own file" and "open ours alongside".
    New chapter 10C: MC-26 (default own session document; ensure sequence launch → create → open → recipes →
    style → hooks; front document on activation; other documents never touched; VERIFY-13/14 with a stop if two
    documents cannot be open), invariant M32, decision R36. Pointers in 10 (startup), 12 (health), map.
    Owner decision, header stays RATIFIED.
25. **2026-11-03 — 10C grounded** (orchestrator, P24 task 0 live probe). Recipes are application-wide (step 4 no
    longer says "in that document"); Capture One's `open` replaces the front window, so step 3 opens the app's
    document via a throwaway new window, keeping the "alongside" decision. No product sentence changed.
26. **2026-11-04 — Owner: no house style by default** (relayed by the orchestrator). The default `style_name` was
    `PSM House`, a style Capture One does not have, so a fresh setup started with a red Health item. Owner accepted
    the orchestrator's recommendation (an empty default): 10C step 5 now states `style_name` defaults to empty, so
    the next-capture settings are left as the photographer set them. Owner decision, header stays RATIFIED.
27. **2026-11-04 — Owner: composition and framing in Session Manager** (brief "Native image composition &
    framing", proposal reviewed in a shared doc). New chapter 10D (MC-27…MC-29, M33–M35, VERIFY-15): Capture
    One exports an uncropped 16-bit master, the app frames and renders the final files once. H3 narrowed (01),
    R9 narrowed and R37 added (15), 10B retired (no more Capture One crop writes; `crop_on_arrival` becomes
    `default_shape`), 10C recipes become PSM Preview 2560 px and PSM Master, M15 counts outputs, M31 retired;
    05, 05A MC-6/MC-8, 07A MC-11/12/14, 07B MC-21 and 10A MC-16/17 point to 10D for what changed. Owner
    decision, header stays RATIFIED.
28. **2026-11-05 — Owner: composition corrections after the first try-out** (relayed by the orchestrator). Owner's words include "the hidden panel is uncomfortable … i prefer the single strip mode", "split shouldn't be limited", "all this keyboard commands … should have a clicking interface, hover over shows the shortcut". 10D §What the photographer sees: single strip while composing (edge reveal dropped), Compose button, overlays and straightening grid, typed straighten, a control and tooltip for every shortcut, Split for any photo, composed result on the stage and tiles with a crop mark, header Details wired and the stage duplicate removed, Sessions to the photo panel header; MC-28 §Thumbnail follows. Decision R38. Orchestrator readings (reversible): the overlay set and O to cycle them (Photoshop's crop-overlay key), 0.1°/1° straighten steps, the crop mark shown whenever the rect is smaller than the frame or the photo is straightened. Owner decision, header stays RATIFIED.


29. **2026-11-05 — Owner: editor chrome after the second try-out** (relayed by the orchestrator). Owner's words include "i will prefer icons rather than names, and the pop over shows the name of the tool the shortcut and a brief small description", "the nudge buttons … should only show if i expand them", "tools panel hides and shows the tool panel that should be on the tool panel and when hidden remain on the left side", "the turn right flip panel button can be done better … perhaps on the drawer". 10D §What the photographer sees: icon toolbar with name/key/description hover cards, folded arrow pad, hide button in the Tools panel header and a left rail when hidden, Rotate and flip drawer, Turn icon beside Shape, grid icon for the straightening grid, frame meter without a button. Decision R39. Orchestrator readings (reversible): the frame meter is a measuring aid and loses its button (the owner asked what it is); the arrow pad and the drawer start closed each time the editor opens. Owner decision, header stays RATIFIED.


30. **2026-11-05 — Owner: editor polish and undo/redo after the third try-out** (relayed by the orchestrator). Owner's words include "the line in the middle is hard to see", "i can't tell if it is active or not", "it looks like to many buttons now, i imagine something more simple in terms of drop down", and "the ability to do comand z and move back also to do comand shift z and go forward. this has to be reliably and save up to 25 actions", "not only on the editing panel but over all". 10D §What the photographer sees (split line, toggle states, dropdowns, undo in the editor); new 05A MC-30 with invariant M36; MC-5's single delete slot replaced; chapters 04 and 06 aligned. Decisions R40, R41. Orchestrator readings (reversible): one history per session kept while the app runs (cleared on quit); the list of actions that are and are not steps; a step that cannot apply is dropped with a notice; Undo/Redo icons in the header and the Edit menu. Owner decision, header stays RATIFIED; MECHANISMS_VERSION unchanged (no stored canonical form changes).


31. **2026-11-06 — Owner: direct camera adapter** (the owner's brief and the Sony Camera Lab handoff, Camera-Connection-Tests `221aa49`; relayed by the orchestrator). New chapter 10E (MC-31 camera sidecar, MC-32 FTP receiver, MC-33 capture ledger and target folder, MC-34 camera ownership guard), evidence `evidence/sony_camera_lab.md` with Session Manager's own Capture One checks V1–V6 (Capture One sees external files only in its current collection; Next Capture Adjustments do not apply, a script-applied style does; Capture One triggers `ptpcamerad`'s USB claim even with its Sony tethering off; an SDK session opened first keeps the camera; a release or cable re-plug while Capture One runs loses it within 28 ms; store-destination writes verified over USB). Chapters 10, 03, 05A MC-2, 10A MC-18, 10C MC-26, 11, 12, 13 and 14 (M37–M39) amended. Decisions R42–R45. Owner answers D1–D7 recorded in 10E; D8 the orchestrator's call; "Take the camera back" on click first (owner: "right when i see it working … we will move to automatic"). Owner decision, header stays RATIFIED.

32. **2026-11-06 — Mechanism inventory of 10E** (pipeline-inventory, Opus; grounded in the lab code at Camera-Connection-Tests
    `221aa49` and this repo at `53d6ea4`). Inventory additions written into 10E under MC-31…MC-34, §Port changes, §Capture One
    alongside, §Camera support packages and §Hardware acceptance; pointers in 05A MC-2 (rule 0) and MC-4, 05B MC-22, 10A MC-18,
    10C MC-26, 11, 12; M37–M39 reworded and M40 added in chapter 14. Gaps and contradictions resolved by contract, pending owner
    ratification as a list (no change to what the photographer gets): R-I18 one camera runtime per process, outside the settings
    rebuild; R-I19 the sidecar's connect sequence (Save-to-PC folder, persistent store-destination write, never *Host PC* alone);
    R-I20 Save-to-PC staging per sidecar run and completion; R-I21 Keychain item names, credentials over stdin, redaction; R-I22 busy
    reasons (Auto FTP never defers a switch); R-I23 the closed list of reasons a USB session may close, idle-sleep assertion,
    `usb.initial` and `usb-retry`; R-I24 the receiver's virtual namespace, upload lifecycle, peers and capture root without Capture
    One; R-I25 ledger tables; R-I26 file key (camera suffixes stripped by the adapter only) and association order with a 300 s FIFO
    window; R-I27 global duplicate identity, one ledger worker, no-replace rename; R-I28 target folder at rename time, folder-key
    freeze at a delivery, MC-2 rule 0 and `captured_at`; R-I29 watchdog counts, reconnect on Wi-Fi only; R-I30 naming the holder;
    R-I31 start order; R-I32 the editor-launch gate and "Take the camera back" step by step; R-I33 camera and session activation
    independent of Capture One's health; R-I35 waiting for the variant before render and style; R-I36 support-package manifest,
    location, signing, spike S1–S6; R-I37 camera status values and precedence; R-I38 M37–M40 wording. (R-I34 is not used: the
    current-collection rule went to card CI1.) Open owner card CI1 (Capture One's browser on arrival), chapter 15. Header stays
    RATIFIED: no material semantic change.

33. **2026-11-06 — Owner: card CI1 answered "always jump"** (relayed by the orchestrator). Capture One's browser switches to the session's folder on every arrival, even while the photographer works in Capture One. 10E §Capture One alongside and 10A MC-18 step 6 updated; R46. Header stays RATIFIED.

34. **2026-11-06 — Orchestrator wording folds from the P42 projection** (no semantic change): MC-31 §Secrets now defers to R-I21 (credentials on the sidecar's first stdin line, not its environment); R-I37 states that `Connecting` needs the sidecar to report a connecting attempt, otherwise `Disconnected`. Header stays RATIFIED.

35. **2026-11-06 — Owner: inventory ratify items R-I18…R-I38 approved as a list** ("perfect, all approved"), after the orchestrator's plain-language summary of all twenty (R-I34 unused: it became card CI1, answered as R46). Entry 32's items are now ratified. Header stays RATIFIED.

36. **2026-11-06 — Orchestrator clarification of R-I26 from the P44 projection (card 1 answered from the book, flow §6).** Association rule (1) now needs the same `file_key` **and** the same SHA-256 (an identical copy). Rule (2) (same stem, RAW + JPEG) applies only within 300 s. Reason: the camera's counter wraps after DSC09999, and the rule as written would file a new photo into an old session. That contradicts §What the photographer gets ("every photo lands in the session that was open when the shutter fired") and R-I27 (same key, other bytes → a new photo). Header stays RATIFIED.

37. **2026-11-08 — Orchestrator rulings from the P56 implement block (flow §6; answered from the owner's instruction "the whole point is that connection and disconnection happen fast and the flow is not disturbed", after P52 run 1).** MC-31 §Transport policy amended: (1) on a USB arrival with the camera not busy, the helper closes the Wi-Fi session at once, attempts USB within 300 ms and repeats at ≤ 500 ms through the 2.5 s settle window; if no USB session results, Wi-Fi reconnects at once; these attempts do not count toward the three-failure fallback. (2) After the three-failure fallback to Wi-Fi, USB is retried only when the cable's holder releases it (IOKit `UsbExclusiveOwner` cleared or ours), detected within 1 s, never by blind probing that would drop a working Wi-Fi session. The P52 A10 expectation ("the camera re-sends the pending shot") is superseded by the measurement in evidence §Acceptance (P52): the A7R V stops FTP after a failed upload until FTP Function is toggled. Header stays RATIFIED; the owner may override either ruling.

38. **2026-11-09 — Owner decisions after P52 run 2.** (1) MC-34 §Take it back: when the camera is plugged in and its cable is held while Capture One runs, the app takes the cable back **automatically, once per plug-in** (same preconditions; it waits and says why when one blocks), behind the setting `camera.auto_take_back` (default on). This replaces "Capture One is quit only on the photographer's click" for this case. Reason (evidence §Acceptance run 2): `ptpcamerad`, started with Capture One, claims the cable at enumeration; the SDK cannot win that race; no Capture One setting stops it. (2) Grabbing the cable directly at plug-in or an own PTP connection is deferred. Header stays RATIFIED.

39. **2026-11-09 — Owner: faster previews (P52 F11).** 10D §What the photographer gets: Compose is also available on the camera's original preview (10A MC-20) when it matches the camera frame (same aspect within 1 %, ≥ 1600 px long edge; the A7R V embeds a full-resolution 6240 × 4160 JPEG), with the line "Camera preview — Capture One's version is on its way"; when Capture One's adjusted preview arrives the image swaps and the composition (fractions) stays. Exports and masters still come only from Capture One (MC-28). The preview render queue serves the focused photo first, then the newest arrivals, then the rest. Header stays RATIFIED.

40. **2026-11-09 — Owner: storage and retention (chapter 10F, DRAFT, not planned).** Duplicates deleted 24 h after verification (amends MC-33); Capture One preview exports deleted once copied; **N days (setting, default 4) after an item is published and clean, its local files including RAWs are deleted and Shopify serves as the archive (amends H2 for that case)**; a minimum-free-space setting with a removal order; recipes checked and repaired before each render batch (the 2026-11-08 TIFF previews came from a hand-changed recipe). Q1–Q5 open. H2 and MC-33 keep their current text until 10F is ratified.

41. **2026-11-09 — Owner ratifies chapter 10F** ("for the 5 questions the suggestions you make are correct"): Q1 all photos of a published item are cleared; Q2 a per-item "keep files" pin; Q3 nothing image-dependent is editable after clearing; Q4 cleared files stay as missing entries in Capture One; Q5 default minimum free space 20 GB. H2 and MC-33 are amended as 10F states; M41 added. Not planned yet (owner: work-Mac installation first).

42. **2026-11-09 — Owner: item type from Shopify's product Type (temporary).** 05 `items.item_type` (U/I) is sourced from the Shopify product's **Type** (`productType`) for found items; a new item picks its type from the shop's existing product Types (free text without an integration, H6); publish writes it back to `productType` (H1). Customize-fields presets are per item type; the preset saved under the empty type becomes the default for types without their own. Later the source moves to the `beyo.item_type` metaobject (owner). Needed before the work-Mac installation.

43. **2026-11-09 — Owner: files deleted outside the app never break the flow** ("if I manually delete a picture this shouldn't break the flow of the app"). A photo whose file is gone is marked missing: it leaves the session views, no render is requested for it, it never blocks a take-back, Health counts it; it returns if the file returns. Also from the evening check: Capture One is never launched while a take-back is in progress; a dialog blocking the quit and a camera service holding the cable with no app are named in the header.

44. **2026-11-10 — Owner, after the first real publish:** (1) photos not yet reviewed are published as main photos, after the approved main photos, in position order (07A `frozen_main`); `ready` (07) no longer needs every photo reviewed; (2) a publish can be cancelled (stops at the next safe point; status `Publish cancelled`; nothing on Shopify deleted by the cancel; the next publish reuses what was uploaded); (3) the publish progress explains its step and errors; uploads are batched and parallel, and files are looked up by name, not by listing the shop; (4) Settings → Style is a drop-down of Capture One's styles.

45. **2026-11-11 — Owner, after the first work-site publish** ("why it takes so long to apply the style", "jobs should queue instead of failing", "the shopify product that is created has inventory track off but I want to be able to select an inventory location and the quantity, I should be able to save the preset I selected"). (1) 10A: right after the app files a photo into an item's folder, it asks Capture One to synchronise that folder's collection (`synchronizing = true`, sdef §collection) instead of waiting for Capture One's own folder check (measured 17–80 s on 2026-11-11). (2) 07/07A: a publish or export whose render meets "Capture One has not seen this photo yet", Capture One busy, or Capture One closed **waits** (state `Waiting for Capture One…`, retried with back-off) instead of failing; it fails only after 10 minutes, with the reason in plain words. Publish may be pressed before previews are ready; it queues. (3) 07A/09: a product **created** by the app has inventory tracking on and the chosen quantity at the chosen Shopify location; the form shows Location (the shop's locations) and Quantity; the last choice is remembered as the default for the next new item (editable in Settings → Shopify). Products found in the shop and later publishes never change tracking or quantities (Shopify owns stock after creation: sales change it). Header stays RATIFIED.

46. **2026-11-11 — Owner, after the first day at work** (answers to the orchestrator's four questions in brackets). (1) 04/sessions list: sessions stay in **creation order, newest created on top**; opening, editing or publishing a session never moves it (time groups and the time filter use the creation time too). (2) 06 Classification: an arriving photo is **approved on arrival** (`main`, at the end of Main, arrival order), so it can be reordered at once and a well-shot session can be published without reviewing. The photographer marks **Condition** or **Deny** instead. `unreviewed` is no longer given to new arrivals [photos already `unreviewed` stay as they are]. **Deny** hides the photo and **deletes its RAW** [owner chose deletion]: amends 01 H2 for denied photos. The RAW is deleted only after the undo window closes (when the session is next published, or 24 h after the deny, whichever comes first); undo restores it until then; a denied photo is never published. Mirror tags unchanged (`main` green on arrival, `deleted` red). (3) 08 Values: the form of an item linked to a Shopify product **shows the product's current values** (title, description, type, tags, every metafield the form shows) instead of blank fields; local edits win over what was read. (4) 08 Groups and presets: every customizable field has a **default value** and a list of **saved values** to pick from, **per item type** [owner choice]; defaults fill empty fields of new items and of linked items whose Shopify value is empty. (5) The form never chooses a product type the photographer did not choose. (6) Batch publish forms open on the step the photographer was on in the previous form of the batch. Header stays RATIFIED.

47. **2026-11-11 — Owner: faster export and publish** (after a 9-item batch where two items failed `export failed: timeout` on the P64 build; retry worked). Answers to the orchestrator's two questions: (1) 10D MC-28: the full-size master is an **8-bit** TIFF (was 16-bit; halves what Capture One writes: ≈ 180 MB instead of ≈ 360 MB per a7R V photo); the published JPEG is still one-to-one from the master and compressed once. (2) Masters are **prepared in the background when a session is Ready** and Capture One is idle (low priority, paused during captures, take-backs, preview renders and publishes of other sessions); they are deleted after publish by the 10F rules; a later adjustment or composition change invalidates them as today. Also: a batch publish overlaps steps (Capture One renders the next item's masters while the current item uploads), and every publish logs per-step times. Header stays RATIFIED.

A1. **2026-11-12 — Owner: research agent ratified (branch `feature/agentic`).** New chapter 08A (the first of three assistants: product facts), evidence `research_providers.md`, measurements MA1–MA9 in chapter 14, chapter 08 §AI agent points to 08A. Engine in-app and service-ready, no Temporal/Python/PostgreSQL; OpenAI as first model provider with a model and effort per stage; unchecked suggestions publish at medium and high only; trusted sites are a user setting with priorities; research record, export and replay tool. The shaping history is 08A's own changelog. (Lettered entry: the numbered entries continue on `main`.)

A2. **2026-11-16 — Owner: shooting templates ratified (branch `feature/agentic`).** New chapter 10G: per item type a template of containers (final order), a shooting order and per-container framing presets; photos fill containers by shutter order on arrival; Condition after the last container; manual changes win with a warning and "Back to template"; retake deletes the old photo; Deny leaves the container empty with "Shift the rest back"; Settings becomes a sectioned drawer. Mechanical, no model. (Lettered entry: the numbered entries continue on `main`.)

A3. **2026-11-16 — Owner: shooting guidance in the session (10G §5).** Empty containers show their example and "Shot n"; the container of the next shot is outlined; the template window switches between final order and shooting order. Display only; placement unchanged. (Owner: "i like the improvement you suggest, let's implement it".)

A4. **2026-11-16 — Owner corrections after the first look at templates.** Settings: the unselected sections are readable; every drop-down in the app is the app's own styled drop-down (shadcn Select) instead of the browser's. Template editor (10G §3): a dashed add tile, an × to remove in the card's corner, a name and description per container (shown in the session and the Template window), the crop and result previews of the presets, no move buttons, and the shooting order set by dragging. Camera (10E): the FTP password is **four digits** (was 16 characters; owner: "too complex to write on the camera"); the receiver stays on the local network only. Joined into `main` directly (owner: "these corrections go directly merged to main").

A5. **2026-11-16 (evening) — Owner corrections after testing templates.** A deleted photo's empty container is **refilled by the next shot** (10G §6 rule 4; several empty containers fill in shooting order; the "Next" outline points there). The Template window shows the containers two per row like a web shop (10G §5). Template editor: every card the same height (the example fits a fixed area), nothing spills out of a card. The item type field is the app's own drop-down list (the browser's suggestion list was white on white and gave no sign it opened); in Settings it marks the types that already have a template ("6 containers"), replacing the unexplained "Armchairs · 6 containers" button.

A6. **2026-11-17 — Owner corrections after the first research runs.** Source links open in the default browser (the app's window ignored them). "n to review" opens the list of fields to review; choosing one goes to the field and opens its suggestion (08A §7, amended). The sessions list and the session header show each session's research state (researching, waiting with its place in line, n to review, done, stopped, or why it cannot run). A queued run says it is waiting and behind which session; research still runs one session at a time (08B MC-A6 unchanged). Deferred by the owner: researching several sessions at once and OpenAI's cheaper "Flex" tier.

A7. **2026-11-17 — Owner corrections: research export and the steps' looks.** Export research stopped with "…images/<sha>.jpg contains a key": the check read the compressed pixels of a photo as text and found a short stored value in them by chance. A JPEG is now checked up to its pixel data (its header, where any text lives), other files whole; the camera's access user name, a name and not a secret, is no longer among the values looked for (08B MC-A9, MC-A11, amended). In the research panel each kind of step has its own icon, label and rail: looking and searching quiet, reading and comparing in the AI colour, a conclusion standing out most, a page that could not be read a muted warning ("Could not read"; 08A §7, amended).

A8. **2026-11-18 — Owner correction: research export, again.** With A7 installed, Export research still stopped with "…images/<sha>.jpg contains a key": listing images are kept as the shop sent them (PNG, WebP, GIF, AVIF under a `.jpg` name), and only JPEGs were trimmed. Every recognised image format is now checked only where text can live; anything else is still checked whole. A choice that matches no run says "No research runs match this choice." instead of writing an empty zip (08B MC-A11, amended).

A10. **2026-11-18 — Late photos, sessions that reopen, and what the logs say.** (1) Photos the camera's FTP receiver had filed were given up when the background loop was held up by Capture One work for more than 120 s, then added at the next launch to sessions already published, which reopened them. Arrival now runs on its own thread, Capture One's follow-up for a new photo is queued to the background loop, the stability limit counts looks at the file instead of wall time, and dropped watcher events start a scan (05A MC-2). (2) A published session that changed says "Changed after publishing" with the reasons and offers "Keep as published" (late photos denied, one undo step; 07 "Dirty"). (3) Opening sessions one after another could leave Capture One, and the capture target, on a session no longer shown, because overlapping switch requests applied in the order they finished; they now apply in the order asked and a request a newer one overtook is skipped. (4) New log lines: per photo the arrival timeline (filed → photo → preview), every Capture One switch step with its result and time, and every photo moved or copied (which also says that moving does not move the RAW or tell Capture One: the known gap "moving photos to a product does not create a Capture One collection for them" is not fixed yet).

A9. **2026-11-18 — Owner corrections from the work Mac's research records.** (1) Export research still stopped on the same image after A8: it was a real JPEG with a 42 KB header, and the cause was the camera's short FTP code on research's secret list; research now looks only for the secrets it can hold (the research keys, the shop's client secret), which also ends the mangling of records (one search result had been redacted) (08B MC-A9, MC-A11). (2) The connected shop's own product pages are read through Shopify's API instead of its web pages, which answered 21 of 23 reads with "too many requests" and cost a minute each. (3) A site that blocks automated reading (403, or 429 without a short wait) is asked once per run; its other pages are skipped at once, saying so. (4) The same product in several languages or collections is read once; collection and category pages are not read (08B MC-A3, 08A §6).

A11. **2026-11-18 — Owner correction: one place to check AI suggestions.** Reaching each suggestion (the "n to review" list, the field, its AI pill) took too long. The form now has a fourth tab, AI review, listing every field with an unchecked suggestion: its step, the previous value, the suggestion with confidence, reason and sources, and the popover's own choices (Looks right / Clear, or a conflict's Keep previous / Use suggestion / Edit), so the rules and the undo are unchanged. The tab shows the count, stays visible at zero and says why it is empty; the form's "n to review" chip and the session header's "AI · n to review" open the form on it (08A §7, amended).

A12. **2026-11-18 — Owner correction: search this photo.** When a prediction was off, the owner closed the form, took a screenshot, dropped it into Google, compared, and typed facts back. A photo of the form's media preview now opens a **Search this photo** window: the photo pinned on the left (another photo of the item can be pinned, which searches again), a browser on the right with Google Lens results for it (Back, Forward, Reload, Results, the site and title), **Save page** keeping pages as tabs per item, and a bar under the browser for selected text: **Put in** a field (the person's own edit, one undo step) or **Ask AI…** with an instruction, whose answers are AI suggestions (medium, the page as source) in the AI review tab and never applied. When Google cannot be used the window lists the matches research already found, or runs one visual search of the photo. Each AI or search call is a `browse` run: recorded, costed, inside the day limit and in the export, but never the session's research run. The web pages are untrusted: they cannot call the app, load only public web pages, and only the person's clicks in the app's own page write a field or call the model (08A §7, amended).

A13. **2026-11-18 — Owner corrections: search window from the first live test.** The window opened, but Google looked old, after the cookie choice it showed an empty Google page instead of results, and the toolbar (Back, Forward, Results, Save page, saved tabs) was hidden. Three causes, each confirmed:

1. **The browser identity.** The page browser now presents itself as desktop Safari. WebKit's default identity made Google serve its basic pages, so the photo's results came back as an empty search page.
2. **The photo was lost after the cookie choice.** On a fresh profile, Google's cookie page swallowed the first post, and A12 never posted again. The photo is now posted once more when the route lands on a Google page that is not the results, at most twice per search, then the window shows its own list.
3. **The toolbar was hidden.** On macOS the window's content runs under the 32 pt title bar, so both views sat 32 pt too high. The app's page is now laid out below the title bar on open and on every resize, and the browser is placed inside it, also when a bar above it appears or goes.

Logs now name every page loaded (host and kind only) and every repeated post (docs/guide/02, 05).

A14. **2026-11-18 — Owner corrections: the search window's selection bar, and links that open new windows.** With the window working, two corrections:

1. **The selection bar is restyled** ("doesn't look that nice or modern"). It is now one floating, rounded bar under the page: the selection as a quoted one-line snippet (whole text on hover), Manufacturer / Designer buttons, "Other field…" as a searchable list inside the bar (arrow keys, Return, Esc), "Ask AI" as a prompt inside the bar (Return sends, Esc cancels) that reports "*n* suggestions sent to AI review" with "Open AI review" (the main window comes forward on that item's AI review tab), and ✕ to dismiss. With nothing selected a hint pill shows. "Put in" is confirmed by a toast with Undo (the field gets back what it held). The toolbar and the saved pages got the same style. Nothing is drawn over the page itself, because the page is a native view on top of the app's page: lists and prompts stay inside the bar, and toasts sit over the photo panel.
2. **Links in Google's AI Overview did nothing.** Probed in WebKit (wry 0.57.1): a page that opens an empty window and then sets its address (`window.open('')`, then `w.location = …`) reaches the app as an empty address, which Tauri drops before the app sees it. An `about:blank` window would have loaded a blank page over the results. That this is what Google's AI Overview does is likely but not confirmed live (Google showed its "unusual traffic" page to the dev Mac). Every frame of the page browser now runs a small script that opens any link, form or `window.open` aimed at a new window in the same browser area, http/https only. It reads nothing, calls nothing in the app, and the navigation check still decides. Refused navigations and new-window requests are logged by host with a reason (docs/guide/02, 03, 04, 05).

A15. **2026-11-18 — Owner correction: the selection is kept when leaving Other field or Ask AI.** Going back from "Other field…" (arrow or Esc) or from the Ask AI prompt without acting lost the selection and its actions. Cause: the window asks the page every 0.7 s what is selected, and replaced the selection taken with "nothing" as soon as the page reported none. The page reports none once the owner clicks into the app's own bar, because its selection goes when focus leaves it. While the field list or prompt was open the bar worked on its own copy, so the loss only showed on the way back. Now an empty reading never drops the selection taken. It goes only when the owner selects something else, selects too much (the reason shows), presses ✕, or the page changes to another address (a #fragment change is the same page). "Put in" and an AI answer keep it for a second action. After ✕, the same text shows again only once it has been deselected and selected anew (docs/guide/01, 04).

A16. **2026-11-18 — Owner correction: session switches no longer wait on the whole library.** On the work Mac (1,593 photos) photos arrived late, some Capture One styles were not applied, and the photos taken for a newly created session (T1-181126) were filed into the previous one (T4-181126) while Capture One was left "loading". Causes, each confirmed:

1. **A switch looked at every photo of the library.** Its last step checked every photo's file and retried every photo's preview, one by one, inside the switch: 4–8 minutes on the work Mac (`collection_switched ms=475730`, `ms=267849`; the 15:49 UTC switch never ended). The step now only notes the switch; the follow-up runs on the background loop and looks only at the opened session's photos. Per-switch cost: the Capture One calls plus one query and one preview pass over that session's photos, never the library (a test with 1,600 photos elsewhere: 81 s before, under 3 s after, no call about another session's photo).
2. **The next session waited behind it.** A10 runs switches one at a time, so T1's switch, and with it where the camera's photos are filed, waited behind T4's unfinished one. Opening a session now sets where photos are filed at once, before Capture One is asked for anything (a short claim in the same order; a request already overtaken is skipped), and a late older switch cannot take it back.
3. **Styles were skipped by a race A10 introduced.** A10 queued the arrival's Capture One work for the background loop, including marking the photo for its style and waiting for Capture One to list it. The photo's preview job could run first and render it without the style; a rendered photo never gets its style later (rule unchanged). Those two marks are now made at once on the arrival thread; only Capture One's work waits for the loop.

Owner rule (2026-11-18): recurring work leaves out deleted photos and sessions that are published (unchanged since) or cleared; the library-wide missing-file check runs only at startup, window focus and Capture One reopening. Every preview-state read is one query (it was one per photo). A photo Capture One does not list is asked again after up to 10 minutes instead of every minute, and logged on the 1st, 2nd, 4th, 8th… attempt. New log lines: `arrival.target`, `capture_one.switch_follow_up`, `capture_one.style applied|skipped|failed` (docs/guide/02, 04, 05).

A17. **2026-11-18 — Owner correction: "Delete session" (Session Manager only).** The app had no way to delete a session. The owner needs one for test items (test-4-4: its Shopify product was deleted, so retention can never verify and clear it) and for mistakes. Scope, in the owner's words: only Session Manager; nothing is asked of or changed in Shopify. The session's ⋯ menu (sessions list row, session header) has "Delete session…"; a dialog names the SKU, the photo count and whether it was published, and says that the files go to the macOS Trash (recoverable there), that the app cannot undo it, and that Shopify is not changed. Amends H2 a third time: the owner's delete moves the session's RAWs to the **Trash** (never a permanent delete).
- **Files to the Trash:** every RAW only this session uses and inside the capture root, Capture One's files named after it, its verified duplicates, the app's preview, master and output folders of it, the item's export folder, and the session's capture folder once only Capture One's data is left in it. A RAW another session uses (a copy) stays.
- **Rows:** in one transaction, every row naming the session, its item, its photos, its RAWs (when no other session uses them), its publish items and its research runs (with their steps, calls, outbound and stage-output rows), and their jobs. The capture ledger keeps its rows without a session (a late file goes to Unassigned). The session's undo history, and any move or copy step naming it, goes too.
- **Guards:** the Unassigned session cannot be deleted; refused while an export, a publish step or a research run of the session is running. When photos are filed into it, the filing target goes to Unassigned before the first file moves, and Capture One is asked to leave it (the ordered switch of A10/A16); Capture One not running never stops the delete. A file that cannot be moved keeps the session and says so.
- **Capture One's collection** for the folder is not removed: the dictionary's only way is the generic `delete` on a session-folder collection, not documented for folders on disk, so the app does not risk it.
- Log line `session.deleted session= sku= photos= files_trashed= files_missing= folder_trashed= research_runs= capture_one_result=` (docs/guide/01, 02, 03, 04, 05).

A18. **2026-11-18 — Owner corrections: search tabs, answers in words, zoom, and a clearer AI review.** After using the research tools for some time:

1. **Changing the pinned photo no longer searches.** Pinning another photo only changes the reference picture. "Search this photo" shows on the pinned photo on hover (as in the form's media preview) and opens a **new search tab**; the tabs already open keep their page, history and scroll. Tabs show the photo's thumbnail and the site they show, switch with a click and close with ✕ (the last one stays; at most 8). The main window's "Search this photo" on an open window pins that photo and opens a new tab. Saved pages open in the current tab.
2. **Ask AI answers in words.** "Answer me" (the default) gives a short plain answer about the selected text (e.g. which name in a table is the designer and which the manufacturer) and offers each value it found as a "Put '<value>' in <Field>" chip; nothing is written until a chip is tapped, and then exactly like "Put in" (with Undo). The answer stays on its tab until dismissed. "Fill fields" keeps A12's suggestions to AI review. Both are recorded browse calls (day limit, export). Selections up to 6,000 characters (was 2,000) so a whole table fits.
3. **Zoom.** The page zooms per tab (−/%/+ in the toolbar, ⌘+ ⌘− ⌘0 from the View menu, 50–300 %). The pinned photo zooms with the wheel or a pinch, a click zooms in on the spot, drag pans, double-click fits it again.
4. **AI review.** Every suggestion over a value the field held offers **Keep previous** (not only conflicts; the backend's Keep previous now takes any suggestion with a prior, same feedback row and undo); one over an empty field offers **Dismiss**. Rows were redesigned: field and step quietly, "before → suggested" in one line, confidence as a soft word badge, the reason as one readable sentence with More, sources as small site chips, and three clear buttons: Accept, Keep previous / Dismiss, Edit (docs/guide/01, 02, 03, 04).

A19. **2026-11-18 — Owner decisions: research runs by itself once per session, "Arranged — next" goes home, and a review queue.** The owner's day: create a session, shoot, let the template arrange, correct a few classifications, press "Arranged — next" and type the next session; later sit down and review what research found, session by session, retouching where needed.

1. **Research starts by itself at most once per session.** "Arranged — next" queues research only when the session has no run that is queued, running, finished or stopped at the cost limit. A failed or cancelled run produced nothing, so arranging again retries it. After that the only way to research again is **Run again** in Details. Photo changes after a run (a new main or condition photo, another cover, a new framing), also during a run, no longer queue a follow-up (supersedes MC-A7's follow-up trigger set; a queued automatic run left by an older build still runs and still reuses unchanged units).
2. **"Arranged — next" goes home.** It marks the session arranged and opens the Sessions page with the New session dialog open and its field focused, ready to type the next SKU. It no longer jumps to the next unarranged session; the "Every session is arranged" toast is gone (a short "Arranged" toast says whether research was queued).
3. **Review queue.**
   - **Sessions page:** "To review · *n*" at the top lists only the sessions whose research finished with AI suggestions waiting (the research pill's "*n* to review" state), in the list's order. Opening one goes to its session page (to retouch), not straight into Details.
   - **Details** (button or D) opens on the AI review tab when suggestions are waiting.
   - **AI review tab:** once the last suggestion is checked it shows "All checked ✓" with **Next to review →**, which closes Details and opens the next waiting session's page; with none left it goes to the Sessions page with "All reviewed".
   - **Session header:** an arranged session whose research has finished (suggestions waiting or all checked) shows **Next to review (*n* left)** in place of "Arranged — next" while other sessions wait; every other session keeps "Arranged — next".
   - **Order:** the sessions list's order (newest created first), starting after the current session and wrapping round.

A20. **2026-11-18 — Owner correction: opening a session no longer slows down with every session.** On the work Mac (A16 build) a switch still took 15–22 s, nearly all of it Capture One answering scripts. Causes, each confirmed in the logs and measured on the dev Mac's Capture One 16.8.6: the document description script listed every collection (three Apple events each, one folder collection per session: ~3.5 s a call with ~125 collections) and a switch asked it four times; finding a session's collection asked each collection in turn; and every switch re-checked both recipes (~13 property reads each) and all three hooks.
- The description reads a fixed handful of properties; the collection list it carried was unused.
- A session's collection is found with one bulk read of every collection's folder (dev Mac, 16 collections: 10 ms against 434 ms), also for the arrival's folder sync and the photo lookups.
- Recipes and hooks are verified once per Capture One process; again after Capture One restarts, after any failed ensure, after a failed render-time recipe repair, and on the Health page's check. A recipe changed by hand is still repaired before each render batch (10F §5). The capture style is still checked on every switch.
- Log lines `capture_one.switch_scripts reason= to= scripts=` and `capture_one.ensure checks=cached|full instance=` (docs/guide/02, 04, 05).

A21. **2026-11-18 — Owner correction: photo files follow their session.** On the work Mac eight photos taken for T1-181126 were filed into T4-181126's folder (the A16 switch bug) and then moved to T1 in the app. Moving only re-pointed the rows: the RAWs and Capture One's files of them stayed in T4's folder, T1's folder stayed empty, and T1's publish waited forever ("waiting for Capture One"). Why Capture One could not find them: it answers a lookup through the collection it shows (T1, empty) or through its own list of the photo's folder, which it refreshes only when it looks at that folder (measured read-only on the dev Mac: two folders listed 0 of 13 and 2 of 9 of their files). Amends H2 a fourth time.
- **Move:** moving photos to another session (and the undo or redo of a move, and Assign product) moves each RAW with Capture One's files of it (`CaptureOne/Settings*/<name>.*`: settings and masks, so the edits travel; `CaptureOne/Cache/**/<name>.*`: proxies and thumbnails) into the target session's capture folder in Capture One's layout, and the app's caches of it; the rows follow in one transaction. Capture One is asked to re-read both folders.
- **Never:** over an existing file (the photo stays and is named); a RAW another session also uses (a copy); a RAW outside the capture root; a RAW Capture One is rendering (later). Refused up front, in the owner's words, while an export or a publish step of a session involved runs. If a file cannot move, what moved of that photo is moved back.
- **Rescue:** the session's ⋯ menu shows **Fix photo files location (N)** when photos of the session have their files in another folder (moved before this change); it moves them the same way. Chosen over an automatic startup repair: the owner sees what moves and when.
- **Stale lists:** a photo on disk that Capture One does not list in its folder makes the app ask Capture One to re-read that folder, at most once a minute per folder.
- Log lines `photos.files_moved`, `photos.files_not_moved`, `photos.files_fixed`, `capture_one.folder_synced reason=photo_files_moved|photo_not_listed`; `photos.moved … files=follow|shared` (docs/guide/01, 02, 03, 04, 05).

A22. **2026-11-19 — Owner ratified chapter 08C: the publication writer.** The writer drafts the title, description, Detailed-condition-led condition report description and Shopify's search title and description. It works from the fields the owner lets it see, from research's new product note (photos are analysed once, in research stages 1 and 6, and the owner's review decisions override the note) and from the titles of matching listings. It runs when the owner moves on with "Next to review", or from "Write texts". It has a deterministic post-check (banned words and patterns, lengths, damage coverage, names only from fields), a typed safeguard (off / note / ask per type, never re-raising what the owner decided), and settings for model, effort, instruction, visible fields, examples and language (English default, Swedish). Restoration becomes fixed choices. Learning from edits is deferred. Evidence: `evidence/publication_writer_research.md`.

A23. **2026-11-19 — Owner correction: the writer follows the company's listing rules.** The owner compared the writer's texts with the instruction the company has used with its listing assistant and asked to bring the parts that matter into the writer. Decisions: (1) "yes we follow that for now": the condition grade words (Excellent / Very Good / Good / Worn) are never written; Detailed condition only shapes the tone (reverses 08C §7's grade word first). (2) "we can leave the tick boxes", then "for now we use the damage details": Damage details and the Restoration notes are the normal restoration source; the "Restoration done" ticks stay as an optional extra (post-check rule 11 unchanged).
- **Switches** in Settings → Writer, all off by default: grade word first (post-check rule 8 only when on; when off the instruction forbids the grade words), stability sentence (rule 9 only when on), the built-in title formula, the dimensions line (format sent only when on). The shipped English and Swedish instructions no longer ask for these or for short paragraphs, and the search description no longer names the grade.
- **The item:** the writer input carries `item {type, sku}` (the item type, which follows Shopify's product type, and the SKU), so an instruction can tell chairs from other furniture.
- **Export… / Import…** of the writer settings (only the `writer` slot; earlier instruction versions are left out of the file and kept on import). The company's own instruction, examples, banned words and lengths are delivered as an importable file outside the public repository.


A24. **2026-11-19 — Owner correction: Write texts always offers new texts, and the writer's state shows.** On the work Mac the owner pressed Write texts on an item reviewed earlier: the writer wrote every text, but the description ("the photographer cleared this field") and the condition report ("the photographer accepted this value") never reached AI review, and nothing said so. The owner also said "it is hard to tell if the publisher is working on it". Decision: "perfect, we can build that".
- **Deliberate requests** ("Write texts", an answer to a writer question) offer a new suggestion for each of the writer's texts even over a text the photographer accepted, typed or cleared. An accepted or typed text becomes the suggestion's previous value, kept whole (its accepted state, reason and sources), so **Keep previous** brings the field back exactly as it was; a cleared field has no value to keep, so the new text is a plain suggestion and **Clear** empties the field again. The same text as the current one is not offered. A deliberate request does not consult the texts dismissed before (the photographer is asking again). A deliberate request that finds an automatic run still queued makes that run deliberate.
- **Automatic requests** ("Next to review →", "All checked") keep MC-A1's refusals and never bring back a dismissed text.
- **Seeing the writer:** "Writing texts…" (or "Writing failed") beside the research pill on the session's row and in the session header; a toast when a run the app saw writing ends ("Texts ready for <SKU> — see AI review", or the failure); in AI review a failed run says why with **Try again**, and a finished run lists each text it did not offer and why ("Description was not rewritten: you cleared it. Press Write texts to get a new one."); the research panel's Writer block says "Last written: <time> · finished / failed / stopped".

A25. **2026-11-19 — Owner correction: Customize fields shows the fields again.** The owner: "there is no way for me to re-arange the ones that already exist, or to manage them, i think this is a ui bug". The "Add a field" box filled the whole step (the command primitive takes the full height), so the step's existing fields (reorder, default value, remove) sat below it out of sight. The box now takes its own height and lists the fields to add only while the owner types; picking one adds it at the end and empties the box.

A26. **2026-11-20 — Owner correction: the description is a plain text box.** The owner: "there is the button on the description field which says ai writes or write manually, i think this is outdated given the current publisher and agentic system flow". The switch predated the publication writer (08C): an empty description opened on "AI agent writes it", which hid the text box and said the agent was not available yet. The description is now a plain multi-line text box like the title, also when empty; the writer's texts arrive in AI review as for the other texts.

A27. **2026-11-20 — Owner: conversations with Pricing (new chapter 09B, RATIFIED).** The owner built Beyo Pricing, where a pricer prices products from what Session Manager published, with a chat per product; the owner asked for "a simple modern ui for this chat interface" in Session Manager: a header icon "like in social medias" for all unresolved conversations or new messages, the same icon inside a session private to that session, jumping to a conversation's session and coming back easily, and sound notifications the user can mute. Plan approved ("perfect, let's implement it") with three answers: the Pricing account is already tied to the real shop; opening a session from a conversation only visits it (the capture folder stays); Mac banners on by default. Chapter 09B: Settings → Pricing (key in the Keychain, store matched to the Shopify shop), event pull every 10 s (no webhooks: a desktop app has no public address), local copy and per-Mac read marks, header icon and panel, Pricing-style conversation view, answering with `clientMutationId` and photo attachments, Mark answered, visit-and-back jump, sound, toast and Mac banner. Milestones C1–C4.

A28. **2026-11-20 — Owner correction: test buttons answer, and the panel says why it cannot connect.** The owner, on the first live connection to Pricing: "on test connection nothing happens, also on the conversation drawer i only see the open settings connect pricing setting -> pricing"; then "with that fix we should also fix the test camera connection which also doesn't work properly". The Pricing key could see only the Dev store, so Session Manager rightly stayed off, but nothing on screen made that plain: pressing Test connection again showed the same words, and the panel always said "Connect Pricing in Settings → Pricing".
- **Settings → Pricing, Test connection** reads "Checking…" while it runs, then the connection in words (or why Pricing could not be reached) and "Checked at HH:MM:SS", on every press.
- **The conversations panel** says why it cannot show conversations, in the same words as Settings (09B §4), with **Open Settings → Pricing**, which opens Settings on the Pricing section; a refused key or a store that is gone shows its sentence with the same button. "Connect Pricing in Settings → Pricing" remains only when there is no key.
- **Settings → Camera, Test camera connection** said only what held the cable ("Nothing is holding the camera"), never whether a camera was there. It now says the camera's state first: "Connected: <name> on the cable / on Wi-Fi", "Connecting on the cable / on Wi-Fi…", what it is busy with, the action it needs, or "No camera found. Check that the camera is on and the cable is plugged in, or that Wi-Fi is set up."; then what holds or could take the camera, when that applies; then "Checked at HH:MM:SS". It reads "Checking…" while it runs. The check only reads: it never takes the cable from Capture One.

A29. **2026-11-20 — Owner correction: the publisher's titles, descriptions and condition reports.** The owner tested the writer on ten products (Ch1–Ch9-201126, Sto1-201126) and had the company's usual listing assistant review them: "it did not do a good job at all on titles and descriptions and the other fields also" (correction brief of 20 Nov, approved before/after texts per product). The texts followed the shipped default guide: plural titles with "Set of 4", country and years; names in capitals; three or four paragraphs; the Damage details pasted word for word ("Surface has been refinished, Completely restored, Reupholstered."); condition reports listing photo numbers and sizes; "| Beyo Vintage" after the search titles; one product (Ch1) kept its SKU as its title. Amends 08C §7 and §9.
- **Default guide** (English and Swedish) and its examples follow the owner's rules where they are not company-specific: singular titles without count, country, years or measurements; names in normal name case; one paragraph opening with provenance; veneer and solid parts; upholstery type and colour; restoration in natural words; "Sold as a set of N." for sets; no shapes; a one-or-two-sentence customer condition report without photo numbers or sizes; no shop name in the search title; ask when a field looks wrong. Default lengths: description 40–100 words, condition report at most 35 words. "Completely restored", "fully restored", "full restoration" and "the whole piece" (and Swedish "helt renoverad", "totalrenoverad") are banned words of the post-check.
- **One paragraph:** the writer's answer gives the description as one string, like the other texts.
- **SKU titles:** a title that is only the item's SKU counts as no title, so the writer offers one also from "Next to review"; adopting a shop product records its title as the shop's.
- **URL handle:** when the publisher changes a title and the handle is still the SKU's, the handle follows the new title with a 301 redirect from the old address (once more with `-<sku>` if taken); a customised handle is never changed.
- The company's own rules (category keywords, price tiers, "price per set", its approved examples) live in its importable writer settings file, outside the public repository.

A30. **2026-11-22 — Owner correction: the product is the conversation's container.** On a Mac without the session, three questions the pricer sent on Ch1-201126 ("title?", "why not ?", "yes") showed as three rows. The owner: "why is it that each new message from the pricing app on the same item on the session manager opens a new conversation?", then, after the explanation that each Pricing case is its own question: "the product is the container for the conversation, with in that container questions about the product and answers are made … on pricing app it behaves that way, so should session manager treat it like that". Amends 09B §6, §7 and §8.
- **List:** one row per product (its Pricing product id, else its SKU), with "N questions", the newest message over all its questions and an unread dot when any has news. Open = a product with any unresolved question; Resolved = all its questions resolved within 30 days.
- **Thread:** "Questions · SKU" with every question of the product oldest first, each with its own header line (topic, "· Blocking", status, Mark answered on an open one); resolved questions stay, quieter. Opening it marks every question read.
- **Composer:** one per thread. It answers the question the thread was opened on (the newest unresolved, or a notification's own), changed with **Answering** or by pressing Reply on any message.
- **Counts:** the header icon counts products with news; the sessions-list "N open" still counts unresolved questions.

A31. **2026-11-23 — Owner correction: the product thread is a plain chat.** Seeing A30's thread, the owner: "the chat interface seems to be adding things that i don't need or ask for … line divisions … status saying other answered … a button that says mark answered, and a drop down also for answering. conversations in chats are simple, i open i see who sent the time, and i answer, i want to reply to some specific text then i select that message and select reply (common industry practice in chat apps)." Amends 09B §7 and §8.
- **Thread:** one chat with every message of the product's questions in time order; no question dividers, topic or status lines, "· Blocking" or dimming. Each message shows who sent it and when.
- **Reply:** on the message itself, a small button on hover or keyboard focus, and a right-click menu; it shows the message above the box (✕ cancels) and sends to that message's question with the reply-to.
- **No Mark answered and no Answering choice** on screen. Without a reply-to, a reply goes to the newest unresolved question, unseen. The list rows stay as A30 made them.

A32. **2026-11-23 — Owner: archived and shop-only items seen, opened and edited like any session (new chapter 10H, RATIFIED).** The owner: archived items show a broken picture in the sessions list and a read-only page; "when i enter into the session i should have the same session interface as if the picture where still existing … the program should allow to download the picture from shopify to be edited and then i can publish those changes", with pages so a load does not spend Shopify points, and pictures on search results. Cards answered: products from the other Mac get the same flow; editing from the published JPEG is fine; 25 sessions per page.
- **Pictures:** every sessions-list row and search result shows the first main picture; remote ones come from Shopify's CDN at 320/160 px, fetched only for rows on screen, cached on the Mac; stale URLs refreshed in one batched query per page.
- **Pages:** the sessions list shows 25 per page with page numbers; search and filters apply before paging.
- **Workspace:** archived and shop-only items open in the normal workspace; details, the writer and details-only publish need nothing downloaded.
- **Bring back:** the first photo edit asks to download the item's published pictures at full size into its folder and Capture One; they become ordinary (JPEG) photos linked to their Shopify media, so a publish uploads only what changed and reorders the rest.
- **Points:** CDN downloads cost none; background GraphQL waits when the throttle budget is low.
- Amends 10F: the read-only rule and Q3 are reversed.

A33. **2026-11-23 — Owner: price labels from Pricing (new chapter 09C, RATIFIED).** The owner: Session Manager should "download the appropriate print templates for a single product / session or a selection of products", with a "labels" box in the sessions list whose search and filters go through the Pricing API (default: not printed), label generation from every session's ⋯ menu, and batch generation from the Labels box. Cards answered: products with no session here are shown as sessions (10H shop-only flow); default "has a price, not printed"; the PDF is saved in a Labels folder and opened in Preview; check list plus label preview before generating; the label marker everywhere; Select all N in the Labels box only; price-change resets update quietly; Pricing's template choice only.
- **Labels box:** a fourth box with the count of missing price tags; provider-backed filters, counts, search and Previous / Next pages of 25; rows matched to local sessions by shop product or SKU, else shown from Pricing and opened by adopt.
- **Generate:** check (grouped by template, outcomes, issues, preview image) → run with one idempotency key per chunk of 300 → done with one Download PDF per file → saved to `~/Documents/Session Manager Labels/` and opened in Preview.
- **Marker and events:** label state per product from Pricing's status call and its `label.printed` / `label.reset` events in the existing 10 s pull; kept only in memory, never as Session Manager's truth; no notifications.
- Extends 09B §4 (scopes `labels:read`, `labels:write`; Test connection reports labels) and §5 (label events no longer skipped).

A34. **2026-11-24 — Owner corrections after the first use of labels and of 10H (09C §14, amends 10H §6).** The owner, with screenshots: the check dialog's titles wrap word by word, warnings and the "not published / QR opens …" note crowd the rows, the footer is too low; "why doesn't it download and open the document ready for command + p?"; and a product from the other Mac, opened without changes, shows under Open.
- **Check dialog:** fixed height with a pinned footer and a scrolling list; one card per product (1:1 picture with the SKU under it, title on one line, price and outcome), warnings as pills under the card ("No price", "Can't generate: …", "Not published yet"), the QR address behind a "QR link" pill.
- **Generate:** saves and opens every PDF in Preview at once; the dialog closes with a toast when all went well and stays on the problems otherwise. No Download PDF step.
- **Shop-only items count as Published** in the sessions list (counts and filters), unless a publish of theirs is running, held, failed or cancelled.

A35. **2026-11-28 — Owner corrections after using research, the search window and publishing in real work.** The owner, after some time of daily use (notes of 28 Nov with a screenshot: "Extension Quantity · AI · Medium confidence · 2", reason "Two extension leaves are suggested by the references to two pull-out leaves, though the cited examples do not conclusively establish this table's configuration", eight shop links, while the photos plainly show both leaves pulled out). Answers on 28 Nov: the source-link field is a list of links, or a single link when the shop field is a single value ("it depends on the metafield type"); asked once per page; no Claude Design for these screens ("a simple and straight forward design using what we already have"). Not live preview (10J untouched). Amends 08A §7, §8, §9; 08B MC-A4; 07 §Publish; 07A MC-10; 04 S-H.
1. **The source link of what was taken from a page.** A setting names the shop field that keeps where information came from (Settings → Research, one field, offered only when its shop type is a link or a single line of text, or a list of either). The search window's address bar has **Keep link**: it stores the current page's address in that field. A list field gains the address (once; an address already in it is not added again); a single-value field gets the address in place of what it held. The first time text from a page is put in a field (or given to Ask AI and accepted), the window asks once for that page whether to keep its link; taking the manufacturer and then the designer from the same page asks nothing more. A different page asks again. The person's edit (provenance human, one undo step, MC-30). No setting chosen → no Keep link and no question.
2. **Research source links open in the search window.** Every source link of research (AI popover, AI review tab, research panel steps) opens as a new tab of the item's **Search this photo** window, beside the item's photos, with the window's usual tools (select, put in, Ask AI, save page, zoom). ⌘-click opens the default browser as before. Replaces the A6 sentence "Source links … open in the default browser".
3. **Zoom with the trackpad everywhere a picture or page is looked at.** Pinch zooms in and out around the pointer; with two fingers the zoomed picture or page moves; the gesture acts on the container under the pointer only (the side photo or the web page). The same behaviour for every zoomable photo (search window side photo, the form's large view, the photo preview of an AI mention). Web pages keep the rule that a page can never reach the app.
4. **Look at the photos while checking the form.** A click on a photo in the form's photo column opens it **large** with the shared zoom, next to the fields: the fields keep their place and size (the large view takes the photo column's place and the free space outside the form, never the fields' width), with the item's other photos to step through and a close button (Esc). "Search this photo" moves to the photo's right-click menu (with "View larger"). The form's photos carry small numbers (Main 1…n, Condition C1…Cn), the numbers the AI uses.
5. **Photos the AI mentions can be seen at once.** Wherever research or the writer mentions a photo (reasons, research steps, "What research saw", writer findings and questions), the mention is tied to the real photo and shown as a chip with the photo's current number; hovering it shows the photo in a preview card like the session list's, beside the AI's text, with the shared zoom. A mention never shows the photo's internal id (today one step reads "Read the marking on photo 1234").
6. **Say where a value came from.** Each research value records the kind of evidence it rests on: the photos (which ones), a label read in a photo (which one), shop listings, or a page the person selected text from. The popover and the AI review tab lead with it ("From photos 2, 5"); listings that agree are secondary ("also on 3 listings", opening the list). The model writing the reason is told the evidence kind and the photos, so a value read from the photos is never explained as found on the web.
7. **AI spending is visible.** Settings shows what the AI has cost: today, this month and in total, split by research runs, the writer and the search window (Ask AI, visual search), and by stage; and the costliest sessions. A session's research panel shows that run's cost. From the costs already recorded per call (MC-A8, MC-A9); any AI call not yet recorded gets recorded.
8. **Publishing a selection goes straight to the photo confirmation.** "Review & publish N" opens the confirmation for all N at once (photos, details count, withheld suggestions, conflicts, research still running), no walk through the forms: the owner checks the forms before publishing. The confirmation stays the safeguard against a mistaken click (H1). The single-session publish is unchanged.
9. **The session header does not move (fix, not a semantic change).** Opening a session showed "Arranged — next" only after the whole sessions list had been read, pushing Details left under the pointer; a click meant for Details pressed "Arranged — next" (which leaves the session and can queue a paid research run). From the first frame, nothing in the header's right group moves when the session's state arrives; the state is read for that one session.

**A35 follow-up (owner, 2026-11-29, after the CR3 review):** two more, before the app goes to the work Mac. 10. **One numbering for photos.** The model names the photos behind each value it reads by their form number (1…n, C1…Cn), the same numbers it uses in its texts, never by their place in the list it was sent; a number that is not among the photos it was sent names no photo. (The CR3 build asked for list positions in one place and form numbers in the other, so "From photos" could point at the wrong photos.) 11. **Paid AI cost stays counted.** Deleting a session never lowers what Settings → AI spending shows, nor today's spend that the day limit checks: "that cost has been paid" (owner). The deleted session's spend keeps its source (research, writer, search window) and stage; in the costliest sessions it appears as "Deleted session", not openable.

**Devices track (D-series).** Entries for the measuring tape (10I) and live preview (10J), numbered D1… so they
cannot collide with the A-series written on `feature/agentic` in parallel.

D1. **2026-11-21 — Shaper: chapter 10I Measuring tape (COLLABORATING)** from the owner's draft
`messuring-tape-implementation/SESSION_MANAGER_REEKON_T1M_INTENTION.md` (kept as raw input). Conflicts resolved by the
shaper, each open to the owner: "measurement" is the ledger's word, so the chapter says tape, reading, measuring order,
step, run, draft; the run controller moves from the UI to a Rust service (H8, R24); readings are integer tenths of a
millimetre (MC-MT1) written in the field's MC-9 canonical form (MC-MT3), unit lengths declared by the commerce adapter
(H7); Confirm goes through `AttributeService::set_value`, provenance human, one undo step (MC-30); drafts in memory only;
Confirm never blocked; readings synced from the tape's memory never fill a step. Cards MT1 (the store has text and
number-plus-unit size fields), MT2 (unit and precision), MT3 (second press in the review pause), MT4 (keyboard mode
before the SDK), MT5 (adapter source vs REEKON's terms in a public repo).

D2. **2026-11-23 — Owner: 10I parked.** Implementation held until later; cards MT1–MT5 answered then.

D3. **2026-11-25 — Owner + shaper: chapter 10J Live preview (COLLABORATING, research phase).** Owner: live view is ruled
in now (reverses the 10E/13 deferral and the camera hard rule "live view is out of scope"); the app may change camera
settings live view requires (network/FTP untouched); one frame source in Rust with many viewers; USB and Wi-Fi; live
view sleeps while nobody looks; overlay style is a setting; the phone app is an installable PWA; the owner's working
loop is the acceptance story. Shaper: own frame channel from the sidecar, newest-frame hub, one WebSocket path for
desktop and phone, no re-encoding; spikes LV-S1…S4.

D4. **2026-11-26 — Owner answers and rebase.** Templates are 10G's shooting templates (published order + shooting
order; placement by shooting order keeps photos in the right container despite transfer delays; drag always allowed;
made in Settings → Shooting templates) — LV-D8; a capture moves to Next, retake and view what was taken — LV-D9; a
retake replaces, the old photo is denied — LV-D10; live-view settings not restored if they neither slow the workflow
nor change captures, live shooting becomes normal — LV-D11; any paired phone, several at once — LV-D12; image analysis
for machine guidance is a future H3 exception — LV-D13. Shaper: MC-LV3 retake aim (extends 10G: the next shutter after
Retake goes to the chosen container, bound at exposure) for owner confirmation; card LV3 (HTTPS for the PWA) stays open.
Both chapters were first committed as 10G/10H on a checkout 610 commits behind `origin/main` (where 10G/10H already
exist); renamed 10I/10J with per-chapter IDs (MC-MT*, M-MT*, MC-LV*, M-LV*). The 10E, 13 and guide texts are amended
at ratification, not before. Book header stays RATIFIED; 10I and 10J are outside it until ratified.

D5. **2026-11-25 — Lab: spikes LV-S1 and LV-S2 done** (camera lab Experiment 07, owner-attended; evidence
`sony_camera_lab.md` §Live view). a7R V live view works over USB (25 fps) and Wi-Fi (~20 fps), 1024×680 High /
640×424 Low, no dropped frames, glass → Mac ≈ 120 ms; no camera setting needed (LV-D2: list is empty); the SDK never
signals "no new frame", so the sidecar paces pulls and de-duplicates by frame number (MC-LV1); capture and Auto FTP
work during live view, FTP uploads dip Wi-Fi live view to ~13 fps, live view never slows uploads; a release without
half-press is silently not taken (Capture keeps 10E's half-press). **The camera keeps live view running whether or not
the app pulls**: wake is instant, pausing saves no camera battery (≈ 27–33 %/h over Wi-Fi) → LV-D5 annotated, MC-LV2
grace proposed 2 s, new card LV4 (what sleep means). Also recorded: one remote session per camera (another Mac's
Session Manager blocks with a generic 0x8202, C12) and an SSH fingerprint change after the owner changed the camera's
Access Authentication credentials (C13).

D6. **2026-11-25 — Owner: no sleep (card LV4 → c).** Since pausing does not rest the camera, live view sleep is not
built: frames are pulled whenever the camera session is up and sent only to viewers showing Live (LV-D5 revised,
MC-LV2 rewritten "Who receives frames", M-LV2 restated; "Waking camera…" and "Live paused" statuses dropped). Reopened
only if LV-S3 measures a real Mac or Wi-Fi cost. Spike LV-S4 prepared in the camera lab (Experiment 08: the same test
phone app over HTTP and HTTPS with a name-constrained lab test certificate, live camera frames over ws/wss).

D7. **2026-11-25 — Lab: spike LV-S4 done, LV-S3 phone half done** (Experiment 08, owner's iPhone, iOS 18.7; new
`evidence/live_preview_lab.md`). The installed phone app opens full screen on plain HTTP and HTTPS and shows the
camera's live view at 25 fps, ~15–30 ms behind the Mac (glass → phone ≈ 145 ms on USB); the screen wake lock and the
service worker exist only on HTTPS: on plain HTTP the phone locked at ~61 s and the stream closed; on HTTPS (one-time
trusted profile, a lab authority limited to local names and private addresses) it stayed on > 3 min. Mac cost ≈ 5–7 %
of a core each for pulling and serving. Card LV3 now carries the evidence; shaper recommends (a), own certificate with
a one-time profile at pairing.

D8. **2026-11-25 — Owner: card LV3 → plain HTTP.** No HTTPS and no certificate on phones: everything the phone app
needs works on HTTP; screen lock is the user's phone setting; offline start has no use without the Mac. Consequences
recorded in 10J: the phone app uses no secure-context API; Android full screen unverified (fallback: public
certificate on an owner domain, no phone install); studio Wi-Fi traffic unencrypted, accepted, per-phone revocable
tokens. The video keep-awake test (option A) was not run, not needed after this answer.

D9. **2026-11-25 — Lab + owner: Android test; card LV3 → HTTPS on an owner domain.** Android Chrome over plain HTTP
refuses to install the app ("This app cannot be installed"; shortcuts open in Chrome); a Full screen button works on
HTTP but needs a tap each open. The owner chose the full app experience: HTTPS with a publicly trusted certificate for
a subdomain of the owner's Route 53 domain pointing at the Mac's local address, renewed and re-pointed automatically
by Session Manager; nothing installed on phones (supersedes D8). Lab Experiment 09 to verify (router, iPhone, Android).

D10. **2026-11-25 — Owner: card LV3 final → plain HTTP now, HTTPS later** (supersedes D9's route as the build target;
D9's owner-domain design is kept as the later HTTPS plan, lab Experiment 09 deferred). iPhone: Add to Home Screen
once, full screen; Android: shortcut + Full screen button (added to the phone UI). The phone app uses no
secure-context API and the server keeps the same paths so HTTPS can be added without changing the phone app.

D11. **2026-11-25 — Owner: MC-LV3 retake aim confirmed** as written (any button; bound at exposure; Next returns; one
photo; cancel / session switch / relaunch clears). 10J has no open owner card; left before READY_FOR_RATIFICATION:
spike LV-S3's desktop-webview half. At ratification the 10E, 13 and guide texts are amended (live view in scope,
camera-settings rule narrowed, phone remote moves up).

D12. **2026-11-26 — Owner: focus from the live picture (LV-D14).** Clicking or tapping the live view (Mac or phone)
moves the camera's focus point there and focuses, as Imaging Edge Desktop does; needed because moving the furniture
moves the subject. Non-goals narrowed; new spike LV-S5 (lab Experiment 10). Grounding: SDK 2.02 has
`AF_Area_Position` (x<<16|y in 640×480), `RemoteTouchOperation` (Spot / Tracking AF) and `GetLiveViewProperties`
(focus frames to draw). Also left before ratification: LV-S3 desktop half; the owner's phone design folded in first.

D13. **2026-11-26 — Lab: LV-S3 desktop half and LV-S5 done** (Experiments 09 and 10, owner-attended). Desktop window:
a Tauri channel delivered every frame at ~16 ms (p95 22 ms) even with the window hidden, while a WebSocket in the same
window (allowed from `tauri://localhost`, loopback and LAN name) dropped frames with ~110 ms tails → 10J delivery is
now two outlets over one hub: Tauri channel for the desktop, WebSocket for phones. Focus from the live picture works
on the a7R V with the owner's settings unchanged (AF-S, Flexible Spot S): 9/9 focused, click → focused ≈ 0.4 s; the
focus frame (centre + size, 640×480 grid) is drawn over live view; focus and capture run on their own threads so live
view keeps moving. All spikes done; 10J waits only for the owner's phone design before ratification.

D14. **2026-11-26 — Owner: focus setting and three more tests.** If the camera's Focus Area is not movable, the app
reports it and does not change it (confirmed). Before implementation the owner wants: tap-to-focus from a phone over
Wi-Fi, a photo sharp where tapped, and several phones at once → new spike LV-S6 (lab Experiment 11).

D15. **2026-11-26 — Lab: spike LV-S6 done** (Experiment 11, Wi-Fi, owner-attended). From the Android phone over Wi-Fi
10/10 taps focused in 0.38–0.83 s; both photos taken after a tap are sharp exactly where tapped; the Mac and the Android
phone watching together each got every frame (19.4 fps) with none skipped. The iPhone could not reach the Mac that
session (worked the day before); the owner skipped it. All 10J spikes done; the chapter waits for the phone design.

D16. **2026-11-26 — Owner design: Shoot Companion (phone app).** Handoff in `claude_design/live_preview/
design_handoff_shoot_companion/` (high fidelity). Recorded: LV-D15 the design is the phone app (gestures; overlay
opacity gesture replaces LV-D6's style setting), LV-D16 split preview on live, LV-D17 item drawer with an empty "Fill
item properties" page for later inputs (e.g. 10I), LV-D18 the phone follows the Mac's active session (session
completion and opening from the phone later). Conflicts with the book raised as cards: LV5 current shot vs 10G shot
order, LV6 retake timing vs MC-LV3, LV7 after the last shot extra Main vs Condition, LV8 move = swap vs replace,
LV9 clearing focus, LV10 the Mac's live view.

D17. **2026-11-26 — Owner answers LV5–LV10; 10J READY_FOR_RATIFICATION.** LV5 (a): one current shot per templated
session, every exposure bound to it at the shutter, advancing in shooting order → MC-LV3 rewritten as "Current shot"
(absorbs 10G's shot-index placement, refill and the retake aim; amends 10G §4 rule 2 and §6 at ratification). LV6 (a):
Retake denies the old photo at once (undoable). LV7: shots after the last template shot stay Condition (10G §4 rule 4);
the design's Free shot adapted. LV8 (a): phone Move swaps, the Mac keeps replace-by-drop. LV9 (a): clearing focus
returns the camera's focus point to the centre. LV10: the Mac's live view screen waits for a later owner design; the
phone first.

D18. **2026-11-26 — Owner: chapter 10J RATIFIED** ("i ratify"). Amended with it: guide `03_rules_and_principles.md`
(live view in scope; only live-view settings and the focus point are written, never exposure, network or FTP;
focus/capture off the pull loop; clean camera stops), 10E (capabilities `camera.live_view`, `camera.focus.point`;
live view leaves §Out of scope), 10G (§4 note: placement by 10J's current shot), 11 (phone remote = Shoot
Companion, plain HTTP, follows the active session), 13 (phone remote and live view leave the deferred list),
04 S-M. Owner: design folders are not committed (`claude_design/` git-ignored from now on; files already in the
repo stay until the owner decides). Next: mechanism inventory, then planning (docs/process/flow.md).

D19. **2026-11-26 — Owner answers at the 10J hardware check (LV4, paused part-way).** 10J LV-D19: the phone's shot
dock drops hold-to-magnify and hold-and-drag-up (larger tiles, sideways scroll, single tap opens a filled shot's
preview or makes an empty shot current); a removed phone's installed app is reinstalled from the new QR code (no
re-pair into an installed app for now). Findings of the check so far (to fix, not semantic changes): Mac review
actions do not reach phones; the next shot can briefly aim at a shot whose file is still on the way (contrary to
MC-LV3); a Wi-Fi stall closes a phone's socket instead of skipping frames; Focus Area Wide not reported; the camera's
exposure readout not read; tile previews stuck as broken images. Evidence: `docs/implementation/STATUS_live.md` (LV4
running record), to be written into the evidence files when the check completes.
D19 addendum (2026-11-26, owner): the phone's slide-up-to-lock distance halves (110 → 55 px), 10J LV-D19 (3).

D20. **2026-11-27 — Owner: sort and arrange on the phone (10J LV-D20).** After the hardware check (LV4 DONE, 20/20,
M-LV6 targets set): swipe left/right/up in the phone's Preview = Deny / Main / Condition (a template-shot photo asks
before leaving its shot for Main); the Preview gets the live screen's photo row; press-hold-lift drag and drop in both
rows (swap between template shots, insert-and-shift among other Main and among Condition photos). Built from the
description; the owner judges comfort in use.

D21. **2026-11-27 — Owner: try-out corrections to LV8 and the next phone tools (10J LV-D21).** Loading cue in every
strip; no flicker when tiles move; a lifted template-shot photo leaves its template picture; the Preview without
header or button row (⋯ drawer with info and Retake, close icon); pinch to zoom in the Preview; reframe on the phone
(10D MC-27 composition, two-finger gestures, straightening grid, composition guides); composition guides on the live
view from the ⋯ menu. Built from the description.

D22. **2026-11-29 — Owner, after the first real work session with the phone (10J).** On the work Mac the live preview
lagged more and more, was missing for long stretches and, when shown, came at few frames. Log of 29 Nov: the camera's
Wi-Fi dropped twice (camera `NetworkErrorOccurred`, then not found until the owner switched it off and on), the
camera's frame rate fell from ~20 to 7–12 while phones watched, phones skipped many frames and were closed as silent
nine times, two pairings watched at once. Owner: "i need a smooth experience and reliable"; "if you place the correct
logs to find the culprits i can run a fresh real work test". Decided: (1) **measure before changing**: each hop of the
live picture (camera → Mac, the Mac's own Wi-Fi link, Mac → each phone, and the phone's own view of what it received
and drew) reports a short summary every 10 seconds in the Mac's log, with the reason of every drop; the phone's
summary travels over its existing connection; nothing else in the live picture changes, so the next real session
shows where it is lost. (2) **No help texts over the live preview**: the standing hint lines on the phone's live
screen and photo drawer go; a camera problem (lost, busy) is still said, only while it lasts. The cure follows from
the measured session (a later entry). Owner's alternative to weigh then: keep the phone's picture off the shared
Wi-Fi (Ethernet for the Mac, camera on USB, or a link of their own).

D23. **2026-11-29 — Owner, after the measured work session (CR5 build) (10J).** "It was a bit better this time but it
still lags"; a photo taken on the first template shot was placed on the second after the owner moved on before it
arrived; previews appear after a while, "understandable, but I need that container to show a loading animation …
gradient loading". The measured log (12:33–12:49Z) shows: (a) **misplaced photo = a bug against 10J MC-LV3/M-LV4**
(each exposure lands in the shot current when the camera fired): the late-exposure match claimed two stray files filed
minutes earlier while no session was open, so the shutter's own file found no shutter and was bound at arrival to the
then-current shot, and every later shutter took the previous file (a chain); (b) **the lag is mostly the camera
making fewer live frames while it uploads each ~50 MB RAW over its own Wi-Fi** (≈19 fps without an upload, ≈14 with,
lowest ≈9); the Mac's Wi-Fi was strong and the Mac → phone link and the phone drained what they got (0.5 % skipped);
one drop came from the phone page being hidden; (c) the camera helper's own summary fields were empty (a helper bug),
so the camera hop is half-measured. Decided (owner wants "smooth and reliable", wireless): (1) every photo lands in
the shot that was current when the camera fired, whatever arrives in between; (2) a clearly visible, modern gradient
loading sweep on every photo container from the shutter until its picture is actually shown on the phone (replaces
the quiet band of D21 (1)); (3) the live picture made as smooth as the camera's frames allow: steady pacing on the
phone instead of bursts, an immediate reconnect when the page is shown again, the helper's summary fixed and the
picture's age measured; a camera-side change (RAW size, pacing during uploads) only on the owner's word or a measured
gain.

D24. **2026-11-29 — Owner, after trying the phone again (10J LV-D22).** "The live preview is too overwhelmed with
info around it, i just want to see what im taking and if i place guides, nothing else, we can make that a simplify
view setting, this should also apply with the split view (no text around just view and grid i have active)."
Decided: (1) a **simplified view** setting on the phone (⋯ menu): no text on the live picture; the guides, the split
line, the opacity bar while sliding, a camera problem while it lasts and the focus point until focused stay; (2) a
**double-tap** on the live screen returns to basic — template at full opacity, live only while holding, opacity
reset to 35 % (and unlocks when locked). Also observed with the previous version: the iPhone did not lag while an
Android phone struggled; the next log (CR6 build) is read per phone.

D25. **2026-11-29 — Owner: frame position and property rules for shooting templates (10G §3, §11).** "Not only i
need the capability of setting the zoom reframing … but also the capability of moving the frame around." And: "tables
where it has 2 extensions have a different framing zoom for some shot templates than tables with 1 or none extension
boards … this system should not become tedious to set up, the per item property rule is a narrow one but if the item
type doesn't have that narrow it falls into the wide set up of the item type template"; the capability "will be used
also on other aspects like the wireless measurement recording". Owner answers in chat: rules change framing and which
shots; narrowest rule wins; a rule stores only its differences; conditions are equals and number ranges; properties
come from the Mac, Shopify or the session-creation step ("it can be a mix"). Recorded as 10G §3 (frame position) and
§11 (property rules, a shared mechanism).

D26. **2026-11-30 — Owner, after first use of the rule editor (10G §12).** The owner could not tell whether the cards
showed the template or a rule, nor how to get back to the template. Decided: rules are **sets**, the Original template
is the first set (empty, always there); a **set bar** above the cards moves through the sets (previous/next and a
list) and shows what each set changes; × says Delete shot (Original) or Leave out in this set; a set can have **its
own final and shooting order**; the property picker offers **every field** of the type's form with **is any of** for
all, the field's own values loaded and made-up values allowed (comma decimals accepted, a message when fields cannot
be read); and a **side-by-side comparison** of a shot with any shot of another item type's template, as an editor aid.

D27. **2026-11-30 — Owner, after a real work day with the CR11 build (10J LV-D23, 10G §12 rule 6 amendment).** "The
phone app is nice but on workflows it seems slow … it has to wait for the response of the server in order to execute
its actions … what the frontend of this app is missing is an optimistic system". The day's log (read on the Mac,
not copied): each action is decided by the Mac in under a millisecond but shows on the phone only after its answer
and 3–5 full re-reads (0.4–0.9 s); a new photo shows ≈13 s after the shutter (camera 0.6 s, before sending 0.9 s,
sending ≈39 MB 3.3 s, filing 1.1 s, Capture One's styled preview 6.8 s); photos landed in the right shot all day;
the live picture ran ≈17 fps, ≈0.17 s behind the camera, with a ≥0.4 s freeze in 30 % of 10-s stretches (46 %
before), not tied to uploads or downloads; four camera drops (the camera sleeping or off) reconnected in ≈1 s once it
was back, but the first attempt after a drop hangs 75 s. Decided: actions show at once and settle in the background
(a refusal undoes quietly with a reason); the live picture at the moment the camera fires is the photo's **quick
picture** on the phone and the Mac, croppable, replaced by Capture One's preview (no built-in JPEG step); fewer trips
(state in the answer, one read for several changes, pictures kept, no database write per picture); a shorter first
reconnect after a drop; opening a session without waiting for Capture One; an unchangeable storage warning told once;
one measurement to find the remaining live freezes. In the editor, the comparison's two crop previews sit together.
Owner, not changed: the Shopify key may stay without store locations; the owner checks the deferred Shopify picture
of the left session.

D28. **2026-12-01 — Owner, after trying the CR14 build in real work (10J LV-D24, 10G §13, 08A §7, 08C §6 and §7,
09 Shopify adapter).** The owner reported: the quick picture shows fast on the phone but not on the Mac; neither
allows re-framing until the real picture arrives; a shutter tapped on the phone sometimes fires a couple of seconds
later ("it is priority"); the template editor needs the arrow keys to move a zoomed crop precisely; a picked shop
product's filled fields (e.g. a table's extension quantity, which a set's condition uses) are asked again and
research says they were empty; the barcode should be searchable in the same box; the AI review page must answer at
the tap; the publisher repeats questions. The day's log and research export (read on the Mac, not copied) gave the
causes: the Mac's window was not allowed to show the quick-picture folder; framing was planned to open on the file's
arrival (≈10 s); the shutter waited behind any phone action awaiting its answer, and each answer rebuilt the whole
session (0.6 s on average, up to 3 s), plus the camera focusing again (≈0.33 s); a picked product kept only its SKU,
barcode, type and title (its other shop values were read only when the item form opened, and a field with an AI
proposal skipped the shop's value); the publisher's "not in the condition report" check missed "nick" and
"discolouration". Decided: the shutter first and no second focusing after a tap-to-focus within 10 s (owner: "yes");
the Mac shows the quick picture; framing on the quick picture on both; faster answers; the shutter tap time logged;
arrow keys on template cards; a picked product brings all its shop values and research reads them again first;
barcode search; an instant review page; and the publisher rules in 08C (photos show the piece as sold; new upholstery
has no marks; "Completely restored" means the usual work; the writer decides the upholstery material from the photos
until a shop field exists; Missing in text goes back to the writer and is a note at most; one question per thing).

D29. **2026-12-01 — Owner: installing a new version must just work (11 "Updating to a new version").** Replacing the
app in Applications left it bouncing (force quit and a restart needed), then the keychain asked again for every
saved key. The work Mac's log: the old version stopped without a clean exit and the new one started only after the
restart; every build carried a one-off signature. Decided: quitting always finishes within a few seconds, the camera
helper ends with the app; leftovers of an earlier run are ended at start; the zip holds an install step that quits the
running app, replaces it and opens the new one; every build is signed with one local signature so the keychain stops
asking (one last time with the first such build).

D30. **2026-12-01 — Owner, trying the CR17 build (10J LV-D25, 10G §14).** A shutter right after a tap-to-focus did
not take the photo: the camera focused again and gave up, yet the app moved to the next shot. Cause: the no-refocus
shutter sent only a short full press while the tap's focus had already been let go, and the shot counted as taken
when the Mac accepted the shutter. Decided: a missed press is repeated once with focusing (no photo lost); the tap's
focus is held until the shutter (≤ 10 s); the shot moves on only when the camera fired, else it stays with "The
camera did not take the picture". Also: set conditions on fields whose choices are numbers (Quantity, Extension
Quantity) compare as numbers, with is, greater than, less than, at least, at most, between and is any of; number
fields gain greater than and less than.

D31. **2026-12-06 — Owner, trying the CR19 build (11 "Instant actions, one standard", 06, 10G §15).** The Mac reacts
slowly: Main / Condition / Delete and "Arranged — next" wait for the Mac's work and a full re-read before anything
moves. Decided: one instant standard for the photographer's flow on the Mac and the phone (shown at the tap, work in
order in the background, a refusal undone with a reason, one shared set of rules for the shown result, each change
read once, background time logged), applied first to the open session's actions, "Arranged — next", opening and
starting sessions, the template editor and the AI review page. Shooting-template sets can give a shot its own photo
(and name, description); adding and leaving out shots in a set stay and are easier to find. Defect: a split photo
framed by a template or on the quick picture refused reframing ("invalid split framing") until made Normal and Split
again; such a framing is now fitted to the photo, never refused. Owner (card 1, 2026-12-06): starting a new session from a shop product whose type has set conditions
still waits for the shop's values (about a second) before the properties step shows (09 amendment unchanged).

D32. **2026-12-06 — Owner: sessions from the phone (10J LV-D26).** After finishing a session the owner is already
walking with the phone to the next item. Decided: a Sessions screen on the phone (one search for SKU, title or barcode;
open sessions; items to start; New item), Done in place of Next after the last shot (same size: the lower bar never
resizes) and Arranged — next / Sessions in the Menu, starting a session from the phone with only the set fields
(filled from the shop), a photo barcode scan, and the Mac window following the session the phone opens. The phone and
the Mac use the same actions on the instant standard; nothing may slow either side. The item form stays on the Mac.

D33. **2026-12-06 — Owner, trying the CR24 build (10G §16).** A split photo still refused reframing: the refusals came
seconds after Capture One's full photo replaced the preview, so a framing made on what the person saw is now fitted to
the photo as stored, never refused for that. A set condition on a measured field gets a unit picker (cm, not only mm),
converting the typed numbers when the unit changes. The Sideboards set did not apply because its second condition
(height under 70 cm) was false for a 76 cm sideboard: correct behaviour, explained to the owner.

D34. **2026-12-11 — Owner: 10I resumed with the tape and REEKON's SDK in hand (cards MT1–MT6).** MT1: the tape fills
the fields of the Dimension guide (08D): decimal fields in cm, lists of decimals, legacy Dimension fields; never text.
MT2: "round values to full [numbers] and always round up, so 10.25 cm rounds to 11 cm" (tape readings; typed values as
typed, shaper). MT3: a second press during the review pause follows a per-dimension setting, Retake (default) or Next
("I could double tap round tables for depth and width, or extensions which measure the same … but a double tap on a
square table on width is certainly a retake"). Lists are measured one entry per press ("i want the system to remain
general and configurable"). MT4: no keyboard mode ("it takes control over the device keyboard"); SDK Rev 1.5 received.
MT5: REEKON allows publishing the adapter. MT6: the phone's Fill item properties page measures in this build ("it is
practical to use the phone for treating an item"); one run, two views. Shaper from the SDK: readings are integer µm
(MC-MT1); the T1M does not mark synced readings, so readings in the sync window (until 2 s of quiet) are stored and
fill nothing; repeats by device_id + uuid ignored; the draft's default measuring order dropped (the guide is the one
home). Open: MT7 (how many entries a list step takes), MT8 (round and square tables of one item type), and the
owner's design for desktop and phone before ratification. Evidence `reekon_t1m.md` S1–S20.

D35. **2026-12-11 — Owner: cards MT7, MT8 and the phone page (10I).** The phone's Fill item properties page holds the
properties that choose the item's set ("the form fields for the other item properties needed to classify a product
for a shooting template") and the measuring. MT7: a list's number of entries comes from its count field, filled in
advance ("the shooting template asks how many extensions, the user places two … then moves to measuring"); the
dimension names its count field in Settings › Dimensions. Asked whether the tape has a next button: the SDK reports
only saved readings, so Next/Back/Retake are on screen. MT8: "the user creates a shooting template for dining tables
that have shape of rectangular and one for circle": round and square tables are sets (10G §11), and a set of the
Dimension guide (08D §16 item 6) may change a dimension's second press and count field. No card open; ratification
waits for the owner's desktop and phone design.

D36. **2026-12-11 — Owner, comments on the first design canvas (10I).** The phone's Fill item properties page is a
sequence, Properties → Dimensions → the session's photos, with the header's back arrow (no tab switch). No Retake
button: "the user moves to the measurement for re-taking". No Save: "placing the measurement is placing the
measurement on the field", so each accepted reading is written at once, one undo step each; the chapter's Confirm,
Cancel and in-memory drafts are dropped (the armed run and current step stay the safeguard, M-MT1). No Skip: "if the
user moves to the next dimension it already skipped the current one". Done at the end of the list moves on (phone: the
session's photos; Mac: back to the session), never blocked. Tape status and battery leave the header for a three-dot
menu (drawer on the phone) with Reconnect tape, the home for later options. The review pause has no visible timer: the reading types
itself in quickly (about 60 ms a digit) and the next empty dimension opens a fixed 0.8 s after the press (no longer a
setting); the drawing sits in a square
frame (1:1 illustrations). On the Mac the measuring panel is a popup over the session with the phone's sequence,
Properties → Dimensions.

D37. **2026-12-11 — Owner, design finished (10I).** The owner's Mac and phone design is in: copies in
`evidence/design/10I_measuring_phone.dc.html` and `10I_measuring_mac.dc.html`, folded into 10I §The design. Later
comments: the next empty step opens **0.5 s** after the press (was 0.8 s); the reading types in at 60 ms a digit **in
the card and on the drawing's line**; no explanation line under the value; Properties uses **dropdowns** for choice
fields and a whole-number field with − / + for counts, in **two columns** on the Mac and full width, touch-sized, on the
phone; the list has no blank space and scrolls straight to Done. Open before ratification: cards **MT9** (drop the
per-dimension second-press rule?), **MT10** (measuring order = the guide's order?), **MT11** (typing a value on the
phone).

D38. **2026-12-11 — Owner, cards MT9–MT11; 10I RATIFIED.** **MT9** yes: the per-dimension second-press rule (MT3's
Retake | Next) is dropped; a second press within the 0.5 s review pause fills the next empty step (entry), never the
step just taken; a retake is choosing the row. **MT10** "for now only one order": the Dimensions list's order in
Settings › Dimensions is the measuring order. **MT11**: on the phone, tapping the current value opens the number
keypad to type it. Neither screen shows an explanation line under the value (the Mac design's line is not built).
08D §5.1 amended: the list's order is the measuring order, and a list dimension has a count field (cards MT7, MT8).
Owner ratified 10I the same day; next the mechanism inventory.

D39. **2026-12-11 — Owner, after ratification (10I).** Correction: the count of a list (Extensions Quantity) is not
filled in advance; **every property may be empty**. An empty count is asked when the list's step is reached; nothing
is required before measuring (10I item 6, MC-MT2; 08D §5.1 wording). And, with Manager items coming in parallel
(09D), 10I gains §Items from any source: the Properties and Dimensions forms are origin-blind, read no supplier,
draw each field from the attribute schema by its kind, handle an item with no item type, and show the article
number when there is no SKU; a supplier's prefill stays out of this chapter.

D40. **2026-12-11/12 — Mechanism inventory of 10I (round 1, finished in round 1b after a usage limit).** Gate:
10I RATIFIED (D38–D39). Every load-bearing mechanism of the chapter now has a contract-grade definition in
§Inventory additions (MC-MT4…MC-MT14): the tape port and the core tape service that holds the duplicate memory
(4 096 pairs per tape, in memory) and the 2 s sync window through the clock port (MC-MT4); status values, texts,
the bounded reconnect policy, Health and Settings › Tape (MC-MT5); the run's views, arming, joining and closing,
one holder that survives an App rebuild, one lock and the `run_id` check (MC-MT6); the order computed when the run
enters Dimensions, the forward-only next-empty rule, the 0.5 s pause as a clock deadline and the total acceptance
table (MC-MT7); list steps with contiguous entries and the count question (MC-MT8); the count field's storage and
validation in Settings › Dimensions and the tape setting (MC-MT9); the exact value forms, the write call with its
own undo verbs and limits (MC-MT10); the full-snapshot `rev` stream to the Mac and the phone (MC-MT11); the
Properties fields (MC-MT12); the REEKON adapter with `btleplug` 0.13.5, the connect sequence and the byte decoder
(MC-MT13); the fake tape and the debug-only press (MC-MT14). SDK facts S21–S33 and pages for S1–S20 recorded in
`evidence/reekon_t1m.md`, with hardware probes P1–P9 (all UNPROBED; no Bluetooth scan was started). Ledger:
M-MT1…M-MT6 reworded so a test can decide them, M-MT7 (run closing), M-MT8 (decoder on SDK fixtures) and M-MT9
(lists and count field) added; all nine registered in chapter 14. **Inventory decisions for ratification** (none
changes the owner's design or answers MT1–MT11): (1) the duplicate memory and the sync window live in the core
service, not the adapter (amends the layer table); (2) the duplicate memory is not persisted; (3) "snapshot at
arming" means the moment the run enters Dimensions, so a Shape chosen on Properties applies to the Dimensions that
follow; (4) next-empty is forward only, no wrap-around; (5) a list's entries are contiguous (no gaps), entries beyond
the count are kept; (6) a count answer with no count field is kept by the run until it closes; (7) the current list
step keeps the count it read for the visit; (8) a phone with no open socket for 60 s leaves the run, and a reloaded
Mac window drops its earlier view; (9) a run closes when its session's item changes; (10) the run's writes get their
own undo labels ("Measure", "Type", "Set") so two readings are never merged into one undo step; (11) a value outside
the field's limits is kept invalid as typing would and the screens say so; (12) the reconnect timings (60 s fast
phase, 5 attempts at 1–16 s, then one 10 s scan a minute); (13) the adapter keeps the sync request even if the probe
shows live items arrive without it; (14) keyboard mode is recognised by " [HID]" in the name, or the HID service with
a "REEKON" name; (15) firmware below V1.5.0 or Protocol Version ≠ 3 is `needs_action`. Next: planning.
**Ratified 2026-12-12 by the orchestrator** under the owner's delegation (2026-12-11: resolve the clarifications and
questions that come up during the process): the 15 decisions stand; the owner may change any of them on reading, as a
correction.

E1. **2026-12-06 — Shaper: chapter 08D Dimension illustrator drafted (COLLABORATING).** From the owner's description
and the proposal the owner accepted. One Dimension guide per item type becomes the single home of "which dimensions,
where" for the illustrator and the tape (10I's measuring order = the guide's order); code draws every line and
number (HD1); illustrations are not photos; publish to a second file-list metafield (09A M30 to be amended at
ratification). Branch `feature/illustrator`.

E2. **2026-12-06 — Owner answers for 08D.** A style step is required (outline alone is not minimal) and will be
retouched in use; a missing dimension does not block publishing; approval before publish with a setting to turn it
off; centimetres, plain number; Keep as guide warns and asks before replacing; the shaper designs the screens in the
app's current style; the owner provides photos and creates the metafield. Cards 1–2 of 08D open.

E3. **2026-12-06 — Shaper: 08D spike folded in** (`evidence/dimension_illustrator_spike.md`). The cutout becomes a
check and a crop (Vision fills the space between legs; the colour clean-up fails on light upholstery); lines are
placed on the styled drawing's own outline; a row-profile check joins the overlap check (overlap alone missed an
erased leg) and a failed check gives "needs check", never published without approval. Dependencies fixed. Live
style test with the owner before ratification.

E4. **2026-12-06 — Owner answers 08D cards 1–2.** An unapproved drawing is left out of a publish (the confirmation says
so); a dimension may point only to a Shopify Dimension-type field. Owner photos given for the live style test and
fixtures. Test metafields created in the store by the shaper with the owner's permission (`custom.test_illustration_*`).

E5. **2026-12-06 — Shaper: 08D live style test** (15 owner photos, ≈ $1.05): white background cleared by code; drawing
check by a model comparison replaces the cutout checks as the gate; 3/4 views allowed; colour reduction before WebP.

E6. **2026-12-06 — Owner: 08D detail views.** Backrest width/height and seat lines for chairs in separate detail
views that share the main drawing (no extra style call); `spots` rule; spots and Place points on the drawing. Tested
on six chair views (21/21 spots).

E7. **2026-12-06 — Owner: 08D aligned dimension lines.** A line between two named spots may follow their angle (3/4
views), offset to the outer side with an upright rotated label; heights stay vertical by default.

E8. **2026-12-06 — Owner: chapter 08D RATIFIED** ("the intention is ratified"), surface: outcome, ledger M-DI1…M-DI7,
scope, no open cards, detail views and aligned lines. Amended with it: 09A (M30 per role), 10G (a container may be a
dimension view's source), 14 (M-DI1…M-DI7); 10I's note stands. Owner for the build: the shaper orchestrates overnight;
Codex implements, Claude Opus if Codex runs out; Fable implements the UI milestone. Next: planning on
`feature/illustrator`.

E9. **2026-12-07 — Owner: 08D corrections after first use** (§16). House look from the owner's example image (dark warm
outlines, cream wood, greige upholstery, grey metal, no ground shadow; drawings snapped to the house palette, which
also fixes outlines erased by the colour reduction); catalogue dimension lines (slash ticks, number in a gap); style
quality low by default ($0.020 against $0.075, same judge findings); starting lines by meaning (width bottom, height
right), next free row, no shared side and row; choosing a photo closes a drawing's large view; one guide per item type
whose template sets store differences only, shot picker by picture grouped by set. Local drawings and model training
parked (study on `research/local-illustrator`).

E10. **2026-12-07 — Owner: simpler house colours** (08D §16 item 1, amended). After trying the E9 build the owner found
the dark grey handles "very intense … cheap" and asked for something simpler, also for the future local model. Of two
tested options (one colour; two colours) the owner chose two: cream for every part including handles and metal, light
greige `#DDD5CA` for upholstery only, handles outline only; the metal grey is dropped from the palette. The style text
asks the model to count drawers, doors and legs. All three test drawings passed the drawing check ($0.021 each, low).

E11. **2026-12-08 — Owner: research goes on without the visual search** (08B MC-A9, amended). On the work Mac the
SerpApi account ran out of searches (2026-12-05 to 12-07, 33 failed calls); every research run then ended `failed` at
Find, though the owner could still search by hand in the "Search this photo" window. The owner: "the whole system
shouldn't collapse because serpapi ran out of credit". A failed search now leaves Find without candidates, says so,
and the run continues with the photos; the out-of-credit reply is a `quota` (asked once, not three times); a later
run searches again.

E12. **2026-12-08 — Owner: the automatic web search is muted** (08B MC-A9 amended, new setting `research.web_search`,
off by default). From the work Mac's records (17 Nov–7 Dec, 117 searches): the web path (Lens, 1,160 pages read,
1,006 comparisons) cost $16.35 against $9.53 for the photos, and its only unique gain was designer and maker, of
which the owner cleared half (designer 30 of 60, maker 13 of 32); country, wood and years the photos already gave.
The owner: vintage furniture has many replicas and small deviations that an untrained system does not see; he
verifies by hand with Google Lens anyway, and the plan is a model trained on this product rather than SerpApi. The
search stays available (free plan) for the "Search this photo" window and can be turned back on; out of credit it
does not disturb the flow (E11).

E13. **2026-12-08 — Owner: corrections after using research without the search, the illustrator and the templates.**
(1) **Batch actions** (07 amended): every unpublished session can be ticked; a white ⋯ on the dark selection bar
offers **Research again** and **Write texts again** for the selection (the 11 sessions stopped by SerpApi's credit,
5–7 Dec, are restarted this way; a failed run still never restarts by itself, A19). (2) **The illustrator draws the
piece** (08D §17 item 1): the piece is chosen inside the shot's framing, nearest its centre, and the photographer can
tap it on the photo (defect: T1's foreground stool was larger than the table, so the model received and drew the
stool; the Send back note could not reach the cut-out). (3) **Drawings open with the session** (08D §17 item 2).
(4) **Place points picks the dimension** (08D §17 item 3); the automatic way stays the Named spot lines of the guide.
(5) **Compare within the same item type** (10G §12 rule 6 amended). (6) **Page view**: two-column grid of the
published Main photos, panel twice as wide, shortcut G, remembered (06 new section). No Claude Design (owner: "follow
the minimalistic approach we have"). If Codex runs out, the build continues on Claude Opus.

E14. **2026-12-08 — Owner: screens open with what was last seen** (11 "Instant actions, one standard", rule 7). Going
back to the Sessions page re-reads every row; opening a session is slow on its pictures, and Details is slow to open.
Each screen keeps its last answer for the life of the app, shows it at once on return and refreshes in the background,
updated by the existing change messages; the session's photos and the list's cover pictures are loaded ahead; Details
opens at once with the last known form; each screen's time to show its data is logged. Added to the E13 round as a
fourth milestone after the page view.
    *Amended the same day (owner, after the orchestrator read the work Mac's log):* the tiles already use the 640 px
    thumbnails (the full-size `original.jpg` is only a placeholder before Capture One's preview), so no new small copies.
    The defect is that a session shows only after Capture One has switched, although by design neither waits for the
    other (the app's data is one shared connection; the open action takes ~0.9 s before Capture One is asked). Decided:
    the session shows at the tap from kept data and never waits for the open action, Capture One or the shop; every
    unpublished session (at most ~60 a week, owner) is kept ready from start-up, on the Mac and for the phone; reads log
    their wait for the shared connection.
    *Amended again the same day (owner):* the window keeps its answers in **TanStack Query** (one query client: kept
    answers, background refresh, change messages update or invalidate them, prefetch), not a homemade store; the instant
    layer for actions is unchanged; no Zustand. Step CR29 is re-planned on it.
    *Amended a third time (owner):* not only the screens of rule 7 — **every read of the window's data** goes through
    the one query client (pills, research, AI review, drawings, labels, conversations, templates, settings, health,
    publish), action results are written into it, a suite check refuses reads around it, and the phone's page gets its
    own client. Planned as CR29 (foundation and the screens of rule 7), CR30 (the rest of the window), CR31 (the phone).


E15. **2026-12-09 — Owner: the app's database stays fast as it grows** (11 "The app's database stays fast as it
grows", rules 1–5). The orchestrator checked the plan of every query the app runs and timed the frequent ones on a copy
the size of a year's work (3,000 sessions, 60,000 photos, 400,000 job rows). Opening a session is indexed and fast. The
background job table has no index and is never cleared, and three job workers ask it for their next job every 50 ms
while holding the shared connection: 8 ms an ask at a year's size, about half of every second during which no screen can
read. Finding a photo by its file reads the whole photos table. Decided ("let's fix it"): the missing indexes in one
migration and a suite check on every query's plan; finished and failed jobs cleared after two weeks, keeping those still
needed; a render retry reuses its row; `PRAGMA optimize` and `synchronous=NORMAL`; the jobs table's size logged. Added to
the E13 round as CR32, after CR31.

E16. **2026-12-09 — Owner: published sessions are not drawn on their own** (08D §18). The work Mac's log showed the
illustrator's start-up scan ordering eight drawings for four older sessions of types newly set up for drawings, three
of them published; each delivered drawing marked its session "changed after publishing" and the note said only "edited
in the app". Decided: the automatic trigger never starts a drawing for a published session (Draw, Redraw and Send back
still do); the changed note names drawings in their own line ("New dimension drawing", "Dimension drawing redrawn").
Added to the E13 round as CR33, after CR32.

E17. **2026-12-09 — Owner: lengths are decimal fields in centimetres; extensions are a list** (08D §19; amends 05A
MC-9, the 07A type map, 08D §5.1 and MC-DI1). The owner moved every measurement in the shop from Shopify's Dimension
type to plain decimal fields in centimetres (`measurements.*`, values moved by the owner) and keeps a table's
extensions as a list of decimals (`measurements.extensions`, one entry per extension; 1 294 products, up to six
entries). The app could neither draw a decimal field (the guide took Dimension fields only) nor edit a list of
decimals (it fell to `reference`). Decided: a decimal field in a Dimensions guide is a length in cm (number as typed,
`cm` beside it on the form); a guide dimension's field can be changed keeping its lines; `list.number_decimal` becomes
the editable core type `decimal_list` (form list, any-entry number tests, published as a JSON array, writer facts,
never filled by AI); a list dimension is drawn by a general **repeated parts** line (rule `parts`: set up once with
the part's name and a side, one segment per entry on one row, touching or apart, optional total; for extensions,
drawers, shelves, modules) on a view made from a new extended shot the owner will take; research converts a guide length found in other units to cm. Added to the E13 round as CR34,
after CR33.

E18. **2026-12-09 — Owner: the exported drawing's shape is a setting, square by default** (08D §20). The delivered
drawings took the drawing's own shape (about 4:3 for tables, 1:1 for chairs, 3:4 for cabinets), because the style call
answers at `size: auto` and the line layer adds an even border. Decided ("we should have the setting to choose an end
formating, defaults to 1:1"): Settings → Illustrator → Exported shape (1:1 default, 4:5, 2:3, 3:4, 4:3, 3:2, As drawn),
long edge 1600 px, the composed drawing fitted and centred with transparent space, never cropped; the card shows the
exported shape; a change recomposes the drawings of unpublished sessions without a call, and published sessions keep
theirs until recomposed for another reason. Added to the E13 round as CR35, after CR34.

E19. **2026-12-09 — Owner: lines across what they measure, extension lines that stop at the piece, sum lines**
(08D §21). Drawing a table with the new fields, the owner found the leg gap drawn under the piece with long extension
lines, a floor clearance whose extension line ran across a leg, and an extended-view total that summed only the
extensions; asked for general fixes. Decided: extension lines start just outside the outline; each line is Outside
or Across (gap lines Across by default, at the middle of the opening, existing gap lines switched, unpublished drawings
recomposed without a call); sum lines (two or more dimensions, e.g. Width + Extensions) replace the parts line's total
(existing totals become a sum line of the list alone). The view-setup assistant the owner proposed is shaped as its
own chapter. Added to the E13 round as CR36, after CR35.

E20. **2026-12-09 — Owner: the view assistant and the Settings kit (draft)** (new chapter 08E). The owner proposed
replacing the line editor's settings with an assistant: the owner draws lines on an example drawing, a setup agent
works out what each measures, asks when unsure and writes the view's setup, which a drawing agent follows on new
pieces. A live test (drawing by example, 24/24 lines found on four drawings, across item types) supported it. The owner
designed it in Claude Design as the first page of a Settings redesign (full-window pages, a shared kit, an app-wide
assistant); adaptations: shot pickers show the shot's photo, the canvas can show the selected shot. UI by Fable.
DRAFT with three owner cards.

E21. **2026-12-09 — Owner: 08E ratified.** Cards: the new Settings shell for every category now, pages not yet
redesigned shown inside it (1 = yes); the assistant only on pages that use it (2 = yes); "As published" numbers from
the most recent piece of the item type, the measurement's name when there is none (3 = a).

E22. **2026-12-10 — Owner (testing the Settings track on side tables): a line with nothing to draw never blocks a
drawing** (08D §22). A stool with no shelf stayed Needs points for its Shelf height line. Decided: a line whose
measurement has no value on the piece is not placed or drawn and does not ask for points (placed when the value comes:
rule lines without a call, spots/example lines with one call); a line of a measurement that is not required can be
left out of one piece's drawing with "Not on this piece", kept like hand points and undone with "Show it again".
Publishing unchanged. Ratified with the decision ("yes 1 is correct"; part 2 "yes, not-required only").

E23. **2026-12-10 — Owner (testing seating benches): a line can stand beside the part it measures** (08D §23). A
bench's Height line was set on the right, but the cabinet it is read on is on the left on some benches and on the
right on others. Decided: a line's side can be "Beside the part": on each piece the line goes on the side nearer to
its measured ends (for a whole-piece line, nearer to where the piece reaches furthest), decided with no call; the side
it was drawn on is the fallback; rows follow the side it lands on; the setup agent proposes it for a line on one part;
existing lines keep their side, a switch recomposes unpublished drawings without a call. Ratified with the decision
("yes lets doit").

E24. **2026-12-10 — Owner (testing coffee tables): where lines cross, the guide line is cut** (08D §24). Width's long
guide line crossed both Shelf height guide lines. After a sample: avoiding a crossing is the owner's setup of the view
(e.g. Width on top), the app never moves a line for it; a crossing that remains is drawn with a small gap in the guide
line ("just the spacing", no circle); the longer of two crossing guide lines is cut, dimension lines and numbers never;
Settings (example drawing, Try on) points out crossings with a suggestion, shooting never asks; unpublished drawings
recomposed once without a call. Ratified with the decision.

E25. **2026-12-11 — Owner (no time to approve each drawing): confirming the publish approves the drawings** (08D §25).
Approving by hand stays; when the owner confirms a session's Publish window, every drawing that is to check or needs
check is approved and sent in that publish. Asked: the step is the Publish window (not the writer's Accept), and
drawings the check flagged are approved too (amends HD2, M-DI2). The window says how many it will approve and how many
the check flagged, with Check one click away; drawings that need points or are not ready are left out as today.
Ratified with the decision. Same day, a defect found while answering the owner: a view's lines saved in Settings
reached existing drawings only after the app was restarted or the session changed (§6, GS.7); fixed as CR41.

E26. **2026-12-11 — Owner (placing an extending table's leaves by hand): Place points and the crossing note** (08D §26,
defects). The spots call found no extensions on one drawing; the owner placed Extension 1 and pressed Done: the handles
were drawn above the taps (the drawing letterboxed in its frame, the stored points right), the part read "not placed"
on reopening (a part was listed as placed only once every part was), and Done closed without saying Extension 2 was
still missing. Now: handles follow the drawing as shown, a stored part shows as placed, Done stays open on what is
missing and says so, and the Settings crossing note names lines by their names, not field keys. Fixed as CR43.

E27. **2026-12-11 — Owner: the Manager integration (draft)** (new chapter 09D). Manager (the owner's operations app)
published its side: item search by SKU or article number (transitional, until Central Domain), the photographer's
current activity (one state-setting call, heartbeats, several instances), completion after every successful
publication with an accurate-time mark, and a later correction (contract v2 and story in
`docs/integration-manager-application/`, never edited here). Shaped against the repo: time follows the active session,
Manager hits join the New session search, a durable outbox written in the publish's own transaction, Photography never
blocked by Manager. DRAFT with eight owner cards (photographer per Mac, the active-session rule, idle pauses, what
"published" means, items picked from Manager, H1's reach, design, a live check against a local Manager).

E28. **2026-12-11 — Owner: 09D cards 1–8 answered** ("1-7 yes recommendation is the correct approach"; "8 it is now
live, i can provide the api key"). Cards 1–7 as recommended (header photographer picker; time follows the active
session; idle pause; "published" from local facts; Manager picks become local items with the barcode; H1 covers the
shop only; the owner designs the header indicator and the search group). Manager is live: a read-only check with the
owner's key is next; new card 9 asks whether the check may write. 09D COLLABORATING until the design and card 9.

E29. **2026-12-11 — Owner: Manager's wake addendum, design and test items** (09D §4, §6.7, §14). The owner added
`SESSION_MANAGER_WAKE_AND_ACTIVITY_v1_20261211.md` (Manager's server sleeps outside its hours; an activity header on
every call; one shared wake flow; no timed calls; the outbox never wakes). Card 7 revised: no Claude Design, the
Settings layout and kit, minimal and modern, new parts made reusable in the kit. Card 9: the owner creates five test
items `PSMT-01…05` and a test worker for the live write check. The read-only live check passed
(`evidence/manager_api.md`). Shaper's resolutions: the launch reconciliation never wakes; the outbox waits for
Manager's hours when it is asleep. 09D READY_FOR_RATIFICATION.

E30. **2026-12-11 — Owner: live write checks against a local Manager** (09D §14). Not production: a local Manager
(Manager's own simulator machinery: isolated database, server, key, sweeper workers) seeded with the scenario items,
or the owner's staging as an optional last run. Manager's simulator ran on the dev Mac, 55/55.

E31. **2026-12-11 — Owner: 09D ratified** ("local it is. approved"). Surface: the outcome, M-MG1…M-MG7 (entered in
chapter 14), the scope ladder with its non-goals (no backfill), no open decisions, the shaper's resolutions (launch
never wakes; the outbox waits for Manager's hours), live writes against a local Manager (E30). Decision R47.
Mechanism inventory next.

E32. **2026-12-11 — 09D mechanism inventory** (inventory role, Opus; 09D §10A, §15 entry 6). Contracts MC-MG8…MC-MG16
deepen MC-MG1…MC-MG7: the tracked session follows the screen (archived and shop-only items included), idle signals,
published? from three stored facts (a new write-once shop-pictures fact), one activity sender (coalescing, causes,
retry identity, a 60 s takeover window, latches, quit), the completion row inside `complete_publish_item`'s
transaction with the worker frozen at confirmation, accepted task work and `photographyRef`, item reference and the
fold, wake joiners, headers and the key. Ledger M-MG8…M-MG12 added; M-MG1, M-MG2, M-MG3, M-MG5, M-MG7 reworded so a
test can decide them (intent unchanged). Probes on a local Manager (Manager's simulator machinery, isolated database,
dropped afterwards): a late takeover retry from a superseded instance takes the time back; a republish without a
reference marks a tracked step inaccurate. Resolutions R-MG1…R-MG8 for the owner's ratification; owner card I1 open
(what a republish may mark). No material semantic change: 09D stays RATIFIED.

E33. **2026-12-11 — Owner: 09D card I1 = (b), inventory resolutions ratified** ("about card I1: b"; "eight calls are
fine"). A publish never marks Manager time that was recorded; only a step it closes that was never worked on, for an
item this Mac never tracked, is marked. Carried out as R-MG9 (09D MC-MG13 §3): the sender reads the item status and
puts the mark on the completion itself, because Manager refuses a separate mark on a never-worked step
(`NO_RECORDED_TIME`). M-MG2 reworded. Decision R48. Planning next.

E34. **2026-12-11 — 09D planned; two fold-backs** (09D §4, MC-MG15 §2, §15 entry 8). Nine milestones MG1…MG9
(`master_plan_manager.md`, `phases_manager.txt`). The server address accepts http only to this Mac's own address, for
the local Manager; a `set` naming nothing never joins a wake. Neither changes what the owner ratified.

E35. **2026-12-11 — Owner: Manager search on the phone; categories are product types** (09D §5, §11, §15 entry 9).
"The phone should be capable of searching in manager results just like the pc": the phone's New session search gets
the "In Manager" group and the same pick. Manager's categories are the shop's product types ("the same system"): the
type is proposed by name, no mapping table. Added to the plan as MG6·U4 (backend) and MG8·U3 (phone screen).

E36. **2026-12-12 — Owner corrections after the Manager build** (09D §2, §5, §6.5, §15 entry 10, §16 card MG3-1).
"I want the same cards as shopify cards display, that search shouldn't show differences on the found items; upholstery
was a property left for item properties … not a first class identity": the "In Manager" hits use the shop result's
card, no upholstery or swatch. Card MG3-1 "yes b": after a crash the Mac takes back its own leftover activity at
launch, never another Mac's. Recorded as corrections MGC1–MGC2 (`docs/implementation/corrections_manager.md`), not
started until the owner returns with more.

E37. **2026-12-12 — Owner: one avatar instead of the Manager header parts** (09D §6.4, §15 entry 11). "The header is
super cluttered … the user only needs to understand which user is it asking as (user pill round avatar with initial,
placed on the right side after the three dot menu; if user taps there it displays more info regarding that
implementation) … same goes in here, we should place that user avatar in the right most corner": the "Who's
shooting?" text and the time indicator pill leave both headers; a round initial avatar sits right-most and opens a
panel with who is shooting, the tracking state and Manager settings. With MGC1–MGC3 this starts the Manager
corrections track (MGC1–MGC4).
Owner, same day: "yes small dot on the avatar" — a small dot on the avatar only when something is wrong (tracking
refused or offline, completions held), 09D §6.4.

E38. **2026-12-14 — Owner: new SKUs are made as Manager makes them** (05B MC-22 amended; 09D §5, §15 entry 13).
"On phone it doesn't let me do that, only through pc … it asks me to create an sku as im selecting it from the manager
application … we should generate that sku just like the manager application generates them … if i have to change it
then i can do that by going to the session in details": the proposal becomes Manager's house SKU
`<prefix><N>-<DDMMYY>` (prefix from the item type, number of the day), checked free in the shop and in Manager. Owner's
answers the same day: every new item, Mac and phone; a type without a house prefix asks for the SKU; the prefix table is
a fixed copy of Manager's. The phone's New item sheet gets an editable SKU box, so Manager hits can always be started.
Correction MGC5 (`docs/implementation/corrections_manager.md`).

E39. **2026-12-16 — Owner after a work day: no local drawing, a status everyone sees, taps that answer** (08D §27;
amends §6 step 2, M-DI2, M-DI6). "When I run out of usage on the external model it just doesn't fall back to a lower
quality"; taps on draw, redraw, send back "don't show process or response … if this is queue related it should react
the same way as the researcher does with the pills"; after re-ordering photos the illustration "doesn't run or seems to
struggle". The log showed 12 code drawings during an OpenAI credit gap, 25 silently refused taps, waits behind research
shown as "Drawing…", Redraw drawing the old photo, and lines measured during a placing run left for the owner. Local
drawing off by default (setting), code drawings count as not drawn, refused taps answer, waiting vs drawing with place
in line from the shared state, an illustrator pill and ready notice, a view follows its current photo (a new photo is
queued), a follow-up placing run for values that arrived during one, a log line per drawing. Corrections UC1–UC7
(`docs/implementation/corrections_2026-12-16.md`).

E40. **2026-12-16 — Owner: more independent drawings, centred, and framing for drawings** (08D §28; amends §20.2).
"90% of the times it asks me to place the points manually" for seat depth, also chair width and table extensions;
sometimes "the wrong sizing and places the item in the incorrect placement"; "we need a way of framing the illustration
also (like we have on pictures)". Owner: the illustrator may use the measured values to place or check points (yes).
Parts matched by the side's first word and told how many; one span split by measured lengths; measured values check and
complete model points; clearer shipped specs; drawing cropped to its silhouette; failed cutout stops the run; backstop
checks position and fill; Frame with the picture framing tool. Corrections UC8–UC11.

E41. **2026-12-16 — Owner: trusted fields, and one place to confirm all AI content** (08A §7B, 08B MC-A10 amended, 08C
§7A.5, 08D §29). "Have the capability on settings to mark a field the researcher fills as not needing to wait for
approval … it should still show it was AI generated"; the same for the publisher; drawings shown for approval in the
form's approval section. The owner pointed out that most values he approves are low confidence; the feedback rows
confirm it (92 % of low suggestions accepted unchanged), so trust works at any confidence and Settings shows each
field's record; conflicts always stay listed; trusted values are published at any confidence; a trusted title is
accepted at the publish confirmation. Corrections UC12–UC14.

E42. **2026-12-16 — Owner: the publisher writes plainly, asks less, and reads my notes** (08C §7A). "It writes complex
words and wired ways of describing items"; "asking sometimes unnecessary questions"; "a notes container in the details
for publisher". The stored lengths were the pre-A29 defaults, so 60 of 96 runs padded to a minimum with construction
detail. Lengths from one source (stale stored lengths upgraded), plain buyer language with banned words and the owner's
shop texts as examples, defaults from his answers (the set-quantity question kept: "that question was actually
useful"), never-ask rules enforced in the safeguard filter, an app-local "Notes for the publisher" field, trusted texts.
Corrections UC15–UC17.

E43. **2026-12-16 — Owner: straight to Dimensions, the item's own drawing, a tape that connects by itself** (10I
§Corrections after a work day 11–16; amends MC-MT5, MC-MT6, MC-MT12, MC-MT13, supersedes part of D46 point 1). "Once
filled I don't have to tap done every time"; the item's illustration should replace the primary one (it was never shown:
D46); "when I enter to take dimensions I want to just grab the tape and start taking measurements". The log showed
most disconnects were the Mac sleeping, a 10 s-per-minute scan when away, and no connect on opening the page. Properties
only when a set field is empty, the item's drawing per view with a live refresh, an attending tape adapter (connect on
open, continuous scan, timeouts, system-held tape, power re-read), the Mac kept awake while measuring (owner accepts the
battery cost). Corrections UC18–UC20.

E44. **2026-12-17 — Owner after the second work day: a person in the shot, shots already in place, choosing the shot**
(08D §30). "Many items … end up with drawings failed, I try tapping draw but still says drawing fails" ("could not find
the piece in the photo", often the second view); "it says waiting for shot x but I already took it and placed it on the
container"; "the possibility of telling the illustrator use this shot instead". The log and DB showed 26 of 62 cut-outs
failing (0–1 a day before): the owner stands at the side of the frame and Vision takes him as the only object; on the
framed area alone it finds the piece in 8 of 8 photos. Views added by a set edit or a template made after the shots stayed
waiting because the trigger decides per photo. A second look on the framed area; per-view cards that never stay waiting;
"Preparing shot N…"; template edits note sessions; Use another shot with Back to shot N. Corrections UC21–UC24
(`docs/implementation/corrections_2026-12-17.md`).

E45. **2026-12-17 — Defects: trust switches that do not stay, an export that fails** (08A §7B.7, §10A). "For the
researcher I placed the fields … it shouldn't ask for approval but it doesn't seem to be saving … when I go back to
settings … the fields still show as ask"; "I was not able to export the researcher". Settings › Research saved without
updating the window's kept settings, so the next change sent an old copy; the export stopped on the Views assistant's
setup runs (no item). Corrections UC25–UC26.

E46. **2026-12-17 — Owner: a right drawing that "differs from the photo", and a line I cannot place** (08D §31). An
X-legged table: all six drawings flagged by the fill comparison (the AI canvas's shape and margins differ from the photo
crop; thin legs); the floor clearance line was not found and the needs-check card offered no Place points. Place points
whenever a line is unplaced; fill compared inside the aligned silhouette boxes. Corrections UC27–UC28.

E47. **2026-12-17 — Owner: the publisher's texts are too simple; write the instruction again** (08C §7B). Today's
titles and descriptions had no country, years or wood (those research values were unchecked at low confidence, so not
facts, because the trust switches did not stay: E45) and no colour or selling sentence (the instruction's "no praise",
"do not describe shapes", "never a sales line" contradicted the owner's own example texts). Trusted research values are
facts; a hint when new facts arrive; the shipped instruction rewritten from scratch around the owner's texts (provenance
first, wood, colours and character, restoration by our team, one use sentence; warm, never hype), English and Swedish;
unedited instructions upgraded, edited ones offered the new one. Corrections UC29–UC30.

D41. **2026-12-12 — Any input the photographer makes is Manager activity, through one central signal** (09D MC-MG9
§1 (d), §15 entry 12; 10I §Time in Manager). Owner, after the Manager track (PR #41) merged into the tape branch:
"the whole form (property and measurement) counts as start recording time for the task in manager … any form of input
the user fills counts towards activity, a general and central reusable action". A tape press arrives over Bluetooth,
not as a window event, so the idle timer could pause Manager's time while the photographer measures. Now every
photographer edit (any form, Mac or phone, undo/redo) and every live tape press is an activity signal, all through
one backend entry that features call instead of their own rules. Built as the tape track's milestone MT1A before the
screens.

D42. **2026-12-12 — MT5 projection settles the reconnect wording** (10I MC-MT5). The pre-implementation projection of
the REEKON adapter milestone found MC-MT5's "retried after 1, 2, 4, 8, 16 s (5 attempts)" self-contradictory; the
ledger row M-MT4 ("at most 5 connect attempts") decides: 5 attempts in all, retries after 1, 2, 4, 8 s. Also written
into MC-MT5: no attempt starts after the fast phase's 60 s; how a phase that saw the tape, or only a keyboard-mode
advertiser, ends; when slow scans start; and that a first-time Bluetooth deny shows as `bluetooth_denied` only after a
restart (btleplug maps macOS's "unauthorized" to an unknown state). Orchestrator, under the owner's delegation.

D43. **2026-12-12 — Hardware check: round up what the display shows, not the micrometres** (10I §Writing the values,
MC-MT3, MC-MT10, M-MT3). The owner's T1M (firmware V1.4.11) sent 21 presses at 70, 65 … 5 and 6 … 0 cm; the tape
sends micrometres beyond its display (600 062 µm while it reads 600 mm), and `ceil(length_um / 10 000)` wrote 9 of
the 21 one centimetre too long (61 for 60). Now the length is rounded to the display's whole millimetre (half up),
then up to whole centimetres: all 21 match; 1 203.5 mm → 121 and 1 200.0 mm → 120 as before. Owner rule MT2
("10.25 cm rounds to 11 cm") unchanged. Fixed in `cm_from_um` with the 21 values as its test.

D44. **2026-12-12 — Owner: round to the nearest centimetre** (10I §Writing the values, MC-MT3, M-MT3; supersedes card
MT2's "always up"). After seeing the hardware check's readings the owner said: "from 0 to 4 it rounds down and from 5
up it rounds up". A reading is rounded to the display's whole millimetre (D43), then to the nearest whole centimetre:
604 mm → 60, 605 mm → 61; `cm = ((length_um + 500) / 1 000 + 5) / 10`. Typed values stay as typed.

D45. **2026-12-12 — Hardware check with the owner's T1M: no memory request; firmware V1.4.11 accepted** (10I §Device
behaviour, MC-MT5, MC-MT13; supersedes inventory decision 13 of D40). The owner's tape runs firmware V1.4.11 and REEKON's
app would not update it. With the minimum lowered for the check it behaved as the SDK Rev 1.5 describes for V1.5.0:
protocol 3, MTU 498, 21 + 5 live presses with no loss or repeat, a press after 7 min asleep arrived, power-off →
"Reconnecting…" → "Tape away" after 60 s → found on the next minute's scan → "Connected". With the memory request the
tape resent its whole memory (~270 readings, ~7 s of "Loading tape memory…") on every connection; without it the 5 live
presses arrived at once (probe P3). Owner: the memory is "something I will not use at all". Now: no Request Unsynced
write (the 2 s window still opens after subscribing), and the firmware minimum is V1.4.11.

D46. **2026-12-12 — Corrections after the hardware check: the view's example drawing is the measuring drawing; fast
drawing and the design's zoom; counts without a count field; no sync window; the phone's typed values and instant taps**
(10I §Corrections after the hardware check; 08D §8 superseded for measuring). The owner used the build with the real
tape: drawings loaded in ~3 s per step (re-rendered per line), the zoom was barely visible, "6 of 7 measured" without a
visible missing step and a "How many extensions?" that never stayed answered (a list without a count field forgot the
answer on leaving the step), the phone's typed values were never sent (no Return key on its keypad), taps on the phone
waited for the Mac, and a quick first press after connecting hit the 2 s window. Owner on the drawing: use the view's
drawing made on Settings › Views, "the simple fact of making one on the view already makes it the preview one"; Keep as
guide is no longer needed. Owner on zoom: automatic, as designed ("yes we can try that"). Built as MTC1–MTC3. Added the same day: **Start over** on the Dimensions page (10I §Corrections 8; owner: start fresh after a mess), in MTC2 (backend + Mac) and MTC3 (phone). 2026-12-13: the run's drawings follow the template rule the properties select (`rule_id` in the snapshot; 10I §Corrections 9) and the development "Press tape" button is removed (§Corrections 10), both owner.

N1. **2026-12-19 — Native development and studio retouch, first draft (shaper).** Source:
- the owner's brief "Native Image Processing and Intelligent Retouching";
- the assessment `improved-session-manager/native_image_engine_assessment.md`, with four rounds of owner answers;
- the evidence `evidence/native_develop_r0_r1.md`.

New chapters:
- **10K Native development**: DRAFT. Decisions ND1–ND8, shaper resolutions NS1–NS8, contracts MC-ND1…ND7,
  ledger M-ND1…ND7, cards K1–K7.
- **10L Studio retouch**: a stub until the white studio's first day.

Owner decisions recorded:
- independence from Capture One for development;
- the A7R V's own colour baseline (the ZV-E10 profile carried by the `BEYO 2026` Style is not reproduced);
- professional controls with a furniture focus;
- ISO 100 main shots;
- a four-point perspective tool;
- the white studio;
- clean plates accepted.

Nothing ratified; 13, 14 and 15 untouched until ratification.

N2. **2026-12-19 — Owner answers 10K's cards.** "Yes about your planned approach": all seven recommendations
accepted.
- K1: native development; the H3 rewrite applies on ratification.
- K2: perspective in Compose.
- K3: switching affects new sessions only.
- K4: the owner flips the switch.
- K5: the hand wins.
- K6: dust spots are removed on every photo.
- K7: looks per template shot.

Recorded in 10K as ND9–ND15; status COLLABORATING. Still owed: the owner's UI design and the work Mac timing.

N3. **2026-12-19 — Design scope and 10L timing (owner).**
- The framing editor was designed for adjustments. 10K's design work is how the adjustment inputs are displayed,
  used, separated and reached in the editor's existing Tools panel, stage and toolbar, not four new screens.
- The work Mac speed test is ready: `tools/spikes/native_develop/time_work_mac.sh`.
- 10L's tools are built without waiting for the white studio. Its first day tunes and measures them.

N4. **2026-12-19 — 10L Studio retouch shaped (shaper).** DRAFT, from the assessment §11–§13, §15 and §17 and the
owner's answers.
- Plate-based and deterministic: no generative model; the gap is closed by moving the piece, never by stretching
  it; a zone audit; background flat-field; scene extension from a wide plate.
- Decisions SR1–SR7, resolutions SRS1–SRS8, contracts MC-SR1…SR6, ledger M-SR1…SR7, cards L1–L6 open.
- 10K's pipeline order is adjusted: masks are computed in the source frame before the perspective.

N5. **2026-12-19 — Owner answers on 10L.**
- Rollers are found by interchangeable finders (colour of any choice, shape, location, AI later); not all furniture
  is on rollers.
- L1 yes. L2 publishable. L3: several removal methods (plate, surrounding floor, AI later). L4: every arriving
  photo. L6: set extension replaces the lights and walls outside the white set.
- The chapter's word "retouch" became "clean-up" (the owner read it as light and colour); the file was renamed
  `10L_studio_cleanup.md`.
- L5 re-asked with "evening" explained; new card L7 (set extension automatic). Status COLLABORATING.

N6. **2026-12-19 — 10L's last cards.**
- L5: evening the background is a remembered switch of the studio set, off until turned on, with a per-photo
  override; the owner wants to experiment.
- L7: set extension is automatic.
- 10L has no decision open. Both 10K and 10L now wait only for the owner's design; 10K also waits for the work Mac
  timing.

N7. **2026-12-19 — Work Mac timing (M1 Pro).**
- Preview 0.6 s, one slider change 12 ms, full-size output 0.9 s, peak memory 1.4 GB; engine start-up ~5 s once.
- All inside 10K's targets; the engine warms at launch.
- Recorded in `evidence/native_develop_r0_r1.md`. 10K and 10L now wait only for the owner's design.

N8. **2026-12-19 — Shaper's MVP design for 10K and 10L (owner's request).** The owner's brief: organised, intuitive,
simple, minimal. Adjustments are set once and rarely changed per photo; rotation, re-framing and Split are the daily
work.
- Composition is first and unchanged (plus a Perspective row).
- A Look section is folded by default, with Adjust this photo behind a disclosure.
- Show clean-up in the toolbar; a source tag on Original / Adjusted.
- Settings gains a Looks page and a Studio set page; the shooting view gains plate states.
- Canvas: https://claude.ai/artifact/6ypUXJR68a5g9ws882NRoF. It awaits the owner's review.

N9. **2026-12-19 — Design accepted as a start; 10K and 10L READY_FOR_RATIFICATION.** Owner: "that is a good start;
as I use it I will probably change it." The ratification surface (outcome, ledgers M-ND1…7 and M-SR1…7, scope,
non-goals, readings SR10–SR13) was presented to the owner.

N10. **2026-12-19 — Owner: 10K and 10L RATIFIED.** The owner answered the ratification surface (outcome, ledgers M-ND1…7 and M-SR1…7 verbatim, scope, non-goals, the four readings SR10–SR13, no decision open) with "approved".
- 01 H3 rewritten (R49); pointer notes in 07B, 10, 10A, 10C, 10D, 10F and 10G; 13 gains "Added after the MVP".
- Ledgers M-ND1…7 and M-SR1…7 entered chapter 14; R49 and R50 entered chapter 15.
- Next: the mechanism inventory of 10K and 10L, then the planner.

N11. **2026-12-19 — Mechanism inventory of 10K and 10L (inventory, Claude Opus 5.5).** Gate: 10K, 10L and the map read
RATIFIED (N10).
- New chapter `10M_native_contracts.md`: MC-ND8…MC-ND17 and MC-SR7…MC-SR13, deepening MC-ND1…ND7 and MC-SR1…SR6;
  where they differ on a mechanism, 10M wins. Ledger rows M-ND8…M-ND17 and M-SR8…M-SR14 in chapter 14. 05A MC-2 gains
  a pointer: a plate RAW creates no `photos` row.
- Probes on real A7R V files (evidence §Inventory probes, IP1…IP11): the same recipe renders byte-identically twice and
  in two processes; decoder 7 vs 8 differ by up to 155 levels (the decoder is pinned explicitly); lens correction keeps
  9504 × 6336; the Vision mask is repeatable but size-dependent (one 2560 px analysis rendition); a banded render
  differs from a whole one by up to 2 levels (one render geometry per purpose); the linear-light hook runs after lens
  correction; lens correction moves edge content by ~60–80 px, differing by ~10–20 px between 26 and 70 mm.
- Resolutions for the owner's ratification, R-N1…R-N15 (10M §0). The ones with product effect: hand-adjusted photos
  stop following their look (R-N1); a photo is pinned at publish confirmation, not by export (R-N2); generations and
  retouch per photo row, so a copy in another session is never dirtied (R-N3); every person's action on a published
  photo, Re-develop included, is a retouch (R-N4); after a macOS update nothing re-renders by itself and Health says so
  (R-N5); clean-up pixels re-made at each render from cached decisions (R-N6); unreviewed photos are cleaned in outputs
  because they are published as main photos (R-N7); a plate is never a photo or a shot (R-N8).
- Owner card **D1** open: dust spots marked once, or per zoom setting (only MC-ND16 §B waits).
- No material semantic change: 10K and 10L stay RATIFIED. Next: the owner's answer to D1 and ratification of R-N1…R-N15,
  then the planner.

N12. **2026-12-19 — Owner: no dust removal; set marks anticipated.**
- "I won't use the dust removal; it is my responsibility to keep it clean." 10K ND14 (K6) withdrawn, card D1 closed
  (R51), 10M MC-ND16 §B withdrawn, dust removed from the baseline, the adjustment sections and the design.
- On the white set having nothing to align on: the owner may put guide lines at the sides, or lines in a colour, for
  aligning and straightening; they are removed with the same capability as rollers. Later, but anticipated now:
  10L SR16; 10M MC-SR8 §6 (an extra feature source for registration) and MC-SR9 §7 (a removable kind's `role`).
- R-N1…R-N15 still await the owner's approval.

N13. **2026-12-19 — Owner ratifies the native contracts.** Presented in plain language (the 15 resolutions R-N1…R-N15 of
10M §0), the owner: "yes i approve them". 10M RATIFIED (R52). No card open. Next: the planner.

N14. **2026-12-20 — Owner: one wide plate per set; no clean plate per shot.** Asked whether the first build should drop
the clean plate per template shot, the owner answered "yes".
- One wide plate per set (a zoomed-out photo of the empty set), for the set's outline and for set extension past a
  photo's edge. It is re-taken from a session's three-dot menu (Retake wide plate: the next exposure becomes the active
  set's wide plate) and from Settings › Studio set.
- Rollers are removed from the surrounding floor on every shot, tripod or hand-held, close-ups included. No Take clean
  plate per shot, no plate state per shot, no "camera moved, take a new plate" prompt.
- Planning card OD-1 (a "hand-held" switch per shot) closed: no switch; `CleanupPreset` unchanged.
- The per-shot plate method is anticipated, not built (like set marks): `plates.kind` keeps `shot` reserved, `plate`
  stays a reserved method id, the method port keeps its optional plate. Trigger: a textured floor that the surround
  method cannot fill. The shadow ratio uses the fitted floor model; the plate difference finder waits with per-shot
  plates; the reference white is measured from the wide plate or set by the person.
- 10L: SR3 and SR9 withdrawn, SR11 and SRS8 amended, SR17 added (R53). 10M: MC-SR7…MC-SR12 per-shot clauses struck
  through and marked anticipated. 14: M-SR9 wording. Plans SC1–SC11, the master plan and the status file re-scoped;
  SC10 keeps its id and becomes the wide plate on the phone. Status stays RATIFIED.

N15. **2026-12-20 — Owner: the colour editor turns hues; Subject and Background get the colour tools.** Asked by NE7's
projection (two cards), the owner chose: (1) each colour-editor range can turn its colour's hue, as Capture One's
editor does (`{hue, shift −180…180, saturation, lightness}`); (2) Subject and Background layers also hold colour
balance and the colour editor. 10M MC-ND8 §2 and 10K §The adjustment set amended; R54. Status stays RATIFIED.

N16. **2026-12-20 — Owner: rollers are removed in any scene.** Asked what to do on close-ups where the piece detection
picked a hand and a tape measure, the owner answered that roller removal is targeted by the rollers' own settings, so
it should work with hand-held shots and other objects in the scene; keeping roller-coloured things out of shot is the
photographer's job ("like a green screen"). Skipping and marking Check clean-up is viable where the piece detection
cannot be trusted. Recorded: 10L SR18, 10M MC-SR9 §8 (untrusted mask: removal still runs; no shift, contact shadow or
Subject/Background; Check clean-up), R55. SC3/SC4/SC6 plans pick it up at their projection. Status stays RATIFIED.

N17. **2026-12-21 — Owner: evening reaches under the feet.** Asked by SC5's projection (card 1), the owner chose that
when Even background is on, the floor rebuilt where rollers were removed and the strip the piece was lowered from are
evened too, so no faint smudges show at the feet; only the thin 0.5 % ring around the piece stays untouched as
protection. 10M MC-SR10 §3 amended. Status stays RATIFIED.

N18. **2026-12-21 — Owner: native from the start; Capture One retired at once.** "I see no value on keeping Capture
One active." The owner shoots test sessions on the new build and starts real sessions only when the output is what
they want, so there is no production overlap. Native development is the default from the first build; NE20 (Capture
One out of the default path, an app-owned capture folder) runs right after SC12 instead of waiting for two production
weeks; M-ND3's A/B against Capture One no longer gates. 10K ND12 and §Migration exit amended. Status stays RATIFIED.

N18a. **2026-12-22 — Text fold of N18 (no new decision).** `10M` MC-ND14 §1 gains the pointer "switched by N18: missing →
`native`", which N18 had already decided but the contract text had not caught up with (NE20 projection r0 L16).

E48. **2026-12-24 — Shop request via the owner: drawings uneven side by side** (08D §32). Each view was composed on its
own, so the longer side of every piece filled about 1210 px whatever its size, and fonts and strokes followed the
drawing's size. Example: a sideboard's 71 cm side drawn about 1.5× larger than its 71 cm front. Owner: keep the style;
views keep free-text names (no view type); "simple and reliable, no needs checking, 100 % correct every time".
- One 1600 × 1600 PNG sheet per view. A view's size in cm comes from its full-width and full-height lines.
- One `px_per_cm` per product: `min(1020 / widest, 1060 / tallest)`. The extended table gets its own group.
- Each drawing is fitted exactly to its numbers. Feet on y = 1360, centre x = 800; a view seen from above is centred.
- Fixed numbers (68 px) and lines (4 px). The 100 px safe area is kept by lowering the group's scale. Numbers are
  placed by rule and never overlap.
- Detail views are not sent to the shop. The Exported shape setting is removed. Old drawings are recomposed with no
  model call; published ones by one action.
- Proposed ledger M-DI8…M-DI12. **RATIFIED 2026-12-24** (owner: "push both, then start the inventory").

E49. **2026-12-24 — Owner: dimensions are taken when the session is created** (10I §Dimensions when the session is
created, rules 17–22; 10G note; 04 S-B pointer). Dimension-based template sets and the drawing sheet both need values
before the first shot.
- New session continues into Properties → Dimensions → Open session. Dimension fields leave the Properties page.
- Dimensions used by set conditions are measured first. The set is chosen again live after each value, replacing the
  snapshot at arming (MC-MT7).
- Set and view-size dimensions are required before Open session. Closing the popup still opens the session, marked
  "Dimensions to take".
- **RATIFIED 2026-12-24** (owner: "push both, then start the inventory").

E50. **2026-12-24 — Mechanism inventory of E48 and E49** (pipeline-inventory, round 1; no code changed).
- 08D §32A: MC-DI6…MC-DI13. 10I: MC-MT15…MC-MT20. Dated notes on MC-DI1…DI5 and MC-MT6…MT9, MT11, MT12.
- Chapter 14: M-DI8…M-DI12 made exact; new M-DI13…M-DI15 and M-MT10…M-MT12.
- Main gaps closed: a drawing now depends on its product's other views, so recomposition is decided for the whole
  product; steps are addressed by field, because the list can change while measuring; files keep their own format, because
  old WebP and new PNG live side by side.
- Contradictions resolved by contract: R-1…R-11 and R-17 (08D §32A), R-12…R-16 (10I). **They await the owner's ratification.**

E51. **2026-12-24 — Owner: size each view from two fields, not from its lines** (08D §32B). The work PC's guides (22
views, 11 types) put each overall size on one view only: side views don't repeat the height, and top views show seat
sizes. Most overall lines were set up by example. Under MC-DI6, 4 of 22 views could be drawn. The owner's picture is
kept: a 1020 × 1060 container that the largest view fills, width or height first, lines outside, and the other views
sharing its scale.
- Each view gets "Drawn at: horizontal × vertical", one field or a sum per side (Width + Extensions for the extended
  table). It is suggested by the app, confirmed once in Settings › Views, and never drawn.
- R-1 ("Spans the whole piece") is withdrawn. Groups, "seen from above" and the required fields read Drawn at.
- **RATIFIED 2026-12-24** (owner: "yes, write it that way and start the planner"). R-2…R-17 ratified the same day
  (owner: "yes ratified").
