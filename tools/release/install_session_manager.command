#!/bin/zsh
# Install Session Manager (CR18 IN1–IN8; book 11 "Updating to a new version" decision 3).
#
# Packed in the release zip as "Install Session Manager.command", beside "Session Manager.app". Opening it:
#   1. checks the app beside it is Session Manager (IN1);
#   2. copies it into Applications under a hidden name and clears the download mark (IN5, first half);
#   3. asks a running Session Manager to quit (the terminate signal, which the app treats like ⌘Q), and ends it
#      if it does not quit in time (IN2–IN3);
#   4. ends a camera helper left from an earlier run (IN4; only processes started from our data folder's
#      camera/sony/<version>/camera-sidecar);
#   5. puts the new app in place of the old one (IN5, second half; the old one is kept until the new one is in place)
#      and opens it (IN6).
# It never writes under the data folder and never signals any other process (M39 read with D29).
#
# Overrides (tests): PSM_INSTALL_APPS_DIR, PSM_INSTALL_DATA_DIR, PSM_INSTALL_BUNDLE_ID, PSM_INSTALL_QUIT_WAIT_S,
# PSM_INSTALL_OPEN_CMD.
emulate -L zsh
setopt no_nomatch
typeset -F SECONDS  # fractional, for the waits below

APPS="${PSM_INSTALL_APPS_DIR:-/Applications}"
DATA="${PSM_INSTALL_DATA_DIR:-$HOME/Library/Application Support/com.loorenz.sessionmanager}"
ID="${PSM_INSTALL_BUNDLE_ID:-com.loorenz.sessionmanager}"
QUIT_WAIT_S="${PSM_INSTALL_QUIT_WAIT_S:-10}"
OPEN_CMD="${PSM_INSTALL_OPEN_CMD:-open}"

here="${0:A:h}"
new="$here/Session Manager.app"
target="$APPS/Session Manager.app"
copy="$APPS/.Session Manager.app.installing-$$"
previous="$APPS/.Session Manager.app.previous-$$"

