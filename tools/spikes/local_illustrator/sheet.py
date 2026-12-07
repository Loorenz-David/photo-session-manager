"""Comparison sheets for the local illustration lab (R&D only).

    python -I tools/spikes/local_illustrator/sheet.py --lab <lab out dir> --ai <dir of original AI drawings> \
        --cli <psm-illustrate binary> --out <dir> [--tiles key1,key2,...]

One JPEG per photo: labelled tiles in a grid. The last tile is the chosen local drawing run through the production
engine (`psm-illustrate draw`) with a width and a height line, so the dimension pipeline is exercised for real.
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

REPO = Path(__file__).resolve().parents[3]
PHOTOS = REPO / "crates/illustrate/fixtures/photos"
FONT = REPO / "crates/illustrate/assets/fonts/Inter-Medium.ttf"
TILE, PAD, LABEL = 360, 10, 26

DEFAULT_TILES = [
    ("photo", "Photo"),
    ("ai", "External AI (gpt-image-2)"),
    ("contour_raw", "Contour · raw photo"),
    ("anime_raw", "Anime · raw photo"),
    ("opensketch_raw", "OpenSketch · raw photo"),
    ("contour_bg", "Contour · background removed"),
    ("anime_bg", "Anime · background removed"),
    ("contour_bg_meanshift", "Contour · bg + mean-shift"),
    ("anime_bg_l0", "Anime · bg + L0 smoothing"),
    ("final_outline_only", "Outline only (no network)"),
    ("final_contour_meanshift_b200", "Local final · contour"),
    ("engine", "Local final + dimension lines"),
]


def tile(img: Image.Image, label: str, font) -> Image.Image:
    img = img.convert("RGBA")
    bg = Image.new("RGBA", img.size, (255, 255, 255, 255))
    img = Image.alpha_composite(bg, img).convert("RGB")
    img.thumbnail((TILE, TILE))
    t = Image.new("RGB", (TILE, TILE + LABEL), "white")
    t.paste(img, ((TILE - img.width) // 2, LABEL + (TILE - img.height) // 2))
    ImageDraw.Draw(t).text((4, 4), label, fill=(30, 30, 30), font=font)
    return t


def engine_draw(cli: str, drawing: Path) -> Image.Image:
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        view = {"lines": [
            {"id": "w", "rule": "extent", "side": "bottom", "row": 0, "direction": "straight", "flip": False},
            {"id": "h", "rule": "extent", "side": "right", "row": 0, "direction": "straight", "flip": False}]}
        (d / "v.json").write_text(json.dumps(view))
        (d / "vals.json").write_text(json.dumps({"w": {"value": "120", "unit_dmm": 100},
                                                 "h": {"value": "75", "unit_dmm": 100}}))
        out = d / "x.webp"
        r = subprocess.run([cli, "draw", "--drawing", str(drawing), "--view", str(d / "v.json"), "--values",
                            str(d / "vals.json"), "--out", str(out), "--report", str(d / "r.json")],
                           capture_output=True, text=True)
        if r.returncode != 0:
            return Image.new("RGB", (TILE, TILE), (255, 220, 220))
        return Image.open(out).copy()


def main():
    a = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    lab, ai, out = Path(a["--lab"]), Path(a["--ai"]), Path(a["--out"])
    out.mkdir(parents=True, exist_ok=True)
    tiles = DEFAULT_TILES
    if "--tiles" in a:
        want = a["--tiles"].split(",")
        tiles = [t for t in DEFAULT_TILES if t[0] in want] + [(k, k) for k in want if k not in dict(DEFAULT_TILES)]
    final_key = a.get("--final", "final_contour_meanshift_b200")
    font = ImageFont.truetype(str(FONT), 15)
    head = ImageFont.truetype(str(FONT), 20)
    cols = 4
    for photo in sorted(PHOTOS.glob("*.jpg")):
        name = photo.stem
        imgs = []
        for key, label in tiles:
            if key == "photo":
                img = Image.open(photo)
            elif key == "ai":
                p = ai / f"{name}_v2.png"
                img = Image.open(p) if p.exists() else Image.new("RGB", (TILE, TILE), (240, 240, 240))
            elif key == "engine":
                img = engine_draw(a["--cli"], lab / f"{name}__{final_key}.png")
            else:
                p = lab / f"{name}__{key}.png"
                img = Image.open(p) if p.exists() else Image.new("RGB", (TILE, TILE), (240, 240, 240))
            imgs.append(tile(img, label, font))
        rows = (len(imgs) + cols - 1) // cols
        sheet = Image.new("RGB", (cols * (TILE + PAD) + PAD, 40 + rows * (TILE + LABEL + PAD) + PAD), (246, 246, 244))
        ImageDraw.Draw(sheet).text((PAD, 10), name, fill=(0, 0, 0), font=head)
        for i, t in enumerate(imgs):
            sheet.paste(t, (PAD + (i % cols) * (TILE + PAD), 40 + (i // cols) * (TILE + LABEL + PAD)))
        sheet.save(out / f"{name}.jpg", quality=86)
        print(out / f"{name}.jpg")


if __name__ == "__main__":
    main()
