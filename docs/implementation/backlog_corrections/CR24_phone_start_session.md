# Backlog: CR24_phone_start_session (reviewer notes; none of them blocks)

- **CR24 reviewer r1 N1 (note, route: production; destination: the phase that adds a second commerce adapter, or any
  phase touching `session_actions::start`): `start` decides "linked to a shop product" with the literal
  `item_link(item_id, "shopify")`.** `session_actions.rs` (`start`, `StartFrom::Item`) names the platform instead of
  the configured integration's kind (`integration(h)`, which the same module already reads). Not an H7 breach (the
  integrations crate is adapter-side, and `lib.rs` has the same literal), but a second shop adapter would silently never
  refresh a Mac item's shop values at start, and never await them when the type has sets. Fix: look the link up under
  `integration(h)` (or any link the item has).
- **CR24 reviewer r1 N2 (note, route: production; destination: next phone phase): the phone's item search queues cover
  downloads for hits it then throws away.** `GET /items/search` calls `session_actions::search_items`, which runs the
  Mac's `request_covers(CoverSource::Search, …)` for every hit **with a session** whose picture is pending; the route
  then drops exactly those hits (SX8: they are found as sessions). Each pause in typing on the phone can start
  background picture downloads for rows the phone never shows. Why it matters: LV-D26 (7) "nothing that slows either
  side". Fix: a `search_items` variant (or flag) that skips the cover request, used by the phone route.
- **CR24 reviewer r1 N3 (note, route: production; destination: next phone phase): ‹ does nothing while a start is
  unanswered (Assumption 6).** PS6 says ‹ → `leave`; while the target is `STARTING` the tap is ignored. A shop product
  whose type has sets waits for the shop's read (SH1) before the answer, so on a slow shop the person cannot back out
  for seconds. Not wrong (there is no session to leave yet), but worth a decision: queue a `leave` after the start (it
  would leave whatever the start opens), or keep it inert.
- **CR24 reviewer r1 N4 (plan lesson, route: plan; destination: coordinator, §4.22 registry): the registry names
  `rule_keys(h, session_id)`; the code has `rule_keys(h, item_type)`** (the Mac command's argument, moved unchanged as
  SX8 requires; `fields(session_id)` resolves the type). Update §4.22 so later plans cite the real signature.
- **CR24 reviewer r1 N5 (plan lesson, route: plan; destination: coordinator, later plans with shop fixtures): C1(c)'s
  fixture needed the fake shop to match an exact barcode** (SH5's adapter behaviour), and `crates/testkit/src/
  fake_commerce.rs` was not in U1's Files. The implementer disclosed and grounded it (SH5). A row whose fixture relies
  on a fake's search semantics should name the fake's file, or state that the fake already behaves that way (checked).
