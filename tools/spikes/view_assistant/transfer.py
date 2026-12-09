import sys, os, json, base64, io, urllib.request
from PIL import Image, ImageDraw, ImageFont
example, target, lines, effort, out = sys.argv[1], sys.argv[2], sys.argv[3].split('|'), sys.argv[4], sys.argv[5]
def enc(p):
    im=Image.open(p).convert('RGB'); im.thumbnail((1024,1024)); b=io.BytesIO(); im.save(b,'JPEG',quality=88)
    return im, "data:image/jpeg;base64,"+base64.b64encode(b.getvalue()).decode()
_, ex = enc(example); tim, tg = enc(target)
pt={"type":"object","additionalProperties":False,"required":["x","y"],"properties":{"x":{"type":"number"},"y":{"type":"number"}}}
schema={"type":"object","additionalProperties":False,"required":["lines"],"properties":{"lines":{"type":"array","items":{"type":"object","additionalProperties":False,"required":["name","found","a","b"],"properties":{"name":{"type":"string"},"found":{"type":"boolean"},"a":pt,"b":pt}}}}}
instr=("The first image is an EXAMPLE furniture line drawing on which the owner drew dimension lines. The second image is a NEW "
 "line drawing of a different piece of the same kind. For each named dimension line of the example, find what it measures on "
 "the new drawing and give its two measured ends on the new drawing's outline, as x, y in normalised coordinates of the second "
 "image (0,0 top-left, 1,1 bottom-right). Give the points the measurement is taken between (on the piece itself, e.g. the outer "
 "edges of the top, the inner edges of two legs, the floor under a leg), not where the example's line is drawn off to the side. "
 "found=false (zeros) if the new piece has no such measurement or you are unsure.")
body={"model":"gpt-6.1-terra","reasoning":{"effort":effort},"instructions":instr,
 "input":[{"role":"user","content":[{"type":"input_text","text":"Example lines: "+"; ".join(lines)},
  {"type":"input_image","image_url":ex},{"type":"input_image","image_url":tg}]}],
 "text":{"format":{"type":"json_schema","name":"lines","strict":True,"schema":schema}}}
req=urllib.request.Request("https://api.openai.com/v1/responses",data=json.dumps(body).encode(),headers={"Authorization":"Bearer "+os.environ["OPENAI_API_KEY"],"Content-Type":"application/json"})
r=json.load(urllib.request.urlopen(req,timeout=300))
txt=[c["text"] for o in r["output"] if o.get("type")=="message" for c in o["content"] if c.get("type")=="output_text"][0]
res=json.loads(txt); u=r.get("usage",{})
print(os.path.basename(out), effort, u.get("input_tokens"), u.get("output_tokens"), json.dumps(res))
d=ImageDraw.Draw(tim); W,H=tim.size; cols=['#d62728','#1f77b4','#2ca02c','#9467bd']
for i,l in enumerate(res["lines"]):
    if not l["found"]: continue
    c=cols[i%4]; a=(l["a"]["x"]*W,l["a"]["y"]*H); b=(l["b"]["x"]*W,l["b"]["y"]*H)
    d.line([a,b],fill=c,width=4)
    for p in (a,b): d.ellipse((p[0]-8,p[1]-8,p[0]+8,p[1]+8),outline=c,width=4)
    d.text(((a[0]+b[0])/2+8,(a[1]+b[1])/2+6),l["name"],fill=c)
tim.save(out+'.png'); json.dump({"answer":res,"usage":u},open(out+'.json','w'),indent=1)
