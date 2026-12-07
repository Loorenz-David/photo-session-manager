"""Mock of the house look (owner 2026-12-07, image #33): palette snap + catalogue-style dimension lines.
R&D only — the production change goes into psm-illustrate (compose / layer). Usage:
    python3 -I tools/spikes/dimension_illustrator/house_look.py <drawing.png> <out.png> <view json>
view json: {"bottom": "190 cm", "left": "76 cm", "top": null, "right": null}
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

FONT = Path(__file__).resolve().parents[3] / "crates/illustrate/assets/fonts/Inter-Regular.ttf"
INK, CREAM, GREIGE, METAL = (59, 52, 48), (239, 232, 222), (205, 195, 182), (158, 150, 141)
SHADOW = (226, 223, 219)
PALETTE = [INK, CREAM, GREIGE, METAL, (245, 244, 242), (236, 234, 231), SHADOW, (255, 255, 255)]  # three soft shadow tints
DIM_LINE, DIM_TICK, DIM_TEXT = (200, 193, 185), (59, 52, 48), (92, 85, 80)


def snap(rgb):
    """Each pixel to the house palette plus the half-way blends between ink and each fill (smooth outlines)."""
    pal = PALETTE + [tuple((np.array(INK) + np.array(c)) // 2) for c in (CREAM, GREIGE, METAL)]
    pal = np.array(pal, np.int32)
    flat = rgb.reshape(-1, 3).astype(np.int32)
    d = ((flat[:, None, :] - pal[None, :, :]) ** 2).sum(-1)
    return pal[d.argmin(1)].reshape(rgb.shape).astype(np.uint8)


def piece_box(rgb):
    """Bounding box of what is not white or shadow-grey (the piece itself)."""
    lum = rgb.mean(axis=2)
    sat = rgb.max(axis=2).astype(int) - rgb.min(axis=2)
    solid = (lum < 215) | ((lum < 250) & (sat > 6))
    ys, xs = np.nonzero(solid)
    return xs.min(), ys.min(), xs.max(), ys.max()


def dim_line(d, a, b, label, side, font, off):
    (x0, y0), (x1, y1) = a, b
    tick = 12
    if side in ("bottom", "top"):
        y = y0 + off if side == "bottom" else y0 - off
        ext_from = y0 + (6 if side == "bottom" else -6)
        for x in (x0, x1):
            d.line([(x, ext_from), (x, y + (10 if side == "bottom" else -10))], fill=DIM_LINE, width=3)
        tw = d.textlength(label, font=font)
        mid = (x0 + x1) / 2
        gap = tw / 2 + 14
        d.line([(x0, y), (mid - gap, y)], fill=DIM_LINE, width=3)
        d.line([(mid + gap, y), (x1, y)], fill=DIM_LINE, width=3)
        for x in (x0, x1):
            d.line([(x - tick, y + tick), (x + tick, y - tick)], fill=DIM_TICK, width=4)
        d.text((mid, y), label, fill=DIM_TEXT, font=font, anchor="mm")
    else:
        x = x0 - off if side == "left" else x0 + off
        ext_from = x0 + (-6 if side == "left" else 6)
        for y in (y0, y1):
            d.line([(ext_from, y), (x + (-10 if side == "left" else 10), y)], fill=DIM_LINE, width=3)
        return x


def compose(drawing_path, out_path, view):
    src = Image.open(drawing_path).convert("RGB")
    rgb = snap(np.array(src))
    img = Image.fromarray(rgb)
    x0, y0, x1, y1 = piece_box(rgb)
    m = int(max(img.size) * 0.16)
    canvas = Image.new("RGB", (img.width + 2 * m, img.height + 2 * m), "white")
    canvas.paste(img, (m, m))
    x0, y0, x1, y1 = x0 + m, y0 + m, x1 + m, y1 + m
    d = ImageDraw.Draw(canvas)
    font = ImageFont.truetype(str(FONT), int(max(canvas.size) * 0.03))
    off = int(max(canvas.size) * 0.045)
    if view.get("bottom"):
        dim_line(d, (x0, y1), (x1, y1), view["bottom"], "bottom", font, off)
    if view.get("top"):
        dim_line(d, (x0, y0), (x1, y0), view["top"], "top", font, off)
    for side in ("left", "right"):
        if not view.get(side):
            continue
        edge = x0 if side == "left" else x1
        x = dim_line(d, (edge, y0), (edge, y1), view[side], side, font, off)
        label = view[side]
        tw = d.textlength(label, font=font)
        mid = (y0 + y1) / 2
        gap = tw / 2 + 14
        d.line([(x, y0), (x, mid - gap)], fill=DIM_LINE, width=3)
        d.line([(x, mid + gap), (x, y1)], fill=DIM_LINE, width=3)
        for y in (y0, y1):
            d.line([(x - 12, y + 12), (x + 12, y - 12)], fill=DIM_TICK, width=4)
        txt = Image.new("RGBA", (int(tw) + 8, int(font.size) + 12), (255, 255, 255, 0))
        ImageDraw.Draw(txt).text((txt.width / 2, txt.height / 2), label, fill=DIM_TEXT, font=font, anchor="mm")
        txt = txt.rotate(90, expand=True)
        canvas.paste(txt, (int(x - txt.width / 2), int(mid - txt.height / 2)), txt)
    canvas = canvas.resize((1600, int(1600 * canvas.height / canvas.width)), Image.Resampling.LANCZOS)
    canvas.save(out_path)


if __name__ == "__main__":
    compose(sys.argv[1], sys.argv[2], json.loads(sys.argv[3]))
