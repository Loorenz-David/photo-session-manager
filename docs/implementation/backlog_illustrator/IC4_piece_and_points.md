# Backlog — IC4_piece_and_points (reviewer notes; none blocks)

- **2026-12-08 r1 · the large view's Photo layout in tap mode is unverified in WebKit.**
  - `DimensionStage.tsx` now wraps the photo in an inline-block `.tap-surface` (`workspace.css`). The `img`'s
    `max-height: 100%` then resolves against a parent with no set height, so a tall (portrait) photo may not be capped
    to the stage and may be clipped by `.dimension-stage-body { overflow: hidden }`. The marker's `top: <y>%` is a
    share of the wrapper, which then may not equal the share of the image. The click itself is mapped on the image's
    own box (`toNormalised`), so the stored tap stays right.
  - Why it matters: on a portrait photo the dot could sit away from the spot the photographer tapped, or the photo
    could look cropped. jsdom computes no layout, so no test can see it. The owner's try-out on a portrait shot
    settles it. If it shows, give `.tap-surface` the stage's height (or size the image, not the wrapper).
- **2026-12-08 r1 · a tap while that photo's run is already open stores the tap but queues no correction.**
  - `illustration_tap_piece` stores the tap in the same transaction as `queue_illustrate_with`. That transaction
    refuses a second run of the same (item, photo) while one is queued or running (logged `queue_refused … busy`).
    The list marks every card of a photo with an open run `drawing`, and the button is hidden there, so this is
    reachable only in the short window before the strip reloads (for example a run queued by a framing save a
    moment earlier).
  - Why it matters: in that window the photographer taps, nothing redraws, and the day's count does not move. The
    tap is used by the open run only if that run has not passed its cut-out yet, otherwise by the next redraw. This
    is the implementer's recorded assumption (the same no-op as Send back). Answering "busy" from `tap_piece` would
    make it visible.
- **2026-12-08 r1 · PC5 says the cut-out identity holds `"tap": [x, y]`; the code holds millionths.**
  - `run.rs` writes `[round(x·1e6), round(y·1e6)]` because the research fingerprint refuses floats in a unit
    identity (`FloatInIdentity`; with floats every tapped run got stuck at its first unit, found by `IC4·C6(a)`).
  - Why it matters: master plan illustrator §5 PC5 and §4.10 should say millionths, so a later reader does not
    "correct" it back to floats and get stuck runs again. The guide row (`02_architecture.md`) already says
    millionths.
- **2026-12-08 r1 · "Tap the piece on the photo" from a card whose source photo has no preview opens an invisible
  tap mode.**
  - `DimensionsStrip` passes `photoUrl = null` when the source photo has no preview path. `DimensionStage` then
    shows the drawing (Photo is disabled), but `tapping` is true, so the first Esc only leaves that hidden mode.
  - Why it matters: rare (a drawn card always had a photo with a preview), and harmless beyond one extra Esc. The
    Send back button could hide "Tap the piece on the photo" when there is no photo to show.
- **2026-12-08 r1 · the plan's unit and review commands lack `--` before several filters (again, as in IC3).**
  - `cargo test -p psm-illustrate --test engine ic4_piece:: id1_clearing::` and
    `cargo test -p psm-testkit --test suite illustrator:: p01_storage_identity::` are refused by cargo ("unexpected
    argument"). They work as `--test <name> -- <filters>`.
  - Why it matters: every session that copies the command from the plan stalls once. Plans written by the
    orchestrator should write `-- <filters>` whenever they list more than one filter.
