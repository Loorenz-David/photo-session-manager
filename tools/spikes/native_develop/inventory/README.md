# Mechanism-inventory probes (10K/10L, 2026-12-19)

Read-only probes for `docs/intention/evidence/native_develop_r0_r1.md` §Inventory probes (IP1–IP10). They open RAWs
with Apple's `CIRAWFilter` through `osascript -l JavaScript` (no installs) and write only into the output folder given
as the first argument. Run them under `bash` (zsh does not split the loop words in the examples below).

| Probe | Command | What it settles |
|---|---|---|
| IP5, IP6 | `osascript -l JavaScript info.js <file.ARW>…` | native size, decoder versions, lens-correction frame size, preview size, orientation |
| IP1, IP2 | `osascript -l JavaScript det.js <out> <file.ARW> A gpu` then again with tag `B`; `shasum -a 256 <out>/*` | same recipe twice in one process and in two processes |
| IP3, IP4 | `osascript -l JavaScript det2.js <out> <file.ARW> <tag> <gpu\|cpu> <7\|8>` | software vs default renderer; decoder 7 vs 8 |
| IP7 | `osascript -l JavaScript mask.js <out> <file.ARW> <tag> <runs>` | Vision foreground mask: repeatability, revision, size dependence (edit the scale line for other sizes) |
| IP8 | `osascript -l JavaScript band.js <out> <file.ARW>` | a 1024-row band rendered alone vs the same rows of a whole render |
| IP9 | `osascript -l JavaScript hook.js <out> <file.ARW>` | whether `linearSpaceFilter` runs before or after lens correction |
| IP10 | `osascript -l JavaScript lc.js <out> <file.ARW> <tag>` for two focal lengths, then `python3 -I disp2.py` (expects `out/f26-*`, `out/f70-*`) | how far lens correction moves edge content, per focal length |

Comparisons used Pillow (`python3 -I`), no numpy.
