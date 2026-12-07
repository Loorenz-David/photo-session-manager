# Phase CR21_instant_standard: sorting on the Mac is instant, and "Arranged — next" opens the next session at once

## What you can do now
On the Mac, Main, Condition and Delete (keys A, C and ⌫, the Stage buttons, swipe, the menu and drag) now show the moment you press them. The next photo opens straight away, and the delete toast appears at once. You can press several in a row without waiting: the Mac does them one after another in the background, in the order you pressed them. If the Mac refuses one (rare), only that photo goes back to where it was, with a short reason. The others stay done. ⌘Z and ⇧⌘Z also work at once, even while earlier presses are still being done.

"Arranged — next" now opens the Sessions page with the New session search at the tap, so you can type the next SKU straight away. A moment later "Arranged" (or "Arranged · AI research queued") confirms it.

Behind the scenes, the phone and the Mac now share one sorting rule and one change counter. Each screen refreshes at most once per change instead of several times. The phone works exactly as before. Every action writes one line with its time to the day's log.

## Try it yourself
On the work Mac (and the phone for step 4). Make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager-corrections
tools/release/release.sh --sdk <Sony SDK folder>
```
1. **Classify twenty photos fast.** Open a session with twenty or more photos. Press A, C and ⌫ quickly, one photo after another, without waiting. Every press shows at once, the next photo opens at once, and the delete toast shows at once. Then press ⌘Z twice: the last two photos go back where they were.
2. **A refusal.** (Rare in practice.) If a photo cannot be moved, it goes back with a short message, and the others stay.
3. **Arranged — next.** At the end of the session press "Arranged — next". The Sessions page and the New session search open at once; type the next SKU straight away. A moment later "Arranged" (or "Arranged · AI research queued") shows.
4. **The phone still works the same.** On the phone, classify and move a few photos. They show at once as before, and the Mac shows them too.
5. **Log check.** In the day's log, look for one `action.done` line per action, with its time in ms.

## Choices made for you
- **The fix round:** the first version could miss a change that arrived while a screen was refreshing for an unrelated reason, such as research or publish progress. That screen then stayed out of date until the next change. Now it always refreshes once more, and the phone's refreshing is exactly what it was before this phase.
- If the Mac refuses a move and you had already pressed Delete on that same photo behind it, the delete is dropped too, so the photo really goes back where it was. Say "keep the delete" to change this.
- ⌘Z on a press the Mac has not started yet simply cancels it. ⌘Z on one already sent waits until it is done, then undoes it.
- Presses you make are still carried out if you leave the session page before they finish. "Arranged — next" waits behind them, so the session is marked arranged only after your last sort.
- If marking the session arranged fails, you stay on the Sessions page with "Could not mark the session arranged: …" and are not taken back to the session. Say "take me back on failure" to change this.
- A photo not yet reviewed can now be sorted from the phone too (it used to be refused), because the phone and the Mac use one rule.
- A sort made on the phone now has the same undo name as on the Mac (for example "Approve 06" instead of "Move image").
- Publish progress and research progress still refresh the lists at each update, because they are not session changes.
- Restarting the app forgets which presses were already done. Nothing is waiting on either side after a restart, so nothing is lost.

## Not yet
- Reordering, moving, copying, dropping onto the template, framing, opening or switching sessions, starting a session, the template editor and the AI review page do not use the instant standard yet. They come next, along with moving the phone onto the same queue as the Mac.
- Small things noted for later: if the phone sorts a photo in the session you have open and you then press ⌘Z on the Mac, the Mac can for a moment show its own last photo put back before it corrects itself (well under a second). The commands that are not instant yet do not report their change number; they will when they join the standard.

## Needs you
Nothing.
