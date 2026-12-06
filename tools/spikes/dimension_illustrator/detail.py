# Detail view test (08D): same styled drawing, AI-located spots on the drawing, code-drawn detail lines.
import sys, os, json, base64, io, urllib.request, subprocess
from PIL import Image
from collections import deque
name, view, out = sys.argv[1], json.loads(sys.argv[2]), sys.argv[3]
DIMSPIKE = sys.argv[4]
src = Image.open(f"out/{name}_v2.png").convert('RGB'); W0, H0 = src.size
# 1. clear pure white: edge-connected + enclosed regions
px = src.load(); white = lambda p: min(p) >= 245
seen = bytearray(W0*H0); rgba = src.convert('RGBA'); rp = rgba.load()
for sy in range(H0):
    for sx in range(W0):
        i = sy*W0+sx
        if seen[i] or not white(px[sx, sy]): continue
        comp = []; q = deque([(sx, sy)]); seen[i] = 1; edge = False
        while q:
            x, y = q.popleft(); comp.append((x, y))
            if x in (0, W0-1) or y in (0, H0-1): edge = True
            for a, b in ((x+1,y),(x-1,y),(x,y+1),(x,y-1)):
                if 0 <= a < W0 and 0 <= b < H0 and not seen[b*W0+a] and white(px[a, b]):
                    seen[b*W0+a] = 1; q.append((a, b))
        if edge or len(comp) > 150:
            for x, y in comp: rp[x, y] = (255, 255, 255, 0)
bb = rgba.getbbox()  # opaque box
# 2. locate spots on the drawing
spots = sorted({s for l in view for s in (l["a"], l["b"]) if s != "FLOOR"})
im = src.copy(); im.thumbnail((1024, 1024)); buf = io.BytesIO(); im.save(buf, 'JPEG', quality=90)
schema = {"type":"object","additionalProperties":False,"required":["points"],"properties":{"points":{"type":"array","items":{"type":"object","additionalProperties":False,"required":["name","found","x","y"],"properties":{"name":{"type":"string"},"found":{"type":"boolean"},"x":{"type":"number"},"y":{"type":"number"}}}}}}
instr = ("You locate named spots on a furniture line drawing. For each name give the exact spot as x, y in normalised image coordinates "
         "(0,0 top-left, 1,1 bottom-right), on the drawn outline of the piece. found=false (x=y=0) if the spot is not visible or you are unsure.")
body = {"model":"gpt-6.1-terra","reasoning":{"effort":"low"},"instructions":instr,
        "input":[{"role":"user","content":[{"type":"input_text","text":"Spots, answer in this order: "+"; ".join(spots)},
                 {"type":"input_image","image_url":"data:image/jpeg;base64,"+base64.b64encode(buf.getvalue()).decode()}]}],
        "text":{"format":{"type":"json_schema","name":"points","strict":True,"schema":schema}}}
req = urllib.request.Request("https://api.openai.com/v1/responses", data=json.dumps(body).encode(),
      headers={"Authorization":"Bearer "+os.environ["OPENAI_API_KEY"],"Content-Type":"application/json"})
r = json.load(urllib.request.urlopen(req, timeout=180))
txt = [c["text"] for o in r["output"] if o.get("type")=="message" for c in o["content"] if c.get("type")=="output_text"][0]
ans = json.loads(txt)["points"]
json.dump({"spots":spots,"answer":ans,"usage":r.get("usage")}, open(out+".points.json","w"), indent=1)
P = {}
for s, a in zip(spots, ans):
    if a["found"]: P[s] = (a["x"]*W0, a["y"]*H0)
# 3. canvas with margins, SVG lines
size = max(bb[2]-bb[0], bb[3]-bb[1]); fs = size*0.04; m = int(fs*5)
cw, ch = W0+2*m, H0+2*m
canvas = Image.new('RGBA', (cw, ch), (0,0,0,0)); canvas.paste(rgba, (m, m))
canvas.save(out+".base.png")
INK = "#262626"; sw = max(fs*0.09, 1.5); ah = fs*0.55
def arrow(x, y, dx, dy):
    px_, py_ = -dy, dx
    return (f'<path d="M{x-dx*ah+px_*ah*.35} {y-dy*ah+py_*ah*.35} L{x} {y} L{x-dx*ah-px_*ah*.35} {y-dy*ah-py_*ah*.35}" '
            f'fill="none" stroke="{INK}" stroke-width="{sw}" stroke-linejoin="round" stroke-linecap="round"/>')
