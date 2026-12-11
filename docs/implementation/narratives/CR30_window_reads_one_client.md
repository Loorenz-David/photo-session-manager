# Phase CR30_window_reads_one_client: every screen of the window shares one memory, so reopening is instant

## What you can do now
The rest of the Mac window now works the way the Sessions page and the workspace have worked since the last phase. Settings, the conversations panel, the Labels box, the publish confirmation and progress, templates, Health, AI spending and the search window open at once from the second time on. Each then quietly checks for anything newer. When two parts of the window show the same thing, they now read it once and always agree. For example, the camera dot in the header and Settings → Camera show the same status, and the sessions panel and the Move… picker show the same list. When you save something, the screen shows the saved value straight away, with no extra reload. A built-in check now stops any future screen from reading data on its own, outside this shared memory.

## Try it yourself
On the work Mac, make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager
tools/release/release.sh --sdk <Sony SDK folder>
```
1. Open Settings, go to a session, then come back to Settings. It should show at once. Change a setting and save it: the new value should show.
2. Open the conversations panel, close it, then open it again. The second time it should be there at once. When Pricing sends a new message, it should show in the panel.
3. In a session press **G**, **G**, **G** (page view, normal view, page view). The page view should show at once the third time.
4. In Settings → Templates, change a template's preset (for example a card's Split). Then open a session that uses that template: the change should show.
5. Watch the camera dot in the header and Settings → Camera while you switch the camera off and on. They should always agree.
6. Open Health twice. The second time it should show the last numbers at once, then update.

## Choices made for you
- **Some data can change on the Mac without the app being told** (writer settings, saved research keys, phone pairings, stock, presets, the dimension guide, the helper log, typed searches). These screens show what they had, then read again every time they open. To change this, say "read those only once".
- **Things that were checked every few seconds still are** (take-back, the FTP address, free space, Pricing, publish activity), at the same intervals as before.
- **The Settings form takes a newer value from elsewhere only while you have no unsaved change in it**, so your typing is never overwritten.
- **"Add without a photo" in the template editor now shows the new container at once**, before the Mac confirms it.
- **A template change is remembered under that template's own item type**, even if you switch to another type before the Mac answers. Before this was corrected, an answer could end up under the wrong type, and one type's cards could then show under another.
- **One older test of the search window was made to wait for the photo** instead of checking at once. It failed about half the time because the window now loads through the shared memory, which takes a moment longer. The app itself did not change.

## Not yet
- The phone still reads as before. It moves to the same memory in the next phase.
- Small things noted for later. None leaves anything wrong that you would normally see for long:
  - The research pill in a session's header can show an old state after research finishes while you are elsewhere, until any session changes.
  - If you add a container, switch template types and come back before the Mac answers, the container is saved but shows only after you pick the type again.
  - When a shop's item type is spelled differently from its template (for example a different capital letter), some screens can show that template's older state until it is read again.
  - A shop session's cover, once fetched, still stays until the app restarts (noted in the last phase).
  - One older test of the split grid still fails now and then when the whole test suite runs. It has done so since November and does not come from this phase.

## Needs you
Nothing.
