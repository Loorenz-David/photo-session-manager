# Phase CR38_set_view_examples: A set's own view gets its example drawing

## What you can do now
A view that a set adds now works like any other view. Example: Bedside Tables, set "Quantity is 1", view "flat front" on Shot 3. **Make the example drawing** now makes the drawing; before, it did nothing.

The drawing is made from the photo that set shows for the shot. That is the set's own photo if you gave the shot one in that set, otherwise the Original's photo. For a shot the set added, it is that shot's own photo. Everything else on a set's view works too: the lines on the example, drawing a line and confirming it (the line stays in the set), **As published**, **Try on recent pieces**, **Use a drawing** and the assistant.

If the shot has no photo yet, the page now says so in words, and the message stays after the page moves to a new view. Original views on Original shots work as before.

## Try it yourself
On the work Mac, with its real data.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions → Bedside Tables → set "Quantity is 1" → the view "flat front" → **Make the example drawing**. After a few seconds the drawing appears. Settings → AI spending shows one small cost.
3. Draw a line on it and confirm it. The line stays on the set's view. The Original has no new line.
4. Open **As published** and **Try on recent pieces** on that view. Both open.
5. In the same set, add a view on a shot the set added (one with a photo). Its example drawing is made when you create it.
6. Add a view on a shot that has no photo yet. The page says: "The example drawing could not be made: this shot has no photo yet; add it in Shooting templates".
7. On an Original view of any item type, **Make the example drawing** works as before.

## Choices made for you
- An Original view placed on a shot that only a set has uses that shot's photo, because it is the only photo there. Nothing to change here.
- A view the app cannot find gets the same "no photo" refusal as before, not a new message. Nothing to change here.
- The free drawings offered for a set's view are its own saved reference and the newest pieces drawn on the same shot, as for Original views. Nothing to change here.
- The words for a missing photo are made in the window, so the app's internal message is unchanged. Say "change the no-photo words" to reword it.

## Not yet
- An Original view whose shot a set changed to its own photo is offered the same recent pieces as before.
- If you leave a shot out of a set after adding a view on it, that view's Make button says the shot has no photo yet, even though it has one. This is noted for a later fix.
- The phone still shows no drawings.

## Needs you
Nothing.
