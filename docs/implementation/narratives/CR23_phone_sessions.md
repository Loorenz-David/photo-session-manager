# Phase CR23_phone_sessions: choose, leave and finish sessions from the phone, and the Mac follows

## What you can do now
When no session is open, the phone shows a Sessions screen. It has a search box at the top ("SKU, title or barcode") and the open sessions below it, newest first. Each row has a small cover, the SKU, the title and the photo count. Type part of a SKU, a title or the item's barcode number to find any session, including published ones. Tap a row and the session opens on the phone at once. The Mac window moves to the same session and shows "Opened on the phone", and Capture One switches only once.

"‹ 4412" at the top left takes you back to the list. When every shot of the template has its photo, the arrow at the bottom right becomes **Done**, in the same place and size. Tap Done to mark the session arranged, which queues research as the Mac's Arranged — next does. The search box then opens with the keyboard ready for the next item. The Menu starts with "Arranged — next" and "Sessions", which do the same as Done and ‹.

## Try it yourself
On the work Mac and the phone, with a few sessions made on the Mac. Make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager-corrections
tools/release/release.sh --sdk <Sony SDK folder>
```
1. **Finish with Done.** Open a session that has a template, then shoot every shot from the phone. After the last photo reaches the Mac, the arrow becomes **Done**. Tap it. The phone shows the Sessions screen with the keyboard up, the session is marked arranged on the Mac, and the Mac window goes to its Sessions page.
2. **Open another session from the phone.** Tap a row, or type part of its SKU, title or barcode number first. "‹ SKU" shows at once, the Mac window moves there with "Opened on the phone", and Capture One switches once.
3. **‹ SKU and back.** Tap "‹ 4412" at the top left. The phone shows the Sessions screen and the Mac goes to its Sessions page. Tap 4412 in the list: its photos show at once, because the phone has seen it.
4. **The Menu.** Menu → Sessions does the same as ‹, and Menu → Arranged — next does the same as Done.
5. **An archived item.** Tap a session whose item is archived. The phone goes back to the list with "Bring this item back on the Mac to shoot it".
6. **The Mac as before.** On the Mac, open a session, use Arranged — next and make a New session. Each works as it did.

## Choices made for you
- **Photo count.** A row's count includes Main, Condition and not-yet-sorted photos (everything not deleted). Say "count only Main photos" to change it.
- **Covers.** A row shows a cover only when its first Main photo has a small preview on the Mac. A shop-only item shows none, because the Mac does not fetch the shop's picture for the phone.
- **Search results.** A search lists at most 25 sessions, newest first.
- **Item not on this Mac.** If the Mac doesn't yet know whether an item is still on this Mac, it opens from the phone, as it does on the Mac.
- **‹ waits for photos.** ‹ and the Menu's Sessions wait until any photo you just shot of that session has been taken by the camera, then leave. That photo is never sent to Unassigned.
- **What Done counts.** Done counts a photo already arriving on the Mac, for example from the camera's own button, as taken. A photo your own press is still taking counts only once the camera reports it.
- **While a session opens.** Between your tap and the Mac's answer, the phone shows the session's last view, or empty tiles with the loading sweep. The shutter, the Menu and the photo actions are off until the Mac has opened it; ‹ works. Say "let the Menu open while the session is opening" to change this.
- **Refusals.** If the Mac refuses an open, ‹ or Done, the phone shows what the Mac has, with a short reason. A session that was deleted shows "That session is no longer on the Mac".
- **List updates.** The list reads again when the Mac reports a change, and "Show more" pages are folded back to the first page then.
- **A page that asks first.** When a Mac page asks before you leave it, "Opened on the phone" still shows, but the Mac window moves only after you agree. If you stay, the next navigation behaves as usual.
- **The Mac's open of an archived item** answers the same as before (nothing switches). The phone gets the refusal.

## Not yet
- Starting a new session from the phone (picking a Mac item or a shop product, New item, the set fields) and the barcode scan come in the next phase.
- Small things noted for later; none leaves anything wrong for good:
  - On a Mac with very large sessions, each search answer reads more than it needs and could feel slower.
  - If you click a session on the Mac and tap ‹ on the phone at the same instant, the Mac's open can be undone. The window then shows the Sessions page, which matches what happened.
  - The Mac's log calls an archived item's open "refused" even though the Mac behaved as before.
  - While a session is opening on a tethered camera (up to 8 seconds), the Menu button does nothing; ‹ works.

## Needs you
Nothing.
