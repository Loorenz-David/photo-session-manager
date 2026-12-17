# UCk_cutout_second_look — reviewer notes (r1, 2026-12-17, opus)

Notes never block (flow.md §5). Each: what, why it matters, where it goes.

- **N1 — C1(b)'s inside tap would pass unmapped too.** The row's tap (0.45, 0.5) lands on `piece` both when it is mapped
  into the box (crop x 64, A4) and when it is passed unchanged (crop x 72). So the tap mapping of `cut_with_second_look`
  is guarded only by reading it. A tap at a point where mapped and unmapped choose different objects (e.g. whole x 0.70
  → crop 0.9, on `other`; unmapped 0.70 → crop x 112, on `piece`) would discriminate. → next phase touching `framed.rs`
  (one input change to the existing row, not a new test).
- **N2 — a second look that errors reads as "nothing seen".** A6: any second-look error other than `NothingInFrame`
  (Vision "perform: busy" on the crop, an unreadable scratch) gives `framed_seen: 0`, step "…nor on the framed area
  (0 seen)" and log `outcome=nothing seen=0`, the same as an empty framed area. Diagnosing a "Could not find the
  piece" report from the log cannot tell a Vision failure from an empty crop. An `outcome=error` (log only) would.
  → owner if it ever matters; cheap, `run.rs` + `framed.rs`.
- **N3 — A3's step words read twice "cut-out".** First look found no object, second nothing: "Cut out the piece:
  cut-out: no foreground found, nor on the framed area (0 seen)" (the `IllustrateError::Cutout` display prefix, as
  today's first-look-only step). Plain-words only, the trace is not shown to the owner by default. → any writer/trace
  wording pass.
- **N4 — no red baseline for this milestone.** The first runner attempt (Codex, at capacity) left uncommitted
  production edits; the Opus fallback kept them and could not run the new tests on a clean "before". The reviewer read
  every row's code path instead (each test fails on the plan's wrong outcomes by reading). → runner: on a fallback after
  a partial attempt, stash the partial edits as a WIP commit first so a baseline stays possible.
- **N5 (pre-existing) — research temp files are never swept.** `ResearchFiles::temp_path` files (`.tmp-<pid>-<n>.jpg`,
  now also `.png` for the second look's scratch) are removed by their callers; a crash between write and remove leaves
  one in the research files root forever (no sweep at start). Harmless in size per file. → any storage-tidy phase.
