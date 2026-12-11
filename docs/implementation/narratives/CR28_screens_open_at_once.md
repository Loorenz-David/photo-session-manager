# Phase CR28_screens_open_at_once: sessions open at once, and the log says how long every screen took

## What you can do now
Opening a session should now show its photos straight away. The app no longer waits for Capture One to switch folders, and it no longer queues behind other work for the app's data. When the app starts, it reads every session that is not published yet and keeps it ready in memory. A quiet background helper keeps that copy up to date as you shoot, sort and edit. Both the Mac and the phone show a session from this ready copy. When you open several sessions quickly one after another, the ones you skipped past no longer wait for Capture One. Capture One ends on the last one you opened. The app also starts loading a session's pictures as soon as you open it.

Every screen open now writes one line to the day's log: how long it took and whether it came from the ready copy. A line is also written whenever something holds the app's data for a long time, with what held it. That shows us what to fix next.

## Try it yourself
On the work Mac, make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager
tools/release/release.sh --sdk <Sony SDK folder>
```
1. Start the app and wait a few seconds. Open a session from the Sessions page. The photos should show at once. Capture One switches a moment later.
2. Open several sessions one after another, quickly. Each should show at once, and Capture One should end on the last one.
3. In a session, change the item's type in Details, or set a property that picks a different set of shots. Leave the session and open it again. It should show the new type and the new shot list straight away.
4. On the phone, open the Sessions screen, then open a session. It should be as fast as on the Mac.
5. After a working hour, send the day's log (Settings → Health → logs folder). The useful lines start with `screen.shown` (how long each screen took, and `from=kept` when it came from the ready copy), `view.read`, `store.slow` and `store.held_across`. A `store.held_across` line is something to fix next.

## Choices made for you
- **The ready copy is only used when it matches the latest change.** If anything changed since it was made, the app reads fresh data and rebuilds the copy in the background. To change this, say "show the kept copy even if it is a moment old".
- **Changes to an item now refresh its ready copy.** This was added by the one fix round: an item's type, SKU, title or property values were not updating the ready copy. Now every edit to them marks it out of date: in Details, the AI review, the search window, the properties step on the Mac and on the phone, and reading the item from the shop. Before the fix, changing a chair to a table could leave the old type and the old shot list showing. Nothing to say unless you still see an old value.
- **The phone's first page of open sessions is also made ready at start**, so the phone's Sessions screen is quick the first time too.
- **Newest sessions are made ready first** when the app starts; the Unassigned session comes last.
- **Deleting a session also removes it from the ready copy**, so it can no longer be opened from there.
- **The phone still checks its pairing on every request.** If the app's data is busy, the phone waits for that short check even when its page is ready. Making the check fully instant would change how pairing is secured, so it was left for later. If the log shows the phone's screens are slow behind a long `store.slow`, say "make the phone's pairing check instant".
- **The tests found nothing that holds the app's data while Capture One, the camera, the shop or the network works.** So far, only the work Mac's log can show such a case.

## Not yet
- The window's own memory of the Sessions page and Details comes in the next phase. So does a limit on how much it keeps.
- Published sessions are not kept ready. They are read when you open them, as before.
- No new picture sizes. Tiles still use the same thumbnail files.
- Small things noted for later; none leaves anything wrong today that you would normally see:
  - When the research reads the item again from the shop, it does not mark the ready copy out of date. If the product's type or title was changed in the shop since you picked it, the old one can show until the session's next change.
  - While you shoot, the background helper re-reads the session after each burst. Your log will tell us whether that costs anything.
  - A few tests compare answers more loosely than they could.

## Needs you
Nothing.
