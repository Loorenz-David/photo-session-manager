"""Round 4 of the local illustration lab (R&D only): the clean-up of round 3's opensketch-only agreement.

    python -I tools/spikes/local_illustrator/lab4.py --models <dir> --masks <dir> --out <dir>

On the strokes opensketch@512 and @768 agree on (round 3):
  1. LSD segments ≥ 5 % of the piece's larger side;
  2. drop a segment lying mostly along the outline (the outline is drawn already — no double edges);
  3. drop near-duplicates (a shorter segment mostly covered by a longer one);
  4. keep only anchored segments: an end within 12 px of the outline or of a kept segment (structure attaches to the
     frame; grain floats), repeated until stable;
  5. long curves (≥ 10 %) kept when anchored too;
  6. thin, even line weights; flat fill.
Writes `final4.png` per photo and timings per step.
"""
import json
import sys
import time
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
from lab import PHOTOS, clahe, infer, load, metrics, on_white, session  # noqa: E402
from lab2 import as_lines, structural, thin  # noqa: E402
from lab3 import agree, light_smooth  # noqa: E402

FILL, INK = (238, 235, 229), (45, 45, 45)


def outline_px(mask, w=2):
    contours, _ = cv2.findContours(mask, cv2.RETR_LIST, cv2.CHAIN_APPROX_NONE)
    o = np.zeros_like(mask)
    cv2.drawContours(o, contours, -1, 1, w)
    return o, contours


def seg_pixels(shape, s, w=1):
    m = np.zeros(shape, np.uint8)
    cv2.line(m, (int(s[0]), int(s[1])), (int(s[2]), int(s[3])), 1, w)
    return m > 0


def clean_segments(agreed, mask, size):
    lsd = cv2.createLineSegmentDetector(cv2.LSD_REFINE_STD)
    found = lsd.detect(cv2.GaussianBlur(255 - agreed * 255, (3, 3), 0))[0]
    segs = [] if found is None else [s for s in found.reshape(-1, 4) if np.hypot(s[2] - s[0], s[3] - s[1]) >= 0.05 * size]
    segs.sort(key=lambda s: -np.hypot(s[2] - s[0], s[3] - s[1]))
    outline, _ = outline_px(mask, 1)
    near_outline = cv2.dilate(outline, np.ones((17, 17), np.uint8)) > 0
    kept, covered = [], np.zeros(mask.shape, bool)
    for s in segs:
        px = seg_pixels(mask.shape, s)
        if near_outline[px].mean() > 0.6:
            continue  # (2)
        if covered[px].mean() > 0.6:
            continue  # (3)
        kept.append(s)
        covered |= cv2.dilate(px.astype(np.uint8), np.ones((11, 11), np.uint8)) > 0
    # (4) anchoring
    anchor = cv2.dilate(outline, np.ones((25, 25), np.uint8)) > 0
    final, changed = [], True
    pending = kept
    while changed:
        changed, rest = False, []
        for s in pending:
            ends = [(int(s[1]), int(s[0])), (int(s[3]), int(s[2]))]
            if any(0 <= y < mask.shape[0] and 0 <= x < mask.shape[1] and anchor[y, x] for y, x in ends):
                final.append(s)
                anchor |= cv2.dilate(seg_pixels(mask.shape, s).astype(np.uint8), np.ones((25, 25), np.uint8)) > 0
                changed = True
            else:
                rest.append(s)
        pending = rest
    return final, anchor, len(segs)


def draw(mask, segs, curves):
    h, w = mask.shape
    out = np.full((h, w, 3), 255, np.uint8)
    out[mask > 0] = FILL
    layer = np.zeros((h, w), np.uint8)  # interior lines, anti-aliased, clipped to the piece (never on the floor)
    for s in segs:
        cv2.line(layer, (int(round(s[0])), int(round(s[1]))), (int(round(s[2])), int(round(s[3]))), 255, 2, cv2.LINE_AA)
    layer[curves > 0] = 255
    layer = (layer.astype(np.float32) * (cv2.erode(mask, np.ones((5, 5), np.uint8)) > 0))[..., None] / 255.0
    out = (out * (1 - layer) + np.array(INK)[None, None, :] * layer).astype(np.uint8)
    contours, _ = cv2.findContours(mask, cv2.RETR_LIST, cv2.CHAIN_APPROX_NONE)
    smooth = [cv2.approxPolyDP(c, 1.2, True) for c in contours]
    cv2.drawContours(out, smooth, -1, INK, 2, cv2.LINE_AA)
    return out


