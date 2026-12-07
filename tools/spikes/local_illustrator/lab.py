"""Local illustration lab (R&D only, never shipped): Informative Drawings ONNX on the 08D fixture photos.

Usage (from the repo root, with a venv that has onnxruntime, opencv-contrib-python-headless, numpy, pillow, psutil):
    python -I tools/spikes/local_illustrator/lab.py variants --models <dir> --masks <dir> --out <dir>
    python -I tools/spikes/local_illustrator/lab.py bench    --models <dir> --out <dir>

`variants` writes, per photo, the line maps of every pipeline step (raw / background removed / texture suppressed /
post-processed) and a JSON of cheap local metrics. `bench` measures load time, latency, CPU use and peak memory for
each model × execution provider × resolution in a fresh child process each (so peak RSS is that config's alone).
Masks come from the production cut-out (`psm-illustrate cutout`, Apple Vision).
"""
import json
import subprocess
import sys
import time
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

REPO = Path(__file__).resolve().parents[3]
PHOTOS = REPO / "crates/illustrate/fixtures/photos"
STYLES = ["contour", "anime", "opensketch"]


# ---------- model ----------
def session(models: Path, style: str, provider: str = "cpu"):
    import onnxruntime as ort

    opts = ort.SessionOptions()
    opts.log_severity_level = 3
    providers = ["CPUExecutionProvider"]
    if provider == "coreml":
        providers = [("CoreMLExecutionProvider", {"ModelFormat": "MLProgram", "MLComputeUnits": "ALL"}),
                     "CPUExecutionProvider"]
    name = "contour_fp32.onnx" if style == "contour_fp32" else f"{style}.onnx"
    return ort.InferenceSession(str(models / name), opts, providers=providers)


def infer(sess, rgb: np.ndarray, long_edge: int) -> np.ndarray:
    """rgb uint8 HxWx3 → line map float 0..1 (0 = ink) at the input's size."""
    h, w = rgb.shape[:2]
    s = long_edge / max(h, w)
    nh, nw = max(8, int(round(h * s / 8)) * 8), max(8, int(round(w * s / 8)) * 8)
    x = cv2.resize(rgb, (nw, nh), interpolation=cv2.INTER_AREA).astype(np.float32) / 255.0
    x = np.transpose(x, (2, 0, 1))[None]
    y = sess.run(None, {sess.get_inputs()[0].name: x})[0][0, 0]
    return cv2.resize(np.clip(y, 0, 1), (w, h), interpolation=cv2.INTER_LINEAR)


# ---------- pre-processing ----------
def load(name: str, masks: Path):
    rgb = np.array(Image.open(PHOTOS / f"{name}.jpg").convert("RGB"))
    m = np.array(Image.open(masks / f"{name}.png").convert("L"))
    m = cv2.resize(m, (rgb.shape[1], rgb.shape[0]), interpolation=cv2.INTER_NEAREST)
    return rgb, (m > 127).astype(np.uint8)


def on_white(rgb, mask, feather=2):
    a = cv2.GaussianBlur(mask.astype(np.float32), (0, 0), feather)[..., None] if feather else mask[..., None]
    return (rgb * a + 255 * (1 - a)).astype(np.uint8)


def clahe(rgb):
    lab = cv2.cvtColor(rgb, cv2.COLOR_RGB2LAB)
    lab[..., 0] = cv2.createCLAHE(clipLimit=2.0, tileGridSize=(8, 8)).apply(lab[..., 0])
    return cv2.cvtColor(lab, cv2.COLOR_LAB2RGB)


SMOOTHERS = {
    "bilateral": lambda x: cv2.bilateralFilter(cv2.bilateralFilter(x, 9, 60, 9), 9, 60, 9),
    "edgepreserve": lambda x: cv2.edgePreservingFilter(x, flags=cv2.RECURS_FILTER, sigma_s=60, sigma_r=0.35),
    "guided": lambda x: cv2.ximgproc.guidedFilter(x, x, 8, (0.04 * 255) ** 2),
    "rolling": lambda x: cv2.ximgproc.rollingGuidanceFilter(x, d=-1, sigmaColor=25, sigmaSpace=6, numOfIter=4),
    "l0": lambda x: cv2.ximgproc.l0Smooth(x, None, 0.01, 2.0),
    "meanshift": lambda x: cv2.pyrMeanShiftFiltering(x, 12, 28),
}


# ---------- post-processing ----------
def postprocess(lines, mask, *, outline_px=3, min_blob=60, keep_interior=True):
    """Line map → clean drawing (uint8 gray, 255 paper): interior lines thresholded, specks removed, cut to the
    mask, thickness normalised by thinning + one dilation; the mask's own outline drawn at a fixed width."""
    ink = (lines < 0.5).astype(np.uint8)
    inner = cv2.erode(mask, np.ones((5, 5), np.uint8))
    ink = ink & inner if keep_interior else np.zeros_like(ink)
    n, lab, stats, _ = cv2.connectedComponentsWithStats(ink, connectivity=8)
    keep = np.zeros(n, bool)
    keep[1:] = stats[1:, cv2.CC_STAT_AREA] >= min_blob
    ink = keep[lab].astype(np.uint8)
    if ink.any():
        ink = cv2.ximgproc.thinning(ink * 255) // 255
        ink = cv2.dilate(ink, np.ones((2, 2), np.uint8))
    contours, _ = cv2.findContours(mask, cv2.RETR_LIST, cv2.CHAIN_APPROX_NONE)
    outline = np.zeros_like(mask)
    cv2.drawContours(outline, contours, -1, 1, outline_px)
    return ink, outline


