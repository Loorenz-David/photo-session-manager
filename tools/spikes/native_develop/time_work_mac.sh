#!/bin/bash
# Speed test of native development on this Mac (chapter 10K, ledger entry M-ND4). It needs no Xcode and
# nothing installed: it drives Apple's RAW engine through the built-in JavaScript bridge (osascript).
#
# READ-ONLY on your photos: it reads a few RAWs and writes test JPEGs only into a temporary folder,
# which it deletes at the end. It changes nothing in Session Manager or Capture One.
#
# Usage:  bash time_work_mac.sh                 # 8 newest RAWs under Session Manager's capture root
#         bash time_work_mac.sh /path/to/folder # 8 newest RAWs in that folder (searched recursively)
# Output: ~/Desktop/psm-timing-<date>.txt (also printed)
set -u
N=8
SETTINGS="$HOME/Library/Application Support/com.loorenz.sessionmanager/settings.json"
OUT="$HOME/Desktop/psm-timing-$(date +%Y%m%d-%H%M).txt"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/psm-timing.XXXXXX")

if [ $# -ge 1 ]; then SRC="$1"; else
  DOC=$(plutil -extract document_id raw -o - "$SETTINGS" 2>/dev/null)
  [ -f "$DOC" ] && DOC=$(dirname "$DOC")
  SRC="${PSM_CAPTURE_ROOT:-$DOC/Capture}"
fi
[ -d "$SRC" ] || { echo "Folder not found: $SRC  (run again with a folder: bash time_work_mac.sh /path/to/raws)"; exit 1; }

# The N newest RAWs over 10 MB (skips placeholders)
LIST="$TMP/list.txt"
find "$SRC" -type f -iname '*.arw' -size +10M -print0 2>/dev/null | xargs -0 stat -f '%m %N' 2>/dev/null \
  | sort -rn | head -$N | cut -d' ' -f2- > "$LIST"
[ -s "$LIST" ] || { echo "No RAWs found under $SRC"; exit 1; }

cat > "$TMP/probe.js" <<'JS'
ObjC.import('Foundation'); ObjC.import('CoreImage'); ObjC.import('CoreGraphics');
function run(argv) {
  const tmp = argv[0], files = argv.slice(1);
  const now = () => $.NSDate.date.timeIntervalSince1970 * 1000;
  const ctx = $.CIContext.contextWithOptions($());
  const cs = $.CGColorSpaceCreateWithName($.kCGColorSpaceSRGB);
  const jpeg = (img, name) => ctx.writeJPEGRepresentationOfImageToURLColorSpaceOptionsError(
    img, $.NSURL.fileURLWithPath(tmp + '/' + name + '.jpg'), cs, $(), $());
  const lines = [];
  files.forEach((p, i) => {
    const name = p.split('/').pop();
    // 1. Full size: open + develop (lens correction on) + one JPEG encode
    let t = now();
    const f = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p));
    if (!f || f.isNil()) { lines.push(name + '\tnot decodable'); return; }
    const okFull = jpeg(f.outputImage, 'full' + i);
    const full = now() - t;
    // 2. Preview 2560 px on the long side
    t = now();
    const g = $.CIRAWFilter.filterWithImageURL($.NSURL.fileURLWithPath(p));
    g.setScaleFactor(2560 / 9504);
    jpeg(g.outputImage, 'prev' + i);
    const prev = now() - t;
    // 3. Interactive: 6 exposure changes on the open preview, each rendered
    const steps = [];
    [0.3, -0.3, 0.6, -0.2, 0.1, 0].forEach((ev, k) => {
      t = now(); g.setExposure(ev); jpeg(g.outputImage, 'int' + i + '_' + k); steps.push(now() - t);
    });
    steps.sort((a, b) => a - b);
    lines.push([name, okFull ? 'ok' : 'FAILED', 'lens ' + (f.lensCorrectionSupported ? 'yes' : 'no'),
      'full ' + Math.round(full) + ' ms', 'preview ' + Math.round(prev) + ' ms',
      'slider median ' + Math.round(steps[3]) + ' ms, worst ' + Math.round(steps[5]) + ' ms'].join('\t'));
  });
  return lines.join('\n');
}
JS

{
  echo "Session Manager native development speed test, $(date)"
  sw_vers | tr '\n' ' '; echo
  sysctl -n machdep.cpu.brand_string hw.model; echo "memory $(( $(sysctl -n hw.memsize) / 1073741824 )) GB"
  echo "RAWs from: $SRC"
  echo "(the first photo includes the engine's start-up; full = develop at 9504x6336 + JPEG)"
  echo
} > "$OUT"
FILES=()
while IFS= read -r l; do FILES+=("$l"); done < "$LIST"
/usr/bin/time -l osascript -l JavaScript "$TMP/probe.js" "$TMP" "${FILES[@]}" >> "$OUT" 2> "$TMP/time.txt"
echo >> "$OUT"
awk '/real/ {print "total time " $1 " s"} /maximum resident set size/ {printf "peak memory %.1f GB\n", $1/1073741824}' "$TMP/time.txt" >> "$OUT"
grep -i 'error' "$TMP/time.txt" >> "$OUT"

rm -f "$TMP"/*.jpg "$TMP"/*.js "$TMP"/*.txt; rmdir "$TMP" 2>/dev/null
cat "$OUT"
echo
echo "Saved to $OUT. Send that file back."
