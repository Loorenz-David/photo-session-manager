# Phase VA1_kit_and_shell: Settings in its new frame, with the shared parts every new page will use

## What you can do now
Settings opens in the frame of the design. The left column lists every category, each with a small `›`, and the
chosen category's page fills the rest of the window. Every page is still the one you know, unchanged. Capture One,
Camera, Export and previews and Shopify still share the Save button at the bottom and the "unsaved changes" question.
The others still save by themselves. The column can also slide to a second level (back row, title, item-type picker,
rows with counts). No category uses that level yet. Behind the screen, the design's shared parts are built once for
the pages that come next: buttons, the two selects, switches, menus, the page header with undo and "Saved", lists,
the canvas, dialogs. The round Assistant is mounted once for the whole window. It stays hidden until a page uses it.

## Try it yourself
On the work Mac, with its real data. No cost.
1. Build and open the app:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager
   tools/release/release.sh --sdk <Sony SDK folder>
   ```
2. Open Settings. Every category is listed in the same order as before, and each one opens its usual page. Research,
   Writer, AI spending and Illustrator are listed only when research is set up.
3. Make the window as small as it goes (about 924 × 640). Nothing is cut off at the right. A long page scrolls down,
   not sideways, and the left column stays where it is.
4. Open Labels, then use a label's "Pricing settings" link (or the one in the conversations panel). Settings opens on
   Pricing.
5. Look at every screen: there is no round Assistant button yet.
6. In Shopify, change a value and click Health without saving. The "Save your changes?" question still appears.
7. Save Settings. The "Settings saved" message now appears a little higher than before, at the bottom right.
8. Switch to the dark theme and open Settings again. Check that the column's hover and selected rows are easy to read.
   The design only gave light colours, so the dark ones were chosen during the build.

## Choices made for you
- The `›` beside each category is drawn by the style, so a category's name is exactly its label. Nothing to change.
- The old pages keep their own width with a margin at the left, instead of the old centred column. Say "centre the old
  pages" to change it.
- Messages ("Settings saved" and the others) now sit 80 px from the bottom on every screen, even while no Assistant
  shows, so they will never cover it. Say "keep messages low until the Assistant shows" to change it.
- The dark-theme colours of the new parts were chosen during the build. Say which row looks wrong to change them.
- On the new pages, text fields will save on Enter, when you leave the field, or after a short pause in typing. Esc or
  an empty name puts the saved name back. Say "save only on Enter" to change it.
- Undo will keep the last 40 changes of a page. A failed undo says "Not saved" and that change leaves the list. Say
  "keep a failed undo to try again" to change it.
- If several saves are running at the same time, the page shows "Saving…" until the last one finishes. It shows "Not
  saved" if any of them failed. Nothing to change.
- The Assistant will open when you select something on a page, or when you click its button or its small note. It
  never opens just because something is waiting. The note always names the newest waiting item. Nothing to change.
- While the Assistant's card is open, Esc closes the card first. A second Esc does what it did before. Say "Esc goes
  back even with the card open" to change it.
- The list rows of the new pages have no up/down arrows or "×" yet. Their pages will add them where needed. Nothing to
  change.

## Not yet
- No page is redesigned yet. Dimensions › Measurements comes next, then Views.
- The Assistant shows nothing until the Views page uses it.
- Nobody has looked at this in a real window yet: the automatic checks cannot see layout. Steps 3 and 8 above are the
  first look. If something looks off there, it is a style fix, not a change in behaviour.

## Needs you
Nothing.
