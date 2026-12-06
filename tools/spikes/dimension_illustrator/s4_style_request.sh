#!/bin/zsh
# S4 style step — READY, NOT RUN (spike 2026-12-06). Sends ONE cut-out photo to OpenAI's image
# edit endpoint and checks the answer against the Vision mask (IoU + row profile).
# Usage: OPENAI_API_KEY=... ./s4_style_request.sh <name>   (name = sideboard | chair2 | shelf | cabinet)
# Cost: one call; gpt-image-2 quality=medium ≈ $0.05 output + input image tokens (≈ $0.01).
set -euo pipefail
: "${OPENAI_API_KEY:?set OPENAI_API_KEY in the environment (never pass it on the command line)}"
S=${0:A:h}
NAME=${1:?name}
MODEL=${MODEL:-gpt-image-2}          # transparent background is a preview feature of gpt-image-2 (docs 2026-12)
QUALITY=${QUALITY:-medium}
OUT=$S/out/${NAME}_S4_${MODEL}_${QUALITY}

# 1. The cut-out: the photo with everything but the piece transparent, cropped to the piece.
python3 -I - "$S/in/$NAME.jpg" "$S/out/${NAME}_mask.png" "$OUT.input.png" <<'EOF'
import sys
from PIL import Image
photo, mask, out = sys.argv[1:4]
p = Image.open(photo).convert('RGBA'); m = Image.open(mask).convert('L')
p.putalpha(m); bb = m.getbbox(); pad = 24
box = (max(bb[0]-pad, 0), max(bb[1]-pad, 0), min(bb[2]+pad, m.width), min(bb[3]+pad, m.height))
c = p.crop(box); c.thumbnail((1536, 1536)); c.save(out)
EOF

PROMPT='Redraw this furniture piece as a clean, minimalist product illustration. Thin uniform dark grey outlines (#262626), flat light warm grey fill (#EFEBE5), no shading, no texture, no wood grain, no reflections, no shadow, no floor, no background. Keep exactly the same viewpoint, proportions and silhouette, and every visible part: every leg, rail, door, drawer, handle and gap. Do not add, remove or move any part. No text, no numbers, no dimension lines. Transparent background.'

# 2. The call (multipart; values sent with --form-string, the file with -F).
curl -sS https://api.openai.com/v1/images/edits \
  -H "Authorization: Bearer $OPENAI_API_KEY" \
  -F "image[]=@$OUT.input.png" \
  --form-string "model=$MODEL" \
  --form-string "prompt=$PROMPT" \
  --form-string "background=transparent" \
  --form-string "output_format=png" \
  --form-string "quality=$QUALITY" \
  --form-string "size=auto" \
  --form-string "n=1" \
  -o "$OUT.response.json"

# 3. Decode the image; keep the usage (tokens) for the price check; never keep the request headers.
python3 -I - "$OUT.response.json" "$OUT.png" <<'EOF'
import sys, json, base64
r = json.load(open(sys.argv[1]))
if 'error' in r: sys.exit('API error: ' + r['error'].get('message', '?'))
open(sys.argv[2], 'wb').write(base64.b64decode(r['data'][0]['b64_json']))
print('usage', json.dumps(r.get('usage')))
r['data'][0]['b64_json'] = '<stripped>'; json.dump(r, open(sys.argv[1], 'w'), indent=1)
EOF

# 4. The guard: shape overlap and the row profile (a missing leg shows up here, not in IoU).
"$S/dimspike/target/release/dimspike" iou "$OUT.png" "$S/out/${NAME}_mask.png"
echo "image: $OUT.png"
