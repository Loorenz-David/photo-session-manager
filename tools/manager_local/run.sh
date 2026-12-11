#!/usr/bin/env bash
# The local Manager (MG1·U4; book 09D §14): an isolated Manager on this Mac for try-outs, built from
# Manager's own simulator machinery without editing Manager's repository. Production is never
# touched. See README.md.
#
#   tools/manager_local/run.sh up [--port 8765] [--wake-port 8766] [--keep-db]
#   tools/manager_local/run.sh key | sleep | read [SKU…] | check
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP="${PSM_MANAGER_APP:-$HOME/Desktop/Developer/BeyoApps_2025/ManagerBeyo-app/backend/app}"
PY="$APP/.venv/bin/python"

if [[ ! -x "$PY" ]]; then
  echo "Manager's Python was not found at $PY (set PSM_MANAGER_APP to Manager's backend/app folder)." >&2
  exit 2
fi

# Never write bytecode into Manager's tree (or ours).
export PYTHONDONTWRITEBYTECODE=1

command="${1:-}"
case "$command" in
  up | key | sleep | read)
    exec "$PY" "$HERE/manager_local.py" --app "$APP" "$@"
    ;;
  check)
    shift
    exec "$PY" "$HERE/check.py" --app "$APP" --run "$HERE/run.sh" "$@"
    ;;
  *)
    sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
    exit 2
    ;;
esac
