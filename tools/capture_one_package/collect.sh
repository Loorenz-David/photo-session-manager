#!/bin/bash
# Collect a reference package of how Capture One is really used on this Mac, for the native image engine
# assessment (docs/intention/improved-session-manager/native_image_engine_assessment.md, proofs R0/R1).
#
# READ-ONLY: it only copies files and reads the app's database; it changes nothing in Capture One,
# Session Manager or the capture folders. No secrets: settings are read key by key (no tokens), the
# database is queried, never copied, and Capture One's preferences/licence are not touched.
#
# Usage:  bash collect.sh                      # the 6 newest item folders that still hold RAWs
#         bash collect.sh SKU-A SKU-B ...      # these item folders (names under <document>/Capture/)
# Output: ~/Desktop/psm-c1-package-<date>/     (override with PSM_PKG_OUT; capture root with PSM_CAPTURE_ROOT)
set -u
DATA="$HOME/Library/Application Support/com.loorenz.sessionmanager"
DB="$DATA/session_manager.db"
SETTINGS="$DATA/settings.json"
CO_SUPPORT="$HOME/Library/Application Support/Capture One"
OUT="${PSM_PKG_OUT:-$HOME/Desktop/psm-c1-package-$(date +%Y%m%d-%H%M)}"
N_DEFAULT=6
mkdir -p "$OUT/items" "$OUT/thumbs" "$OUT/capture_one_support" "$OUT/system"
note() { echo "$*" | tee -a "$OUT/README.txt"; }
note "Session Manager / Capture One reference package, $(date)"

# 1. This Mac and Capture One's version
{ sw_vers; sysctl -n machdep.cpu.brand_string hw.model hw.memsize; df -h "$HOME"; } > "$OUT/system/system.txt" 2>&1
for app in /Applications/Capture\ One*.app; do
  [ -d "$app" ] && echo "$app $(defaults read "$app/Contents/Info" CFBundleShortVersionString 2>/dev/null)"
done > "$OUT/system/capture_one_version.txt"

# 2. Session Manager settings: only these keys
for k in document_id style_name preview_recipe master_recipe default_shape output_format; do
  v=$(plutil -extract "$k" json -o - "$SETTINGS" 2>/dev/null || plutil -extract "$k" raw -o - "$SETTINGS" 2>/dev/null)
  printf '%s = %s\n' "$k" "$v"
done > "$OUT/system/session_manager_settings.txt"

# 3. Capture One styles, presets, guides, recipes, defaults (what "the retouch already set" is made of);
#    queues, logs and diagnostics are skipped, and so is anything over 50 MB
if [ -d "$CO_SUPPORT" ]; then
  du -sh "$CO_SUPPORT"/* > "$OUT/capture_one_support/_listing.txt" 2>/dev/null
  for d in "$CO_SUPPORT"/*; do
    name=$(basename "$d")
    case "$name" in Batch*|Diagnostics*|Errors*|Rollbar*|*Cache*|*Log*) continue ;; esac
    if [ "$(du -sk "$d" | cut -f1)" -lt 51200 ]; then ditto "$d" "$OUT/capture_one_support/$name"
    else note "Skipped Capture One support folder $name (over 50 MB)"; fi
  done
else
  note "No Capture One support folder at $CO_SUPPORT"
fi

# 4. The capture root (the Capture One document's Capture folder) and the document itself
DOC=$(plutil -extract document_id raw -o - "$SETTINGS" 2>/dev/null)
[ -f "$DOC" ] && DOC=$(dirname "$DOC")
CAP="${PSM_CAPTURE_ROOT:-$DOC/Capture}"
if [ ! -d "$CAP" ]; then
  note "Capture folder not found ($CAP). Run again with PSM_CAPTURE_ROOT=/path/to/Capture bash collect.sh"
  exit 1
fi
note "Capture root: $CAP"
for f in "$DOC"/*.cosessiondb; do
  [ -f "$f" ] || continue
  if [ "$(du -sk "$f" | cut -f1)" -lt 512000 ]; then mkdir -p "$OUT/capture_one_document"; cp -p "$f" "$OUT/capture_one_document/"
  else note "Skipped $(basename "$f") (over 500 MB)"; fi
done

# 5. Items: RAWs, Capture One's per-image settings and masks, the app's previews, framings and final outputs
ITEMS=()
if [ $# -gt 0 ]; then ITEMS=("$@")
else
  while IFS= read -r d; do ITEMS+=("$(basename "$d")"); done < <(
    ls -1dt "$CAP"/*/ 2>/dev/null | while IFS= read -r d; do
      ls "$d" | grep -qi '\.arw$' && echo "${d%/}"
    done | head -n "$N_DEFAULT")
