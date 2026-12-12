# MT3_phone_api — reviewer notes (non-blocking)

Notes never block (flow §5). Each: what, why it matters, where it should land.

## Review r1 (opus, 2026-12-12)

- **N1 · The "which drawing for this step" rule exists twice.** The Mac popup picks it in TypeScript
  (`features/measuring/StepDrawing.tsx`: the first card of the view with an illustration id, `illustration_render`,
  any failure → `reference_render`) and the phone route picks it in Rust (`phone/measuring.rs` `drawing`/`lines`). 10I
  §The phone wants both screens to show the same step. Two copies have already drifted (B1-1 of this review). Why it
  matters: every later change to drawings must be made twice. Destination: a later correction; one integrations
  function (session, view, line → file or reference) used by a Mac command and the phone route.
- **N2 · Removed illustrations: lines and drawing disagree, and the Mac shows the removed one.** `drawing` skips a card
  in state `removed` and serves the kept reference. `lines` does not skip it, so it returns the removed illustration's
  points, which belong to a different picture than the one served. On the Mac, `illustration_render` does not refuse a
  removed illustration (its drawing row is kept), so the popup still shows the drawing the photographer removed. Why it
  matters: MT4 draws the value over the line; on a removed view it would sit at the wrong place. Destination: MT4 (use
  the same choice for lines as for the drawing) and the N1 correction.
- **N3 · Socket counts can drift.** The ws `serve` loop tells the runtime about an open socket only when
  `Shared.measuring` is already set, and it ignores `phone_sockets`' result. A socket opened in the short startup window
  before `set_measuring` is never counted. A handles error at open loses the count. Either way, a phone that views the
  run with a live socket can be detached after 60 s. The window is milliseconds and handles errors are rare. Destination:
  backlog; count sockets in the phone server and let the runtime read the count when it is set.
- **N4 · Blocking work on the socket task.** `phone_sockets` takes the run lock and `refresh` reads the store (item,
  steps) inside the async `serve` function on a tokio worker, not in `spawn_blocking` as the routes do. This is cheap
  today. Destination: backlog.
- **N5 · A route name is string-matched inside the shared wrapper.** `routes.rs` `action_by` has
  `if route == "/api/phone/v1/tape/reconnect"` to skip `with_session` so the answer is exactly `{}`. This works, but a
  wrapper that branches on one route's text is easy to break silently. Destination: backlog (a parameter or a small
  wrapper variant).
- **N6 · A missing query parameter answers 400 before auth.** `properties`, `lines` and `drawing` use axum's
  `Query<…>` extractor, which runs before the token check. A request without the parameter gets axum's plain-text 400
  even with no token, where every other phone route gives 401 `{error}` JSON. Not reachable from the phone page.
  Destination: backlog (parse inside `api`/`file`, as `body` does for POSTs).
- **N7 · Two tests take shortcuts on their row's input.** C4(a) never closes or reopens a socket; GET does not depend on
  the socket, so the test still catches a stale snapshot. C6(a) checks each answer only as an object and never compares
  it with the Mac's snapshot for the same input, so a broken `/choose` would not be caught (the route was read correct).
  Neither is B2: each test fails on a wrong value, history step or close reason. Destination: none required; the MT3 fix
  may tighten C6(a) if it touches the file anyway.
- **N8 · `runtime()` unset answers `run_changed`.** Without `set_measuring`, `GET /measuring` and `/tape` answer 409
  `run_changed`, which is misleading. This never happens in production, because the desktop always sets it. Destination:
  backlog.

## Re-review r2 (opus, 2026-12-12)

- **N9 · The phone falls back to the reference only when the session drawing has no picture.**
  - The fix for B1-1 matches `Err(Error::IllustrationActionRefused)` only. Any other `illustration_render` failure still
    answers 500 `internal`, for example the drawing's PNG missing or unreadable on disk (`InvalidData`). The Mac popup
    (`StepDrawing.tsx`) falls back to the reference on any failure.
  - Reachable only with damaged app data.
  - Destination: the N1 correction. One shared drawing-choice function removes the asymmetry.
