# Phase CR2_search_window: the search window as the place to check what research found

## What you can do now
In the **Search this photo** window, web pages now zoom with the trackpad. Pinch to zoom in around your fingers, and move two fingers to move around the magnified page. This uses the Mac's own web view zoom, so pages still cannot reach the app. The photo on the right zooms the same way: pinch around your fingers, move two fingers to move a zoomed photo. Only the photo under your fingers reacts.

When you click a source link in the form (the AI pill's popup, the AI review tab or the research panel), it opens as a new tab of that item's search window, beside the item's photos. If the window is closed, it opens beside the item's first main photo, or the first photo not yet sorted when there is no main one. ⌘-click still opens the link in your browser.

**Settings → Research** has a new **Source link field**: pick the shop field where page addresses should go. Then, in the search window, **Keep link** in the address bar saves the current page's address there, with Undo. The first time you put something into the form from a page, the window asks once whether to keep that page's link. Shopify fields that hold a list of links can now be filled from the app.

## Try it yourself
1. Start the app from this branch, on your real data:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections/apps/desktop
   npm run tauri -- dev
   ```
2. Open a session's **Search this photo** window. On the Google page, pinch: the page zooms in around your fingers. Move two fingers: the magnified page moves. Pinch out to go back. In the terminal log you should see a line ending in `allowed=true`. Nobody has watched this on a real trackpad yet, so this step is the first live check.
3. Over the photo on the right, pinch: it zooms around your fingers. Move two fingers: the zoomed photo moves, and the page beside it does not react. A plain mouse wheel no longer zooms the photo; hold ⌘ or ctrl while scrolling, or click it.
4. Close the search window. In a researched item's form, open the AI review tab and click a source chip: the search window opens on that page, beside the item's photos. Click another source: it opens as a new tab. ⌘-click a third: it opens in your browser.
5. Open **Settings → Research**, choose your shop's sources field under **Source link field**, and save.
6. In the search window, on a dealer's page, select the designer's name and put it in. The window asks "Keep this page's link in …?". Press **Keep link**. Put in the manufacturer from the same page: no question this time. Open another dealer page and put something in: it asks again. On a Google page, **Keep link** is greyed out.
7. Open the item's form and check the sources field: each address is there once. Press ⌘Z to take back the last one.
8. To run the automated checks for this phase:
   ```
   cd ~/Desktop/Developer/Photo-Session-Manager-corrections
   cargo test -p psm-desktop --lib cr2_
   cargo test -p psm-core --lib source_link::
   cargo test -p psm-testkit --test suite cr2_source_link::
   cd apps/desktop && npx vitest run src/components/zoom src/features/search src/features/form src/features/settings
   ```

## Choices made for you
- A plain mouse wheel over a photo no longer zooms it. Two fingers now move a zoomed photo, so zooming is the pinch, ⌘ or ctrl with the wheel, or a click. Say "let the plain wheel zoom the photo again" to change it.
- Keep link is greyed out on Google's own pages (search results, Lens, the cookie page), because a search page is not where the information came from.
- Once the "keep this page's link?" question has been shown for a page, it counts as asked, even if you just let it disappear. Say "ask again if I ignored it" to change it.
- The window decides whether the field already holds a page's address from the form it has loaded. If the field is hidden in that form, Keep link still never adds an address twice.
- A link opened from research shows the site's name on its tab until the page reports its title.
- A field that holds one address is replaced when you keep a new page. A list of addresses gets the new one added at the end. The part of an address after "#" is ignored, so the same page is never kept twice.
- On computers other than a Mac, page zoom stays on the toolbar only. This matters only if the app is ever built elsewhere.
- To make the page safety check pass, a do-nothing piece of the popup helper for web pages was removed. It never gave pages any access to the app. A page whose own script used it could now show an error in that page.

## Not yet
- Nobody has tried the page pinch on this Mac yet. Step 2 above is the first real check.
- The form's large photo view and the previews of photos the AI mentions come in the next correction phase. They will use the same photo zoom.
- Small things were noted for later. The Keep link button's hover text says "link" where the agreed wording is "address". The settings row is missing its one-line hint. On Google's country sites (for example google.se), Keep link would not be greyed out. Google sends those to google.com today, so you should not meet this.

## Needs you
Nothing.