def compose(ink, outline, mask, *, fill=(236, 233, 226), line=(40, 40, 40)):
    """The 08D look: flat light fill inside the mask, dark lines, white paper."""
    out = np.full(mask.shape + (3,), 255, np.uint8)
    out[mask > 0] = fill
    out[(ink | outline) > 0] = line
    return out


# ---------- metrics (cheap, local) ----------
def metrics(lines, mask):
    ink = lines < 0.5
    inner = cv2.erode(mask, np.ones((9, 9), np.uint8)) > 0
    ring = (cv2.dilate(mask, np.ones((3, 3), np.uint8)) - cv2.erode(mask, np.ones((3, 3), np.uint8))) > 0
    near = cv2.dilate(ink.astype(np.uint8), np.ones((9, 9), np.uint8)) > 0
    outside = (cv2.dilate(mask, np.ones((15, 15), np.uint8)) == 0)
    return {
        "interior_ink": round(float(ink[inner].mean()), 4),          # texture proxy: share of the inside that is ink
        "outline_cover": round(float(near[ring].mean()), 4),        # share of the silhouette with a line within 4 px
        "outside_ink": round(float(ink[outside].mean()), 4),        # background left behind
    }


def variants(models: Path, masks: Path, out: Path, long_edge=1024):
    out.mkdir(parents=True, exist_ok=True)
    sess = {s: session(models, s) for s in STYLES}
    report = {}
    names = sorted(p.stem for p in PHOTOS.glob("*.jpg"))
    for name in names:
        rgb, mask = load(name, masks)
        r = report[name] = {}
        save = lambda key, img: Image.fromarray(img).save(out / f"{name}__{key}.png")
        white = on_white(rgb, mask)
        for style in STYLES:
            for tag, src in (("raw", rgb), ("bg", white)):
                t = time.perf_counter()
                y = infer(sess[style], src, long_edge)
                r[f"{style}_{tag}"] = {**metrics(y, mask), "ms": round((time.perf_counter() - t) * 1000)}
                save(f"{style}_{tag}", (y * 255).astype(np.uint8))
        for sm, fn in SMOOTHERS.items():
            t0 = time.perf_counter()
            pre = on_white(fn(clahe(rgb)), mask)
            pre_ms = (time.perf_counter() - t0) * 1000
            save(f"pre_{sm}", pre)
            for style in ("contour", "anime"):
                y = infer(sess[style], pre, long_edge)
                r[f"{style}_bg_{sm}"] = {**metrics(y, mask), "pre_ms": round(pre_ms)}
                save(f"{style}_bg_{sm}", (y * 255).astype(np.uint8))
                for blob in (60, 200):
                    ink, outline = postprocess(y, mask, min_blob=blob)
                    final = compose(ink, outline, mask)
                    save(f"final_{style}_{sm}_b{blob}", final)
                    r[f"final_{style}_{sm}_b{blob}"] = metrics(1 - ((ink | outline) > 0).astype(np.float32), mask)
        # Outline only (no neural network at all): the deterministic baseline.
        _, outline = postprocess(np.ones(mask.shape, np.float32), mask, keep_interior=False)
        save("final_outline_only", compose(np.zeros_like(mask), outline, mask))
        print(name, "done", flush=True)
    (out / "variants.json").write_text(json.dumps(report, indent=1))


# ---------- benchmark ----------
def bench_one(models: Path, style: str, provider: str, edge: int):
    import psutil

    proc = psutil.Process()
    t = time.perf_counter()
    s = session(models, style, provider)
    load_ms = (time.perf_counter() - t) * 1000
    rgb = np.array(Image.open(PHOTOS / "sideboard_front.jpg").convert("RGB"))
    t = time.perf_counter()
    infer(s, rgb, edge)
    first_ms = (time.perf_counter() - t) * 1000
    c0, t0 = proc.cpu_times(), time.perf_counter()
    runs = []
    for _ in range(5):
        t = time.perf_counter()
        infer(s, rgb, edge)
        runs.append((time.perf_counter() - t) * 1000)
    wall = time.perf_counter() - t0
    c1 = proc.cpu_times()
    cpu = (c1.user + c1.system - c0.user - c0.system) / wall
    import resource

    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (1024 * 1024)  # macOS: bytes
    print(json.dumps({"style": style, "provider": provider, "edge": edge, "load_ms": round(load_ms),
                      "first_ms": round(first_ms), "median_ms": round(sorted(runs)[2]),
                      "cpu_cores_busy": round(cpu, 2), "peak_rss_mb": round(peak)}))


def bench(models: Path, out: Path):
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for style in ("contour", "contour_fp32", "anime", "opensketch"):
        for provider in ("cpu", "coreml"):
            for edge in (512, 768, 1024, 1536):
                if style != "contour" and edge not in (1024,):
                    continue
                r = subprocess.run([sys.executable, "-I", __file__, "_bench_one", str(models), style, provider,
                                    str(edge)], capture_output=True, text=True, timeout=600)
                line = (r.stdout.strip().splitlines() or ["{}"])[-1]
                try:
                    row = json.loads(line)
                except json.JSONDecodeError:
                    row = {"style": style, "provider": provider, "edge": edge, "error": r.stderr[-300:]}
                rows.append(row)
                print(row, flush=True)
    (out / "bench.json").write_text(json.dumps(rows, indent=1))


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "_bench_one":
        bench_one(Path(sys.argv[2]), sys.argv[3], sys.argv[4], int(sys.argv[5]))
    else:
        args = dict(zip(sys.argv[2::2], sys.argv[3::2]))
        if cmd == "variants":
            variants(Path(args["--models"]), Path(args["--masks"]), Path(args["--out"]))
        elif cmd == "bench":
            bench(Path(args["--models"]), Path(args["--out"]))
