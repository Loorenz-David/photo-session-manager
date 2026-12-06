#!/bin/zsh
# Live style test 08D (owner approved key use 2026-12-06). Usage: OPENAI_API_KEY=... style.sh <name> [tag]
set -euo pipefail
: "${OPENAI_API_KEY:?missing}"
L=${0:A:h}; NAME=$1; TAG=${2:-v1}
MODEL=${MODEL:-gpt-image-2}; QUALITY=${QUALITY:-medium}
PROMPT=${PROMPT:-$(cat $L/prompt_$TAG.txt)}
OUT=$L/out/${NAME}_$TAG
python3 -I -c "
from PIL import Image; im=Image.open('$L/in/$NAME.png').convert('RGB'); im.thumbnail((1536,1536)); im.save('$OUT.input.jpg',quality=92)"
curl -sS https://api.openai.com/v1/images/edits \
  -H "Authorization: Bearer $OPENAI_API_KEY" \
  -F "image[]=@$OUT.input.jpg" \
  --form-string "model=$MODEL" --form-string "prompt=$PROMPT" \
  --form-string "background=transparent" --form-string "output_format=png" \
  --form-string "quality=$QUALITY" --form-string "size=auto" --form-string "n=1" \
  -o "$OUT.response.json"
python3 -I - "$OUT.response.json" "$OUT.png" <<'PY'
import sys, json, base64
r = json.load(open(sys.argv[1]))
if 'error' in r: sys.exit('API error: ' + r['error'].get('message', '?'))
open(sys.argv[2], 'wb').write(base64.b64decode(r['data'][0]['b64_json']))
print('usage', json.dumps(r.get('usage')))
r['data'][0]['b64_json'] = '<stripped>'; json.dump(r, open(sys.argv[1], 'w'), indent=1)
PY
echo "ok $OUT.png"
