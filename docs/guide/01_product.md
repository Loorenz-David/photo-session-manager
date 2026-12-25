# 01 — The product: idea, intention, vocabulary, decisions

Authority: the intention book (`docs/intention/intention.md` maps the chapters). This file is the
short form with chapter pointers; when in doubt the chapter wins.

## Who uses it, and for what
- One photographer (the owner) photographs second-hand items (furniture, lamps, …) and lists them on
  a Shopify store. Book `02_product_direction.md`, `03_grounding.md`.
- Two Macs: the **dev Mac** (studio, where the pipeline runs) and the **work Mac** (where real
  sessions happen; receives an ad-hoc-signed `.app` as a zip). Book `03`.
- Outcome (book `01`): "position the piece, press the shutter, sort" → a completed session: adjusted
  photos in order, split into main and condition images, item information filled, exported locally
  or published to the connected platform.
- Three integration families, one adapter each in the MVP: **camera** (Sony, directly through the
  sidecar, or through Capture One's tether), **editing** (Capture One Pro 16.8.6), **commerce**
  (Shopify). The core workflow must work with no commerce integration configured (H6).

## The end-to-end workflow (book `04`; details in the chapters named)
| Step | What happens | Chapter |
|---|---|---|
| Create item/session | New session → search the shop and the Mac's items by SKU, title or **barcode** (CR17: the box reads "Title, SKU or barcode"; a hit found by its barcode ends its line with "· barcode <barcode>") or create a local item (house SKU `<prefix><N>-<DDMMYY>` proposed from its type, else the configured `sku_prefix` proposal, else none); **a picked shop product brings all its shop values before anything is asked** (CR17 SH1, 10I MC-MT15: the set for, e.g., a table's extension quantity is chosen from the shop's value; a failed read never holds the session); **then the session opens and goes on into measuring** (DS13, 10I rules 17–21): the measuring popup opens over the session on **Properties** (item type, the set fields, the count fields) or on **Dimensions** (the set's dimensions first), skipping a page whose fields are all filled; an item with nothing to ask opens straight into the session. The popup's last button reads **Open session** (it reads **Done** when measuring was opened from the tape button); it stays grey with "Still needed: <names>" while a dimension the sets or the drawings need is missing (those are marked **Required**). × always leaves the popup with the session open; the session's photo panel header then shows **Dimensions to take** (its tooltip names what is missing), which reopens the popup on Dimensions and disappears by itself once the values are there. The New session window itself no longer asks any property. **The phone does the same with the same words** (DS14): an item picked or created in its New session search opens the session and goes on into its measuring page, Properties or Dimensions (its "Start shooting" step is gone); ‹ on either page opens the session's camera view, and the item drawer's measuring row reads **Dimensions to take** (with a dot) while required dimensions are missing, opening the page on Dimensions. A session belongs to one item; `Unassigned` is the built-in session with no item | `04` S-B/S-D, `05`, `05B` (MC-22 SKU) |
| Shoot | **Direct camera**: the sidecar connects over USB-C or Wi-Fi; files arrive over the app's own FTP receiver (Wi-Fi) or Save-to-PC (cable); the capture ledger files them into the active item's folder under the app's **capture folder** (Settings › Storage › Capture folder, `capture.root`, default `~/Pictures/Session Manager/Capture`; NE20, `10M` MC-ND14 §6) while Capture One is not needed, else under the Capture One session's `Capture/` root as before. **Or** Capture One's tether: Capture One writes the RAW; its capture-done hook tells the app. For a Capture One session while Capture One is needed, Capture One is made to show the active folder (R46 "always jump") | `10E` MC-31…MC-34, `10A`, `10C` |
| Arrival | One photo row per (session, RAW); since P66 the photo **arrives approved** (Main, end of list, arrival order); original preview from the camera's embedded JPEG within ~1 s; Capture One renders the adjusted preview (`PSM Preview` recipe); the configured Style is applied once per RAW; the colour tag mirrors the classification (green main, blue condition, red deleted) | `06` §Arrival, `10A` MC-15…MC-20, changelog 46 |
| Shooting template (optional) | Per item type, a **shooting template** (Settings → Shooting templates): containers in final order, the order they are shot in, per container an example image, framing presets (split, shape, zoom; the editor previews the crop and the result; a zoomed crop can be dragged on the card to where the shot is framed, and the photo and the phone get the same crop, CR7; CR17: once pressed (or reached with Tab) the zoomed crop also moves with the arrow keys like re-framing in a session, one screen pixel, Shift ten, inside the photo, saved 0.3 s after the last press) and an optional name and description (shown in the session and the Template window). Containers are dragged into final order and, in the Shooting order view, into shooting order. In a session of that type arriving photos fill the containers **by shot order** (shutter time, the camera's file counter, held places for reported shutters), take the container's presets, and become Condition after the last container. The session shows each empty container with its example and its shot number, outlines the one the next shot goes to, and the Template window (two containers per row, like a web shop) can list them in shooting order. Anything the person changes wins: the photo is "placed by hand", a quiet warning counts photos that differ, **Back to template** restores them (one undo step). A photo without a container dropped on a filled one is a **retake** (the old one is denied); Deny leaves its container empty and the **next shot refills it** (several empty containers fill in shooting order); **Shift the rest back** moves the later photos back instead (one undo step). **Property rules (CR8, book 10G §11):** a template can carry rules on the item's own properties (e.g. "Extensions is 2", "Quantity 7–12") that change a shot's framing, leave shots out or add shots, stored as differences only (a shot the rule does not change follows the type's template). The narrowest matching rule applies (most conditions; a tie goes to the rule higher in the list); no match, an empty property or a field no longer in the type's form gives the type's template. The rule is chosen again at every read and placement, so a property changed mid-session makes the next shots follow the new rule while placed photos keep their shot and framing; the Template window says "Set in use: <name>" ("Set in use: Original" otherwise) and the phone's Item drawer has the row **Set** with the set's name or "Original" (CR10). Rules are edited under the type's cards (CR9): a **Rules** list (+ Rule; each rule named from its conditions until renamed and read back as one sentence, "Table where Extensions is 2"; drag to order; delete after a confirmation); the selected rule shows its conditions as three pickers in a row (property → condition → value: options to tick, typed texts, yes/no, numbers with the unit, "between" with From/To); every change is saved at once. With a rule selected the cards are the rule's shots: a changed card says **Changed**, an added one **Added** (a full card), a type shot's × leaves it out (**Left out**, with **Bring back**). **Sets (CR10, book 10G §12):** on screen a rule is a **set** and the type's own shots are the **Original**, always first, with no conditions and never deleted. A **set bar** above the cards shows the open set (its name, its sentence, "<n> shots changed"; the Original: "Used when no set matches"), **Previous set** / **Next set** (stopping at the ends), **Choose set** (a list: the Original, then the sets in priority order, each with its sentence and count; press one to jump; drag to change the priority) and **+ Set**; the open set's name, conditions and **Delete set** (after a confirmation) are edited in the bar. In a set the cards are framed and a line says "Editing set Sets: changes apply only to Armchairs where Quantity is 1–5 · **Original**" (the button goes back; a set whose conditions are not complete says "not used until its conditions are complete"). × says what it does: **Delete shot** on the Original and on a set's added shot (with a confirmation), **Leave out in this set** on a type shot in a set (no confirmation). **Order per set (CR10):** in a set every card but a left-out one can be dragged in the Final order and in the Shooting order; once the Original's shots are reordered in a set, that order is the set's **own** ("Own order", with **Use the Original's order** to go back), each order on its own; until then the set follows the Original (its added shots where they were placed). A shot added to the Original later goes last in a set's own order; a removed one leaves it. Placement, Next, the Main/publish order and the phone follow the order of the set in use; a change of set mid-session keeps every placed photo in its shot. The set fields are asked on the measuring popup's Properties page when a session is created (DS13). **All fields (CR11, book 10G §12 rule 5):** a set's conditions may test every field of the type's form, built-in ones too (Title, Description, Tags, the search texts, Restoration done) and every shop field except photo lists; every field offers **is any of** (numbers, measurements and weights keep is / at least / at most / between first); the value shows the field's own values as ticks (a choice's options; **Yes** / **No** for a yes/no field) and, except for yes/no, a box to type a value that becomes a removable chip (a made-up option matches only items that really hold it). A comma is a decimal sign ("1,5" is saved as 1.5); a typed value that is not a number says "Not a number". Choices, texts, dates, colours and links compare by the name rule (case, spaces and punctuation folded); money compares the amount. If the shop's fields cannot be read the conditions say **Fields could not be read** and "+ condition" is off. **Compare (CR11, book 10G §12 rule 6):** every shown card (not a left-out one) has **Compare**: choose another item type that has a template, then the Original or one of its sets, then one of its shots (thumbnails); that shot shows beside the card's own, the same size, each with its own crop and presets, captioned "Dining chair · Original · Corner", until × removes it. The two crop previews (the results) sit together in one row under the two pictures, side by side, touching, at the same height, and the two columns are the same width (CR12). It is remembered per card per set (it shows only while that set is open), survives a restart, follows later edits of the compared shot, changes neither template, is never shown in sessions or on the phone, and goes quietly when the compared template, set or shot (or the card itself) is deleted. No model, no network | `10G`; `docs/implementation/master_plan_templates.md` §5 (the placement contract P1–P10) |
| Review | The exceptions are marked: **C** → Condition, **⌫** → Deny (hidden, never published; its RAW is deleted when the undo window closes: next completed publish or 24 h); drag to reorder; move/copy between sessions; ⌘Z/⌘⇧Z up to 25 steps per session | `06`, `05A` MC-30, changelog 46 |
| Compose/reframe | Compose mode: shape (original, 1:1, 4:5, 3:2, 2:3, 16:9, free), quarter turns, flip, straighten, crop rect; Split makes left/right outputs from one photo; default shape per settings; a composition that no longer fits a changed frame is `needs_review` | `10D` MC-27…MC-29 |
| Product form | Details / Condition / Product steps; fields come from the shop's metafield definitions (plus built-ins); values saved locally as typed with provenance (human, AI, default); defaults and saved values per item type; linked items show the shop's current values ("from Shopify"); item type comes from Shopify's product Type; AI suggestions are written by the research assistant (§Research assistant below) | `08`, `08A`, `05A` MC-9, changelog 42, 46 |
| Export | Writes the ordered outputs (the app's own render of each composition from Capture One's master) to `<export folder>/<folder key>/…` with `item.json` and `manifest.json`; also step one of every publish | `07` §Completion, `05A` MC-8, `10D` MC-28 |
| Publish | Confirmation popover (H1) → steps `prepare` (create product if local item, export) → `upload` (staged uploads, media attach, poll) → `update` (gallery = Main list in order, attributes incl. damage report, title/type/tags/description, inventory for new products) → `done`. Resumable, idempotent (H4). Unreviewed photos publish after Main (changelog 44). Waits up to 10 min for Capture One instead of failing (changelog 45). Cancel stops after the request in flight | `07`, `07A` MC-10…MC-14, `09`, `09A` MC-23/24, changelog 44, 45, 47 |
| Retouch after publish | A Capture One edit to a published photo dirties the session; republish replaces the image in place | `07B` MC-21 |
| Photo files follow their session (A21) | Moving photos to another session (and its undo/redo, and Assign product) moves their RAWs with Capture One's files of them (settings and masks, so the edits travel; proxies, thumbnails) into that session's folder; Capture One is told to look at both folders. Never over an existing file; refused while an export or publish of a session involved runs. The session's ⋯ menu shows **Fix photo files location (N)** when photos of it still have their files elsewhere (moved before A21) | changelog A21 |
| The form's photos (A35 (4)) | The photo column of the Details form numbers its photos (Main and unreviewed 1…n, Condition C1…Cn, the numbers the AI uses; computed each time, never stored). A click opens the photo **large** from the window's left edge to the fields' left edge (the fields keep their place and size) with the shared trackpad zoom, Previous / Next through Main → unreviewed → Condition, Close and Esc (a second Esc closes the form). Right-click: **View larger**, **Search this photo** | changelog A35 (4) |
| Publish a selection (A35) | Tick sessions, then **Review & publish N** to see one confirmation with all selected products, photos, details and research warnings. Cancel keeps the selection; Confirm publishes all and clears it. | changelog A35 (8) |
| Delete session (A17) | The session's ⋯ menu (list row, session header): **Delete session…** for test items and mistakes. Session Manager only: its files (RAWs no other session uses, Capture One's files of them, the app's caches, exported JPGs, then the emptied capture folder) go to the macOS Trash, its records are removed in one step, Shopify is not changed. Not undoable in the app; refused for Unassigned and while an export, a publish step or research of it runs | changelog A17 |
| Archived in Shopify (H4) | An archived or shop-only product opens in the **usual workspace**: its Shopify pictures (1600 px, downloaded in the background, 4 at a time, each as it arrives) fill the stage and the Main / Condition groups, and a line under the header says "Photos are on Shopify. Editing a photo brings them back to this Mac first." with **Bring back now**. Opening it **never moves the camera's capture folder** (new photos keep going where they went). Selecting and looking, the Details form, the writer and conversations need nothing back; the item's ⋯ menu offers **Refresh from Shopify**; **Publish sends its details only** ("Details only: the photos stay as they are on Shopify." / **Publish details**; gallery and damage report on Shopify untouched). An adopted product is read the first time it is opened ("Checking Shopify…"; on failure "Could not check Shopify for this product's photos." with Try again, and it behaves like any session). While visiting such a product from a conversation, **Shoot here instead** is not offered | `10H` §6; master plan archive MC-H3 |
| Bring back (H3, H4) | The first photo edit of a remote product (classify, deny, drag, compose, split, move, copy, assign) asks "Bring back N photos from Shopify to edit them? About X MB." (**Bring back** / **Cancel**), then shows "Bringing back k of N photos…"; afterwards the product is an ordinary session (the capture folder follows it). An archived product (its files cleared after publishing) or a shop-only product (linked, never photographed on this Mac) gets its **published pictures** back from Shopify at full size into its session folder (`<SKU>-main-01.jpg` …, `-b2` on a second time), **all of them or none** (three tries per picture; a failure removes what it downloaded and changes nothing). They become the session's photos in the published order, exactly as published (no crop, no turn, no house style), each linked to the Shopify media it came from, so the next Publish uploads only what was changed since. The earlier photo entries stay, hidden; the undo list starts empty; a published product stays Published and is not cleared again before its next publish. Brought-back photos are JPEGs and work like RAWs everywhere | `10H` §7; master plan archive MC-H4 |
| Retention/cleanup | Duplicates deleted 24 h after verification; Capture One preview exports deleted once copied; a storage budget (min free space, default 20 GB) with a removal order; **published, clean items are cleared N days after publish (default 4) and shown from Shopify afterwards** (amends H2); a per-item "keep files" pin | `10F`, M41 |

