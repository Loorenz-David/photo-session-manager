# Phase CR27_page_view: see a session as its shop page will show it

## What you can do now
In a session, press **G** (or the new grid button in the photo panel's top bar) and the panel turns into the page view. It is twice as wide and shows only the pictures that will go to the shop's gallery, two per row, in publish order: the cover first, then the other Main photos, then any photos you have not reviewed yet (they are published after the Main ones). Each picture shows its framing, and a split photo shows as its two halves, as the shop gets them. There are no headings, numbers, badges or buttons. Condition photos are left out. Clicking a picture shows it on the stage. Press **G** again for the normal view, where you reorder, sort and frame. The app remembers your choice in every session and after a restart.

## Try it yourself
On the work Mac, make the release first:
```
cd ~/Desktop/Developer/Photo-Session-Manager
tools/release/release.sh --sdk <Sony SDK folder>
```
1. Open a session with several Main photos (some framed, one split if you have one). Press **G**. The panel doubles in width and shows only the photos that will be published, two per row, the cover first, each cropped as it will be. Look at whether they line up and look good together.
2. Click a photo: it shows on the stage. Press **G** again: you are back in the normal view.
3. Hover the grid button in the panel's top bar: it says "Page view" with the key **G**.
4. Turn the page view on, open another session: it is still on. Quit the app and open it again: still on.
5. Open the Unassigned session: there is no page view there, and **G** does nothing.

## Choices made for you
- **The button's icon** is a small four-square grid, like the other panel icons. To change it, say "use a two-column icon for the page view".
- **Every picture sits in a square cell**, centred, so a tall or wide picture has empty space beside or above it. Tell us after step 1 if the shop shows pictures differently, for example "let each page cell follow its picture's shape".
- **The two halves of a split photo** are built the same way as the split's thumbnail in the normal view, so they match what you framed.
- **In the Unassigned session** the page view stays off, but your choice is kept and comes back when you open a normal session.

## Not yet
- Reordering, sorting or framing in the page view (they stay in the normal view).
- The page view on the phone.
- Small things noted for later; none leaves anything wrong for you:
  - With no shop connected, the page view says "The page could not be read." instead of showing the photos.
  - The upcoming "screens keep what they showed" work must also take in the page view's list.
  - One test reads the list again after a change but gets the same answer back, so it would not notice an old list being kept.
  - One photo-cutout test still fails on this Mac because macOS cannot load its built-in model. It has nothing to do with this phase.

## Needs you
Nothing.
