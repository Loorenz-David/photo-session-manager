# Backlog: CR2_search_window (reviewer notes; none of them blocks)

- **CR2 reviewer r1 (note): which pages are "keepable" is decided by a second, different rule in the window.**
  - SL4 says a page is keepable when `nav_kind` = `Other`. `SearchWindow.tsx` `keepable()` checks hosts on its own:
    it blocks `google.com` and every `*.google.com` host. `nav_kind` treats `www.google.<any>` / `google.<any>` and
    `consent.google.<any>` as Google. They differ in two places. `https://www.google.se/search?q=…` and
    `consent.google.se` are keepable in the window but not by `nav_kind`. Google's other sites (`books.google.com`,
    `support.google.com`) are blocked in the window but are `Other` for `nav_kind`. C10(c) uses only `google.com` URLs,
    so it passes.
  - Why it matters: low today, because Google sends its country domains to google.com. A search page on a country
    domain would offer Keep link and ask the question. Fix: mirror `nav_kind`'s host rule in TS (or have the page event
    carry the kind). Route: production, small.
- **CR2 reviewer r1 (note): two §6 texts differ.**
  - The Keep link button's title reads "Keep this page's link in <label>". §6 says "Keep this page's **address** in
    <label>". The Settings → Research hint "Keep link in the search window saves the page's address here." is missing.
  - Why it matters: cosmetic (a hover title and a hint). No row tests them.
- **CR2 reviewer r1 (note): the window's `?url=` route parsing has no test.**
  - C6(a) renders `SearchWindow` with `initialUrl` directly. `searchRoute()` (what `main.tsx` uses) is tested only
    without `?url=` (a12). The reviewer checked the parse by hand: the Rust `search_route` output
    `#/search/7/12?url=https%3A%2F%2Fwww.pamono.se%2Fx%3Fa%3D1%26b%3D2` decodes back to the exact URL, and the Rust
    encoder matches `encodeURIComponent` byte for byte. C6(a)/C6(b) also do not assert the pinned photo; it is unchanged
    in the code.
  - Why it matters: if the regex ever broke, a link opened into a closed window would show "This search window could
    not open" with every test green. One `searchRoute` assertion would cover it.
- **CR2 reviewer r1 (note): removing `postMessage` from the popup stand-in changes what pages see.**
  - To pass C1(b)'s exact word rule, `page_popups.js` lost the stand-in window's no-op `postMessage`. A page that
    calls `window.open(...)` and then `.postMessage(...)` on the result now gets a TypeError, where before nothing
    happened. App access is the same either way: it was a no-op.
  - Why it matters: a dealer page with a popup flow could now throw in its own script. The C1(b) rule was meant to ban
    an app channel, not a harmless no-op name. Route: plan (word the rule as "no channel to the app").
- **CR2 reviewer r1 (note): a rule about which field applies sits in a command.**
  - `search_source_field` filters with "a Product-group definition needs an item type" inside the Tauri command.
    `search_keep_link` → `AttributesService::keep_link` does not apply it. So Keep link could write a field that the
    window says is not there (only reachable by calling the command directly).
  - Why it matters: low. H8 says commands stay thin. Moving the check into the service would keep the two paths the
    same.
- **CR2 reviewer r1 (note): two-finger pans read the view from the last render.**
  - `ZoomablePhoto` computes a wheel pan from `currentView.current`, which updates only when React renders. Two wheel
    events that land before a render both start from the same view, so one movement is lost. (Zoom uses a functional
    update and is not affected.)
  - Why it matters: possible slight stutter when panning a zoomed photo fast. Not seen live. Fix: functional
    `setView`, or update the ref straight away.
- **CR2 reviewer r1 (note): the live magnification probe was not run.**
  - The implementer could not drive the GUI in an unattended session. The API is grounded in the installed source
    (`tauri-2.12.5/src/webview/mod.rs:199–205` `inner()` returns the WKWebView, `:1857–1866` `with_webview`; the
    reviewer checked both lines). The owner's try-out step 1 is the first live check (`allowed=true` in the log).