## Development: Capture One or the app itself (the transition; book `10K` ND11, ND12, `10M` MC-ND14)
Two development sources live side by side: **Capture One** (the old route) and **Session Manager** (the app's own
native development). Settings › Capture One › **Development** sets "New sessions are developed by" (default **Session
Manager** since NE20, the owner's flip N18; a missing key reads native; `development.source`) and the shadow previews switch (a native preview of Capture One photos, to compare). Open sessions
keep their source until switched one by one (the sessions panel's ⋯: **Develop this session natively** / **with Capture
One**, with a confirmation that says how many photos change and how many published photos keep their rendering);
published photos never change by themselves: **Develop natively** in the photo menu (one photo or a selection) is the
person's change that moves them, and the session then shows as changed. **Re-develop** in the same menu re-renders native
photos. A Capture One photo that cannot render because Capture One is absent says "Capture One is needed to render this
photo" with **Develop natively**. The **readiness card** beside the switch reports M-ND1…M-ND4 (every photo develops,
colour from the chart, speed on this Mac, the owner's own "I compared about 30 items and approve the look") and reads
"Ready to switch" or "Not ready yet: …"; it never switches anything: native becomes the default only when the owner sets it
(the owner's flip, ND12). NE15.

**Capture One out of the path** (NE20, `10M` MC-ND14 §3, §5, §6). `editing_needed` = the setting says Capture One, or some
photo that is not pinned is Capture One-sourced. While it is false Capture One is never started, provisioned, given hooks,
told which folder to show, sent colour tags or listened to; Health shows no Capture One entry; Take the camera back skips
the relaunch. A native session never switches Capture One's folder, even while the flag is true. The capture roots
become a list: the app's capture folder, plus the Capture One root while a RAW of an item that is not cleared is still
there (scanned and watched without asking Capture One; its path is remembered from the last inspection). A RAW never
moves between roots. When the flag turns true while the app runs (a Capture One photo arrives), the editing start-up
waits for the next launch. Settings › Storage › **Capture folder** (Change…) is refused inside the app's own data or when
not writable, and takes effect at the next launch.

**Camera baseline, once per camera** (book `10K` NS3, §Design 4; `10M` MC-ND16 §A; NE18, NE19). Settings › Looks' **Camera
baseline** card lists each camera ("Calibrated <date> · ΔE mean … · max …" or "Not calibrated") and offers **Calibrate
from chart…**: choose the ColorChecker Classic photo among the open session's native photos (a Capture One photo is
listed with "Develop it natively first"), put the four handles on the outer corners of the 24 patches (from the brown
patch, clockwise; the 24 sampling squares follow), **Measure** (mean and max ΔE2000 against the target mean ≤ 2.0, max
≤ 4.0, and each patch as reference | measured with its ΔE), then **Save as this camera's baseline** (a new baseline
revision; unpublished photos of that camera follow it, published ones keep their rendering) or **Place again**. Nothing
is saved until Save. The camera's colour lives only here, never inside a look.

**The studio set, once per set** (book `10L` §Design, SR8, SR11, SR14, SR17; SC8). Settings › **Studio set** (after
Looks) has four cards. **Wide plate**: "Wide plate · <time>" with **Retake wide plate** (or "No wide plate yet" with
**Take wide plate**): with a session open, the next exposure becomes the set's wide plate ("Next shot is the wide
plate…"; click again to cancel); **Edit outline…** drags the set's outline points over the wide plate's picture (click
an edge to add one, Backspace removes one). **Rollers**: each roller kind with its height, "Found by" chips and "Calibrated" / "Not calibrated";
**Add roller kind (shoot it alone)…** then choose the photo of the roller alone. **Removing rollers**: Surrounding floor
on every shot (Clean plate per shot and AI fill read "Later"), and **Calibrate (3 shots)…** for the contact shadow
(the card reads its strength and radius, e.g. "Contact shadow: 30 % · 12 px", or "Not calibrated").
**Background**: the remembered **Even background** switch and the reference white (Measure from the wide plate, or
Set… a colour). **Advanced** (folded): the first-day tuning values — the wide plate's registration thresholds and the
floor texture limit — with Reset to defaults. A template shot's **Clean-up** group (Settings › Shooting templates) switches roller removal and set
extension and sets Frame beyond the edge (0…50 % per side).

**Clean-up in daily use** (book `10L` §What the photographer gets, §Design, SR17; SC9). In a native session the
session's **⋯** menu has **Take wide plate** (or **Retake wide plate**): the workspace reads "Next shot is the wide
plate…" with **Cancel** until the next exposure becomes the set's wide plate. Photos are cleaned as they arrive. In the
editor's **Look** section the clean-up block says what was done ("2 rollers removed (surrounding floor)", "Background
evened", "Nothing to clean", "Check clean-up: …", "Condition photos are never cleaned"), with the photo's **Clean-up**
switch, **Show changes**, **Mark roller** (drag a box over a missed roller; each mark has a remove button; Esc leaves)
and **Even background** (the studio setting, or the photo's own with "Use the studio setting"). **H** (Show clean-up in
the toolbar) outlines the changed regions with their method. A photo marked Check clean-up carries a small mark on its
tile (reasons in its title); Publish lists it on its own line and still publishes.

## Research assistant (book `08A`, `08B`; the code is `crates/research`)

Research source links open in the item's Search this photo window beside a reference photo. ⌘-click opens the default browser.
Settings → Research can name one writable source-link field. On a dealer page, Keep link saves the page address as a human field edit with Undo. A successful Put in or accepted Ask AI fill asks once per page whether to keep its link. Shopify lists of links use the same ordered list field as tags.
Photos the AI mentions (A35 (5)) are chips with the photo's current number (1, 2, … C1, …) in reasons, research steps, "What research saw" and writer findings and questions; hovering one shows the photo beside the text with the trackpad zoom. A mention of a photo no longer in the form reads "a removed photo". Each research value says where it came from (A35 (6)): the AI popover and the AI review tab lead with "From photos 2, 5", "From the label in photo C1", "From 3 listings" or "From the page you selected"; listings that agree with a photo value are behind "also on 3 listings". The model writing the reason is told the evidence, so a value read from the photos is explained as such.
What the person sees; the mechanics are in `02_architecture.md` §Research.
- **What it does.** For one item session it looks at the photos, finds visually matching listings
  (Google Lens through SerpApi), reads the pages, compares them with the piece, reads labels and
  condition photos, and writes **suggested** values into the item's form. Each suggestion carries a
  confidence (`low`, `medium`, `high`), a reason and the links it relied on. Models are OpenAI's, one
  model and effort per stage (Settings → Research → Stages).
