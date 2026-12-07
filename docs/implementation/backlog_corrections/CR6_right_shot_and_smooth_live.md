# Backlog: CR6_right_shot_and_smooth_live (reviewer notes; none of them blocks)

- **CR6 reviewer r1 (note): `emit_stats` itself is reached by no automated test.**
  - C7(a)/(b) prove `stats_event_fields`. In the stub build `LiveRunner` never streams, so the C++17 fix in
    `live_runner.cpp` (`Fields window = stats.window(now, final);` then `stats_event_fields(…, window)`) is checked by
    reading only. The plan accepted this.
  - Why it matters: the bug it fixes was invisible in tests before, too. Route: the orchestrator checks, in the owner's
    next measured log, that `liveview.stats` lines carry `window_ms= pulls= … final=` (the `final=true` line included).
- **CR6 reviewer r1 (note): `cr5_c7c_time_hidden_is_reported` changed, and the plan did not list it.**
  - The handoff discloses it as an RV1 change: the page is shown again over an open socket and the fake Mac stayed
    silent for 4 s, so RV1 now replaces the socket. The test gains one Mac message; its assertion is unchanged. The
    change is correct.
  - Why it matters: the plan named only `lv3_socket.test.ts` for this kind of change. Route: lesson for the planner (when
    a rule changes socket liveness, search every test that hides and shows the page).
- **CR6 reviewer r1 (note): only the real-camera helper reports `build=`.**
  - HC2 is in `camera_discovery.cpp` (SDK backend). The stub helper's `sdk.init` (`sdk_stub.cpp`) has no `build=`
    (implementer assumption 7).
  - Why it matters: the guide's release check ("`sdk.init build=` matches the build") works only on an SDK build, which
    is the only one with live view. Route: backlog; add it to the stub only if a test build ever needs the check.
- **CR6 reviewer r1 (note): `CRLAB_BUILD_ID` is a CMake cache value.**
  - `tools/sidecar/build.sh` passes it on every configure, so its builds are right. A direct `cmake --build` on a
    folder configured earlier keeps the earlier id.
  - Why it matters: `build=` could name an older commit if someone skips `build.sh`. Route: backlog.
- **CR6 reviewer r1 (note): `refresh_sidecar_copy` now runs when no camera support is installed.**
  - To report `not_installed`, `runtime.rs` now calls it in that case too. It hashes the bundled helper and returns
    without touching any file.
  - Why it matters: a hash of a few MB at each helper start; harmless. Route: none, unless start-up time shows it.
- **CR6 reviewer r1 (note): the "refreshed at every start" suspicion is still open.**
  - Planning suspected that the installed helper copy is signed ad hoc, so its bytes never equal the bundle and it is
    copied again at every start. CR6 adds the line that shows it (`camera.helper_copy state=`) and changes nothing else.
  - Why it matters: harmless (one copy and one signature per start) but worth knowing. Route: the orchestrator reads
    `state=` in the owner's next log; if it is always `refreshed`, compare against the signed copy instead.