PRE = "white"


def tidy_mask(mask):
    """Vision's mask, tidied: specks (< 0.3 % of the piece) dropped, holes smaller than 0.3 % filled, edge smoothed."""
    n, lab, stats, _ = cv2.connectedComponentsWithStats(mask, connectivity=8)
    if n > 1:
        big = stats[1:, cv2.CC_STAT_AREA].max()
        keep = np.zeros(n, bool)
        keep[1:] = stats[1:, cv2.CC_STAT_AREA] >= 0.003 * big
        mask = keep[lab].astype(np.uint8)
    inv = 1 - mask
    n, lab, stats, _ = cv2.connectedComponentsWithStats(inv, connectivity=4)
    area = mask.sum()
    for i in range(1, n):
        x, y, w, h, a = stats[i]
        touches = x == 0 or y == 0 or x + w >= mask.shape[1] or y + h >= mask.shape[0]
        if not touches and a < 0.003 * area:
            mask[lab == i] = 1
    blur = cv2.GaussianBlur(mask.astype(np.float32), (0, 0), 1.5)
    return (blur > 0.5).astype(np.uint8)


def prepare(rgb, mask, how):
    """white: background → white (round 4). raw: the photo as it is (mask applied after the network). flat: the
    background → its own mean colour, so the network's instance-norm statistics stay close to the photo's."""
    sm = light_smooth(clahe(rgb))
    if how == "white":
        return on_white(sm, mask)
    if how == "raw":
        return sm
    bg = rgb[mask == 0].mean(axis=0) if (mask == 0).any() else np.array([200, 200, 200])
    a = cv2.GaussianBlur(mask.astype(np.float32), (0, 0), 2)[..., None]
    return (sm * a + bg[None, None, :] * (1 - a)).astype(np.uint8)


def main():
    global PRE
    a = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    models, masks, out = Path(a["--models"]), Path(a["--masks"]), Path(a["--out"])
    out.mkdir(parents=True, exist_ok=True)
    PRE = a.get("--pre", "white")
    os_ = session(models, "opensketch")
    report = {}
    for name in sorted(p.stem for p in PHOTOS.glob("*.jpg")):
        rgb, mask = load(name, masks)
        mask = tidy_mask(mask)
        ys, xs = np.nonzero(mask)
        size = max(xs.max() - xs.min(), ys.max() - ys.min())
        times = {}
        t = time.perf_counter()
        pre = prepare(rgb, mask, PRE)
        times["pre_ms"] = (time.perf_counter() - t) * 1000
        t = time.perf_counter()
        m512, m768 = thin(infer(os_, pre, 512) < 0.5), thin(infer(os_, pre, 768) < 0.5)
        times["infer_ms"] = (time.perf_counter() - t) * 1000
        t = time.perf_counter()
        agreed = agree(m768, [m512], 1) & cv2.erode(mask, np.ones((5, 5), np.uint8))  # only strokes on the piece
        segs, anchor, n_lsd = clean_segments(agreed, mask, size)
        curves = structural(agreed, mask, min_frac=0.10, min_elong=1e9)
        outline, _ = outline_px(mask, 1)
        curves &= (cv2.dilate(outline, np.ones((15, 15), np.uint8)) == 0).astype(np.uint8)  # not along the outline
        n, lab = cv2.connectedComponents(curves)
        keep = np.zeros(n, bool)
        for i in range(1, n):
            keep[i] = anchor[lab == i].any()
        curves = keep[lab].astype(np.uint8)
        curves = cv2.dilate(curves, np.ones((2, 2), np.uint8)) & cv2.erode(mask, np.ones((5, 5), np.uint8))
        final = draw(mask, segs, curves)
        times["post_ms"] = (time.perf_counter() - t) * 1000
        Image.fromarray(final).save(out / f"{name}__final4_{PRE}.png")
        report[name] = {**metrics(as_lines(final), mask), "segments_found": n_lsd, "segments_kept": len(segs),
                        **{k: round(v) for k, v in times.items()}}
        print(name, report[name], flush=True)
    (out / "variants4.json").write_text(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()