- **AI spending (A35).** Settings → AI spending shows today, this month and all time by Research, Writer and Search window, with stages and the costliest sessions. Per-call costs survive the expiry of detailed call records; older run totals without calls appear as "Earlier runs". **Paid cost stays (CR4, A35 follow-up (11)):** deleting a session never lowers any total, source or stage, nor today's spend that the day limit checks; among the costliest sessions a deleted one reads "Deleted session" (one entry per deletion) and cannot be opened.
- **When it runs.** Only on an explicit request: the header button **"Arranged — next"** (marks the
  open session arranged, queues its run, then goes to the Sessions page with the New session dialog
  open and its field focused (A19); shown as "Arranged ✓ — next" once marked, and an "Arranged" pill in
  the sessions list), opening the publish popover for a session not yet marked (it is marked first), or
  **Research / Run again** in the research panel. A19 (owner 2026-11-18): research starts by itself at
  most **once per session**: arranging queues a run only while the session has no run queued, running,
  finished or stopped at the cost limit (a failed or cancelled one may be retried); afterwards only
  **Run again** researches it again, and photo changes never queue one. Photos arriving start nothing
  (08B changelog 13). The Unassigned session is never researched.
- **Review queue (A19).** The Sessions page has **"To review · *n*"** (only the sessions whose research
  finished with suggestions waiting, in the list's order); opening one goes to its session page.
  **Details** (button or D) opens on the AI review tab while suggestions wait. When the last one is
  checked the tab shows **All checked ✓** with **Next to review →** (the next waiting session's page;
  none left: the Sessions page and "All reviewed"). In the header, an arranged session whose research
  has finished (suggestions waiting or all checked) shows **Next to review (*n* left)** in place of
  "Arranged — next" while other sessions wait.
- **Only chosen fields.** Settings → Research → **"Fields research fills"** (`research.fill_keys`)
  lists the shop fields research may suggest. It is **empty on a fresh install: research does
  nothing until the person ticks fields**, and a new shop field stays empty until it is added (08B
  changelog 17). "Designer and maker" (`attribution_keys`) and the detailed-condition field only say
  *how* a chosen field is decided.
- **Trusted fields and texts (UCi, 08A §7B, 08C §7A.5; E41).** A field research fills
  (`research.trusted_keys`) or a writer text (`writer.trusted_keys`) can be marked "Doesn't need my approval"
  (empty by default; UCj: a switch "Doesn't need my approval" per field under Settings → Research → "Fields
  research fills" and per text in Settings → Writer → "Texts that need no approval", each with its record, saved at
  once). Its suggestions stay AI suggestions but do not wait
  for review: they are not counted in "n to review" (research status, sessions list and header), **Accept all** leaves
  them as they are, and a publish sends them at **any** confidence (never withheld); a trusted `product.title` is
  accepted inside the publish confirmation so the shop gets it. A **conflict** is always listed, trusted or not, and a
  writer text still carrying a "Check:" note (low) is always listed. A later research run may still replace a trusted
  suggestion. Turning trust off lists the suggestions again. Each field's record ("*a* of *n* approved unchanged" over
  its last 100 checks, or "Not checked yet") is shown beside its switch. The form's AI review list, its badge, its
  landing, "All checked ✓" and both Accept all counts leave trusted values out (conflicts stay listed); when only
  trusted suggestions remain, the AI review tab says "*n* AI values you trust are filled in without waiting for you."
- **Detailed condition** is never read from a photo: it is worked out from the condition levels
  that have a value, through the Settings → Research → "Detailed condition" table (worst filled
  level → grade; shipped default None/Minor → Very Good, Moderate → Good, Major → Worn; "Levels with
  no value do not hold the grade back").
- **In the form** (`features/form`): the AI pill's popover shows confidence, value, reason and
  sources with **Looks right / Clear** (or just edit the field; a human edit makes it human-owned);
  a fourth tab, **AI review**, after Details / Condition / Product, gathers every field holding an
  unchecked suggestion in one place, with the count on the tab (A11, owner 2026-11-18). Each row shows the
  field and its step, what the field held before ("The field was empty" or "Replaces *x* · from Shopify /
  preset default"), the suggestion, confidence, reason and sources, and the same actions as the pill
  (`SuggestionBody`, shared with the popover, so the same rules and undo apply): Looks right / Clear, or a
  conflict's Keep previous / Use suggestion / Edit, where Edit goes to the field on its own step. **Show field**
  goes to the field and opens its popover. **Accept all** is at the top of the tab. **Drawings (UCd, 08D §29):** the tab
  ends with a **Drawings** section listing the session's drawings that need the owner (needs points, needs check not
  approved, failed, and to check not approved while drawings are approved before publishing) as the strip's own cards
  and actions; their large view and Place points open over the form's photo column. They count in the tab's badge and
  "n to review" and make the form open on AI review, but never hold back **All checked ✓** or the writer. **Every review button answers at
  the tap (CR17, 08A §7 (a)):** Accept / Looks right, Keep previous, Dismiss / Clear, a conflict's Use suggestion and
  Keep previous, and Accept all show their result at once (the row leaves, the count drops, the field shows the
  value); the work runs in order behind, the form is read again once when it is done, a refusal brings the suggestion
  back with "<failure>: <reason>", and Next to review or closing never wait. At zero the tab stays
  visible and says why: research is running, hasn't run (and why it can't), every suggestion was
  checked, or the run suggested nothing. The form header's **"n to review"** chip and the session
  header's "AI · n to review" pill open the form on this tab. The header's Research button opens the **research
  panel** (every step the run took, each kind with its own icon and look: conclusions stand out, a page
  that could not be read is a muted "Could not read" (A7), with the reason underneath: a site blocking automated
  reading is asked once per run and its other pages say "Skipped: <site> is blocking automated reading"; the shop's
  own product pages are read through Shopify's API, not its web pages; one read per product, no collection or
  category pages (A9); "Finished · n fields filled · n to review", why research cannot
  run, Research / Run again, **Accept all**, which skips `low` suggestions, conflicts and trusted rows). Source
  links open in the default browser. A checked value is never overwritten and a cleared value is
  never suggested again (HA1).
