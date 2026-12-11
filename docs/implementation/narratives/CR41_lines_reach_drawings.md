# Phase CR41_lines_reach_drawings: Line changes in Settings reach your drawings without a restart

## What you can do now
When you change a guide in Settings → Dimensions, the drawings of that item type follow within a few seconds. You no longer need to restart the app. This covers every change you can save there: moving a line, adding or removing a line, a dimension or a view, changing a view's shot, and every change to a set. It also covers lines you confirm or drag in the assistant. An unpublished drawing whose lines changed is redrawn on the drawing it already has. There is no AI call and no cost, and its approval stays as it was. Drawings whose lines did not change are left alone, and published sessions are treated exactly as they are after a restart today.

## Try it yourself
On the work Mac, with its real data, on your coffee tables.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Open an unpublished coffee table session whose "front side" drawing is ready. Note where Width's line is.
3. Go to Settings → Dimensions → Coffee Tables → "front side" and set Width's Side to Top.
4. Go back to the session. Within a few seconds, without restarting, its drawing shows Width on top. Its approval is as it was, and Settings → AI spending shows no new illustrator cost.
5. Set Width back to the bottom. The drawing follows again within a few seconds.
6. Open a published coffee table session. It shows what it would show after a restart today.
7. Optional: the app's log has a line `illustrator.guide_saved item_type="Coffee Tables" sessions=<n>`, once for each moment the app picks up your changes.

## Choices made for you
- **Changes are picked up together.** Several changes saved within the same few seconds are picked up in one go, so a drawing is redrawn once, with your last change. Say so if you want each change applied separately.
- **Every session of that item type is checked**, not only the ones the changed view appears in. Sessions whose lines did not actually change are left as they are and cost nothing. Say so if you want this narrowed.
- **A test detail with no effect on you:** the automatic tests give their wide sideboard an Extension value, so moving its Extension line visibly changes the drawing.

## Not yet
- Changing a set's conditions in Shooting templates still reaches a drawing only when that session changes or the app restarts.
- Importing a guide from outside the app reaches drawings at the next start.
- A published drawing is still not redrawn by itself. That is unchanged and by design.

## Needs you
Nothing.
