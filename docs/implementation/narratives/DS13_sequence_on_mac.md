# Phase DS13_sequence_on_mac: New session on the Mac goes straight on into measuring

## What you can do now
When you pick or create an item in New session, the window closes, the session opens, and the measuring popup opens over it on the
page that still has something to fill: Properties or Dimensions. When nothing is missing, the session just opens, with no popup.
On a New session run the last button reads **Open session**. It stays grey and says "Still needed: Depth" (or whatever is missing)
until the measurements that the sets and the drawing need are filled. Those steps say **Required**. The × always lets you out and
leaves the session open. The session's photo panel then shows **Dimensions to take**, which reopens measuring on Dimensions and
disappears once the values are there. The New session window no longer asks for the properties itself: they are on the popup's
Properties page, in one place.

## Try it yourself
You need an item type with a Dimension guide whose views have their sizes confirmed (Settings › Views, "Drawn at"), for example a
sideboard. This uses scratch data, not your real sessions.
1. Start the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. Press **New session** and pick (or create) a sideboard without measurements. The window closes, the session opens and the popup
   asks for what is missing: Properties first if a set field is empty, otherwise Dimensions.
3. Leave Depth empty. The last button reads **Open session**, is grey and says "Still needed: Depth". Depth's row says Required.
4. Press ×. The session is open and the photo panel's header shows **Dimensions to take** (hover it: "Still needed: Depth").
   Press it, enter the depth and press **Open session**. The popup closes and the button disappears.
5. Start **New session** again for the same item. It opens at once, with no popup.
6. The **Measure** (tape) button still opens the popup on Properties with "Continue to measure", and its last button reads **Done**,
   which is never grey.

The automatic checks for this part:
```
cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
npx vitest run src/features/measuring/__tests__/ds13_sequence.test.tsx src/features/workspace/__tests__/ds13_dimensions_to_take.test.tsx
```
Nobody has tried this by hand yet. The checks use a simulated Mac and shop.

## Choices made for you
Say which one you want different, and it can be changed.
- "Dimensions to take" sits in the photo panel's header next to the photo counts, as an action pill with a ruler. Hovering it names what
  is missing. Say "put it in the top bar" if you want it there instead.
- When the photo panel is folded into the strip, or while you compose a photo, "Dimensions to take" is not shown until you unfold.
  Say "show it in the strip too" if you want it there.
- From New session, Properties ends in **Open session** when there is nothing left to measure. From the tape button it keeps
  "Continue to measure", as before.
- If the Mac refuses Open session because a value is missing, the popup stays and names it, until the next change arrives.
- If starting the sequence fails, the session still opens and a message says why.
- The New session window no longer reads the shop itself. The Mac reads the shop's values before it decides the page. For an item type
  with no sets and no guide, it reads them in the background.
- "Required" also shows when you measure from the tape button, but there it never holds Done. On a list measurement only its first row
  carries the mark.
- "Dimensions to take" follows the session's view that the app already keeps, so opening a session costs no extra read.

## Not yet
- The phone's New session doesn't go on into measuring yet. That comes in the next phase.
- Nobody has watched "Dimensions to take" disappear in the real app after a value is entered. Step 4 above checks that.

## Needs you
Nothing.
