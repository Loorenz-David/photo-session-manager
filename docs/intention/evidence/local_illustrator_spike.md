# Local illustration spike (2026-12-07): Informative Drawings on this Mac

Owner request 2026-12-07: make local inference the default drawing generator, keep the external AI for corrections
and fallback, investigate before any production change. This file is the evidence; nothing in the app changed.
Code: `tools/spikes/local_illustrator/` (R&D only, Python, never shipped). Sheets: `local_illustrator/`.

## 1. Findings in one paragraph
A local pipeline built from the **production Vision cut-out** + **Informative Drawings `opensketch`** (ONNX, 8.6 MB)
+ a deterministic clean-up produces, in **about 0.9 s on the CPU and $0**, a drawing that is **pixel-aligned with the
photo** (better geometric fidelity than the AI, which redraws), clean of background and mostly clean of wood grain.
On the 15 fixture views, **11 look usable as dimension drawings**, **2 suffer from a ragged Vision cut-out**
(sideboard side, cabinet side) and **2 lose real structure** (the chest front's drawer gaps on
dark rosewood; the open cabinet's shelves only partly). Small parts (handles, keyholes, screws) are lost everywhere.
Cheap numeric checks cannot tell a good local drawing from one missing its drawers; the existing photo-vs-drawing
check call (~$0.003) or the photographer's approval must make that call.

## 2. Model, licence, runtime (research, sources in the session report)
| | Fact |
|---|---|
| Model | Informative Drawings (Chan, Durand, Isola, CVPR 2022): CycleGAN-style ResNet generator, 3 residual blocks, InstanceNorm, sigmoid; ~4.3 M parameters. Input RGB 0..1 `[1,3,H,W]`, H/W dynamic (multiples of 8); output lines 0..1, dark on white. |
| ONNX | `ipsilondev/informative-drawings-onnx` (MIT card): `contour/anime/opensketch.onnx` 8.6 MB fp16 each (+ `contour_fp32` 17 MB), opset 17. SHA-256 verified on download. |
| Code licence | MIT (upstream and the ONNX export). |
| **Weights / training data** | No licence stated for the weights. **contour**: trained on the Contour Drawings dataset, **CC BY-NC-SA** (non-commercial) → **not for us**. **anime**: Kaggle anime sketch pairs, licence unknown → **unclear**. **opensketch**: OpenSketch product-design sketches, **CC0**, + COCO photos (mixed Flickr licences) → **the cleanest; recommended**, still "unclear, leaning OK" (no legal advice). |
| Alternatives | TEED (58 K params) and DexiNed: code **and** weights MIT, but they give thin edge maps, not drawings (a candidate for the edge source if opensketch is ruled out). PiDiNet: commercial use needs permission. Photo-Sketching: same NC dataset. ControlNet "lineart" annotators = the same Informative Drawings weights. No better 2023–2026 photo→object-line-drawing model found. |
| Rust runtime | `ort` 2.0.0-rc.15 (MIT/Apache), statically linked ONNX Runtime with the Core ML execution provider on macOS; adds roughly the size of `libonnxruntime` (33.6 MB in the Python wheel). `tract` (pure Rust, CPU only, smaller) has every operator this model needs. **Core ML direct** (`.mlpackage` converted once at build time, run through `objc2-core-ml`): no runtime to ship, uses the Neural Engine; needs a one-off Python conversion and a ReflectionPad workaround. |

## 3. What the current illustrator already gives us (reused unchanged)
- **Cut-out**: `psm_illustrate::Cutout` port + Apple Vision adapter (`crates/illustrate/src/cutout.rs`, `vision.rs`),
  0.2 s per photo. In the local pipeline the mask **is** the silhouette, so its quality caps the drawing (§5).
- **A local drawing exists already**: `psm_illustrate::code_drawing` (outline + flat fill) is the fallback when the
  model cannot be used (`DrawingSource::Code`, `illustrator/run.rs`). The local provider is that path made rich.
- **Lines and numbers** (extent / gap / spots, straight / aligned, rows, halo), colour reduction, WebP — all work on
  the local drawing unchanged (every sheet's last column is the production `psm-illustrate draw`).
- **Check call** (photo vs drawing, strict schema, ~$0.003), **spots call**, **IoU backstop**, **runs/units/resume,
  quiet timer, cost record and day limit** (`CallGateway`), **approval, Send back, Keep as guide, publish** — unchanged.
- Changes needed: a drawing **source** beside `Styled`/`Code` (`Local`), a provider choice in the run's style unit,
  local timing/provenance in the record, settings (§7).

## 4. What was tried (all on the 15 fixture photos, `lab.py` → `lab4.py`)
| Round | Pipeline | Result |
|---|---|---|
| 1 | each style on the raw photo; on a white background; 6 smoothers (bilateral, edge-preserving, guided, rolling-guidance, L0, mean-shift); threshold + thinning + mask outline | raw: grain, floor, wall everywhere (the browser result). White background removes the floor but **amplifies interior texture**. Mean-shift is the best smoother; still 5–6 % of the inside is ink (AI drawings: 2.7 %). |
| 2 | strong smoothing; lower inference size (384/512/768); long-stroke filter; k-means region boundaries; fusion (network ∩ region boundary) | grain gone, **structure gone too** (doors, drawers, rails). |
| 3 | agreement: a stroke kept where two runs agree (opensketch 512 + 768, ± anime); LSD straight segments | **doors, drawers, rails come back**; grain mostly gone; double edges and tabletop dashes. |
| 4 | clean-up: drop segments along the outline, drop near-duplicates, keep only segments **anchored** to the frame (structure attaches, grain floats), thin even weights | case pieces good; fabric and figured rosewood still leak (white background). |
| 5–6 | the network sees the **photo with its own background** (instance-norm statistics stay natural), every line clipped to the mask after; mask tidied (specks, small holes, 1.5 px smoothing) | **the final pipeline.** Fabric clean (easy chairs), rosewood grain gone (but so are its drawer gaps). |

Final pipeline per view: Vision cut-out → CLAHE + light mean-shift/bilateral → opensketch @512 and @768 → strokes both
agree on, on the piece → LSD segments ≥ 5 % of the piece, not along the outline, not duplicated, anchored → long
anchored curves → Vision outline (tidied) + flat fill. Sheets: `local_illustrator/overview_{1,2,3}.jpg` (photo · AI ·
local · local + dimension lines), `steps_{cabinet_front,easychair_main,chest_front}.jpg` (each step).

## 5. Visual verdict per view (shaper's reading of the sheets; the owner's eye decides)
| Verdict | Views |
|---|---|
| Usable now (11) | cabinet_front, chest_side, dchairA_main, dchairA_side, dchairB_main, dchairB_side, easychair_main, easychair_side (busier than the AI), sideboard_front, table_extended, table_main |
| Ragged cut-out (Vision blends a wood top into a similar wall) | sideboard_side (bad), cabinet_side (top edge) |
| Missing structure | chest_front (drawer gaps lost — a chest with no drawers is **wrong information**), cabinet_open (shelves partly) |
| Lost everywhere | handles, keyholes, screw heads, the AI's crisp joinery lines |
| Better than the AI | silhouette and proportions (exact, from the photo); legs where they really are; nothing invented |

## 6. Measured on this Mac (Apple M4 Pro, 14 cores, 24 GB; ONNX Runtime 1.32, Python harness)
| Config | 512 px | 768 px | 1024 px | 1536 px |
|---|---|---|---|---|
| CPU, dynamic shape — median | 185 ms | 379 ms | 646 ms | 1485 ms |
| CPU — peak memory | 0.7 GB | 1.4 GB | 2.7 GB | 5.1 GB |
| CPU — cores busy | 6.3 | 5.8 | 5.4 | 4.6 |
| Core ML, dynamic shape (768) | — | 448 ms, 5.3 GB (half the graph falls back: "unbounded dimension") | — | — |
| **Core ML, fixed square shape**, ALL / GPU / Neural Engine | **68–72 ms**, 0.7 GB | **140–196 ms**, 1.5–1.8 GB | **237–381 ms**, 2.0 GB | — |
| Core ML first-load (compile) | 0.2–0.5 s once per model and size | | | |

Styles cost the same (contour/anime/opensketch 648–674 ms at 1024 CPU); fp16 = fp32 speed on the CPU.
Whole local pipeline per view (mean of 15): cut-out 200 ms + preparation 75 ms + two inferences 566 ms (CPU) + clean-up
81 ms ≈ **0.9 s** (≈ 0.55 s with fixed-shape Core ML). Output = the photo's size (1024 px here); the engine renders the
delivered WebP at 1600 px as today. GPU / Neural Engine utilisation was not measured (needs `sudo powermetrics`).

## 7. Local checks: what a number can and cannot catch
| Check | Catches | Misses |
|---|---|---|
| Mask touches the frame | a cropped piece | — (none in the fixtures) |
| Edge roughness (perimeter / smoothed perimeter) on box-like pieces (hull > 0.75) | sideboard_side (1.049) | cabinet_side's smaller tear (1.031, same as good views) |
| Interior ink share | gross texture leaks | **the chest without drawers** (1.9 % — normal) |
| IoU drawing vs mask | nothing for local drawings (≈ 1 by construction) | — |
So the existing photo-vs-drawing check call (~$0.003, `responses/checks.json` shape) stays the quality gate when the
photographer's approval is not enough on its own; it must be tried on local drawings before it is trusted (§9 M1).

## 8. Cost model (per drawing; today: style ≈ $0.075 + check ≈ $0.003)
| Mode | Calls | Expected cost |
|---|---|---|
| Today (external only) | style + check (+ retry) | ≈ $0.078 (≈ $0.16 with a retry) |
| Local-first + check, fallback external when the check finds missing parts (≈ 20–30 % on these photos) | check always; style+check on fallback | ≈ $0.003 + 0.25 × $0.078 ≈ **$0.023 (−70 %)** |
| Local-first, photographer approval only (no check) | none unless Send back / "Draw with AI" | **$0** + corrections |
| Local only | none | $0 |

## 9. Risks and open decisions
- **Licence of the weights** (opensketch: CC0 sketches + COCO photos; no weight licence stated). Owner decision, or
  replace with an MIT edge model (TEED/DexiNed) + the same clean-up, or train our own later from approved drawings.
- **Missing structure is silent** (chest front). Needs the check call or the photographer's eye; never publish a local
  drawing without approval (HD2 already).
- **Cut-out quality** now matters directly. Options: Vision at full photo resolution, a straight-edge repair for
  box pieces, Place-points-style "fix the outline", or the external AI for that view.
- **Memory**: 1.4–2.7 GB transient at 768–1024 px on the CPU; fixed-shape Core ML halves the time and memory. The work
  Mac's specification is unknown.
- **Bundle size**: +34 MB for ONNX Runtime, or ~0 with Core ML direct (build-time conversion, padding workaround).
- **Style gap**: local lines are honest but plainer and a little rougher than the AI's; small parts are lost.
