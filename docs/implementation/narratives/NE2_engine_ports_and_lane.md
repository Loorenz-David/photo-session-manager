# Phase NE2_engine_ports_and_lane: the one queue every photo's development will go through

## What you can do now
Nothing new on screen yet. This phase builds the single queue the app's own photo developing will run through. It serves work in your order: what you are adjusting right now, then the pictures on screen (top to bottom), then new arrivals, studio clean-up, exports and publishes, and background work last. If you move a slider three times quickly, only the last setting is developed. A picture that is already out of date when it finishes is thrown away and never shown. Arrivals and exports are written down in the database, so a crash never loses them and they run exactly once after the restart. Only one full-size render runs at a time, so the engine stays within 4 GB of memory. After a macOS update, Health says so once, and nothing is re-developed because of it.

## Try it yourself
1. Open Terminal in the repository folder.
2. Run:
   ```
   cargo test -p psm-testkit --test suite -- native::ne2_lane::
   ```
3. All 19 lines end in `ok`. They cover the serving order, "latest wins", work surviving a crash, the one-full-size-render rule, the memory limit, the macOS-update message and a Mac with no engine.
4. Open the app as usual. Nothing looks different, except that Health may show "Photo engine: This Mac cannot develop photos". That is expected until the next phase connects Apple's engine.

## Choices made for you
- A picture on screen without a known position in the list is developed after the ones with a position. Say "serve those first" to change it.
- The memory estimate counts 36 bytes per pixel, so one full-size export from the camera takes about 2.2 GB and two at once would go over 4 GB. A single render that alone would go over the limit fails with an error instead of waiting forever. Say "use a different memory estimate" to change it.
- Arrivals, exports and anything else written down in the database are never skipped, whatever their place in the queue; only quick on-screen work is replaced by newer requests. Nothing to decide.
- Only the arrival-development job runs in this phase. Analysis and studio clean-up jobs wait for their own phases. A job that fails is retried later with the app's usual waiting times. Nothing to decide.
- The engine version, decoder and Vision name are recorded the way the book describes, and the macOS build is kept so the next launch can compare. Nothing to decide.

## Not yet
No picture is developed for real yet. Apple's engine arrives in the next phase. Saving developed previews on disk, the editor's sliders, exports from the app's own development and studio clean-up all come in later phases. One older storage test has been failing since the previous phase because it does not yet know that phase's four new tables. That is a one-line fix outside this phase, and it is passed to the coordinator.

## Needs you
Nothing.
