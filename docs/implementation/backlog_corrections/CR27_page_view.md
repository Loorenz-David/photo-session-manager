# Backlog: CR27_page_view (reviewer notes; none of them blocks)

- **CR27 reviewer r1 N1 (note, route: production; destination: any later publish or workspace phase): without a shop
  connected, the page view says "The page could not be read."** `publish_page_photos` answers `NoIntegration` when
  `App.publish` is absent (it exists only with a commerce adapter), although `page_photos` needs nothing from the shop
  (it reads local photos through `frozen_main`). Why it matters: H6 keeps the photography workflow usable with no
  commerce configured; a photographer without a shop sees an error where the gallery order could be shown. Either make
  the read independent of the adapter or hide the page view while no shop is connected.
- **CR27 reviewer r1 N2 (note, route: plan; destination: CR29_screens_kept_in_the_window): the page view reads
  `publishPagePhotos` in its own `useEffect`/`useState` (`features/workspace/PageView.tsx`).** E14's third amendment
  (book 11, after CR27 was built) puts every read of the window, publish included, through the one TanStack Query
  client, with a suite check that refuses screens reading around it. Why it matters: CR29 must list this read (keyed
  by session, invalidated by the photo change messages) or its check will refuse the page view.
- **CR27 reviewer r1 N3 (note, route: verification; destination: any later phase touching the page view):
  `cr27_c5c` answers the second read with the same ids as the first (`[M1, M2, M3, U1]`, as the plan's row says).** The
  call count proves the re-read; the grid check would also pass if the view kept the first answer. Why it matters: a
  regression that re-reads but ignores the new order would pass. A second answer in another order (e.g. `[U1, M1, M2,
  M3]`) closes it. Lesson for plans: a "read again" row should change the answer.
- **CR27 reviewer r1 N4 (note, route: owner try-out; destination: orchestrator): the page cells are squares; a framed
  picture is centred and fitted inside (`.tile-composed`, contain), so 4:5 or 3:2 pictures show bands beside or
  above them.** The book asks "is it correctly aligned to one another, does it look good?"; jsdom cannot see this.
  Why it matters: if the shop's gallery shows pictures at their own ratio, the owner may want cells that follow the
  picture's ratio. The narrative asks the owner to look.
