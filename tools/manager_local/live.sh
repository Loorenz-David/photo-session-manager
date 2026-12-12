#!/usr/bin/env bash
# MG9 — the live check (book 09D §14, card 9): our backend, with its real Manager adapter, against
# the isolated local Manager. Never production: both addresses are 127.0.0.1 and the run's host
# guard aborts on any other host. Called by `run.sh live`.
#
# 1. builds the run (`cargo build -p psm-testkit --example manager_live`);
# 2. starts `run.sh up` on free ports in the background and waits until it is ready;
# 3. runs the scripted day and the §14.1 scenarios (one PASS/FAIL line per plan row);
# 4. stops the local Manager (its database is dropped) and checks Manager's repository is untouched;
# 5. writes the evidence (`docs/intention/evidence/manager_live_check.md`; no key, no ids) and
#    prints `N passed, M failed`.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
APP="${PSM_MANAGER_APP:-$HOME/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app}"
PY="$APP/.venv/bin/python"
STATE_DIR="$HOME/.psm-local-manager"
EVIDENCE="${PSM_LIVE_EVIDENCE:-$ROOT/docs/intention/evidence/manager_live_check.md}"

if [[ -f "$STATE_DIR/up.json" ]] && kill -0 "$("$PY" -c 'import json,sys;print(json.load(open(sys.argv[1]))["pid"])' "$STATE_DIR/up.json")" 2>/dev/null; then
  echo "A local Manager is running: stop it first (the live check starts its own)." >&2
  exit 2
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/psm-live.XXXXXX")"
chmod 700 "$WORK"
OUT="$WORK/run.txt"
UP_LOG="$WORK/up.log"
UP_PID=""

manager_repo() { git -C "$APP" rev-parse --show-toplevel 2>/dev/null || echo "$APP"; }
repo_status() { git -C "$(manager_repo)" status --short; }

stop_up() {
  if [[ -n "$UP_PID" ]] && kill -0 "$UP_PID" 2>/dev/null; then
    kill -INT "$UP_PID" 2>/dev/null || true
    for _ in $(seq 1 90); do kill -0 "$UP_PID" 2>/dev/null || break; sleep 1; done
    kill -0 "$UP_PID" 2>/dev/null && kill -KILL "$UP_PID" 2>/dev/null || true
  fi
  UP_PID=""
}
cleanup() { stop_up; rm -rf "$WORK"; }
trap cleanup EXIT

echo "Building the live run…"
(cd "$ROOT" && cargo build -q -p psm-testkit --example manager_live)

