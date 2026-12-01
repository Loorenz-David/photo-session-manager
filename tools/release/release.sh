#!/usr/bin/env bash
# Build, check and pack a Session Manager release in one command (CR18 RS1–RS4; book 11 decisions 3–4).
#
#   tools/release/release.sh --sdk <Sony SDK root> [--out <zip>] [--dry-run]
#   tools/release/release.sh --package <Session Manager.app> --out <zip>      (step 5 only)
#
# Five steps, each printed as `step <k>/5 <what>: <command>` before it runs; a failing step stops the script and no
# zip is written:
#   1. the camera helper against the SDK (tools/sidecar/build.sh --sdk <root>)
#   2. the app (npm run tauri -- build --bundles app), signed with the local signing identity when this Mac has it
#      (PSM_SIGNING_IDENTITY, default "Session Manager Local Signing"; made once by make_signing_identity.sh),
#      ad hoc otherwise (tauri.conf.json keeps "-")
#   3. the signature (codesign --verify --deep --strict; Authority=<identity> or Signature=adhoc)
#   4. the bundled helper's build = this commit (git rev-parse --short=12 HEAD, no -dirty)
#   5. the zip: "Session Manager.app" + "Install Session Manager.command" (an existing zip at --out is first renamed
#      "<stem> (previous).zip")
set -euo pipefail

usage() {
  echo "usage: tools/release/release.sh --sdk <sdk root> [--out <zip>] [--dry-run]" >&2
  echo "       tools/release/release.sh --package <app> --out <zip>" >&2
  exit 2
}

repo="$(cd "$(dirname "$0")/../.." && pwd)"
installer="$repo/tools/release/install_session_manager.command"
identity="${PSM_SIGNING_IDENTITY:-Session Manager Local Signing}"
sdk=""
out="$HOME/Desktop/Session Manager.zip"
dry_run=0
package=""
while [ $# -gt 0 ]; do
  case "$1" in
    --sdk)
      [ $# -ge 2 ] || usage
      sdk="$2"
      shift
      ;;
    --out)
      [ $# -ge 2 ] || usage
      out="$2"
      shift
      ;;
    --package)
      [ $# -ge 2 ] || usage
      package="$2"
      shift
      ;;
    --dry-run) dry_run=1 ;;
    *) usage ;;
  esac
  shift
done
case "$out" in
  /*) ;;
  *) out="$PWD/$out" ;;
esac

app="$repo/apps/desktop/src-tauri/target/release/bundle/macos/Session Manager.app"

# Temporary files of step 5, removed however the script ends.
stage=""
tmp_zip=""
cleanup() {
  [ -n "$stage" ] && rm -rf "$stage"
  [ -n "$tmp_zip" ] && rm -f "$tmp_zip"
  return 0
}
trap cleanup EXIT

# Step 5: the zip, written beside --out first and moved into place only when complete.
pack() {
  local source_app="$1" previous
  stage="$(mktemp -d)"
  tmp_zip="$(dirname "$out")/.$(basename "$out").partial-$$"
  /usr/bin/ditto "$source_app" "$stage/Session Manager.app"
  cp "$installer" "$stage/Install Session Manager.command"
  chmod 755 "$stage/Install Session Manager.command"
  /usr/bin/ditto -c -k --norsrc --noextattr --noacl "$stage" "$tmp_zip"
  if [ -e "$out" ]; then
    previous="${out%.zip} (previous).zip"
    rm -f "$previous"
    mv "$out" "$previous"
  fi
  mv "$tmp_zip" "$out"
}
step5_line() {
  echo "step 5/5 pack $out: Session Manager.app + Install Session Manager.command"
}

if [ -n "$package" ]; then
  [ -d "$package" ] || { echo "App not found: $package" >&2; exit 2; }
  step5_line
  pack "$package"
  echo "Packed: $out"
  exit 0
fi

[ -n "$sdk" ] || usage
[ "$dry_run" -eq 1 ] && echo "Dry run: nothing is built, signed or written."
if [ ! -d "$sdk" ]; then
  echo "SDK folder not found: $sdk" >&2
  exit 1
fi
sdk="$(cd "$sdk" && pwd)"

# RS2: the local identity when this Mac has it (listing identities reads no keychain item).
signed_by="ad hoc"
config_args=()
config_text=""
if security find-identity -v -p codesigning 2>/dev/null | grep -F -q "\"$identity\""; then
  signed_by="$identity"
  config_json="{\"bundle\":{\"macOS\":{\"signingIdentity\":\"$identity\"}}}"
  config_args=(--config "$config_json")
  config_text=" --config '$config_json'"
else
  echo "Warning: no local signing identity \"$identity\" on this Mac. This build is signed ad hoc, so the work Mac will ask again for the saved keys. Run tools/release/make_signing_identity.sh once to fix this."
fi

build_id="$(git -C "$repo" rev-parse --short=12 HEAD)"
helper="$app/Contents/MacOS/camera-sidecar"
line1="step 1/5 build the camera helper: tools/sidecar/build.sh --sdk $sdk"
line2="step 2/5 build the app (signing: $signed_by): npm run tauri -- build --bundles app$config_text"
line3="step 3/5 check the signature: codesign --verify --deep --strict $app"
line4="step 4/5 check the helper's build: $helper version → build $build_id"

if [ "$dry_run" -eq 1 ]; then
  echo "$line1"
  echo "$line2"
  echo "$line3"
  echo "$line4"
  step5_line
  exit 0
fi

echo "$line1"
"$repo/tools/sidecar/build.sh" --sdk "$sdk"

echo "$line2"
(cd "$repo/apps/desktop" && npm run tauri -- build --bundles app "${config_args[@]+"${config_args[@]}"}")

echo "$line3"
codesign --verify --deep --strict "$app"
details="$(codesign -dv --verbose=2 "$app" 2>&1)"
if [ "$signed_by" = "ad hoc" ]; then
  grep -q "^Signature=adhoc" <<<"$details" || { echo "The app is not signed ad hoc:" >&2; echo "$details" >&2; exit 1; }
else
  grep -F -q "Authority=$identity" <<<"$details" || { echo "The app is not signed by \"$identity\":" >&2; echo "$details" >&2; exit 1; }
fi

echo "$line4"
helper_build="$("$helper" version | sed -n 's/.*"build":"\([^"]*\)".*/\1/p')"
if [ "$helper_build" != "$build_id" ]; then
  echo "The bundled camera helper is build \"$helper_build\", not this commit ($build_id). Commit the helper's sources and run again." >&2
  exit 1
fi

step5_line
pack "$app"
size="$(du -h "$out" | cut -f1 | tr -d ' ')"
echo "Release ready: $out (build $build_id, signed by $signed_by, $size)"
