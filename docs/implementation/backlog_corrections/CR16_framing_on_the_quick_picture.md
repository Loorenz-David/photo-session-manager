# Backlog: CR16_framing_on_the_quick_picture (reviewer notes; none of them blocks)

- **CR16 reviewer r1 (note): the Mac's stand-in editor sends the photo's revision as its next exposure revision.**
  - `ComposeMode.tsx` (the `save` option) stores each `exposureCompositionSet` answer as the revision of the next exposure
    save. Under QF4 (d) the answer is the **photo's** revision, but `QuickFraming::write` checks the next save against
    the **held** revision (which (d) raises by one). In a session whose container has presets, arrival bumps the photo's
    revision once more than the held one (`template_frame_unknown`), so they differ: a second save sent between the
    arrival and the workspace's switch to the photo (key repeat on a nudge, or a queued latest-wins save) is refused
    `409 composition_changed`, the toast "Not saved: …" shows and the editor snaps back one step. The phone is not
    affected (its editor sends once per opening).
  - Why it matters: the owner's try-out step 2 ("keep the editor open while the real picture lands") is exactly this
    window; the window is short (the workspace's refetch after `photo_added`), so it shows rarely. Route: production,
    next phase touching Compose (or a small follow-up): keep the held revision on the client as "sent revision + 1"
    after every successful exposure save (both (c) and (d) raise it by one), in the `save` option and the stand-in's
    reset; plan lesson: QF4 (d) should say which revision the next exposure save carries.
- **CR16 reviewer r1 (note): the carry-over is its own transaction after the arrival's.**
  - `ArrivalService` commits the photo, then `adopt_quick_frame` (CR14), then `quick_framing::carry` runs in a new
    transaction. A crash (or a `quick.carry_failed`) between them leaves the photo with its template framing and the held
    row with no `photo_id`; later exposure saves keep landing on the held row and never reach the photo.
  - Why it matters: H4 asks that resuming yields the same end state. The window is microseconds and the same shape as
    CR14's quick-frame adoption, so it is not a new class. Route: when arrival's quick-picture steps are next touched,
    run the quick frame and the carry-over in the arrival's transaction, or re-run the carry for rows with revision ≥ 1
    and no `photo_id` whose exposure's photo exists.
- **CR16 reviewer r1 (note): earlier tests changed beyond the plan's "none".**
  - `cr14_c2a` / `cr14_c2b` (strip QF3's new fields), `p01_storage_identity` (the table), 19 TS fixtures (`exposure_id:
    null`) and the CR14 workspace test (`framing: null`). All declared, all construction only; no assertion weakened.
  - Why it matters: nothing is wrong. Plan lesson (as CR15's): when a view or DTO gains a field, the planner greps the
    tests that compare it whole and lists them.
- **CR16 reviewer r1 (note): QF4 (b)'s "(a reset uses the start)" reads two ways.**
  - QF2 calls the shot's preset framing "the start"; QF7 and plan row C10(a) define the reset as `resetValues(frame,
    default_shape)` (the app's default framing). The implementer followed C10(a) (Assumption 1), so Reset on a quick
    picture gives the default shape centred, not the container's preset framing.
  - Why it matters: an owner may expect Reset to return to the shot's framing. Route: plan lesson (one name per
    framing); the narrative tells the owner how to ask for the other behaviour.