BEFORE="$(repo_status)"
read -r PORT WAKE_PORT < <("$PY" -c '
import socket
def free():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p
print(free(), free())')

echo "Starting the local Manager on 127.0.0.1:$PORT (wake stub $WAKE_PORT)…"
"$HERE/run.sh" up --port "$PORT" --wake-port "$WAKE_PORT" >"$UP_LOG" 2>&1 &
UP_PID=$!
for _ in $(seq 1 180); do
  grep -q "Local Manager ready" "$UP_LOG" && break
  kill -0 "$UP_PID" 2>/dev/null || break
  sleep 1
done
if ! grep -q "Local Manager ready" "$UP_LOG"; then
  echo "The local Manager did not start:" >&2
  tail -20 "$UP_LOG" >&2
  exit 1
fi
# The run reads the key and ids from the launcher's state file; a copy (mode 600, in this run's
# private folder) is kept only to check that none of them reached the evidence.
cp "$STATE_DIR/state.json" "$WORK/state.json"

echo "Running the live check…"
set +e
(cd "$ROOT" && cargo run -q -p psm-testkit --example manager_live -- \
  --server "http://127.0.0.1:$PORT" --wake "http://127.0.0.1:$WAKE_PORT" \
  --state "$STATE_DIR/state.json" --run "$HERE/run.sh") 2>"$WORK/run.err" | tee "$OUT"
RUN_STATUS=${PIPESTATUS[0]}
set -e

echo "Stopping the local Manager…"
stop_up

row() { # row <ok 0|1> <text> [detail]
  if [[ "$1" == 1 ]]; then echo "  PASS  $2"; else echo "  FAIL  $2${3:+: $3}"; fi
}
{
  echo "- MG9·C6(b) production untouched"
  if [[ "$RUN_STATUS" == 0 ]] && ! grep -q PSM_ABORTED "$OUT"; then
    row 1 "MG9·C6(b) the run ended normally (no call refused by the host guard)"
  else
    row 0 "MG9·C6(b) the run ended normally (no call refused by the host guard)" "exit $RUN_STATUS; $(tail -3 "$WORK/run.err" | tr '\n' ' ')"
  fi
  AFTER="$(repo_status)"
  if [[ -z "$BEFORE" && -z "$AFTER" ]]; then
    row 1 "MG9·C6(b) Manager's repository status is empty before and after"
  else
    row 0 "MG9·C6(b) Manager's repository status is empty before and after" "before: ${BEFORE:-empty}; after: ${AFTER:-empty}"
  fi
  absent="$("$HERE/run.sh" read PSMT-01 2>&1 || true)"
  if [[ "$absent" == *"No local Manager database"* ]]; then
    row 1 "MG9·C6(b) psm_local_manager was dropped"
  else
    row 0 "MG9·C6(b) psm_local_manager was dropped"
  fi
} | tee -a "$OUT"

# The evidence: the rows in words, the date, both commits; nothing secret.
MANAGER_COMMIT="$(git -C "$(manager_repo)" rev-parse --short HEAD 2>/dev/null || echo unknown)"
OUR_COMMIT="$(git -C "$ROOT" rev-parse --short HEAD)"
if [[ -n "$(git -C "$ROOT" status --short -- crates tools apps 2>/dev/null)" ]]; then
  OUR_COMMIT="$OUR_COMMIT (with uncommitted changes)"
fi
write_evidence() {
  local passed failed
  passed=$(grep -c '^  PASS' "$OUT" || true)
  failed=$(grep -c '^  FAIL' "$OUT" || true)
  {
    echo "# Manager live check (MG9; book 09D §14, §14.1, MC-MG13 §3)"
    echo
    echo "Written by \`tools/manager_local/run.sh live\`: our backend (the real Manager adapter and"
    echo "\`ReqwestManager\`, fake Capture One and fake shop) against the isolated local Manager on this Mac"
    echo "(\`psm_local_manager\`, seeded with 09D §14.1's items). Production Manager, its wake service and"
    echo "Shopify were never called. Manager's own records were read back between steps (\`run.sh read --json\`)."
    echo
    echo "- Date: $(date '+%Y-%m-%d %H:%M %Z')"
    echo "- Manager commit: \`$MANAGER_COMMIT\`"
    echo "- Session Manager commit: \`$OUR_COMMIT\`"
    echo "- Result: **$passed passed, $failed failed**"
    echo
    echo "## Checks"
    echo
    echo '```'
    grep -E '^(- |  PASS|  FAIL|  \()' "$OUT"
    echo '```'
    echo
    echo "## How the run acts"
    echo
    echo "- The photographer is \`psm-test\`, picked from Manager's own list, with the pause reason"
    echo "  \`Product photos\`, as Settings → Manager is filled in by hand. Three app instances (three"
    echo "  data folders, three launches) stand for this Mac, \"another Mac\" and a third one for C3(b)."
    echo "- Our clock is a test clock moved forward by the run (heartbeats every 60 s of it); Manager's clock"
    echo "  is real, so the whole run takes well under Manager's 3-minute heartbeat expiry."
    echo "- \"In Manager\" (C3(c)): \`run.sh pause PSMT-01 psm-test\` pauses the step through Manager's own"
    echo "  step command (\`transition_step_state\`), as a manager would in Manager's app."
    echo "- C2(b): the run's transport sends the \`set\`, lets Manager apply it, then reports a timeout to"
    echo "  the app instead of the answer; the app retries the same bytes (after its wake flow)."
    echo "- C5(a), PSMT-05: the app stores Manager's step reference only from accepted task work, a"
    echo "  completion or a correction, so a never-worked, unpublished item has none and its correction is"
    echo "  not offered. The run stores the reference an \`open\` status read returns (MC-MG13 §2) before"
    echo "  pressing the correction; everything after that is the app's own path."
  } >"$EVIDENCE"
}
write_evidence

# C6(a): the evidence holds every row, the date and both commits, and no key or id.
secrets_found="$("$PY" - "$WORK/state.json" "$EVIDENCE" <<'EOF'
import json, sys
state = json.load(open(sys.argv[1]))
text = open(sys.argv[2]).read()
values = [state["key"], state["reason_id"], *state["workers"].values()]
print(sum(1 for v in values if v and v in text))
EOF
)"
rows_listed=1
for r in 'C1(a)' 'C1(b)' 'C2(a)' 'C2(b)' 'C3(a)' 'C3(b)' 'C3(c)' 'C3(d)' 'C4(a)' 'C4(b)' 'C4(c)' 'C5(a)' 'C5(b)' 'C6(b)'; do
  grep -qF "MG9·$r" "$EVIDENCE" || rows_listed=0
done
{
  echo "- MG9·C6(a) the evidence"
  if [[ "$secrets_found" == 0 && "$rows_listed" == 1 ]] && grep -q "Manager commit" "$EVIDENCE" && grep -q "Date:" "$EVIDENCE"; then
    row 1 "MG9·C6(a) the evidence lists every row with PASS/FAIL, the date and both commits; no key, no worker id"
  else
    row 0 "MG9·C6(a) the evidence lists every row with PASS/FAIL, the date and both commits; no key, no worker id" "secret values found: $secrets_found; every row listed: $rows_listed"
  fi
} | tee -a "$OUT"
write_evidence

PASSED=$(grep -c '^  PASS' "$OUT" || true)
FAILED=$(grep -c '^  FAIL' "$OUT" || true)
echo
grep '^  FAIL' "$OUT" || true
echo "$PASSED passed, $FAILED failed"
echo "Evidence: ${EVIDENCE#"$ROOT/"}"
[[ "$FAILED" == 0 ]]