- **Search this photo** (A12, owner 2026-11-18; since A35 (4) from the photo's right-click menu in the form): it opens a separate
  window for that item: the photo pinned on the left (the item's other photos below it, tap one to pin it and
  search again), a browser on the right showing **Google Lens results for the pinned photo**, as if the person had
  dropped the picture into Google. Back / Forward / Reload, **Results** (back to Google's results page), the
  current site and title. **Save page** keeps the page as a small tab above the browser (site · title; tap to
  reopen, ✕ to remove); saved pages belong to the item and are still there in a later search. Selecting text on a
  page shows it in the bar under the browser with **Put in Manufacturer / Designer** (the fields whose name says
  so first; "Other field…" lists the rest), which writes the text as the person's own edit (one undo step; a
  choice or number field takes it only when the text maps to one of its values), and **Ask AI…** with the person's
  instruction ("find the production year"): the model reads only the selected text and its answers become
  **AI suggestions** (medium, the page as source) in the AI review tab, never applied. Google's first page in the
  EU asks about cookies: the person chooses, and the search starts right after. When Google cannot be used
  (no results within 30 s, a "confirm you are a person" page) the window shows its own list: the matches
  research already found for the item, or one new visual search of the pinned photo (a research call, counted
  in the day's spend). Every Ask AI and visual search is a `browse` run in the research record and export, but
  never shows as the session's research run.
  A14 (owner 2026-11-18): the selection bar is one floating bar under the page: the selected text as a quoted
  one-line snippet (the whole text on hover), **Manufacturer** / **Designer** buttons, **Other field…** (a
  searchable list inside the bar: type to filter, arrow keys, Return, Esc), **Ask AI** (a prompt inside the bar:
  Return sends, Esc cancels; "Asking AI…", then "*n* suggestions sent to AI review" with **Open AI review**,
  which brings the main window forward on that item's AI review tab) and ✕ to dismiss it until the next
  selection; with nothing selected a small hint pill shows. A18: every search is its own tab (photo thumbnail + the
  site it shows; switch and close; the others keep their page); pinning another photo only changes the reference
  picture, and "Search this photo" on it (hover) opens a new tab; page zoom (−/%/+, ⌘+ ⌘− ⌘0, kept per tab) and a
  zoomable pinned photo; Ask AI has "Answer me" (a short answer in words with one-tap "Put '<value>' in <Field>"
  chips, nothing written until tapped, kept on its tab until dismissed) and "Fill fields" (suggestions to AI
  review); selections up to 6,000 characters. A15: the selection taken stays in the bar until another
  selection, ✕ or another page (a #fragment change is the same page); leaving **Other field…** or **Ask AI**
  without acting, a "Put in" and an AI answer all keep it, because the page's own selection goes as soon as
  the owner clicks into the bar. "Put in" is confirmed by a toast with **Undo** (the
  field gets back what it held, or is emptied). Toasts show over the photo panel. The toolbar: Back / Forward /
  Reload grouped, Results, the address as a pill, Save page (Saved once the page is saved), search again; saved
  pages are pills in a "Saved" row, the one on show highlighted. Links and pop-ups a page opens in a new window
  (Google's AI Overview sources, `target=_blank`, `window.open`, an empty window pointed somewhere afterwards)
  open in the same browser area.
- **One at a time.** Research runs one session at a time app-wide (MC-A6). A queued session's panel
  says "Waiting — researching *name · SKU* first (*n*th in line)"; "Research this next" moves it to
  the front. The sessions list (beside "Arranged") and the session header show each session's research
  state: AI researching…, AI waiting · *n*th in line, AI · *n* to review, AI done, AI stopped, AI
  can't run · *reason* (A6, owner 2026-11-17).
- **At publish.** An unchecked suggestion is sent only at `medium` or `high` confidence, inside a
  confirmed publish; a `low` one never is (the popover counts them). A **conflict** (a suggestion that
  replaced a preset default or a Shopify value and is still unchecked) is shown with Keep previous /
  Use suggestion / Edit; a confirmed item with conflicts waits at the publish step `held` ("Waiting
  for you · n conflicts") and sends nothing until each is resolved; other items run normally
  (`08A` §7, 08B MC-A10).
- **Settings → Research** also holds: the two keys (OpenAI model key, SerpApi visual-search key;
  kept in the macOS Keychain, never shown again), trusted sites (reading order), extra shop
  addresses, cost limits per run and per day, prices, language, "Export research" (the record of
  chosen runs as a zip) and "Reset research settings to defaults" (keeps the person's lists).
- **Where the book lags.** 08A and 08B still describe the first design (runs starting on photo
  arrival after a quiet period, an `auto` switch, "fields research leaves alone", detailed condition
  read from photos, own-shop listings as attribution evidence). The rule today is: chapter text,
  **as amended by 08B changelog 12–18 and by the sections "What this plan supersedes in the book" of
  `docs/implementation/plans/R11_research_on_arranged.md`, `R12_research_cost.md` and
  `R13_research_chosen_fields.md`**; the later entry wins (rows in the table at the end of this file).

## Publication writer (book `08C`; the code is `crates/research/src/writer`, `docs/implementation/master_plan_writer.md`)
What the person sees (W1–W4; the search texts come in W5).
- **What it does.** A second kind of run in the research engine drafts the item's **title**, **description** and
  **condition report** (`custom.condition_report_description` by default) from the fields the writer may see (Details
  and Condition, no prices), research's photo note with the owner's decisions over it, and the titles of matching
  listings. One text call, no images (HW4); a deterministic post-check (banned words and patterns, lengths, damage
  named, grade word, stability, names and years only from fields) with one rewrite; a text that still fails arrives
  `low` with a "Check: …" line.
- **When it runs.** By itself when the owner presses **Next to review** (AI review tab or header) or closes Details
  / leaves the session while AI review shows **All checked ✓**: once per session (a failed or cancelled run may
  be retried), never beside research of the session, never with a toast. **Write texts** in the Product step writes
  again whenever the owner likes and shows why when it cannot ("Research is still working on this session; write
  texts when it finishes", "Add the model key in Settings → Research", …).
- **In AI review.** The texts arrive as suggestions like research's (a long text shows the previous text and the
  suggestion as paragraphs; Accept / Keep previous or Dismiss / Edit). The writer's **questions** sit above them with
  an answer box (answering writes the texts again, without photos; the answer is kept for the item) and its
  **notes** with Dismiss (a dismissed note never comes back; HW3: what the owner decided is never questioned again).
  While it writes the tab says "Writing texts…".
- **The title.** A title suggestion changes the item's title only when the owner accepts it (undo brings the old
  one back); until then the shop keeps the old title, even at publish. Typing a title removes the suggestion.
- **At publish.** A writer description that replaces the shop's description is a conflict: the item waits until the
  owner chooses (as research's conflicts do). Clean texts are `medium`, flagged ones `low` (withheld at publish).
- **Research panel.** Its own **Writer** block: what the latest write used (fields, observations, listing titles),
  each text's reason and facts, the post-check per attempt and "Rewritten once", findings and questions, cost.
- **Settings → Writer (W4).** Next to Settings → Research (shown when research is): model (those priced in Settings →
  Research; a saved model without a price stays, marked "no price") and effort, language (English, Swedish), automatic
  writing on "Next to review", the instruction of the chosen language (**Preview what is sent** shows the exact request
  for a built-in example item under the *saved* settings; **Earlier versions**, the last 20 per language, with **Use
  this**; **Reset to default**), the fields the writer may see (Details and Condition, prices unticked by default),
  style examples per language, extra banned words, target lengths, one off / note / ask mode per safeguard type with
  how often each was answered and dismissed, questions per write, the shop name for search titles. **Save** sends the
  whole `writer` slot (validated, never rebuilds the App); the writer reads it at its next run. A changed instruction
  keeps the text it replaced as an earlier version; an instruction or example list equal to the shipped one is stored
  as the shipped default, so later builds' improvements reach it.
- **Plain words, fewer questions (UCh, 08C §7A).** The shipped instruction (English and Swedish) asks for plain buyer
  words (top, legs, frame, shelf…; no screws, stretchers or hidden parts; no list of what is missing) and carries the
  owner's defaults; its style examples are the owner's own shop texts (a stool, a bookshelf, a dining table). The target
  lengths come **only** from Settings → Writer: they are sent after the instruction (shipped or edited) and the check
  uses the same numbers; a short description stays short (never padded). Settings saved before 2026-12-16 move once
  from 60–120 / 45 words to 40–100 / 35, and an unedited old instruction follows the new one (an edited one is never
  changed). The writer never asks about the item type, measurements, values research found, or condition fields left
  at the shop default; it still asks how many are sold when several chairs are photographed and Quantity is empty.
- **Notes for the publisher (UCh, 08C §7A.4; Mac only).** A free-text box on every form's Details step: the owner's
  own research (maker, model, how to name the piece). Never published, never researched. The writer uses it for the
  title and description (its names pass the check); when it changes after the texts were written, the writer block in
  AI review says "Notes changed since the texts were written · Write texts" and nothing rewrites by itself.
- **Trusted values are facts for the writer (UCp, 08C §7B.1; Mac only).** A research value whose field the owner
  switched to "Doesn't need my approval" is a fact the writer may state (and the check accepts), at any confidence; an
  untrusted, unchecked low value stays out. When a value the texts left out becomes a fact (accepted or trusted), the
  writer block says "New facts since the texts were written · Write texts" (beside "Notes changed" when both hold) and
  nothing rewrites by itself.
- **The publisher's voice (UCp, 08C §7B.2–3).** The shipped instruction (English and Swedish) was written again around
  the owner's shop texts: a short selling paragraph, warm and precise, never hype: provenance first ("Designed by … for
  … in … during the …" when country or years are facts), the wood, its colours and the shapes that give it character,
  the restoration "by our team", and one sentence on what the piece is good for; superlatives (gorgeous, perfect,
  amazing…) are banned words of the check. A stored copy of an earlier shipped instruction follows the new one once; an
  edited one is kept, and Settings › Writer shows "A new shipped instruction is available · Use it · Keep mine" (Use it
  is Reset to default, the owner's text kept among the earlier versions; Keep mine hides the line).

## Conversations with Pricing (book `09B`; `docs/implementation/master_plan_conversations.md`; C1–C4 built)
Beyo Pricing is the owner's second app, where a **pricer** prices one product at a time from what Session Manager
published. The pricer asks the photographer questions about a product there; Session Manager keeps an exact **local
copy** of the questions addressed to the photographer and (from C2) shows them, notifies and lets the photographer answer.
C1 (done): **Settings → Pricing** takes the server address (https only, default
`https://pricing.beyoworkaroundtheclock.com`) and the API key (macOS Keychain only, never shown again), matches the
key's store to the connected Shopify shop (case-insensitive domain) and says in words whether it is connected; a
different server or shop asks for **Test connection** again before any call. Then the app pulls Pricing's event log
every 10 s (at once at launch, on waking and after the key changes; backing off 10 s → 5 min while Pricing cannot be
reached), re-reads each named conversation and replaces it in the copy; a refused key or a store that is gone stops
the pull until the key is replaced. The first connection is silent. Nothing is written to Pricing in C1. Read marks are
per Mac; an open conversation enters unread. Notices (`New question · <SKU> — <topic>`, `New reply · <SKU>`) are made
for questions and pricer messages, never for the app's own replies or the first connection.
C3 (answering): opening a conversation from the panel shows it as in Pricing (the pricer's dark bubbles on the left,
the photographer's light ones on the right, the quote block with its field chip, photos that open large, the reply
line, "· edited"); it counts as read while on screen with the window focused. The photographer answers with text
(Enter sends, Shift+Enter is a new line, at most 4000 characters), a reply to one message and up to ten **published**
photos of that product (gallery order, then condition; both halves of a split; "Publish first to attach photos"; none
for a conversation "Not on this Mac", where text still works). A reply is saved on this Mac at the press and shows at
once as "Sending…"; it leaves within a quarter of a second (also after a restart), never twice (one id per press,
reused by Retry), and a failure shows "Couldn't send" (or Pricing's words) with **Retry** and **Remove**; a failed
reply is never resent by itself. **Mark answered** (open conversations only) tells Pricing the fix was made in the
data; replying to a resolved conversation re-opens it as answered. The only writes to Pricing are these two.
C4 (the jump): **Open session** in a conversation of another session opens that session as a **visit**: the panel stays
open on the same conversation and the camera's new photos keep going where they went (the session being shot, or
Unassigned from the Sessions page or Settings). A slim bar under the header says `Visiting <SKU>: new photos still go to
<SKU or Unassigned>.` (the session the backend reports active) with **← Back to <origin>** (where the photographer was
before the first jump, also after several jumps) and **Shoot here instead** (activates the visited session, as a normal
opening does). Any ordinary navigation ends the visit and behaves as before; a visit does not survive a restart. From
Settings with unsaved changes, Open session asks "Save your changes?" first.

## Price labels (book `09C` incl. §14; `docs/implementation/master_plan_labels.md`; L1–L4 built)
Beyo Pricing also owns price-label templates, renders the labels and records which products have a printed label.
Session Manager only asks and generates; it never stores label state (M-L1), never edits templates and never marks a
label printed itself. Same key and store as conversations; labels need the scopes `labels:read` and `labels:write`
(Settings → Pricing → Test connection says "Labels: allowed").
- **Labels box:** the fourth box after Open / Published / All, its count = Pricing's missing price tags (has a price,
  not printed), shown as soon as the list opens. Inside it the filters (Missing price tag · Not printed · Printed ·
  All), counts and search go through Pricing; pages of 25 with Previous / Next. A row with a session on this Mac is
  that session; any other row shows Pricing's title and picture and opens as a shop-only item (adopt, 10H). Rows can
  be ticked, or **Select all N** across pages.
- **Generate label / Reprint label** in every published session's ⋯ (rows and session page; greyed "Publish first so
  Pricing can see it" before publishing), and **Generate labels for N** in the Labels box.
- **Check dialog** (nothing changes yet): products grouped by template; one card per product (1:1 picture with the
  SKU under it, one-line title, price, outcome), warnings as pills ("No price", "Can't generate: …", "Not published
  yet", a "QR link" toggle); a picture of the real label (PDF rasterised with macOS `sips`); a pinned footer.
- **Generate PDF:** runs in chunks of 300 with one idempotency key per chunk reused on every retry (M-L3), then saves
  every PDF in `~/Documents/Session Manager Labels/` and opens it in Preview at once. All well: the dialog closes
  with a toast; otherwise it stays on the problems ("N of M labels generated").
- **Markers** on every row and the session page ("Label printed · 4 Nov", "Missing price tag", "Price changed: new
  label needed", "No price yet") come from Pricing's status call and its `label.printed` / `label.reset` events in the
  10 s pull; no notifications.
- **Products from the other Mac** (shop-only items) count as Published in the sessions list until their photos are
  brought back for editing (09C §14.3).

## The phone and the current shot (book `10J`, `11` §Phone remote; `docs/implementation/master_plan_live.md`; LV1–LV3 built, LV4 the hardware check)
- **Current shot.** In a templated session one container is "current" (the Mac outlines it "Next"). Every shutter —
  the phone, the Mac or the camera's own button — goes to the shot that was current when the camera fired, even
  when its file arrives late over Wi-Fi; then the current shot moves to the next empty container in shooting order,
  else the first empty one, else none (shots go to Condition). After a Condition shot it goes back to the first empty
  container (P1). A photo with no shutter report (Capture One tether, or a file more than 5 minutes after its shutter)
  takes the shot that is current when it arrives (P2).
- **Retake** (phone) denies the photo in a shot at once (undoable) and makes that shot current; the next shot fills it
  with its presets. A Deny on the Mac no longer refills the container by itself; "Shift the rest back" stays (P3).
- **Pairing.** Settings → Phone → Pair a phone shows a QR code; the phone opens the app from it and keeps its token.
  The phone server is on by default on port 8686 and answers only paired phones (P4). Remove stops a phone at once;
  its installed app stays unpaired, so the phone's screen says to delete the app from the home screen and add it
  again from the new QR code (LV6, LV-D19).
- **Session guard.** Every phone action names its session; if the Mac switched session in between, the phone is told
  "Session changed on the Mac" and nothing happens (P5).
- **The phone app ("Shoot Companion", LV3; the owner's design, book 10J §The phone design).** Plain HTTP, no install
  needed (iPhone: Add to Home Screen opens it full screen; Android: a **Full screen** button). It follows the Mac's
  active session and shows:
  - **Main screen.** The current shot's template in black and white. **Hold** the picture for live, release for the
    template; **slide up** (55 px: half the design's distance, LV-D19) to lock live; **double-tap** goes back to basic (CR7, LV-D22 (2): template, opacity 35 %, unlocked; locked or not); **slide sideways** to set how much of the template shows
    through live (0–100 %, starts at 35 %); while locked, **tap** to focus there ("AF LOCKED"; × sends the focus point
    back to the centre). Long shots turn the view 90° so the phone is held sideways. A split shot shows a centre line
    and Left/Right. The exposure (shutter · aperture · ISO) is read-only on live. **No help text lies over the
    picture** (CR5, changelog D22 (2)): no hint line in any state (template, holding, locked, Free shot, untemplated);
    a camera problem ("Camera busy", "Camera not connected", "Live unavailable on this camera") shows over the picture
    only while live is wanted and the problem lasts, and takes none of the picture's space. Gesture feedback stays.
  - **Shutter.** Flash and haptic at once; the toast ("Shot 04 captured", "Condition image added") comes when the Mac
    shows where the photo landed. The phone never decides the current shot: it shows what the Mac says, and its own
    actions as the Mac's rules will make them until the Mac's answer is in (CR13).
  - **Instant actions (CR13, book 10J LV-D23 (1), (2)).** Choosing a shot, Next, Retake (drawer or swipe), a drop, a
    swipe to Main or Condition, a delete and Reframe Done / Reset show their result **at the tap**, worked out with the
    Mac's own rules (the current shot moves on where the Mac would move it; Next skips a shot whose photo is on its
    way), with their toast at once ("Shot 01 reopened", "Image deleted", "Framing saved"…); the editor closes at Done.
    The actions go to the Mac in the background, in order, one at a time, each with its own id, so a resend after a
    Wi-Fi hiccup is done once. The result stays shown over whatever the Mac sends until the Mac's view has it. **A
    refusal goes back quietly** with a short notice ("That shot already has a photo", "That move is not possible",
    "That shot changed on the Mac", "This session has no template", "That photo is no longer in the session", "The
    photo's picture is not ready yet"; the framing and camera texts as before); only that action and what was made on
    top of it go back, nothing else jumps. An action the Mac never answers goes back after 8 s without a notice; one
    that could not be sent is sent again when the phone is back on the Wi-Fi (not after a relaunch of the Mac).
  - **The quick picture (CR14, book 10J LV-D23 (3)).** Whoever fires the shutter (the phone, the Mac or the camera
    body), the live picture the Mac holds at that moment becomes the shot's picture at once, under the loading sweep,
    until Capture One's styled preview replaces it (usually 6–13 s later). **On the Mac** a container whose shot is on
    its way shows it (or the sweep alone when there was no live picture), a session without a template shows a
    waiting tile at the end of Main (Condition for a Free shot in a templated session), and once the photo exists its
    tile, the folded strip and the large view show the quick picture (never the camera's built-in JPEG in between);
    its "Processing" badge stays until Capture One's picture is there. A crop made on the quick picture is the real
    photo's crop; a photo taken with the camera upright asks to "Re-frame" when Capture One's picture arrives (live
    view is always the camera's sideways picture). Quick pictures are kept at most a day (`<data>/quick/`).
    **On the phone** the dock and the Preview's strip show a shot on its way with its quick picture under the sweep,
    and a photo showing its quick picture keeps the sweep over it until Capture One's picture has loaded. **The
    phone's own shutter** shows the picture you just saw (the last live frame drawn, if live was shown in the last
    second) on that shot at once and moves to the next shot straight away, as the Mac will; the Mac's quick picture
    replaces it once loaded; if the camera does not fire, the shot comes back with "Not taken. Try again." **Reframe**
    works on a photo showing its quick picture, from the moment its file has reached the Mac (a few seconds after the
    shutter); a waiting tile takes no tap. **CR16 (framing on the quick picture, book 10J LV-D24 (4)):** framing opens
    on the quick picture at once, before the photo exists. **On the phone** a tap on a waiting tile that shows the Mac's
    quick picture (the dock, the Preview's strip; a shot, or a group's waiting tile) opens Reframe on it, starting from
    the framing the photo would get (the shot's shape, zoom and position); Done shows the crop at once. **On the Mac** a
    click on a waiting container (or the waiting tile of a session without a template) opens Compose on the quick
    picture; the editor goes on with the photo once it has arrived, and Compose on a photo still showing its quick
    picture shows that picture. The crop becomes the photo's crop when the photo arrives (marked as framed by hand, so
    the shot's own framing is not applied over it); a crop saved just after the photo arrived still counts, unless
    someone changed the photo's framing in between ("Framing changed on the Mac. Open Reframe again."). A retake starts
    from the shot's framing again; a shot without a quick picture (live was off) still has nothing to frame until its
    photo arrives. A waiting tile without a quick picture still takes no tap. **CR15:** the Mac's window may now read the quick-picture folder, so the Mac
    really shows it (containers, tiles, the large view), and the hover peek and the search window's pinned photo show it
    too.
  - **The shutter first (CR15, book 10J LV-D24 (1), (2), (5), (6)).** The phone sends the shutter the moment it is
    pressed, beside any action still waiting for its answer, and names the shot the person saw as current, so the photo
    lands there even when a shot choice made just before has not reached the Mac yet (that choice is carried by the
    shutter and not sent). On the Mac the shutter never waits for another phone action nor for a session view; its answer
    is only its id. After a tap-to-focus that succeeded in the last 10 s (and no new tap or clear since) the camera fires
    without focusing again, also from the Mac's own shutter. The Mac reuses one session view per revision (for at most
    2 s, or until a shot on its way ends) and logs what each view cost (`phone.view`) and when the person tapped
    (`capture.tap`).
  - **Shot dock.** Template shots in shooting order with their final numbers, extra Main images, the **Free shot** tile
    (in a templated session its captures are Condition, card LV7), then Condition images (C1…). 56 px tiles that
    **scroll sideways**; a **tap** selects an empty shot or opens an image's preview (LV6, book 10J LV-D19: no
    magnifier, no drag-up). **Press and hold a photo (0.4 s) to lift it** (LV8, book 10J LV-D20 (3)): it grows and
    follows the finger; dropped **on a template shot** it swaps with that shot's photo (an empty shot is filled, card
    LV8); dragged **along its own group** (extra Main photos, or Condition images) the others slide aside and it is
    inserted there; dropped **into the other group** it goes to that group's end (a template shot's photo dropped
    among the extras asks first, as the right swipe does). Held at an end of the strip, the strip scrolls. A second
    finger, the phone taking the touch away, leaving the app, the Mac changing the photos meanwhile, or letting go
    more than 48 px above or below the strip puts the photo back and asks nothing. **The drop shows at once**; if
    the Mac refuses, the strip goes back and the phone says why; after 8 s without an answer it goes back and asks the
    Mac again (CR13: every action works this way, see Instant actions). An empty shot and the Free shot tile never lift (their long press is a tap). **A photo on its way
    shows a clearly visible loading sweep from the shutter until the picture is shown** (LV9, book 10J LV-D21 (1);
    CR6 SW: also while the picture downloads, the same in the strip, the Preview's photo row and the Preview's
    picture), in the live screen's strip and in the Preview's: a template shot the camera has fired for shows a white band moving over grey in
    place of its template picture and keeps its number; a capture on its way to the Condition images (or to the end
    of Main in a session without a template) shows a waiting tile at the end of that group. "On its way" is the
    Mac's own rule: from the reported shutter until the photo exists on the Mac, at most 5 minutes. Waiting tiles
    take no tap, never lift, are no drop target, and one appearing never cancels a drag. Once the photo exists its
    own tile keeps the cue until its picture is there; the picture appears by itself, never a broken image. A
    picture that failed to load after three more tries is plain grey (it is not on its way); with Reduce Motion on
    nothing moves at all. **Next** jumps to the next empty shot in shooting
    order, then to Free shot. In Free shot live is always on (there is no template to show).
  - **Preview.** Minimal at first glance (LV9, book 10J LV-D21 (4)): only the captured image, the photo strip, a
    **⋯** button (bottom left) and a **close** icon (bottom right). No header, no pill or hint resting on the photo,
    no button block. **⋯** opens the photo drawer: what the photo is ("SHOT 02 · CAPTURED", the shot's name, the
    ratio; CR5 removed the "Hold to view template" line) and under ACTIONS **Retake** (the photo is denied at once, undoable on the Mac, the shot is current again, the drawer and
    the Preview close). While the drawer is open the photo and the strip take no touch; it closes on its ×, on the
    backdrop and with its Preview. **×** goes back to the live screen. **Move image is gone**: dragging in the strips
    and swiping reach every place its drawer offered. **Swipe to sort** (LV8, book 10J
    LV-D20 (1)): **left = Deny** (a template shot's photo as Retake does; ⌘Z on the Mac brings it back), **right =
    Main** (a Condition image goes to the end of Main; a template shot's photo first asks "Move this photo to Main,
    outside its template order?" with Move / Cancel, and its shot is then empty and current), **up = Condition** (a
    template shot it filled is empty and current). A swipe counts from 96 px; the next photo shows at once (after the
    last one the Preview closes); a photo already in that group springs back ("ALREADY MAIN" / "ALREADY CONDITION");
    downwards does nothing. On a template shot's photo a still hold of 0.2 s shows its template instead (sideways
    then sets the overlay); only then do the "TEMPLATE" pill and the overlay readout show. There is **no Delete
    button** (the left swipe denies). The Preview shows **the same photo strip** as the live screen between the
    picture and the two buttons, marking the photo shown: a tap shows another photo, a tap on an empty shot or the
    Free shot makes it current and closes the Preview, and photos are lifted and dragged there as on the live screen.
  - **Pinch to zoom in the Preview** (LV10, book 10J LV-D21 (5)): two fingers zoom the photo about the point between
    them, from 1× to 6× (while the fingers are down it stretches a little past both and settles on release); zoomed,
    one finger moves it, never past its edge, and **swipes and the hold for the template are off** (the strip, ⋯ and
    × still work). A **double tap** zooms to 3× about the tap, or back to 1×. A second finger during a swipe or a
    hold ends it (nothing is sent) and starts a pinch. The phone taking the touch away, leaving the app or a blur
    ends the gesture where it is. Another photo always shows at 1×.
  - **Photos are shown as composed** (LV10, book 10J LV-D21 (6), 10D §The result is shown): once the Mac has Capture
    One's full-frame preview of a photo, the Preview and the strips show it as the Mac frames it (turned, flipped,
    straightened, cut to its frame; a split shows its middle line) and the Preview's picture has the framing's
    shape. Before that (the camera's own preview only) the picture shows as it is. Display only: the phone places
    the Mac's preview with CSS, no image is processed (H3).
  - **Reframe on the phone** (LV10, book 10J LV-D21 (6), 10D MC-27): **⋯ → Reframe** in the Preview opens the
    Mac's composition as an editor over the photo (while the Mac has no full-frame preview of it yet, Reframe is off
    and says "Waiting for Capture One's full-frame preview"). The frame stays centred and the photo moves under it:
    **one finger moves it; two fingers move it, zoom it (spread = closer) and straighten it** (a twist counts after
    3°, then follows the fingers in 0.1° steps, −45° to 45°). **The frame never shows empty corners**: the photo
    stops where the frame would leave it, while moving, never by springing back; straightening shrinks the frame
    about its centre just enough, as the Mac does. A **fine grid** (the Mac's 24 px squares) shows only while two
    fingers straighten or the straighten slider is held. Controls: **Normal | Split**, **Shape** (Original, 1:1, 4:5,
    3:2, 2:3, 16:9, Free) with **Turn** beside it, **Rotate and flip** (Rotate 90° left, Rotate 90° right, Flip
    horizontal; the menu closes after a pick), **Guides** inside the frame (Off, Thirds, Grid, Golden ratio,
    Diagonals; remembered on the phone, Thirds the first time) and **Reset** (the Mac's default framing: the default
    shape, centred, as large as fits). No trimming handles on the phone: a Free shape keeps its proportions (trim it
    on the Mac). The editor stays upright even for a long shot. **Cancel** closes it and nothing reaches the Mac.
    **Done** saves the framing into the Mac's own composition (one request; Done waits for its answer): the toast
    says "Framing saved", the Preview and the strips show the new framing, the Mac shows it at once, its exports
    and uploads follow the new framing as for an edit made on the Mac, and ⌘Z on the Mac undoes it (one step
    "Compose NN"). Done with nothing changed sends nothing; Done right after Reset asks the Mac for its own reset.
    If the photo's framing changed on the Mac while the editor was open, Done is refused and nothing is
    overwritten ("Framing changed on the Mac. Open Reframe again."); a framing the Mac finds invalid stays in the
    editor ("That framing could not be saved."); if the Mac switched session the editor closes ("Session changed
    on the Mac"). The editor also closes, with nothing sent, when its photo leaves the session.
  - **Nothing blinks when photos move** (LV9, book 10J LV-D21 (2), (3)): a drop **and a swipe** show in both strips at
    once; several quick ones stack and the strips keep showing them all until the Mac has answered every one (a
    refusal, or 8 s without an answer, puts the strips back to the Mac's view). A moved photo keeps its picture (it
    is fetched again only when its file changed on the Mac). While a template shot's photo is lifted, its place
    shows that shot's grey template picture with its number, as an empty shot does; extras and Condition images
    leave a gap.
  - **Item drawer** (menu button): item name, SKU, article number (the barcode, only when the item has one), current
    shot, angle, image counts; **Fill item properties** opens the measuring page (MT4), and reads **Dimensions to take** while required dimensions are missing, opening it on Dimensions (DS14). **Guides** (LV10, book
    10J LV-D21 (7)): Off, Thirds, Grid, Golden ratio, Diagonals — the composition guides drawn over the live
    screen's picture, live and template alike (each half of a split shot has its own; they turn with a long shot).
    Off the first time; remembered on the phone; a separate choice from the reframe editor's guides. Drawn by the
    phone only and they take no touch (a tap still focuses).
    **Simplified view** (CR7, book 10J LV-D22 (1)): Off / On, below Guides; off the first time, remembered on the
    phone. On, the live screen draws no text on the picture: no mode pill, exposure, Left/Right labels, AF LOCKED
    chip or the template's name label. What stays: the picture, the guides, the split's centre line, the opacity
    bar with only its percentage while a finger slides, a camera problem while it lasts, and the focus point until
    the camera reports focus (a new tap shows it again; there is no × in this view). The Preview's hold shows no
    TEMPLATE pill and its bar only the percentage. Toasts, the dock and the control bar are unchanged.
  - Haptics on Android only (iPhone browsers have none). No wake lock: the screen follows the phone's Auto-Lock; when
    it comes back the app reconnects by itself.

## Core vocabulary (book `05`; code in `crates/core/src/domain/`)
| Term | Meaning |
|---|---|
| **Item** | The thing being sold: `sku` (unique, editable), `folder_key` (derived from the SKU, frozen once photos exist), `barcode`, `item_type`, `title`, `origin` (`linked` to the integration or `local`). External ids live only in `item_links` (H7). |
| **Session** | One photo session of one item (`sessions.item_id`); `Unassigned` is row 1 with no item. Carries `published_at`, `change_seq`/`published_seq` (dirty = change after publish), `created_at`. List order: creation, newest first (changelog 46). A dirty published session shows **"Changed after publishing"** with the reasons (new photos, edited in Capture One, "New dimension drawing" / "n new dimension drawings", "Dimension drawing redrawn", edited in the app; `session_changes`; CR33) and **"Keep as published"** (late photos denied, published again without publishing, one undo step; A10, book `07` "Dirty"). The illustrator never draws a published session on its own (E16, book `08D` §18). |
| **Photo** | One row per RAW per session (`raw_path`, `raw_hash`, `uid`); copy to another session = second row on the same RAW. `classification` ∈ `unreviewed, main, condition, deleted`; `position` 1-based within Main or Condition; previews and thumbnail paths; `integrity` (`ok`/`raw_changed`/`raw_missing`). A **composition** row per photo (10D). |
| **Attribute** | Definition (`attribute_definitions`: key, label, core type, choices, validations, group, writable) imported from the integration; value (`attribute_values`: canonical JSON, provenance, AI fields); presets per item type; platform type map in `attribute_definition_links` (adapter-owned). |
| **Session status** (derived, never stored; `crates/core/src/mechanisms/status.rs`) | first match: `publishing` (a publish item in prepare/upload/update/describe) → `failed` (latest item failed and never published) → `published` (`published_at` set and not dirty) → `ready` (≥ 1 main or unreviewed photo **and** every non-deleted photo has its adjusted preview — P64 rule) → `in_progress`. Row labels: Publishing n% · Publish failed · Description failed · Published · Ready · Publish · In progress. "Archived in Shopify" (cleared item) and "Waiting for Capture One…" / "Publish cancelled" are labels on top of these, not statuses. |
| **Shooting template / container** (book `10G`; `domain/template.rs`) | One template per item type (`type_key` = trimmed, lower-cased item type): containers with `final_no` (Main order) and `shoot_no` (shooting order), optional example image, `Presets {split, shape, zoom, frame_position}` (CR7: `FramePosition {x, y}`, % of the room the zoom leaves, `CENTRE` 50/50 by default), optional `name` (≤ 60 chars) and `description` (≤ 1000; blank clears). A session is *templated* when its item's type has a template with ≥ 1 container (read at each use; no per-session link). **Property rule** (CR8; `domain/property_rule.rs`, `Rule` in `domain/template.rs`): conditions on the item's properties plus the shot differences; the **effective template** of a session = the type's template with the rule in use applied (`mechanisms/template.rs::effective`); the rule a session's slots were written with is stored in `session_template_rules`. |
| **Placement row** (`photo_places`, `PlaceRow`) | Per photo of a templated session: `slot` (its container's `final_no`), `place_by_hand`, `frame_by_hand`, `released` (left the shot count: a retaken photo, or a denied one after Shift the rest back), `key_at`/`key_name` (shot-order key a retake took over), `pending_zoom`. No row = placed by hand. A photo *differs* when placed by hand away from its expected place, or framed by hand in a container with presets (P9). |
| **Remote item** (book `10H` §3; `domain/remote.rs`) | An item whose pictures are only in the shop: **archived** (its files cleared on this Mac after publishing) or **shop-only** (adopted from the search, linked, its session has no photo of its own, and its first read found pictures); `unknown` = adopted and not read yet; everything else is `local`. Its pictures are the record in `archived_images`; it shows them in the normal workspace and its row reads "Archived in Shopify" (both kinds). Bring back turns it into an ordinary session. |
| **Publish run / item** | `publish_runs` (confirmation, H1) and `publish_items` (per session: frozen main/condition lists, frozen attributes, step, failed step, progress). |
| **Jobs** | `jobs` table: `kind` (`original_preview`, `hash`, `render_preview`, `render_master`, `render_output`, `mirror_tag`, `publish_step`, `verify_hash`, …), status, attempts, backoff; three runners (general, publish, render). |
| **Health item** | `{code, ok, detail}` shown on the Health page and as the header dots; codes registered in master plan §6.6. |
| **Conversation / message** (book `09B` §3; `domain/conversation.rs`) | One question thread about one product (Pricing calls it a *case*): `topic`, `blocking`, `status` open → answered → resolved (`resolved_by` asker or activation, known only when this Mac saw the event), `sku`, its messages (author `asker` = the pricer, `me` = this app's service account, `other`), optional quote (`field`, label, text), reply-to, attachments, `edited_at`. Core says *conversation, message, provider, store, asker, me*; no Pricing word in core (H7). Only conversations addressed to the photographer are kept. |
| **Read mark** | Per conversation, per Mac: a message is unread when the asker wrote it after the mark; a conversation *has news* when it has an unread message (`mechanisms/conversation_rules.rs`). |
| **Exported drawing shape** (CR35, book `08D` §20) | Ended with the drawing sheet (DS8, book `08D` §32): every exported drawing is the same square sheet. The setting is gone from Settings → Illustrator (DS10); a stored value is ignored. |
| **The drawings as the shop gets them** (DS7–DS10, book `08D` §32, MC-DI10–MC-DI12) | Every drawing is one square transparent sheet (1600 × 1600 PNG); the drawings of a product share one scale and one floor line, so equal centimetres look equal. The card and the large view show the whole sheet. A view that cannot be drawn yet **waits** and its card says why, first match: **Set up this view in Settings › Views** (its size is not confirmed; the sentence is a link to that view, in its set when the view is a set's own), **Waiting for shot N**, **Waiting for measurements: <names>**, **Too many lines to fit the sheet**. A waiting view is neither failed nor needs check, is not counted in "n to check" or the AI review, offers no Draw, Redraw or Approve, and starts by itself when what is missing arrives. |
| **Redo published drawings** (DS9, DS10, book `08D` §32 point 12) | Settings → Illustrator: one press brings the drawings of published products onto the present sheet, with no AI call and approvals kept. The button shows "n of m" while it works and then "<n> redone, <m> need attention", with one row per session left as it was and what it needs; pressing a row opens the session. Nothing is sent: a redone session says "Changed after publishing" until it is published again. |
| **Framing a drawing** (UCe, book `08D` §28.5, §29) | The drawing's large view (in the strip and in the form's AI review) has **Frame** while the drawing is to check, needs check or needs points: it opens the photo framing tool (Shape, Rotate and flip, straighten, crop handles, the same gestures) on the drawing alone, without its lines. **Done** stores the framing and recomposes the drawing at once (no AI call; lines and numbers are placed again on the framed drawing, sharp and level); **Cancel** changes nothing; **Reset framing** removes a stored framing. Place points, the measuring page, the exported WebP and Shopify show the framed drawing; a new drawing (Redraw, Use other) arrives unframed; framing a drawing of a published session counts as "Dimension drawing redrawn". |
| **Illustrator status** (UCb, book `08D` §27.1, §27.4–§27.6) | Settings → Illustrator → **Use the local drawing when the AI drawing cannot be made** (off; off = a drawing the AI cannot make fails and waits for Redraw). A drawing's card (and its large view) says **Waiting · n before it** / **Waiting · next** while its run is queued and **Drawing…** only while it runs; a tap that is accepted shows **Waiting…** at once, a refused one **Already drawing** / **Already waiting** for up to 4 s. An **illustrator pill** beside the research and writer pills (sessions list, labels list, session header): **Drawing…**, **Drawing waits · n before it**, **Drawings need you · n**, **Drawing failed** / **n drawings failed**; none when done. A one-time notice **Drawings ready for <SKU>** when a session's drawings finish (not when they end failed). |
| **Views never wait** (UCl, book `08D` §30.2–§30.3) | A drawing card with no drawing says what its shot is doing: **Waiting for shot N** only when the container is empty, **Preparing shot N…** while the photo in it has no ready preview, **Shot N is ready** with **Draw** when the photo is in place but will not be drawn by itself (automatic drawing off, a published session, or a photo whose drawing was cancelled). A view added (guide, set or template change) on a photo that already has an AI drawing gets that drawing with its own lines (a placing run, no new AI call; tried once per app run); on a photo whose latest drawing failed it shows **Failed** with that reason at once (Redraw). Every template change makes the illustrator look at that item type's sessions, as a guide save does; the start of the app looks at every session. |
| **Use another shot** (UCm, book `08D` §30.4) | Every drawing card except one being drawn (the strip, the large view, the form's AI review › Drawings) offers **Use another shot**: a dialog **Use another shot for <view>** lists the session's photos — Main first, then condition, then unreviewed, each in the session's order, never deleted ones — with the photo in use marked **In use**. The photo picked becomes that view's photo and is drawn at once by Draw's rule (its AI drawing in this session is re-placed for the view, else a new AI drawing), even with automatic drawing off or a published session. The choice is kept for that view and wins over its container (re-ordering or retaking does not change it; other views of the container follow the container); the card says **Shot chosen by you** and offers **Back to shot N**, which drops the choice and draws the container's photo again at once. Deleting the chosen photo or moving it to another session drops the choice by itself. Mac only (the phone shows the view's drawing as before). |
| **Guide length** (CR34, book `08D` §19) | A `decimal` or `decimal_list` field shown by a Dimensions guide: a length in centimetres. The form shows `cm` beside it, research answers it as a measurement converted to cm, the writer states it with `cm`, the drawing labels it in cm. |
| **Line placement and sum lines** (CR36, book `08D` §21) | In Settings → Dimensions a gap or named-spot line is drawn Outside (beside the piece, with extension lines) or Across (on what it measures); a gap line is Across by default, at a height in the opening (the card's "Drawn at", 50 % = the middle). "Sum of…" in a line's Measures draws the sum in cm of two or more dimensions as one line named "A + B"; the parts line's old "Show the total" became such a sum line at the update. |
| **Dimensions guide in Settings** (VA2, VA3b; book `08E`) | Settings → Dimensions, per item type: **Measurements** (which shop fields the type is measured for, their names and order) and one **Views** page per view. A view is a shot of the shooting template drawn as an **example drawing** (made by AI when the owner asks: about 3¢; or taken free from the view's kept drawing or a recent piece's drawing). The owner sets a view's lines up by hand on that drawing: drag across the piece (the ends jump to its edges; ⌥ stops that), pick what the line measures, adjust it in the Assistant's card. Every change saves by itself and ⌘Z undoes it. **As published** shows the drawing as a customer will see it, with the numbers of the latest piece of the type. With sets, the page shows a set's differences from the Original (added, changed, left out). **The assistant** (VA4b; about ½¢ per line it reads): a drawn line turns grey ("Assistant is reading the line…"), then the round Assistant's card shows its **proposal** in one sentence (Accept, or change any part first), **one question** (answer with a button, in your words + Enter, or "Set it by hand instead"; it may offer to add a missing shop field) or says it **can't tell** (pick the measurement yourself). Answers that wait raise the Assistant's badge and pill; it never opens by itself. When the assistant is off (offline, no OpenAI key, the day's spending limit, research not set up) the page says why and everything works by hand; Redraw example and Try on recent pieces are disabled. **Try on recent pieces** (VA5b; about ½¢ per drawing tried, free when the view has no line drawn by example): in the Views page header; tick recent pieces of the type that have a drawing of this view, "Try on <n> drawings", and the view's lines are placed on each piece's drawing as on a new piece (nothing of a piece is changed). Click a line that landed wrong: it turns red and a row names it; **Fix on the example** goes back to the drawing with that line selected, and the assistant reads it again knowing where it landed wrong (its answer is a proposal to accept or change). "As published" shows each result as the picture a customer would see. Results and marks stay until the view's page is left. |
| **Repeated parts** (CR34, book `08D` §19) | A guide line set up once (part name, side, optional total) that draws one segment per entry of a list field (Extensions `50, 50` → two 50 cm segments on one row). The spots call finds where each part starts and ends; Place points moves each part. |
| **Measuring run** (book `10I`; UCf, `10I` §Corrections after a work day 11–13) | Measure (the tape button, or the phone's Fill item properties) opens one run per session. It opens straight on **Dimensions** when the type's set fields (the rule fields) are filled — an AI suggestion counts, at any confidence; an invalid stored value counts as empty — and on **Properties** when one is empty or the item has no type; the count fields never force Properties, and a run already open keeps its page (a phone joining it, a field filled meanwhile: Continue moves on). Each view shows the **item's own drawing** with its lines where they are placed (any approval state; not a removed or failed one, nor one still being drawn), else the view's example. Both screens read the drawings again by themselves when the item's illustrations, a view's example or a view's lines change while the run is open (the old drawing stays until the new one has loaded). Run ids are seeded from the clock, so a restart never reuses one. |
| **The tape while measuring** (UCg, `10I` §Corrections after a work day 14–15) | While a measuring run is open (Mac popup or phone page) the app looks for the chosen tape all the time: it first takes a tape macOS already holds connected (no button press), else scans continuously and connects the moment the tape advertises, retrying after 1, 2, 4, 8 s and then every 8 s; it never shows "Away", "Not found" or "Connect failed" then, but **"Searching — press the tape's button"** (muted dot, no Health entry). Every Bluetooth step has a 10 s limit, so "Reconnecting…" cannot hang. Retry and Bluetooth coming back on re-read the Mac's Bluetooth state and forget stale handles. The Mac stays awake while a run is open. With no run open the tape behaves as before (fast phase, then one 10 s scan a minute). |
| **A flagged drawing with a line missing** (UCo, book `08D` §31) | A drawing whose check flagged it ("…differs from the photo") and that has a line without a place says both ("The drawing's position or size differs from the photo · Floor clearance to place") and offers **Place points** as its dark button, beside Approve (or Unapprove), Send back and the rest — in the strip, the large view and the AI review's Drawings section. Placing the points recomposes the drawing; its check warning stays until the next Redraw or Send back. Approving it with the line still missing is allowed: the **Publish window** then says "· 1 approved with lines missing" in its drawings line and offers **Check**. The size check compares the piece in its own box, not the AI's canvas, and counts the open spaces inside the piece (an X table's triangle) on both sides, so a right drawing of an open piece is no longer flagged; drawings flagged before keep their warning until their next check. |
| **Camera status** | `connected{name, link} · connecting{link} · busy{reason} · needs_action{reason, holder, message} · disconnected`; precedence in `10E` §Port changes. |

## The owner's standing product decisions (book `15`, `16_changelog.md`, `CLAUDE.md`)
- Rust/Tauri, no FastAPI, no Docker, no Python in the product (Python only as a sidecar for a
  demonstrated need; none exists). React + TypeScript + Vite + shadcn/ui; typed bindings generated
  from Rust. Design handoff rules in `docs/intention/evidence/design_handoff.md`.
- Capture One is an optional external editor for older sessions (NE20): addressed only while `editing_needed` holds,
  and then driven only through its AppleScript dictionary (H5). The app owns a Capture One
  session document (`<home>/Pictures/Session Manager` by default) and creates/repairs its recipes
  `PSM Preview` and `PSM Master`; the photographer may point it at another session (`10C` MC-26).
- Framing (crop/turn/straighten) is the app's job; development is the app's own (H3 as rewritten by `10K`); a
  Capture One photo is still framed from Capture One's full-size master. Master = 8-bit uncompressed TIFF,
  prepared in the background once a session is Ready (changelog 47, P69).
- The camera is Session Manager's: on cable plug-in the app takes the camera back from Capture One
  automatically (setting, default on): save document, ask Capture One to quit, claim USB, relaunch
  (`10E` MC-34, changelog 38). Capture One is never killed; no other process is ever killed. Live
  view is out of scope. The camera's own settings are never changed by the app.
- Shopify: custom app with client-credentials token (`09A` MC-23); condition photos go to the
  metafield `custom.damage_report` (MC-24); item type = product Type (changelog 42); new products
  get inventory tracking at a remembered location/quantity (changelog 45; app needs the scopes
  `read_locations`, `write_inventory`).
- Photos arrive approved; Deny deletes the RAW after the undo window; sessions list in creation
  order (changelog 46). Unreviewed photos publish after Main (changelog 44).
- Storage is a budget with Shopify as the archive (`10F`).
- Process: unattended phases, one automatic fix then triage, behaviour tests only, narratives for
  the owner (`docs/process/flow.md`).

## Book pending updates (the code is ahead; describe the code's behaviour)

| Topic | Code today | Book still says | Owner of the fix |
|---|---|---|---|
| Approve on arrival; Deny deletes the RAW after the undo window (P66, changelog 46) | `crates/core/src/services/review.rs`, `photo_denials` table, `StorageService` rule `denied` | `06` §Arrival "joins as unreviewed", §Classification "the RAW stays"; `01` H2 "bytes stay on disk" | orchestrator (STATUS 2026-11-11 19:15) |
| Unreviewed photos publish after Main; `ready` needs a main or unreviewed photo plus every preview (P64, changelog 44) | `mechanisms/status.rs`, `mechanisms/publish.rs::frozen_main` | `04` S-G and `07` §Publish N2 "unreviewed photos never publish"; `07` §Status rule 4 | changelog 44 recorded; chapters 04/07 not reworded |
| FTP password: 4 random digits (owner 2026-11-16; was 16 chars), shown again from the Keychain; "The Shopify client ID or secret is wrong" (P68) | `mechanisms/secrets.rs::ftp_password`, command `camera_ftp_password_get`, `core/error.rs` | `10E` R-I21 "32 characters … shown once"; `09A` "Shopify credentials rejected" | orchestrator (STATUS 2026-11-11 23:17) |
| 8-bit master, prepared in the background when Ready (P69, changelog 47) | `editing/capture_one/recipes.rs` (`bits: 8`), `services/prepare_masters.rs` | `10D` MC-28 "TIFF, 16 bits … rendered only when an output is needed" | orchestrator (STATUS 2026-11-12 05:15) |
| Research starts on "Arranged — next" or Run again, never on photo arrival; no `auto`, no quiet period (R11, 08B changelog 13) | `crates/research/src/runs.rs` (`arranged`, `run_again`), `crates/integrations/src/arranged.rs` | `08A` §5 "Start", "Quiet period"; `08B` MC-A6 event table and eighth prerequisite | orchestrator (08B changelog 14: the R11 plan's "supersedes" section is the rule) |
| Research fills only chosen fields (`fill_keys`); `excluded_keys` retired; prerequisite "no field chosen"; detailed condition derived from the filled levels (R11, R13; 08B changelog 12, 17) | `crates/research/src/rules/{confidence.rs (field_class), derived_condition.rs, run_rules.rs}`, `config.rs` | `08B` MC-A4 "Field class" (five classes), MC-A6 prerequisites; `08A` §6 "Other (visible) fields" | orchestrator (08B changelog 18: the R13 plan's "supersedes" section) |
| One stage-1 call over at most `observe_max_photos` photos; page text is a product extract; no Compare for a page listing another kind of piece; for designer and maker no page of the owner's shop is evidence (R11, R12) | `crates/research/src/{stages.rs, rules/photo_plan.rs, adapters/page_reader/extract.rs, rules/confidence.rs}` | `08A` §5, §6 row `high`; `08B` MC-A4, MC-A7 | orchestrator (08B changelog 14: the R11 and R12 plans' "supersedes" sections) |
| 09 amendment 2026-12-01 "find a product by its barcode in the shop": the Shopify search sends `productVariants` with `barcode:"…"` (Shopify's documented search field) but no capture of it exists; a failure costs only the barcode hits (CR17 SH5) | `crates/integrations/src/commerce/shopify/adapter.rs` (`barcode_query`, `item_find`) | the amendment states it as working | orchestrator: the try-out (CR17 step 3) confirms it |
| 08C §6 (1) "never a question" for Missing in text: the default mode is a note (CR17 WR3), but the setting still offers Ask; an owner who sets it to Ask after CR17 still gets questions | `crates/research/src/writer/config.rs` (`SafeguardModes::default`, `from_slot`) | `08C` §6 (1) "then a note, never a question" | orchestrator (`master_plan_corrections.md` §8 v9) |
| Book 11 rule 2 ("background jobs are kept only as long as they are useful") names jobs; the Capture One hook log (`capture_events`) is cleared after two weeks the same way (CR32 DB2 (d), `master_plan_corrections.md` §8 v18) | `crates/infra/src/sqlite/store.rs` `clear_finished` | rule 2's last sentence says so; the keep rules K1–K4 (a settled session = published and unchanged since) are only in DB2 (c) | orchestrator |
| Shopify credentials location | still `settings.json` (mode 0600) per master plan §3 | `12` says the same ("Keychain after the MVP") — consistent; noted so nobody assumes they are in the Keychain | — |
| 10E R-I25 late match: same session, ≤ 15 s, after the capture request (CR6·U1, LR) | `services/current_shot.rs::bind_exposure`, `sqlite/store.rs` `match_late_exposure`, `domain/camera.rs::LATE_REPORT_MS`, `direct/adapter.rs` (`requested_at`) | `10E` R-I25 "a late notification links to an already filed delivery" within the FIFO window, from any session | orchestrator (`master_plan_corrections.md` §5 LR) |
| 10J the phone's playout ≤ 150 ms and the `clock` text; reconnect when shown again (CR6·U3, PB, CK, RV) | `apps/desktop/src/phone/{playout.ts, clock.ts, socket.ts}`, `crates/integrations/src/phone/{clock.rs, ws.rs, client_stats.rs}` | `10J` §Architecture (Delivery): frames drawn as they arrive; PH5 lists no `clock` text | orchestrator (`master_plan_corrections.md` §5 PB, CK, RV) |
| 10G §11 rule 4 'a photo already placed keeps its place' = it keeps its **shot** (its slot is remapped to the same container's number when a change of rule renumbers; CR8 RU3) | `services/template_rules.rs::settle` (`remap`), `session_template_rules` | `10G` §11 rule 4 "keeps its place and framing" | orchestrator (`master_plan_corrections.md` §5 RU3, §8 v6) |
| 10G §12 rule 4 'once dragged in a set' = once the **Original's shots are reordered** in that set; a drag that only moves an added shot among the Original's shots keeps the set following the Original (CR10 RE1 amended) | `services/template_rules.rs::rule_shots_order_set`, `mechanisms/template.rs::sequences` | `10G` §12 rule 4 "once dragged in a set, that set keeps its own order" | orchestrator (`master_plan_corrections.md` §5 RE1 v7, §8 v7) |
| 10J LV-D24 (4) "framing opens on the quick picture at once": a framing saved **after** the photo arrived (an editor opened on the quick picture before) goes to the photo unless the photo's framing changed since the arrival (then refused "Framing changed on the Mac. Open Reframe again."); a reset there stores the photo reset's default framing (CR16 QF4 (d), QF5) | `crates/core/src/services/quick_framing.rs`, `held_framings` table | `10J` LV-D24 (4) names only "the framing set there is the photo's framing when the real picture arrives" | orchestrator (CR16) |
| 10J LV-D23 (3) "crop and frame on the quick picture" = once the photo's file has reached the Mac (≈ 1–5 s after the shutter on Wi-Fi); before that the waiting tile shows the quick picture and takes no tap (CR14 QP5) | `crates/core/src/services/arrival.rs` (the quick frame at arrival), `apps/desktop/src/phone/components/PhotoDrawer.tsx` (`canReframe`) | `10J` LV-D23 (3) "the person can crop and frame on the quick picture" | orchestrator (`master_plan_corrections.md` §8 v8) |
| 10J LV-D24 (2) "no second focusing" also holds for the Mac's own shutter (every app capture through the direct camera; the camera body's own button is the camera's) (CR15 SF4) | `crates/integrations/src/camera/direct/adapter.rs` (`FocusMemory`, `capture`) | `10J` LV-D24 (2) speaks of the person tapping to focus on the phone and the shutter | orchestrator (`master_plan_corrections.md` §8 v9) |
| 10J LV-D22 'holding live in the Preview' = the Preview's hold over the template (it shows no live): simplified view removes its TEMPLATE pill and the overlay bar's word (CR7·U1, SV4) | `apps/desktop/src/phone/components/Preview.tsx` (`simple`) | `10J` LV-D22 (1) "while holding live in the Preview" | orchestrator |
