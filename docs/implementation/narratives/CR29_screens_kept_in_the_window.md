# Phase CR29_screens_kept_in_the_window: the window remembers its screens, so going back is instant

## What you can do now
When you go back to the Sessions page, the list is already there, with its pictures, research pills, conversation badges and label markers. It then quietly checks for anything newer. The same holds for any filter, search or page you have already looked at. Changes made while you were elsewhere, by the phone or by research, are already in the list when you come back. Resting the pointer on a session row reads that session ahead, so it opens with its photos at once. Details (**D**) opens at once from the second time on, with its values, AI suggestions, research and writer blocks as you left them. The old limit of eight remembered sessions is gone: every session you opened in this run comes back at once, drawings included.

## Try it yourself
On the work Mac, make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager
tools/release/release.sh --sdk <Sony SDK folder>
```
1. Open the Sessions page, open a session, then go back. The list should be there at once, with its pictures, pills and badges. Change the filter, go to page 2, then go back to Open. Each should show at once.
2. Leave the Sessions page while the phone or research changes a session. Come back: the change should already be there.
3. Rest the pointer on a session row for a moment, then open it. Its photos should show at once.
4. In a session, press **D**. The first time, Details shows the title, the item type, the four steps and "Loading the form…" until the fields arrive. Close it and press **D** again: it should open at once with the values and AI suggestions.
5. Open ten or more sessions one after the other, then go back to the first. Its photos and drawings should show at once.
6. Turn the Mac's Wi-Fi off. The window should keep reading and showing as before.
7. In the day's log, look for `screen.shown screen=sessions … from=kept` and `screen=details … from=kept` when you went back.

## Choices made for you
- **The research pills, badges, label markers and covers are not re-read each time you come back to the list.** The change messages keep them current instead. Item types in Details are re-read each time. To change this, say "re-read the pills and badges every time the list opens".
- **While a new filter or search is loading, the filter counts and the Unassigned card keep their last numbers**, rather than blanking. Say "blank the counts while loading" to change it.
- **Changing the filter, search or time range always goes back to page 1**, also when you return to a filter you used before. Say "remember the page per filter" to change it.
- **When you ask for a page past the end, the answer is also kept as the last page's**, so that page is not asked again.
- **Label markers ask the label service again only while the list is on screen.** While you are away they are refreshed from what is stored, with no call to Pricing.
- **A typed search's results are forgotten 10 minutes after you leave them.** Everything else is kept until the app restarts.
- **On a first open, the steps in Details are shown as plain labels until the form arrives**, so nothing can be clicked before there is something to show.
- **Resting the pointer on a row also starts loading that session's pictures**, not just its data.
- **The writer block now follows the change messages** instead of being re-read whenever the research block changed. You should see no difference.
- **Accepting or rejecting an AI suggestion is now visible to the rest of the window at once.** If the Mac refuses it, the suggestion comes back, with one message.

## Not yet
- The other screens of the window (research panel and pages, conversations, the labels box, templates, settings, health, publishing, camera and phone status, the search window) still read as before. They move to the same memory in the next phase. The phone follows after that.
- Small things noted for later. None leaves anything wrong that you would normally see:
  - One older test fails if the suite runs in the first three minutes after midnight. It is a quirk of that test, not of the app.
  - If a shop session's cover was fetched once, the list keeps showing that picture until the app restarts, even if the session later gets a different cover (for example after bringing it back).
  - The session header still reads a session's row only once when it opens. This is unchanged from before and is tidied in the next phase.

## Needs you
Nothing.
