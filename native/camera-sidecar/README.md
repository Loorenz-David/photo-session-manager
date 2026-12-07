# Camera sidecar

The C++ helper process Session Manager uses to control a Sony camera over USB-C and Wi-Fi through
Sony's Camera Remote SDK. It is the Sony camera lab's `crlab` (lab repo `Camera-Connection-Tests`,
`sdk/`, commit `221aa49`), imported without any Sony file and extended for the app. The app starts
it as `camera-sidecar auto --save-dir <staging> --usb-product-id 0x0E0C` and talks to it over
stdio: one command per line on stdin, one JSON event per line on stdout, diagnostics on stderr.
Protocol and lifecycle: `docs/intention/book/10E_direct_camera_adapter.md` (MC-31); the lab's
evidence: `docs/intention/evidence/sony_camera_lab.md`.

## Build

| What | Command (repo root) | Output |
|---|---|---|
| Stub (any Mac, CI): refuses every camera operation with `sdk.unavailable` | `tools/sidecar/build.sh --stub` | `apps/desktop/src-tauri/binaries/camera-sidecar-aarch64-apple-darwin` |
| Stub + the mock-camera tests (`ctest`) | `tools/sidecar/build.sh --stub --test` | the same, plus `20 tests, 0 failed` |
| With the Sony SDK (build machine only) | `tools/sidecar/build.sh --sdk <extracted CrSDK_vX_Mac dir>` | the same file, built against the SDK |
| Support-package manifest (hashes only) | `tools/sidecar/manifest.sh <dir holding libCr_Core.dylib and CrAdapter/> <version>` | `native/camera-sidecar/manifest/sony-<version>.json` |

- Builds go to `target/camera-sidecar/{stub,sdk}`, never into this directory.
- `apps/desktop/src-tauri/build.rs` builds the stub when the `binaries/` file is missing, so
  `cargo test` and `tauri build` work on a clean machine (CMake and Apple clang are required).
  It never rebuilds an existing file: **after any C++ edit run `tools/sidecar/build.sh`** (or delete
  the binary).
- The SDK build runs CMake symbol probes (`src/sdk_symbols.def`) against the installed headers and
  copies Sony's runtime libraries next to the binary **in the build directory only**, so it can be
  run there on the build machine. The app never bundles them: the user installs Sony's runtime as a
  camera support package from Settings → Camera.

## Never commit

The repository is public. Never commit a Sony SDK file (headers, `*.dylib`, `CrAdapter/`, the
`CrSDK_*` archive or folder), the lab's hand-written SDK stand-in headers (`sdk_shim`), a `.env`
file, a credential, or an SSH fingerprint (`*.fingerprint`). `.gitignore` covers `vendor/`, `CrSDK*`,
`*.fingerprint`, the build directories and `binaries/`. No Python is used anywhere.

## What changed from the lab

- Credentials arrive only as `auto`'s first stdin line, `credentials user=<pct> password=<pct>`
  (percent-encoded; its `cmd.received` carries no other field). No credential is read from the
  environment; `CRLAB_FINGERPRINT_DIR` (not secret) still is.
- Every new session (USB and Wi-Fi): `SetSaveInfo(--save-dir)`, then the store destination
  (USB *Host PC + Memory Card*, Wi-Fi *Memory Card*) written and read back within 3 s;
  `connection.ready` carries `model`, `store_destination` (`verified`/`failed`) and `store_value`.
  The write is persistent (nothing is restored on disconnect) and *Host PC* alone is never written.
  A quit during a USB session writes *Memory Card* once (≤ 1 s) before closing.
- A USB exposure holds busy `file_transfer` until its download completes (≤ 10 s); a quit while
  busy waits for the safe point, at most 10 s.
- `usb.initial {present}` once after the USB monitor starts; the IOKit match is limited to the
  camera's product ids (`--usb-product-id`); the `usb-retry` command clears the three-failure USB
  fallback (`usb.retry_requested`).
- The executable and CMake project are renamed (`camera-sidecar`, `camera_sidecar`); the internal
  `crlab` namespace and the event names are the lab's.
- `auto --frame-socket <path>` connects a separate binary channel for live JPEG frames. The
  control line stays JSON. Pulling runs on its own paced thread; a latest-only sender drops
  intermediate frames when the reader is slow. `focus x=… y=… af=… cmd_id=…` runs on a separate
  worker and reports a focus result. A capture waits for an active focus and takes priority
  over a queued one. Every disconnect stops and joins those workers first. SIGINT and SIGTERM
  request the same clean stop as `quit`.
- **The held focus and the shutter (CR19, `ShutterControl`, `src/shutter_control.cpp`).** One
  class decides every half-press (S1), press, wait and report of the focus job and the capture,
  through `ShutterOps` (the SDK build: `CameraSession`; the ctest `shutter_control`: a scripted
  fake on a manual clock).
  - A `focus … af=1` whose verdict is `focused` keeps S1 locked (the hold) and emits
    `focus.hold {"state":"started","cmd_id"}` after its `focus.result`. The hold ends, with S1
    Unlocked written exactly once and `focus.hold {"state":"ended","cmd_id","reason","held_ms"}`,
    at the shutter (`shutter`), a new focus job (`new_focus`), 10 s (`timeout`), the live view
    stopping (`live_stopped`), the camera's AF status `unlocked` (`camera_unlocked`) or an
    exposure with no capture pending (`exposure`). SDK callbacks only mark an end; the unlock is
    written by the focus thread's tick (≤ 25 ms) or the capture, under `ActionLock`.
  - `capture id=<id> af=0|1`: on a live hold the press without focusing (`capture.requested`
    `"held":true`); if no exposure is reported within 1.5 s of the release, the hold ends and the
    capture is pressed again once with focusing (`capture.retry_af {"capture_id","skipped",
    "waited_ms"}`; `skipped:true` when the first press's exposure arrived during the AF wait).
    Without a hold (`af=0` whose hold ended on the way: `capture.af` `"reason":"no_hold"`, or
    `af=1`): S1 lock, the AF verdict wait (≤ 3 s), the press, S1 unlock 1 s after the release.
    A focusing press with no exposure within 1.5 s of its release is reported
    `capture.not_exposed {"capture_id","retried","waited_ms"}` and forgotten. The capture
    finishes (exposure or `not_exposed`) before the next stdin command is read.
  - Exposure association: the most recent release at or before the notification, as before. A
    retried capture keeps one entry; within 3 s of its exposure one more notification with none
    pending is `capture.exposed {"capture_id",…,"association":"retry_second"}` (both presses fired).
