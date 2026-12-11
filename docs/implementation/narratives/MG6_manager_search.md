# Phase MG6_manager_search: The groundwork for finding pieces in Manager and correcting a wrong time

*(Draft from planning; the reviewer rewrites it at approval.)*

## What you can do now
Nothing new is on screen. Underneath, Session Manager can now search Manager's pieces by SKU or article number (from 3
typed characters, waking Manager if needed), recognise a Manager piece that is already on this Mac or in the shop,
turn a picked piece into a session item with Manager's SKU, its article number as the barcode and the link to Manager,
and ask Manager to mark a piece's photography time as wrong. Manager's preview photo and upholstery swatch are kept
only in memory while the search is open: never saved on the Mac.

## Try it yourself
With the local Manager running and the dev app set up as in MG2: New session still finds this Mac's items and the
shop's exactly as before, and time tracking works as before. The new search shows up in MG8.

## Choices made for you
- The shop's search is left as it is; Manager is the only new source. Nothing to change here.
- A piece counts as "the same" only when its SKU or barcode matches Manager's exactly (same letters, same case) and
  nothing contradicts. Nothing to change here.
- If a piece already has a different Manager link, it is kept (and logged) rather than replaced. Nothing to change here.
- If Manager answers a correction with something unexpected, the app says **Manager unavailable** and logs it. Nothing
  to change here.

## Not yet
- The "In Manager" group and the correction menu are MG8.

## Needs you
Nothing.
