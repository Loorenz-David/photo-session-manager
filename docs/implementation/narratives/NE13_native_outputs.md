# Phase NE13_native_outputs: native sessions export and publish without Capture One

## What you can do now
A session the app develops itself can now be exported and published like any other. Each exported photo is developed
again from its RAW at full size, your framing and adjustments are applied, and the picture is saved as a JPEG once, with
the camera's make, model and capture time (never the location, never the lens line). Exporting the same photos again
without changes copies the saved files and develops nothing; any change to a photo's look, framing or the export size
gives a fresh file, so an old version is never sent. After a publish, changing one photo marks the session as changed
and the next publish replaces that one photo only; a new look version, or a change to a copy of the photo in another
session, leaves the published photos alone. When the disk runs short, the app's own helper files (subject masks) are
cleared before any Capture One master, and the mask of a published photo is kept.

## Try it yourself
About 8 minutes, with Capture One closed.
1. Make sure new sessions are native (from the previous phase). The settings file should contain
   `"development": {"source": "native"}`:
   ```
   open -e ~/Library/Application\ Support/com.loorenz.sessionmanager/settings.json
   ```
2. Open the native session you made last time, or create a new one and shoot or import a few photos.
3. Frame one photo differently, and change another photo's exposure in the Look section.
4. **Export** the session. Files appear in the export folder within a few seconds per photo, with your framing and
   adjustments. Export again: it is near-instant, because nothing is developed again.
5. **Publish** the item to the shop as usual. Check the product: the photos are the ones the app developed.
6. Change one published photo's exposure. The session shows as changed, and Publish offers to replace that one photo
   only.
7. Capture One was never opened.

## Choices made for you
- **Which engine made a file is kept in a small note beside it** and copied into the export's list of files. Say so if
  you would rather have it stored in the database.
- **The export shows the same progress words as before** while a native photo is developed; there is no special
  "developing" text. Say so if you want one.
- **A photo split into two halves is developed once per half.** Say so if this is too slow on large sessions.
- **A photo you never framed is framed by the template's default for its full picture.**
- **The storage screen does not yet show how much space the helper files take.** They are cleared when space runs out,
  but you cannot see their size. Say so if you want that figure soon.
- **The tests check the full-size development with the simulated engine,** which works at full size by design. The
  real engine's speed and quality are checked in the readiness phase.

## Not yet
- Perspective correction in exported photos, and the studio clean-up, come in later phases.
- Timings and the readiness report come in the next phase.
- There is still no Settings switch or session menu for the source; that screen comes later.

## Needs you
Nothing.
