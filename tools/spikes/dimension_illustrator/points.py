import sys, os, json, base64, io, urllib.request
from PIL import Image, ImageDraw
photo=sys.argv[1]; names=sys.argv[2].split('|'); out=sys.argv[3]
im=Image.open(photo).convert('RGB'); im.thumbnail((1024,1024)); b=io.BytesIO(); im.save(b,'JPEG',quality=88)
schema={"type":"object","additionalProperties":False,"required":["points"],"properties":{"points":{"type":"array","items":{"type":"object","additionalProperties":False,"required":["name","found","x","y"],"properties":{"name":{"type":"string"},"found":{"type":"boolean"},"x":{"type":"number"},"y":{"type":"number"}}}}}}
instr=("You locate named spots on a furniture piece in a photo. For each name give the spot as x, y in normalised image coordinates "
 "(0,0 top-left, 1,1 bottom-right), on the piece itself. found=false (x=y=0) when the spot is not visible or you are unsure.")
body={"model":"gpt-6.1-terra","reasoning":{"effort":"low"},"instructions":instr,
 "input":[{"role":"user","content":[{"type":"input_text","text":"Spots: "+"; ".join(names)},{"type":"input_image","image_url":"data:image/jpeg;base64,"+base64.b64encode(b.getvalue()).decode()}]}],
 "text":{"format":{"type":"json_schema","name":"points","strict":True,"schema":schema}}}
req=urllib.request.Request("https://api.openai.com/v1/responses",data=json.dumps(body).encode(),headers={"Authorization":"Bearer "+os.environ["OPENAI_API_KEY"],"Content-Type":"application/json"})
r=json.load(urllib.request.urlopen(req,timeout=180))
txt=[c["text"] for o in r["output"] if o.get("type")=="message" for c in o["content"] if c.get("type")=="output_text"][0]
res=json.loads(txt); print(os.path.basename(photo), json.dumps(res), r.get("usage",{}).get("input_tokens"), r.get("usage",{}).get("output_tokens"))
json.dump({"names":names,"answer":res,"usage":r.get("usage")},open(out+".json","w"),indent=1)
d=ImageDraw.Draw(im); W,H=im.size
for p in res["points"]:
    if p["found"]:
        x,y=p["x"]*W,p["y"]*H; d.ellipse((x-9,y-9,x+9,y+9),outline='red',width=4); d.text((x+12,y-8),p["name"],fill='red')
im.save(out+".jpg")