say() { print -r -- "$1"; }
# A stop: remove the partial copy (if any), say why, exit non-zero (IN8).
stop() {
  [[ -e "$copy" ]] && rm -rf -- "$copy"
  say "$1"
  exit 1
}
# The last non-empty line of an error output, as the <reason> of a message.
reason_of() {
  local text="$1" line last=""
  for line in "${(@f)text}"; do
    [[ -n "${line// /}" ]] && last="$line"
  done
  print -r -- "${last:-unknown error}"
}
trim_leading() {
  local s="$1"
  print -r -- "${s#"${s%%[![:space:]]*}"}"
}
# The pids of the processes whose argument line begins with $1 (never this installer).
pids_with_prefix() {
  local prefix="$1" line pid args
  /bin/ps -axww -o pid=,args= | while IFS= read -r line; do
    line="$(trim_leading "$line")"
    pid="${line%% *}"
    args="$(trim_leading "${line#* }")"
    [[ "$pid" == <-> && "$pid" != "$$" ]] || continue
    [[ "$args" == "$prefix"* ]] && print -r -- "$pid"
  done
}
# IN4: our camera helpers: the argument line begins with $DATA/camera/sony/, then one path segment, then
# /camera-sidecar, then the end of the line or a space (LO1's rule).
helper_pids() {
  local base="$DATA/camera/sony/" line pid args rest segment program
  /bin/ps -axww -o pid=,args= | while IFS= read -r line; do
    line="$(trim_leading "$line")"
    pid="${line%% *}"
    args="$(trim_leading "${line#* }")"
    [[ "$pid" == <-> && "$pid" != "$$" ]] || continue
    [[ "$args" == "$base"* ]] || continue
    rest="${args#"$base"}"
    segment="${rest%%/*}"
    [[ -n "$segment" && "$segment" != "$rest" ]] || continue
    program="${rest#*/}"
    [[ "$program" == "camera-sidecar" || "$program" == "camera-sidecar "* ]] && print -r -- "$pid"
  done
}
alive() { kill -0 "$1" 2>/dev/null; }
# Waits up to $1 seconds until none of the remaining arguments is alive; true when all are gone.
wait_gone() {
  local pid deadline=$(( SECONDS + $1 ))
  shift
  while true; do
    local any=0
    for pid in "$@"; do alive "$pid" && any=1; done
    (( any == 0 )) && return 0
    (( SECONDS >= deadline )) && return 1
    sleep 0.1
  done
}

say "Installing the new Session Manager."

# IN1: the app beside this installer, and that it is Session Manager.
[[ -d "$new" ]] || stop "Session Manager.app was not found next to this installer. Unpack the whole zip and open the installer from that folder. Nothing was changed."
found_id="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$new/Contents/Info.plist" 2>/dev/null)"
[[ "$found_id" == "$ID" ]] || stop "The app next to this installer is not Session Manager. Nothing was changed."

# IN5 (first half): the complete copy beside the old app, without the download mark.
if ! copy_error="$(/usr/bin/ditto "$new" "$copy" 2>&1)"; then
  stop "The new version could not be copied into Applications ($(reason_of "$copy_error")). Nothing was changed."
fi
/usr/bin/xattr -dr com.apple.quarantine "$copy" 2>/dev/null

# IN2: the running app: started from Applications' Session Manager.app, or the app with our bundle id.
running=(${(f)"$(pids_with_prefix "$APPS/Session Manager.app/Contents/MacOS/")"})
by_id="$(/usr/bin/lsappinfo info -only pid -app "$ID" 2>/dev/null)"
by_id="${by_id//[^0-9]/}"
if [[ -n "$by_id" && "$by_id" != "0" && ${running[(Ie)$by_id]} -eq 0 ]]; then
  running+=("$by_id")
fi

# IN3: ask, then end.
if (( ${#running} > 0 )); then
  say "Session Manager is open; asking it to quit…"
  for pid in "${running[@]}"; do kill -TERM "$pid" 2>/dev/null; done
  if wait_gone "$QUIT_WAIT_S" "${running[@]}"; then
    say "Session Manager quit."
  else
    for pid in "${running[@]}"; do alive "$pid" && kill -KILL "$pid" 2>/dev/null; done
    if wait_gone 2 "${running[@]}"; then
      say "Session Manager did not quit in time ($QUIT_WAIT_S s), so it was ended."
    else
      stop "Session Manager could not be ended. Quit it yourself (or restart the Mac) and open the installer again. Nothing was changed."
    fi
  fi
fi

# IN4: a camera helper left from an earlier run (the data folder is only read).
helpers=(${(f)"$(helper_pids)"})
for pid in "${helpers[@]}"; do
  kill -TERM "$pid" 2>/dev/null
  if ! wait_gone 1 "$pid"; then
    kill -KILL "$pid" 2>/dev/null
    wait_gone 1 "$pid"
  fi
  say "Ended a camera helper left from an earlier run."
done

# IN5 (second half): swap; the old app is moved aside only now, and comes back if the new one cannot be put in place.
if [[ -e "$target" ]]; then
  if ! move_error="$(/bin/mv "$target" "$previous" 2>&1)"; then
    stop "The new version could not be put in place ($(reason_of "$move_error")). The previous version was kept."
  fi
fi
if ! move_error="$(/bin/mv "$copy" "$target" 2>&1)"; then
  [[ -e "$previous" ]] && /bin/mv "$previous" "$target"
  stop "The new version could not be put in place ($(reason_of "$move_error")). The previous version was kept."
fi
[[ -e "$previous" ]] && rm -rf -- "$previous"
say "The new version is in Applications."

# IN6–IN7: open it, once.
say "Opening Session Manager."
"$OPEN_CMD" "$target"
say "Done. You can close this window."
exit 0
