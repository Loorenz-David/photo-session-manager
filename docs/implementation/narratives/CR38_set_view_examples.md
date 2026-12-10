# Phase CR38_set_view_examples: A set's own view gets its example drawing

*Planning draft (2026-12-10). The implementing session rewrites it when the phase closes.*

## What you can do now
A view that a set adds now works like any other view. Example: Bedside Tables, set "Quantity is 1", view "flat front"
on Shot 3. **Make the example drawing** now makes the drawing. Before, it did nothing.

The drawing is made from the photo that set shows for the shot:
- the set's own photo, if you gave the shot one in that set;
- otherwise the Original's photo;
- for a shot the set added, that shot's own photo.

Everything else on the set's view works too: the lines on the example, drawing a line and confirming it, **As
published**, **Try on recent pieces**, **Use a drawing** and the assistant.

If the shot has no photo yet, the page now says so: "The example drawing could not be made: this shot has no photo
yet; add it in Shooting templates." The message stays after the page moves to the new view.

Original views on Original shots work as before.

## Try it yourself
On the work Mac, with its real data.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Settings → Dimensions → Bedside Tables → set "Quantity is 1" → the view "flat front" → **Make the example
   drawing**. After a few seconds the drawing appears. Settings → AI spending shows one small cost.
3. Draw a line on it and confirm it. The line stays in the set. The Original has no new line.
4. Open **As published** and **Try on recent pieces** on that view. Both open.
5. In the same set, add a view on a shot the set added (one with a photo). Its example drawing is made when you create
   it.
6. Add a view on a shot that has no photo yet. The page says the shot has no photo yet.
7. On an Original view of any type, **Make the example drawing** works as before.

## Choices made for you
- The fix covers every place on the Views page that read a set's view the old way: the example's lines, As published,
  Try on, fixing a rule, the assistant and confirming a drawn line. They all failed the same way, so they are fixed
  together. Nothing to change here.
- An Original view placed on a shot that only a set has uses that shot's photo, because it is the only one there.
  Nothing to change here.
- The free drawings offered for a set's view are its own saved reference and recent pieces drawn from the same shot,
  newest first, as for Original views. Nothing to change here.
- The words for a missing photo are made in the window, so the app's internal message is unchanged. Say "change the
  no-photo words" to reword it.

## Not yet
- An Original view whose shot a set changed to its own photo is offered the same recent pieces as before.
- The phone still shows no drawings.

## Needs you
Nothing.
