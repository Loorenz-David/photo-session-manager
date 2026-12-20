# Phase NE4_shadow_previews: the app quietly makes its own preview of every new photo, beside Capture One's

## What you can do now
Shoot or import as usual. Nothing changes in how you work: Capture One still makes the Adjusted preview, the master and every export. A few seconds after each photo arrives, the app also develops the RAW itself in the background, at the lowest priority. It saves a native preview and a small thumbnail next to the photo's other previews. Each photo keeps its own record of how it was developed. When that changes (for example a session-wide exposure change), the app makes a new preview, and it deletes the old one only after the new one is saved. Exports are byte-for-byte the same as before, and if the app is closed or crashes mid-way, the missing previews are made again on the next start.

## Try it yourself
1. Start the app and shoot or import two photos into a session as usual. Everything should behave as before.
2. In Finder, open the previews folder and look for files whose names start with `native-`:
   ```
   open ~/Library/Application\ Support/com.loorenz.sessionmanager/previews/
   ```
   Type `native-` in the Finder search box and choose "previews" as the place to search. You should see one preview and one `-thumb` file per photo, made a few seconds after each photo arrived.
3. Open one. The photo is in neutral colour, because there is no look yet. The next phase shows it inside the app.
4. Optional: delete one of those `native-` files, quit the app and start it again. After a few seconds the file is back, under the same name.
5. To stop these background renders, quit the app and add this to `settings.json` in the same folder, then start again:
   ```
   "development": {"shadow_previews": false}
   ```
   A switch in Settings comes later.

## Choices made for you
- The thumbnail is 640 pixels on its long side, like the app's other thumbnails, and both files are saved as JPEG at quality 90. Say "make the native previews smaller" or "higher quality" to change it.
- The app remembers each photo's camera and size after reading the RAW once, so it does not read it again. Nothing to decide.
- The missing-file check runs when the app starts and whenever the photo engine becomes available. Nothing to decide.
- Turning the switch off takes effect at once for new photos and for renders not yet started; no restart is needed. Nothing to decide.
- If the photo engine is not available at all, a waiting render is marked failed instead of being retried. Any other engine error is retried, every minute at most, until it works. Say "give up on a photo after a few tries" to change it.
- A photo that has just arrived waits for its fingerprint (the RAW's checksum) before it is developed, so a render is never made from an unidentified file. Nothing to decide.
- An old photo, from before this phase, gets its development record the first time the app looks at it. It is "pinned" (left alone) if it was already published, and "following" otherwise. Nothing to decide.
- A copy of a photo in another session gets its own record and its own preview file. It never shares one with the original. Nothing to decide.
- The `development` block in `settings.json` accepts only `shadow_previews` (true or false) and `source` (`capture_one` or `native`). For now nothing reads `source`. Nothing to decide.

## Not yet
- The app does not show the native preview anywhere yet. The next phase adds the Native / Capture One tag so you can compare them.
- Looks, per-photo adjustments and pinning come in later phases.
- Some photos get no native preview yet: photos taken before this update, copies made with "Copy to session", brought-back photos, and photos that arrived before the photo engine was ready. They get one once those later phases develop them. If you notice a photo without a `native-` file, that is why.

## Needs you
Nothing.
