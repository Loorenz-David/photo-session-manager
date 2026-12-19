# Native develop spike (R0/R1), 2026-12-19

Throw-away measurement scripts for `docs/intention/evidence/native_develop_r0_r1.md`. Nothing in the app uses them.

- `probe.swift`: develops ARWs with Apple's `CIRAWFilter` (default settings).
  - Prints native size, lens-correction support and as-shot white balance.
  - Times a forced full-resolution render and a 2560 px preview, and writes `<name>-native.jpg`.
  - Build: `swiftc -O probe.swift -o probe`. Run: `./probe <out dir> <file.ARW>…`.
- `fit.py`: fits one global colour transform (second-order RGB polynomial) from native previews to Capture One's
  adjusted previews of the same RAWs. Reports ΔE2000 mean / p95 per photo. Pure Python + Pillow.
  - Run: `python3 -I fit.py <train names> <test names>`, comma-separated names without extension. Expects the
    `-native.jpg` files in the current folder and the reference package at the path in `ROOTS`.
- `hue_count.py`: saturated-pixel hue histogram over a folder of JPEGs (roller colour choice).
  - Run: `python3 -I hue_count.py <folder>`.
- `keystone.py`: re-applies Capture One's stored keystone angles (TiltX/TiltY/Rotation, focal term) to a native
  render as a virtual camera rotation and compares edges with Capture One's preview (finding: close, not exact).

Input data: the work-Mac reference packages made by `tools/capture_one_package/collect.sh` (kept outside the repo).

## time_work_mac.sh: speed test for the work Mac (10K, M-ND4)

`bash time_work_mac.sh [folder]` takes the 8 newest RAWs (default: Session Manager's capture root). For each, it times:
- the full-size develop + JPEG;
- the 2560 px preview;
- six exposure changes on the open preview.

It also reports peak memory. It needs no installs: it uses Apple's RAW engine through `osascript -l JavaScript`.
Writes `~/Desktop/psm-timing-<date>.txt`.

Dev Mac (M4 Pro, 2026-12-19, 8 RAWs of T2-151226):
- full 592–710 ms;
- preview ~390 ms (includes opening the RAW);
- an exposure change ~7 ms (checked: the output really changes);
- peak 1.4 GB.
