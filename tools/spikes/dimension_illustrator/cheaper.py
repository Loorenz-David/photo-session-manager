"""Cheaper style call test (owner 2026-12-07, option 2): same prompt, lower quality and/or a smaller input photo.

    OPENAI_API_KEY=… python3 -I tools/spikes/dimension_illustrator/cheaper.py <in dir> <out dir>

Variants (name: quality, input long edge):
  A_low_1536: low, 1536 (today's input)   B_low_1024: low, 1024   C_med_1024: medium, 1024
Each drawing is then judged by the production-shape check (gpt-6.1-terra, low, strict schema; same instructions as
compare.py). Writes <out>/<variant>/<name>.png and <out>/results.json (usage, cost, verdict). Never prints the key.
"""
import base64
import io
import json
import os
import sys
import time
import urllib.error
import urllib.request
import uuid
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image

HERE = Path(__file__).parent
PROMPT = (HERE / "prompt_v2.txt").read_text()
KEY = os.environ["OPENAI_API_KEY"]
VARIANTS = {"A_low_1536": ("low", 1536), "B_low_1024": ("low", 1024), "C_med_1024": ("medium", 1024)}
IN_USD, OUT_IMG_USD = 8.0, 30.0  # per million tokens, gpt-image-2 (price table)


def jpeg(path, edge):
    im = Image.open(path).convert("RGB")
    im.thumbnail((edge, edge))
    b = io.BytesIO()
    im.save(b, "JPEG", quality=92)
    return b.getvalue()


def multipart(fields, files):
    boundary = uuid.uuid4().hex
    out = io.BytesIO()
    for k, v in fields.items():
        out.write(f'--{boundary}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'.encode())
    for k, (fname, data, ctype) in files.items():
        out.write(f'--{boundary}\r\nContent-Disposition: form-data; name="{k}"; filename="{fname}"\r\n'
                  f"Content-Type: {ctype}\r\n\r\n".encode())
        out.write(data)
        out.write(b"\r\n")
    out.write(f"--{boundary}--\r\n".encode())
    return out.getvalue(), f"multipart/form-data; boundary={boundary}"


def post(url, data, ctype, timeout=300):
    req = urllib.request.Request(url, data=data, headers={"Authorization": "Bearer " + KEY, "Content-Type": ctype})
    for attempt in range(3):
        try:
            return json.load(urllib.request.urlopen(req, timeout=timeout))
        except urllib.error.HTTPError as e:
            body = e.read()[:300].decode(errors="replace")
            if e.code in (429, 500, 502, 503) and attempt < 2:
                time.sleep(5 * (attempt + 1))
                continue
            return {"error": {"message": f"HTTP {e.code}: {body}"}}
        except Exception as e:  # network
            if attempt < 2:
                time.sleep(5)
                continue
            return {"error": {"message": str(e)}}


def style(src, quality, edge, dest):
    data, ctype = multipart({"model": "gpt-image-2", "prompt": PROMPT, "output_format": "png", "quality": quality,
                             "size": "auto", "n": "1"}, {"image[]": ("in.jpg", jpeg(src, edge), "image/jpeg")})
    t = time.perf_counter()
    r = post("https://api.openai.com/v1/images/edits", data, ctype)
    secs = time.perf_counter() - t
    if r.get("error"):
        return {"error": r["error"].get("message", "?"), "secs": round(secs, 1)}
    dest.write_bytes(base64.b64decode(r["data"][0]["b64_json"]))
    u = r.get("usage", {})
    cost = u.get("input_tokens", 0) * IN_USD / 1e6 + u.get("output_tokens", 0) * OUT_IMG_USD / 1e6
    return {"in_tokens": u.get("input_tokens"), "out_tokens": u.get("output_tokens"), "usd": round(cost, 4),
            "secs": round(secs, 1), "size": r.get("size")}


SCHEMA = {"type": "object", "additionalProperties": False,
          "required": ["faithful", "missing_parts", "extra_parts", "shape_differences"],
          "properties": {"faithful": {"type": "boolean"}, "missing_parts": {"type": "array", "items": {"type": "string"}},
                         "extra_parts": {"type": "array", "items": {"type": "string"}},
                         "shape_differences": {"type": "array", "items": {"type": "string"}}}}
INSTR = ("You check a product line drawing against the photo it was drawn from. The drawing is meant to be simplified: "
         "no colour, texture, grain, fabric, shadow or background. Ignore those. Report only structural differences a "
         "buyer would care about: a part visible in the photo that is missing in the drawing (a leg, rail, stretcher, "
         "door, drawer, handle, armrest, cushion, shelf), a part in the drawing that is not in the photo, or a clearly "
         "different shape or proportion. faithful = true only if there are none.")


def b64img(path):
    im = Image.open(path).convert("RGBA")
    bg = Image.new("RGBA", im.size, (255, 255, 255, 255))
    bg.alpha_composite(im)
    im = bg.convert("RGB")
    im.thumbnail((1024, 1024))
    b = io.BytesIO()
    im.save(b, "JPEG", quality=88)
    return base64.b64encode(b.getvalue()).decode()


def judge(photo, drawing):
    body = {"model": "gpt-6.1-terra", "reasoning": {"effort": "low"}, "instructions": INSTR,
            "input": [{"role": "user", "content": [
                {"type": "input_text", "text": "Image 1: the photo. Image 2: the drawing."},
                {"type": "input_image", "image_url": "data:image/jpeg;base64," + b64img(photo)},
                {"type": "input_image", "image_url": "data:image/jpeg;base64," + b64img(drawing)}]}],
            "text": {"format": {"type": "json_schema", "name": "drawing_check", "strict": True, "schema": SCHEMA}}}
    r = post("https://api.openai.com/v1/responses", json.dumps(body).encode(), "application/json", timeout=180)
    if r.get("error"):  # the Responses API always carries "error": null on success
        return {"error": r["error"].get("message", "?")}
    txt = [c["text"] for o in r["output"] if o.get("type") == "message" for c in o["content"]
           if c.get("type") == "output_text"][0]
    return {**json.loads(txt), "in_tokens": r.get("usage", {}).get("input_tokens"),
            "out_tokens": r.get("usage", {}).get("output_tokens")}


def job(args):
    try:
        return _job(args)
    except Exception as e:  # one failure never loses the others
        print("job failed", args[2], args[0].stem, e, flush=True)
        return {"variant": args[2], "name": args[0].stem, "style": {"error": str(e)}, "judge": {}}


def _job(args):
    src, out, variant = args
    q, edge = VARIANTS[variant]
    dest = out / variant / f"{src.stem}.png"
    dest.parent.mkdir(parents=True, exist_ok=True)
    s = style(src, q, edge, dest)
    j = judge(src, dest) if "error" not in s else {"error": "no drawing"}
    print(variant, src.stem, s.get("usd"), s.get("secs"), j.get("faithful"), s.get("error", ""), flush=True)
    row = {"variant": variant, "name": src.stem, "style": s, "judge": j}
    with open(out / "results.jsonl", "a") as f:
        f.write(json.dumps(row) + "\n")
    return row


def main():
    src_dir, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    work = [(p, out, v) for v in VARIANTS for p in sorted(src_dir.glob("*.png"))]
    with ThreadPoolExecutor(4) as pool:
        results = list(pool.map(job, work))
    (out / "results.json").write_text(json.dumps(results, indent=1))


if __name__ == "__main__":
    main()
