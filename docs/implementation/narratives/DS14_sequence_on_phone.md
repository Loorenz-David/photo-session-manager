# Phase DS14_sequence_on_phone: New session on the phone goes straight on into measuring

## What you can do now
When you pick or create an item in New session on the phone, its session opens and the phone goes straight to the page that still
has something to fill: Properties or Dimensions. When nothing is missing, you go straight to the camera view. The old page with the
set fields and its Start shooting button is gone.
On Dimensions the last button reads **Open session**. It stays grey and says "Still needed: Depth" (or whatever is missing) until the
measurements that the sets and the drawing need are filled. Those steps say **Required**, as on the Mac.
The ‹ button always lets you out to the camera view and keeps every value already saved. While something required is missing, the
item drawer shows **Dimensions to take**, which brings you back to measuring.

## Try it yourself
You need the phone paired, and an item type with a Dimension guide whose views have their sizes confirmed (Settings › Views, "Drawn
at"), for example a sideboard. This uses scratch data, not your real sessions.
1. Start the app on the Mac:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
   PSM_DATA_DIR=$HOME/psm-sheet-dev npm run tauri -- dev
   ```
2. Reload the phone page (pair it in Settings › Phone if this data has no phone yet). In New session, search for a sideboard without
   measurements and tap it, or create one. Properties or Dimensions opens on the phone.
3. On Dimensions, leave Depth empty. The last button reads **Open session**, is grey and says "Still needed: Depth".
4. Tap ‹. The camera view opens. Open the item drawer: the button reads **Dimensions to take**, with an orange dot. Tap it.
5. Tap Depth's value, type it, and close the keypad. Open session wakes up. Tap it: the camera view opens, and the item drawer's
   button reads **Fill item properties** again.
6. Try once more with another item, but tap ‹ while the keypad is still open. Check whether the number you were typing was kept. This
   is the one spot the automatic checks can't answer.

The automatic checks for this part:
```
cd ~/Desktop/Developer/Photo-Session-Manager/apps/desktop
npx vitest run src/phone/__tests__/ds14_sequence.test.tsx src/phone/__tests__/ds14_dimensions_to_take.test.tsx
```
Nobody has tried this on a real phone yet. The checks use a simulated Mac.

## Choices made for you
Say which one you want different, and it can be changed.
- ‹ on Dimensions now opens the camera view; it used to go back to Properties. So while a required dimension is missing, you can't get
  back to Properties on the phone, for example to correct the Shape: do that on the Mac, or fill the dimensions first. Say "let me go
  back to Properties on the phone" if you want a way back.
- ‹ does the same when you opened the page yourself from the item drawer.
- The drawer's button shows both the orange dot and the words. Say "only the words" to drop the dot.
- The New item page's own button still reads "Start shooting", although it now goes on into measuring. Say "rename it" if you want
  other words.
- "Required" also shows when you open measuring from the item drawer, but there the last button is **Done** and is never grey. On a
  list measurement only the first row carries the mark.
- If the Mac refuses Open session because a value is missing, the page stays and names it until the next change arrives.

## Not yet
- Trying it on a real phone, especially typing the last missing value (steps 5 and 6).

## Needs you
Nothing.
