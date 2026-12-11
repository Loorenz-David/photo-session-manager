import sys, os, json, base64, uuid, urllib.request
INSTR = open(sys.argv[1]).read().strip()
for name in sys.argv[2:]:
    data = open(f'in/{name}_photo.png','rb').read()
    b = uuid.uuid4().hex; parts=[]
    def field(k,v): parts.append(f'--{b}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'.encode())
    parts.append(f'--{b}\r\nContent-Disposition: form-data; name="image[]"; filename="photo.png"\r\nContent-Type: image/png\r\n\r\n'.encode()+data+b'\r\n')
    for k,v in [("model","gpt-image-2"),("prompt",INSTR),("output_format","png"),("quality","low"),("size","auto"),("n","1")]: field(k,v)
    body=b''.join(parts)+f'--{b}--\r\n'.encode()
    req=urllib.request.Request("https://api.openai.com/v1/images/edits",data=body,headers={"Authorization":"Bearer "+os.environ["OPENAI_API_KEY"],"Content-Type":f"multipart/form-data; boundary={b}"})
    try:
        r=json.load(urllib.request.urlopen(req,timeout=300))
    except urllib.error.HTTPError as e:
        print(name, 'HTTP', e.code, e.read()[:300]); continue
    open(f'in/{name}_drawing.png','wb').write(base64.b64decode(r["data"][0]["b64_json"]))
    print(name, 'ok', r.get('usage',{}))