def ln(a, b, w): return f'<line x1="{a[0]}" y1="{a[1]}" x2="{b[0]}" y2="{b[1]}" stroke="{INK}" stroke-width="{w}" stroke-linecap="round"/>'
def tx(x, y, rot, t): return f'<text x="{x}" y="{y}" transform="rotate({rot} {x} {y})" font-family="Inter" font-size="{fs}" fill="{INK}" text-anchor="middle" paint-order="stroke" stroke="#ffffff" stroke-width="{fs*0.35}" stroke-linejoin="round">{t}</text>'
svg = []; missing = []
floor_y = bb[3]
for l in view:
    def pt(s, other):
        if s == "FLOOR":
            o = P.get(other); return (o[0], floor_y) if o else None
        return P.get(s)
    a, b = pt(l["a"], l["b"]), pt(l["b"], l["a"])
    if not a or not b: missing.append(l["label"]); continue
    a = (a[0]+m, a[1]+m); b = (b[0]+m, b[1]+m); off = fs*(1.6 + 2.2*l.get("row", 0)); g = fs*0.4
    if l["axis"] == "aligned":
        import math
        dx, dy = b[0]-a[0], b[1]-a[1]; Ln = math.hypot(dx, dy); ux, uy = dx/Ln, dy/Ln
        nx, ny = -uy, ux
        # push away from the piece: compare with the opaque box centre (in canvas coordinates)
        cx, cy = (bb[0]+bb[2])/2+m, (bb[1]+bb[3])/2+m; mx_, my_ = (a[0]+b[0])/2, (a[1]+b[1])/2
        if (mx_-cx)*nx + (my_-cy)*ny < 0: nx, ny = -nx, -ny
        if l.get("place") == "inside": nx, ny = -nx, -ny
        A = (a[0]+nx*off, a[1]+ny*off); Bp = (b[0]+nx*off, b[1]+ny*off)
        for p0, p1 in ((a, A), (b, Bp)): svg.append(ln((p0[0]+nx*g, p0[1]+ny*g), (p1[0]+nx*fs*0.4, p1[1]+ny*fs*0.4), sw*0.7))
        svg += [ln(A, Bp, sw), arrow(A[0], A[1], -ux, -uy), arrow(Bp[0], Bp[1], ux, uy)]
        ang = math.degrees(math.atan2(dy, dx))
        if ang > 90: ang -= 180
        if ang <= -90: ang += 180
        # label on the outer side of the line
        lx, ly = (A[0]+Bp[0])/2 + nx*fs*0.45, (A[1]+Bp[1])/2 + ny*fs*0.45
        base_shift = fs*0.35 if ny > 0 else 0
        svg.append(f'<text x="{lx}" y="{ly}" transform="rotate({ang} {lx} {ly})" font-family="Inter" font-size="{fs}" fill="{INK}" text-anchor="middle" dominant-baseline="{"hanging" if (ny > 0) else "auto"}" paint-order="stroke" stroke="#ffffff" stroke-width="{fs*0.35}" stroke-linejoin="round">{l["value"]} cm</text>')
        continue
    if l["axis"] == "h":
        y = (min(a[1], b[1]) - off) if l["place"] == "above" else (max(a[1], b[1]) + off)
        sgn = -1 if l["place"] == "above" else 1
        for p in (a, b): svg.append(ln((p[0], p[1]+sgn*g), (p[0], y+sgn*fs*0.4), sw*0.7))
        x0, x1 = sorted((a[0], b[0])); svg += [ln((x0, y), (x1, y), sw), arrow(x0, y, -1, 0), arrow(x1, y, 1, 0)]
        svg.append(tx((x0+x1)/2, y - fs*0.45, 0, f'{l["value"]} cm'))
    else:
        side = l["place"]
        if side == "outside": side = "left" if a[0] < cw/2 else "right"
        x = (max(a[0], b[0]) + off) if side == "right" else (min(a[0], b[0]) - off)
        sgn = 1 if side == "right" else -1
        for p in (a, b): svg.append(ln((p[0]+sgn*g, p[1]), (x+sgn*fs*0.4, p[1]), sw*0.7))
        y0, y1 = sorted((a[1], b[1])); svg += [ln((x, y0), (x, y1), sw), arrow(x, y0, 0, -1), arrow(x, y1, 0, 1)]
        tx_x = x + sgn*fs*1.0
        svg.append(tx(tx_x, (y0+y1)/2, 90 if side == "right" else -90, f'{l["value"]} cm'))
open(out+".svg", "w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{cw}" height="{ch}" viewBox="0 0 {cw} {ch}">{"".join(svg)}</svg>')
res = subprocess.run([DIMSPIKE, "render", out+".base.png", out+".svg", out+".png"], capture_output=True, text=True)
print(name, "spots found", len(P), "/", len(spots), "missing lines", missing, res.stdout.strip(), res.stderr.strip()[:200], "usage", r.get("usage",{}).get("input_tokens"), r.get("usage",{}).get("output_tokens"))
