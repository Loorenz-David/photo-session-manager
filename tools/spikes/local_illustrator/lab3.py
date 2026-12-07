"""Round 3 of the local illustration lab (R&D only): keep structure, drop grain, by agreement.

    python -I tools/spikes/local_illustrator/lab3.py --models <dir> --masks <dir> --out <dir>

Grain changes between models and scales; door gaps, drawer fronts, rails and seat edges do not. So:
  votes   — opensketch@512, opensketch@768 and anime@512 on the lightly smoothed, background-removed photo; a stroke of
            opensketch@768 is kept where at least two of the three agree (within 3 px);
  lsd     — OpenCV's line segment detector on the agreed strokes; long segments redrawn as clean straight lines;
  curves  — agreed strokes that are long (chair backs, seat fronts) kept as they are;
  final   — outline (Vision mask) + lsd ∪ curves, flat fill.
`os_only` repeats it with opensketch only (512 and 768 must agree): the licence-cleanest style alone.
"""
import json
import sys
import time
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
from lab import PHOTOS, clahe, compose, infer, load, metrics, on_white, session  # noqa: E402
from lab2 import as_lines, outline_of, structural, thin  # noqa: E402


def light_smooth(rgb):
    return cv2.bilateralFilter(cv2.pyrMeanShiftFiltering(rgb, 8, 18), 7, 40, 7)


def agree(base_thin, others, need):
    votes = np.zeros(base_thin.shape, np.int32)
    for o in others:
        votes += cv2.dilate(o, np.ones((7, 7), np.uint8)) > 0
    return (base_thin & (votes >= need)).astype(np.uint8)


def segments(agreed, mask, min_frac=0.05):
    ys, xs = np.nonzero(mask)
    size = max(xs.max() - xs.min(), ys.max() - ys.min())
    lsd = cv2.createLineSegmentDetector(cv2.LSD_REFINE_STD)
    img = cv2.GaussianBlur(255 - agreed * 255, (3, 3), 0)
    lines = lsd.detect(img)[0]
    out = np.zeros(mask.shape, np.uint8)
    n = 0
    if lines is not None:
        for x1, y1, x2, y2 in lines.reshape(-1, 4):
            if np.hypot(x2 - x1, y2 - y1) >= min_frac * size:
                cv2.line(out, (int(round(x1)), int(round(y1))), (int(round(x2)), int(round(y2))), 1, 2, cv2.LINE_AA)
                n += 1
    return out, n


def finish(ink, mask):
    inner = cv2.erode(mask, np.ones((5, 5), np.uint8))
    return compose((ink > 0).astype(np.uint8) & inner, outline_of(mask), mask)


def main():
    a = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    models, masks, out = Path(a["--models"]), Path(a["--masks"]), Path(a["--out"])
    out.mkdir(parents=True, exist_ok=True)
    sess = {s: session(models, s) for s in ("opensketch", "anime")}
    report = {}
    for name in sorted(p.stem for p in PHOTOS.glob("*.jpg")):
        rgb, mask = load(name, masks)
        r = report[name] = {}
        save = lambda key, img: Image.fromarray(img).save(out / f"{name}__{key}.png")
        t0 = time.perf_counter()
        pre = on_white(light_smooth(clahe(rgb)), mask)
        maps = {k: thin(infer(sess[s], pre, e) < 0.5) for k, (s, e) in
                {"os512": ("opensketch", 512), "os768": ("opensketch", 768), "an512": ("anime", 512)}.items()}
        infer_ms = (time.perf_counter() - t0) * 1000
        for tag, others, need in (("vote3", [maps["os512"], maps["an512"]], 1),
                                  ("os_only", [maps["os512"]], 1)):
            t = time.perf_counter()
            agreed = agree(maps["os768"], others, need)
            seg, n = segments(agreed, mask)
            curves = structural(agreed, mask, min_frac=0.08, min_elong=1e9)  # length only
            final = finish(seg | cv2.dilate(curves, np.ones((2, 2), np.uint8)), mask)
            post_ms = (time.perf_counter() - t) * 1000
            save(f"final3_{tag}", final)
            save(f"final3_{tag}_lsd_only", finish(seg, mask))
            r[f"final3_{tag}"] = {**metrics(as_lines(final), mask), "segments": n,
                                  "pipeline_ms": round(infer_ms + post_ms)}
        print(name, r["final3_vote3"], flush=True)
    (out / "variants3.json").write_text(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
