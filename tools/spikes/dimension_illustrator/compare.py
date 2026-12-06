import sys, os, json, base64, io, urllib.request
from PIL import Image
def b64(path):
    im=Image.open(path).convert('RGBA'); bg=Image.new('RGBA',im.size,(255,255,255,255)); bg.alpha_composite(im)
    im=bg.convert('RGB'); im.thumbnail((1024,1024)); b=io.BytesIO(); im.save(b,'JPEG',quality=88); return base64.b64encode(b.getvalue()).decode()
photo, drawing = sys.argv[1], sys.argv[2]
schema={"type":"object","additionalProperties":False,"required":["faithful","missing_parts","extra_parts","shape_differences"],
 "properties":{"faithful":{"type":"boolean"},"missing_parts":{"type":"array","items":{"type":"string"}},
 "extra_parts":{"type":"array","items":{"type":"string"}},"shape_differences":{"type":"array","items":{"type":"string"}}}}
instr=("You check a product line drawing against the photo it was drawn from. The drawing is meant to be simplified: no colour, "
 "texture, grain, fabric, shadow or background. Ignore those. Report only structural differences a buyer would care about: "
 "a part visible in the photo that is missing in the drawing (a leg, rail, stretcher, door, drawer, handle, armrest, cushion, shelf), "
 "a part in the drawing that is not in the photo, or a clearly different shape or proportion. faithful = true only if there are none.")
body={"model":"gpt-6.1-terra","reasoning":{"effort":"low"},"instructions":instr,
 "input":[{"role":"user","content":[{"type":"input_text","text":"Image 1: the photo. Image 2: the drawing."},
   {"type":"input_image","image_url":"data:image/jpeg;base64,"+b64(photo)},{"type":"input_image","image_url":"data:image/jpeg;base64,"+b64(drawing)}]}],
 "text":{"format":{"type":"json_schema","name":"drawing_check","strict":True,"schema":schema}}}
req=urllib.request.Request("https://api.openai.com/v1/responses",data=json.dumps(body).encode(),headers={"Authorization":"Bearer "+os.environ["OPENAI_API_KEY"],"Content-Type":"application/json"})
try:
    r=json.load(urllib.request.urlopen(req,timeout=180))
except urllib.error.HTTPError as e:
    print(os.path.basename(drawing),"HTTP",e.code,e.read()[:300]); sys.exit()
txt=[c["text"] for o in r["output"] if o.get("type")=="message" for c in o["content"] if c.get("type")=="output_text"][0]
print(os.path.basename(drawing), json.dumps(json.loads(txt)), "usage", r.get("usage",{}).get("input_tokens"), r.get("usage",{}).get("output_tokens"))