fi
[ ${#ITEMS[@]} -eq 0 ] && note "No item folder with RAWs found under $CAP"
for it in "${ITEMS[@]}"; do
  src="$CAP/$it"; dst="$OUT/items/$it"
  [ -d "$src" ] || { note "Not found: $src"; continue; }
  mkdir -p "$dst/raw" "$dst/capture_one" "$dst/adjusted_previews" "$dst/outputs"
  find "$src" -maxdepth 1 -type f -iname '*.arw' -exec cp -p {} "$dst/raw/" \;
  [ -d "$src/CaptureOne" ] && rsync -a --exclude 'Cache' --exclude 'Proxies' "$src/CaptureOne/" "$dst/capture_one/"
  q=$(printf '%s' "$it" | sed "s/'/''/g")
  where="p.raw_path LIKE '%/$q/%'"
  sqlite3 -readonly -header -csv "$DB" "SELECT p.id, p.raw_path, p.classification, p.position, p.adjusted_preview_path,
      c.kind, c.shape, c.quarter_turns, c.flip, c.straighten, c.x, c.y, c.w, c.h, c.frame_w, c.frame_h, c.geometry, c.origin
      FROM photos p LEFT JOIN compositions c ON c.photo_id = p.id WHERE $where ORDER BY p.position;" > "$dst/photos.csv"
  sqlite3 -readonly "$DB" "SELECT adjusted_preview_path FROM photos p WHERE $where AND adjusted_preview_path IS NOT NULL;" |
    while IFS= read -r f; do [ -f "$f" ] && cp -p "$f" "$dst/adjusted_previews/$(basename "$(dirname "$f")")-$(basename "$f")"; done
  sqlite3 -readonly "$DB" "SELECT DISTINCT raw_path FROM photos p WHERE $where;" | while IFS= read -r raw; do
    pk=$(printf '%s' "$raw" | shasum -a 256 | cut -c1-16)
    o="$DATA/outputs/${pk:0:2}/$pk"
    [ -d "$o" ] && { mkdir -p "$dst/outputs/$(basename "$raw")"; cp -p "$o"/*.jpg "$dst/outputs/$(basename "$raw")/" 2>/dev/null; }
  done
  note "Item $it: $(ls "$dst/raw" | wc -l | tr -d ' ') RAWs, $(find "$dst/capture_one" -type f | wc -l | tr -d ' ') Capture One files, $(ls "$dst/adjusted_previews" | wc -l | tr -d ' ') previews, $(find "$dst/outputs" -type f | wc -l | tr -d ' ') outputs"
done

# 6. Small thumbnails of every item still on this Mac (for the roller-colour count over the catalogue)
find "$DATA/previews" -type f -name 'thumb-*.jpg' 2>/dev/null | head -5000 | while IFS= read -r f; do
  cp -p "$f" "$OUT/thumbs/$(basename "$(dirname "$f")")-$(basename "$f")"
done
if [ -d "$DATA/previews/archived" ]; then
  mkdir -p "$OUT/thumbs/archived"
  find "$DATA/previews/archived" -type f -name '*.jpg' | head -3000 | while IFS= read -r f; do
    cp -p "$f" "$OUT/thumbs/archived/$(basename "$(dirname "$f")")-$(basename "$f")"
  done
fi

note "Thumbnails: $(find "$OUT/thumbs" -type f | wc -l | tr -d ' ')"
note "Done: $OUT ($(du -sh "$OUT" | cut -f1))"
