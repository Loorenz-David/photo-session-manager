# Phase CR3_photos_while_checking: look at the photos while you check the form, and see where each AI value came from

## What you can do now
The photos in the form's left column now carry small numbers: 1, 2, 3… for the main photos (and the unsorted ones after them), C1, C2… for the condition photos. These are the same numbers the AI is given. Click a photo and it opens large on the left, from the edge of the window up to the fields. The fields stay exactly where they were. Pinch to zoom, move two fingers to pan, use the arrows to step through the item's other photos. Esc closes the large photo, and a second Esc closes the form. **Search this photo** has moved to the photo's right-click menu, next to **View larger**.

When research or the writer mentions a photo, you now see a small chip with that photo's number. Mentions appear in a suggestion's reason, a research step, "What research saw" and a writer note or question. Hover the chip and the photo appears beside the text, with the same pinch zoom. A step like "Read the marking on photo 1234" now shows a chip instead of the internal number, also for runs made before today.

Each AI suggestion's popup, and its entry in the AI review tab, now starts with where the value came from. It reads "From photos 2 C1", "From the label in photo 3", "From 3 listings" or "From the page you selected". For a value read from the photos, the shop listings that agree are moved behind a small **also on 3 listings** button. The AI that writes the reason is now told the value came from the photos, so it should say so rather than credit the web.

## Try it yourself
1. Start the app from this branch, on your real data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. Open a session that has been researched, and open an item's form. The photos on the left show small numbers in their bottom-right corner (1, 2, … and C1, C2, …).
3. Click a photo. It opens large on the left, and the fields do not move or shrink. Pinch to zoom, move two fingers to pan. Press the right arrow to go to the next photo: after the last main or unsorted photo it goes on to C1, and it stops at the last one. Press Esc: the large photo closes and the form stays open. Press Esc again: the form closes as usual.
4. Right-click a photo: you see **View larger** and **Search this photo**. Pick **Search this photo**: the search window opens on that photo.
5. Run research again on that item (Research → Run again). This run starts fresh, because the instructions to the AI changed. Open the AI popup of a value you can see in the photos, such as the number of extension leaves. It should start with "From photos" and the photo chips. **Check that those chips really are the photos that show the value** (see "Not yet" for why). Press **also on … listings** to see the agreeing shop pages. Read the reason: it should talk about the photos.
6. Hover a photo chip in a reason, a research step, "What research saw" or a writer question. The photo appears beside the text after a moment, and you can pinch to look closer.
7. To run the automated checks for this phase:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   cargo test -p psm-core --lib photo_numbers::
   cargo test -p psm-research --lib rules::
   cargo test -p psm-research --test engine -- cr3_mentions:: cr3_evidence::
   cargo test -p psm-testkit --test suite research::cr3_evidence_seam::
   cd apps/desktop && npx vitest run src/features/form src/components
   ```

## Choices made for you
- The photo numbers the AI sees are read when a research run starts working, and read again if the app restarts in the middle of a run. Each mention still points at the right photo either way. Say "keep the numbers from the very first start" to change it.
- "What research saw" now names a condition photo by its form number (C2) instead of "condition photo 2", which counted only the photos picked for the damage report. A photo you took out of the damage report still reads "photo no longer in the condition photos".
- The writer is given the note's photo mentions as their form numbers (for example "photo C2"), and a photo that has since been removed as "a photo".
- The transcription of a label is treated like the AI's other texts, so a photo it mentions becomes a chip too.
- When a suggestion is later lowered to "No longer supported", it keeps its "From …" line, because the value itself did not change.
- Writer texts, the condition grade worked out from other fields, and the older one-click AI fill record no "From …" line.
- The large photo stays open when you switch between the form's steps. In Customize mode it keeps the place it had.
- The large photo shows the adjusted preview when there is one, otherwise the camera original turned upright, otherwise the small thumbnail.
- In the "From …" line the photo chips are in form order. For values read from photos, the regular source list is hidden behind "also on n listings". For values from listings or a selected page, the sources stay listed as before.
- A chip is a small rounded pill with a photo icon and the number. The hover card is 400 pixels wide, with a 300-pixel photo.
- A step that used to say "marking photo 5 ignored" now says "marking index 5 ignored", so that no text names a photo by its position in a request.

Say what you would like different and it goes into the next correction.

## Not yet
- **The AI is not told clearly how to name the photos behind each value.** Its instructions ask it to name photos by their form number in its texts. For the "From photos" line, though, it must answer with each photo's position in the list it was sent, and nothing says so. Most of the time the two agree, but not always. If the AI mixes them up, "From photos 2 4" can point at photos that do not show the value. Step 5 above is the check. A one-sentence fix to the instructions is in the backlog.
- The large photo's buttons work with the mouse and trackpad. Tab does not reach them yet; Esc still closes the view.
- Reasons written by runs before today show as they were written: they have no chips and no "From …" line until research runs again.
- Nobody has tried this on the real trackpad and real data yet. Steps 3, 5 and 6 are the first live check.

## Needs you
Nothing.
