"""Round 2 of the local illustration lab (R&D only): fight the wood grain.

    python -I tools/spikes/local_illustrator/lab2.py --models <dir> --masks <dir> --out <dir>

Strategies, each on the background-removed photo:
  lowres   — the network at a smaller long edge (grain is fine detail; panels, gaps and legs survive downscaling);
  strong   — stronger mean-shift + a median pass before the network;
  struct   — keep only long, line-like strokes after thinning (grain breaks into short wavy bits);
  regions  — no network: k-means flat regions of the smoothed photo inside the mask, their boundaries as lines;
  fusion   — network strokes kept only where they lie on a region boundary (two sources must agree).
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

STYLES = ["opensketch", "anime", "contour"]


def strong_smooth(rgb):
    x = cv2.pyrMeanShiftFiltering(rgb, 20, 40)
    x = cv2.pyrMeanShiftFiltering(x, 12, 30)
    return cv2.medianBlur(x, 5)


def thin(ink):
    return cv2.ximgproc.thinning(ink.astype(np.uint8) * 255) // 255 if ink.any() else ink.astype(np.uint8)


def structural(ink_thin, mask, min_frac=0.06, min_elong=5.0):
    """Keep strokes whose length is ≥ min_frac of the piece's larger side and that are line-like (PCA elongation)."""
    ys, xs = np.nonzero(mask)
    size = max(xs.max() - xs.min(), ys.max() - ys.min()) if len(xs) else 1
    n, lab, stats, _ = cv2.connectedComponentsWithStats(ink_thin, connectivity=8)
    keep = np.zeros(n, bool)
    for i in range(1, n):
        area = stats[i, cv2.CC_STAT_AREA]  # thinned: pixel count ≈ stroke length
        if area < min_frac * size:
            continue
        pts = np.column_stack(np.nonzero(lab == i)).astype(np.float32)
        ev = np.linalg.eigvalsh(np.cov(pts.T)) if len(pts) > 2 else np.array([1, 1])
        elong = np.sqrt(ev[-1] / max(ev[0], 1e-3))
        if elong >= min_elong or area >= 0.25 * size:  # long curves (chair backs) pass on length alone
            keep[i] = True
    return keep[lab].astype(np.uint8)


def regions(rgb_smooth, mask, k=5):
    """Boundaries of k flat colour regions inside the mask (Lab k-means), small regions merged away."""
    lab = cv2.cvtColor(rgb_smooth, cv2.COLOR_RGB2LAB).astype(np.float32)
    pts = lab[mask > 0]
    crit = (cv2.TERM_CRITERIA_EPS + cv2.TERM_CRITERIA_MAX_ITER, 20, 1.0)
    _, labels, _ = cv2.kmeans(pts, k, None, crit, 3, cv2.KMEANS_PP_CENTERS)
    seg = np.full(mask.shape, -1, np.int32)
    seg[mask > 0] = labels.ravel()
    seg = cv2.medianBlur(seg.astype(np.uint8) + 1, 7).astype(np.int32) - 1  # remove speckle
    edges = np.zeros(mask.shape, np.uint8)
    edges[:, 1:] |= (seg[:, 1:] != seg[:, :-1])
    edges[1:, :] |= (seg[1:, :] != seg[:-1, :])
    edges &= cv2.erode(mask, np.ones((7, 7), np.uint8))
    return edges


def outline_of(mask, px=3):
    contours, _ = cv2.findContours(mask, cv2.RETR_LIST, cv2.CHAIN_APPROX_NONE)
    o = np.zeros_like(mask)
    cv2.drawContours(o, contours, -1, 1, px)
    return o


def finish(ink, mask):
    inner = cv2.erode(mask, np.ones((5, 5), np.uint8))
    ink = (ink > 0).astype(np.uint8) & inner
    ink = cv2.dilate(ink, np.ones((2, 2), np.uint8))
    return compose(ink, outline_of(mask), mask)


def as_lines(final_rgb):
    return (final_rgb.min(axis=2) > 100).astype(np.float32)  # 0 where ink


def main():
    a = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    models, masks, out = Path(a["--models"]), Path(a["--masks"]), Path(a["--out"])
    out.mkdir(parents=True, exist_ok=True)
    sess = {s: session(models, s) for s in STYLES}
    report = {}
    for name in sorted(p.stem for p in PHOTOS.glob("*.jpg")):
        rgb, mask = load(name, masks)
        r = report[name] = {}
        save = lambda key, img: Image.fromarray(img).save(out / f"{name}__{key}.png")
        t = time.perf_counter()
        sm = strong_smooth(clahe(rgb))
        pre = on_white(sm, mask)
        r["pre_ms"] = round((time.perf_counter() - t) * 1000)
        save("pre_strong", pre)
        t = time.perf_counter()
        reg = regions(sm, mask)
        r["regions_ms"] = round((time.perf_counter() - t) * 1000)
        final = finish(thin(reg), mask)
        save("final_regions", final)
        r["final_regions"] = metrics(as_lines(final), mask)
        reg_near = cv2.dilate(reg, np.ones((7, 7), np.uint8))
        for style in STYLES:
            for edge in (384, 512, 768):
                t = time.perf_counter()
                y = infer(sess[style], pre, edge)
                ms = round((time.perf_counter() - t) * 1000)
                save(f"{style}_strong_{edge}", (y * 255).astype(np.uint8))
                ink = thin(y < 0.5)
                for tag, kept in (("plain", ink), ("struct", structural(ink, mask)),
                                  ("fusion", structural(ink & reg_near, mask, min_frac=0.04))):
                    final = finish(kept, mask)
                    key = f"final_{style}_{edge}_{tag}"
                    save(key, final)
                    r[key] = {**metrics(as_lines(final), mask), "ms": ms}
        print(name, flush=True)
    (out / "variants2.json").write_text(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
