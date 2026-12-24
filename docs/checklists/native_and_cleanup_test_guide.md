# Test guide: the app's own photo engine and studio clean-up

What this tests: everything built in phases NE1–NE20 (the app develops RAWs itself, without Capture One) and SC1–SC12
(studio clean-up: rollers removed, background evened, set continued past its edges). Each phase's plain-language note
is in `docs/implementation/narratives/NE*.md` and `SC*.md`; this guide puts them in the order you will actually use them.

**Keep this guide current.** Any later change to these features (the engine, looks, clean-up, wide plate, framing past
the edge, the Development settings) updates the steps here in the same change. See `docs/guide/04_change_impact.md`.

How to use it: work top to bottom. Tick each box. When something is wrong, write one line in the step's **Notes**
and carry on; at the end, give the notes to Claude (see **Reporting a problem**). Part A takes about an hour; the
studio parts (B–E) are best on a real studio day.

---

## 0. Before you start (10 minutes)

- [ ] **Get a fresh build.** Ask Claude: "make a test build of feature/native-development". It appears as
  `~/Desktop/Session Manager.zip`. Quit the running app, unzip, and drag **Session Manager** into Applications
  (replace the old one). The build from 2026-12-22 (815fde69) is already on the Desktop, but later work goes on top,
  so take a fresh one on test day.
- [ ] **Back up the database** (it is small; previews are not needed). In Terminal:
  ```
  cd ~/Library/Application\ Support/com.loorenz.sessionmanager
  cp session_manager.db ~/Desktop/psm-backup-$(date +%F).db
  cp settings.json ~/Desktop/psm-settings-backup-$(date +%F).json
  ```
- [ ] **Shopify is real.** Publishing creates or replaces the real product. Use one test item, or leave publishing
  until the end of Part D.
