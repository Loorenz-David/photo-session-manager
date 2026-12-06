# Phase CR22_instant_everywhere: the rest of your photo work on the Mac is instant, and the phone shares the same rules

## What you can do now
In an open session, reordering photos, dropping a photo on another session, copying, dropping a photo onto a shot, Split / Normal, every framing save, Reset and Apply framing now show the moment you do them. The Mac does the work in the background, one action after another. If it refuses one, only that one goes back, with a short reason. If you save the same photo's framing again before the last save was sent, only the newest is sent.

Opening a session you already opened since starting the app shows it at once. It reads again only if something changed meanwhile. A session you never opened shows its SKU and name in the header straight away. Starting a session for a saved item opens it as soon as it exists; if the item is linked to the shop, its shop values arrive in the background. The one case that still waits is a linked item whose type has set rules: the properties step waits for the shop, as you decided.

In Settings → Shooting templates, split, zoom, frame position, names, the orders, leaving a card out of a set or bringing it back, and a set's own name all show at the tap. On the AI review page, Looks right, Keep previous, Dismiss and Accept all show at once, and Next to review never waits. The phone works exactly as before. It now uses the same request numbers and the same "what to send next" rule as the Mac.

## Try it yourself
On the work Mac and the phone. Make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager-corrections
tools/release/release.sh --sdk <Sony SDK folder>
```
1. **Move fast.** In an open session, drag a Condition photo before another, drop one photo on a session in the Sessions panel, and in Compose switch a photo to Normal and back to Split. Each shows at once.
2. **Open a session twice.** Open a session from the list, go back, and open it again. The second time it is there at once.
3. **Start a new session** for a saved item. It opens as soon as it is made.
4. **A template set.** In Settings → Shooting templates, open a set, drag a card, leave one out and change a zoom. Each shows at once.
5. **The review page.** Accept and keep a few suggestions quickly, then press Next to review. Nothing waits.
6. **The phone.** Shoot, classify, move and reframe. It works as before.
7. **Log check.** In the day's log, each of these actions writes one `action.done` line with its time in ms.

## Choices made for you
- When you move the photo you are looking at to another session, the first photo of the session opens next, as before this phase. Say "open the next photo after a move" to change this.
- Framing saves of different photos also go one after another (one queue per session). Only saves of the same photo replace each other.
- Reset in Compose shows at once once the app knows your default shape (a moment after Compose opens). Before that, it shows when the Mac answers.
- The quick picture's Reset and the template's Back / Shift back still show when the Mac answers. They are not in the list of actions you asked to make instant.
- The memory of opened sessions holds the last eight. It lasts until the app is restarted.
- A refused template write goes back on its own. Other writes you made after it stay. "Use the Original's order" shows when the Mac answers.
- On the review page, decisions you make keep going after you close the page. If you reopen that item before they finish, they already show as decided.
- If reading a type's set rules fails while you start a session, the session opens without the properties step, as before.
- The phone takes the shared request numbers, "next to send" rule and "done" rule. Its resend, its 8-second limit and its reconnect stay in its own code, so nothing it does changed. Say "move the phone's whole queue onto the shared one" if you want that structure change later.

## Not yet
- Small things noted for later. None of them leaves anything wrong for good, and each corrects itself within a moment:
  - Leave a session and reopen it while your last presses are still being done: for that moment it shows those photos as they were before.
  - On the review page, after a refusal, a decision you made right after it can briefly show as undecided until the page reads again.
  - From before: if the phone sorts a photo in the session you have open and you then press ⌘Z on the Mac, the Mac can briefly show the wrong photo put back.
- Anything outside the photographer's flow (publishing, export, research runs, taking a photo, Capture One's own work, shop reads and writes, deleting a session, other Settings) still shows its real progress, as decided.

## Needs you
Nothing.