- [ ] **What to have at hand:** the camera connected to Session Manager (Wi-Fi or cable, not Capture One's tether),
  tripod, the paired phone, the white set, two or three pieces (one with legs, one big, one small), rollers (any
  strong colour until the custom violet ones arrive; see `Rollers` in book chapter 10L), a table top for the
  perspective test, and the ColorChecker Classic for Part F (optional).
- [ ] Use the app with its normal data, on this Mac. Claude can then read the sessions, shots, logs and results
  directly.

**Notes:**

---

## A. First launch and the basics (no studio needed)

### A1. Who develops new sessions (NE15, NE20)
- [ ] Settings › **Capture One** › scroll to **Development**. "New sessions are developed by" reads
  **Session Manager**. If it reads Capture One, choose Session Manager.
- [ ] Quit Capture One. Quit and reopen Session Manager. Check which case you are in:
  ```
  grep -hE "editing\.(skipped|needed)" ~/Library/Application\ Support/com.loorenz.sessionmanager/logs/* | tail -1
  ```
  - `editing.skipped` → Capture One is no longer needed; it stays closed and Health has no Capture One line.
  - `editing.needed … unpinned_capture_one=true` → some older, unpublished Capture One photo still needs it, so
    Capture One opens. **This is expected** while old work is unpublished; it is not a failure.
- [ ] Settings › **Storage** shows **Capture folder** (`~/Pictures/Session Manager/Capture`). Choosing a folder inside
  the app's own data is refused with "Choose a folder outside Session Manager's own data". A change takes effect at
  the next start.

**Notes:**

### A2. A first native session (NE12, NE4, NE5)
- [ ] Create a new session for a test item. Shoot (or import) three photos.
- [ ] Within a few seconds each photo shows developed and framed by its template. Nothing says "Waiting for
  Capture One".
- [ ] The pill under the picture reads **Adjusted · NATIVE**. Without a look the picture is flat and low in contrast:
  that is expected until A3.
- [ ] In Finder the RAWs are in `<Capture folder>/<session folder>/`.

**Notes:**

### A3. Looks (NE10, NE11)
- [ ] Settings › **Looks** › **New look**, name it "Main shot".
- [ ] **Change reference photo…** → pick a typical photo. Switch **Before / After**.
- [ ] Under Light raise Contrast; under Colour lower Saturation a little; drag a Curves point. After each release the
  After picture updates.
- [ ] **Subject** tab: raise Exposure. **Background** tab: lower Saturation. Only the piece / only the floor changes.
- [ ] At the top, set "Main shots without a look" to **Main shot**.
- [ ] Settings › Shooting templates → a shot → its **Look** select → Main shot.
- [ ] Optional: **Match to an approved photo…** → pick an export of the same photo you liked ("Matched to an approved
  photo"). A picture of another photo is refused.
- [ ] Back in the session, new photos arrive with the look. Photos you never touched follow a look change.

**Notes:**

### A4. Adjusting one photo (NE9)
- [ ] Open a photo (C). Left panel › **Look** › **Adjust this photo…** Drag Exposure: the picture follows.
- [ ] Cmd+Z once undoes the whole drag.
- [ ] **Subject** → Contrast up (only the piece); **Background** → Saturation down (only the floor).
- [ ] The section shows an amber dot. **Back to look** removes the change and the dot.
- [ ] Select three photos, adjust one, **Copy to 2 selected**: the others match.
- [ ] **Save as look…** makes a new look; the photo looks identical afterwards.

**Notes:**

### A5. Perspective on a table top (NE17)
- [ ] A top-down photo of a table in a native session → C → **K** (or **4 points**). Drag the four handles onto the
  corners (arrow keys move 1 px, Shift 10 px). **Apply**.
- [ ] The top becomes a rectangle. If the proportions look off, K again → **Aspect**.
- [ ] Straighten, crop, Split still work. The grid tile shows it squared. Cmd+Z removes it in one step.
- [ ] A Capture One photo: **4 points** is greyed out.

**Notes:**

### A6. Export and publish (NE13)
- [ ] Frame one photo differently and change another's exposure. **Export** the session: files appear within a few
  seconds per photo, with your framing and adjustments. Export again: nearly instant.
- [ ] **Publish** the test item. The shop shows the app-developed photos.
- [ ] Change one published photo's exposure: the session shows as changed, and Publish replaces that one photo only.

**Notes:**

### A7. Older sessions (NE15, NE14)
- [ ] An older session still opens; published photos look as before.
- [ ] Right-click an older published photo › **Develop natively**: it warns that published photos will show as
  changed.
- [ ] Session list › **⋯** › **Develop this session natively** (on a test session only): the confirm sentence says
  how many photos change. Its photos come back developed by the app.

**Notes:**

---

## B. Studio set-up (first studio day, about 20 minutes)

### B1. Teach the app your roller (SC7, SC8)
- [ ] Put **one roller alone** on the set floor and shoot it.
- [ ] Settings › **Studio set** › Rollers › **Add roller kind (shoot it alone)…** → name, height in mm (measure it),
  choose that photo. The row reads **Calibrated**.
- [ ] Do the same for each different kind of roller.

**Notes:**

### B2. The wide plate (SC1, SC8, SC9, SC10)
- [ ] Open the session you will shoot in. Zoom the lens out fully and empty the set.
- [ ] Session **⋯** › **Take wide plate** (or Settings › Studio set › Wide plate). "Next shot is the wide plate…"
  appears above Main images. Shoot once.
- [ ] The line goes, **no photo is added**, the shot counter does not move, and the menu now says
  **Retake wide plate**.
- [ ] Phone: the drawer behind the Item button shows "WIDE PLATE · <time>". Tap **Retake wide plate**, then
  **Cancel**: the Mac follows each tap.
- [ ] Wait for the last photo to appear before pressing Take wide plate (a late photo could otherwise become the
  plate).

**Notes:**

### B3. Background white and outline (SC5, SC8)
- [ ] Studio set › Background › **Measure from the wide plate**.
- [ ] Wide plate › **Edit outline…**: drag the corners to the white set's edges, click an edge to add a point, Save.
- [ ] Decide **Even background** on or off (try both on the same photo in C3).

**Notes:**

### B4. Contact shadow (SC7), optional
- [ ] Shoot three photos of pieces standing **without** rollers.
- [ ] Studio set › Removing rollers › calibrate the shadow from those three photos. The line reads
  "Contact shadow: <strength> % · <width> px".

**Notes:**

### B5. Template clean-up switches (SC3, SC8)
- [ ] Settings › Shooting templates → each main shot → **Clean-up**: remove rollers on, replace outside the set on.
- [ ] For big pieces: **Frame beyond the edge** left/right 30 % (used in D2).

**Notes:**

---

## C. Shooting with rollers (the real test)

### C1. Shoot (SC6)
Shoot several items on rollers, each in these situations, and write the file names here:
- [ ] On the tripod, piece fully in frame: `__________`
- [ ] Hand-held: `__________`
- [ ] A close-up (piece touching two edges of the frame): `__________`
- [ ] A piece whose colour is close to the roller's colour: `__________`
- [ ] One photo classified as **Condition**: `__________`

Wait a few seconds after each photo: clean-up runs in the background.

**Notes:**

### C2. Look at each result (SC9)
For each photo: open it (C) › **Look** › **Clean-up** block.
- [ ] The sentence says what was done ("2 rollers removed (surrounding floor)", "Background evened",
  "Nothing to clean", "Not cleaned yet").
- [ ] Press **H**: every changed place is outlined with its method. Press H again to hide.
- [ ] Zoom in on each foot: the roller is gone, the leg stands on the floor, there is no visible patch, no gap, no
  stretched leg, and nothing outside the roller and the moved piece changed.
- [ ] Turn **Clean-up** off and on: the rollers come back and go again.
- [ ] A missed roller: **Mark roller**, drag a box over it. It is removed. The × deletes the mark.
- [ ] The Condition photo keeps its rollers (block greyed out). Move it back to Main: clean again at once.

**Notes (file name → what you saw):**

### C3. Background and set (SC5)
- [ ] With Even background on, the floor is even white from front to back; the piece's own shadow stays.
- [ ] Anything outside the set outline (a stand, the wall) is replaced by floor. The piece is never touched.
- [ ] **Even background** switch in the photo's Clean-up block, then **Use the studio setting**.

**Notes:**

### C4. "Check clean-up" (SC6, SC9)
- [ ] Any tile with **Check clean-up**: hover it and write the reason. Reasons are "roller near a part of similar
  colour", "change outside the zone", "no method available", "set outline unknown", "piece outline unsure".
- [ ] Open Publish: those photos are listed, and Publish still works.

**Notes (file name → reason → was the reason right?):**

---

## D. Framing and output with clean-up

### D1. Export a cleaned session (SC4, NE13)
- [ ] Export: each file has the rollers removed exactly as the editor showed.
- [ ] Publish one test item and check the shop photos.

**Notes:**

### D2. Framing past the edge (SC11, SC12)
- [ ] A big piece on the shot with 30 % margins → C. A light hatched band shows at the sides ("Continued from the
  set"). Drag the frame past the edge: it stops at the band's end.
- [ ] Export: the white set continues past the photo's edge; the piece and the original picture are untouched.
- [ ] Classify that photo as Condition: it asks to be re-framed. Export refuses the session and names the photo
  until you re-frame it.
- [ ] Phone: re-frame the same kind of photo. The band and the stop are the same.

**Notes:**

---

## E. Phone (SC10, NE17)
- [ ] The phone shows native photos, squared photos squared, and re-framing works.
- [ ] Wide plate arm/cancel from the phone (B2) works both ways.

**Notes:**

---

## F. Chart day (NE18, NE19), when the ColorChecker is at hand
- [ ] In a native session, shoot the chart under the studio light, filling about a third of the frame, no glare.
- [ ] Settings › Looks › Camera baseline › **Calibrate from chart…** → pick the photo → drag the four handles onto the
  outer corners of the 24 patches, starting at the brown patch, clockwise → **Measure**.
- [ ] Target: mean ΔE ≤ 2.0 and max ≤ 4.0. Write them: mean `____` max `____`.
- [ ] **Save as this camera's baseline**. Settings › Capture One › readiness shows the same figures.

**Notes:**

---

## G. Readiness and the two working weeks
- [ ] Settings › Capture One › **readiness card**: every photo develops · colour from the chart · speed on this Mac ·
  your approval of the look. It never switches anything by itself.
- [ ] After comparing about 30 items against what you expect, turn on your approval.
- [ ] Two working weeks on this Mac with real items. Only then take the app to the work PC.

---

## Things that are known and not bugs (as of 2026-12-22)
- Without a look, the native picture is flat and low in contrast.
- The photo editor's look list shows only the photo's current look; change looks through templates or Settings.
- Colour balance: set a zone's amount before its hue (a hue set at amount 0 jumps back to 0).
- A roller mark's × works only until the app restarts; the mark itself keeps working.
- On a plain white floor the wide plate may "have nothing to hold on to": then nothing outside the set is replaced and
  the photo is marked Check clean-up. How often this happens is one of the things this test measures.
- On a close-up, the piece outline can pick a hand instead of the piece.
- Portrait (camera on its side) photos have not been checked yet. Shoot one and note whether it is upright.
- Capture One's code is still inside the app; older sessions keep working.
- The full list of reviewer notes is in `docs/implementation/backlog.md`.

---

## Reporting a problem

Tell Claude in a new session, from this project folder. Each problem needs four things:
1. **Session name and file name** (e.g. "session Oak sideboard, DSC01234"). Claude finds the photo in the database
   from these.
2. **What you did** (the step number in this guide).
3. **What you expected and what you saw.**
4. A screenshot if it is about the picture (Cmd+Shift+4).

Example: "Step C2, session Oak sideboard, DSC01234: front-left roller still visible, the H outline shows nothing there."

Claude then reads, without you doing anything:
- the app's database `~/Library/Application Support/com.loorenz.sessionmanager/session_manager.db`,
- the logs `…/logs/psm.<date>.log`,
- the photo's RAW, previews (`…/previews/native-*`), clean-up decision files and exports.

Your photos stay on this Mac; they are never committed.

### Looking yourself (optional)
In Terminal, `cd ~/Library/Application\ Support/com.loorenz.sessionmanager/logs`, then:

| To see… | Run |
|---|---|
| Every clean-up step today | `grep "psm::studio" psm.$(date +%F).log` |
| Why a photo was or wasn't cleaned | `grep -E "cleanup\.(started\|candidate\|method\|done\|skipped)" psm.$(date +%F).log` |
| What a roller calibration measured | `grep "calibration\." psm.*.log` |
| Whether Capture One is still needed | `grep -E "editing\.(skipped\|needed)" psm.*.log \| tail -1` |
| Development and its errors | `grep -E "psm::develop\|ERROR" psm.$(date +%F).log` |

Reading the clean-up lines:
- `cleanup.candidate … verdict=accepted|rejected` lists each roller the finders saw, with its colour and shape score.
- `cleanup.done … status= reasons= found=` gives the result.
- `cleanup.skipped why=` explains a skip (for example a Condition photo).
- `calibration.roller … hue= band= min_sat= height_px=` is what the app learned from the roller photo. A narrow
  band and a strong `min_sat` mean the roller colour is easy to find.

### If the app misbehaves badly
- Quit and reopen; missing previews and clean-ups are redone at start.
- To go back to the backup from step 0, ask Claude: "restore the database backup from <date>". The database has two
  companion files that must go with it, so don't copy it over by hand.
- Health (in the app) names any photo the engine could not develop after eight tries.
