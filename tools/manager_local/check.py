"""Self-check of the local Manager launcher (MG1·U4 rows C16–C18; not part of `cargo test`).

Starts `run.sh up` in the background on free ports, runs the rows with `httpx` (Manager's venv
has it), stops it, and prints `N passed, M failed`. Refuses to run while another `up` runs (they
would share the database name). Never prints the key.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import os
import signal
import socket
import subprocess
import sys
import time
from pathlib import Path

import httpx

HERE = Path(__file__).resolve().parent
DB_NAME = "psm_local_manager"
KEY_FILE = Path.home() / ".psm-local-manager" / "key"
PID_FILE = Path.home() / ".psm-local-manager" / "up.json"
WORKERS = ("recurring_scheduler_runner", "task_router_process", "tasks_worker")
PHASES = ["DATABASE", "SERVER", "APPLICATION", "HEALTH_CHECK"]

results: list[tuple[str, bool, str]] = []


def check(row: str, ok: bool, detail: object = "") -> bool:
    results.append((row, bool(ok), "" if ok else str(detail)[-600:]))
    print(f"  {'PASS' if ok else 'FAIL'}  {row}", flush=True)
    return bool(ok)


def free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def admin_dsn(app: Path) -> str:
    """The local Postgres's admin address, as the simulator derives it (read-only here)."""
    from dotenv import dotenv_values
    from sqlalchemy.engine import make_url

    configured = os.environ.get("DATABASE_URL") or dotenv_values(app / ".env").get("DATABASE_URL")
    if not configured:
        sys.exit("No DATABASE_URL (environment or Manager's .env).")
    url = make_url(configured)
    host = "127.0.0.1" if url.host == "localhost" else url.host
    return url.set(drivername="postgresql", host=host, database="postgres").render_as_string(hide_password=False)


def database_exists(dsn: str) -> bool:
    import asyncpg

    async def exists() -> bool:
        conn = await asyncpg.connect(dsn, timeout=10)
        try:
            return bool(await conn.fetchval("SELECT 1 FROM pg_database WHERE datname = $1", DB_NAME))
        finally:
            await conn.close()

    return asyncio.run(exists())


def descendants(pid: int) -> dict[int, str]:
    """Every process below `pid`, with its command line."""
    table = subprocess.run(["ps", "-axo", "pid=,ppid=,command="], capture_output=True, text=True).stdout
    children: dict[int, list[tuple[int, str]]] = {}
    for line in table.splitlines():
        parts = line.strip().split(None, 2)
        if len(parts) >= 2:
            children.setdefault(int(parts[1]), []).append((int(parts[0]), parts[2] if len(parts) > 2 else ""))
    out: dict[int, str] = {}
    stack = [pid]
    while stack:
        for child, command in children.get(stack.pop(), []):
            out[child] = command
            stack.append(child)
    return out


def alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False


def repo_status(app: Path) -> str:
    top = subprocess.run(["git", "-C", str(app), "rev-parse", "--show-toplevel"], capture_output=True, text=True)
    root = top.stdout.strip() or str(app)
    return subprocess.run(["git", "-C", root, "status", "--short"], capture_output=True, text=True).stdout


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--app", required=True)
    parser.add_argument("--run", required=True)
    args = parser.parse_args()
    app = Path(args.app)
    run = args.run
    if PID_FILE.exists():
        try:
            info = json.loads(PID_FILE.read_text())
            if alive(info["pid"]):
                sys.exit("A local Manager is running: stop it first (check uses the same database name).")
        except (ValueError, KeyError):
            pass
    dsn = admin_dsn(app)
    before = repo_status(app)
    print(f"Manager's repository status before: {'empty' if not before else before!r}")

    print("- C16(b) a remote database is refused")
    if database_exists(dsn):
        sys.exit(f"{DB_NAME} already exists: remove it first (a stopped `up --keep-db`?).")
    refused = subprocess.run(
        [run, "up", "--port", str(free_port()), "--wake-port", str(free_port())],
        env={**os.environ, "DATABASE_URL": "postgresql+asyncpg://u:p@db.example.com/x"},
        capture_output=True, text=True, timeout=120,
    )
    check("C16(b) exits non-zero", refused.returncode != 0, refused.returncode)
    check("C16(b) with the simulator's `Refusing to run` message", "Refusing to run" in refused.stderr + refused.stdout,
          refused.stderr[-400:])
    check("C16(b) no database created", not database_exists(dsn))

    port, wake_port = free_port(), free_port()
    log = open(Path(os.environ.get("TMPDIR", "/tmp")) / "psm-local-manager-check.log", "w")
    up = subprocess.Popen([run, "up", "--port", str(port), "--wake-port", str(wake_port)], stdout=log,
                          stderr=subprocess.STDOUT)
    api = f"http://127.0.0.1:{port}/api/v1"
    wake = f"http://127.0.0.1:{wake_port}/system"
    try:
        deadline = time.monotonic() + 180
        ready = False
        while time.monotonic() < deadline and up.poll() is None:
            if Path(log.name).read_text().find("Local Manager ready") >= 0:
                ready = True
                break
            time.sleep(0.5)
        if not check("`up` became ready", ready, Path(log.name).read_text()[-1500:]):
            return 1
        key = KEY_FILE.read_text().strip()
        http = httpx.Client(base_url=api, headers={"X-API-KEY": key}, timeout=15)

        print("- C16(a) isolated start")
        check("C16(a) database psm_local_manager exists while up", database_exists(dsn))
        workers = http.get("/photography/workers")
        names = [w["username"] for w in workers.json().get("data", {}).get("workers", [])] if workers.status_code == 200 else []
        check("C16(a) workers with the key file's key → 200 psm-test, psm-test-2",
              workers.status_code == 200 and names == ["psm-test", "psm-test-2"], (workers.status_code, names))
        wrong = httpx.get(f"{api}/photography/workers", headers={"X-API-KEY": "not-the-key"}, timeout=15)
        check("C16(a) a wrong key → 401", wrong.status_code == 401, wrong.status_code)
        worker_id = {w["username"]: w["workerId"] for w in workers.json()["data"]["workers"]}.get("psm-test", "")

        print("- C17(a) the scenario items' status")
        expected = {"PSMT-01": ("open", "pending"), "PSMT-02": ("addable", None), "PSMT-03": ("addable", None),
                    "PSMT-04": ("unavailable", None), "PSMT-05": ("open", "pending")}
        for sku, (status, step) in expected.items():
            reply = http.get("/photography/items/status", params={"sku": sku})
            photo = reply.json().get("data", {}).get("photography", {}) if reply.status_code == 200 else {}
            check(f"C17(a) {sku} → {status}" + (f" ({step})" if step else ""),
                  reply.status_code == 200 and photo.get("status") == status and photo.get("stepState") == step,
                  reply.text)
        missing = http.get("/photography/items/status", params={"sku": "PSMT-99"})
        check("C17(a) PSMT-99 → 404 ITEM_NOT_FOUND",
              missing.status_code == 404 and str(missing.json().get("error", "")).startswith("ITEM_NOT_FOUND"), missing.text)
        conflict = http.get("/photography/items/status", params={"sku": "PSMT-01", "articleNumber": "PSMA-02"})
        check("C17(a) PSMT-01 with PSMA-02 → 409 ITEM_REF_CONFLICT",
              conflict.status_code == 409 and str(conflict.json().get("error", "")).startswith("ITEM_REF_CONFLICT"),
              conflict.text)

        print("- C17(b) search and reasons")
        search = http.get("/session-manager/items/search", params={"q": "PSMT"})
        items = {i["sku"]: i for i in search.json().get("data", {}).get("items", [])} if search.status_code == 200 else {}
        check("C17(b) search q=PSMT → 5 items", sorted(items) == [f"PSMT-0{n}" for n in range(1, 6)], search.text[:400])
        first = items.get("PSMT-01", {})
        check("C17(b) PSMT-01 is an Armchair (seat) with an upholstery",
              (first.get("itemType") or {}).get("name") == "Armchair"
              and (first.get("itemType") or {}).get("majorCategory") == "seat"
              and first.get("upholstery") is not None, first)
        check("C17(b) PSMT-03 has no item type", "PSMT-03" in items and items["PSMT-03"].get("itemType") is None,
              items.get("PSMT-03"))
        reasons = http.get("/photography/pause-reasons", params={"workerId": worker_id})
        reason_names = [r["name"] for r in reasons.json().get("data", {}).get("pauseReasons", [])] if reasons.status_code == 200 else []
        check("C17(b) psm-test's reasons include Product photos", "Product photos" in reason_names, reasons.text[:300])

        print("- C18(c) the sweeper runs")
        below = descendants(up.pid)
        for name in WORKERS:
            check(f"C18(c) {name} alive", any(f"beyo_manager.workers.{name}" in c for c in below.values()),
                  list(below.values()))

        print("- C18(b) readback")
        put = http.put(f"/photography/workers/{worker_id}/activity", json={
            "instanceId": f"psm-check-{os.getpid()}", "sequence": 1, "intent": "set", "takeOver": True,
            "sessionRef": "check", "observedAt": None,
            "activity": {"kind": "photography_task", "item": {"sku": "PSMT-01"}},
        })
        check("C18(b) the task activity on PSMT-01 for psm-test is accepted",
              put.status_code == 200 and put.json()["data"]["applied"] == "started", put.text[:400])
        readback = subprocess.run([run, "read", "PSMT-01"], capture_output=True, text=True, timeout=120)
        for line in readback.stdout.splitlines():
            if not line.startswith("{"):  # Manager's own JSON log lines are left out
                print(f"    {line}")
        photo_line = next((line for line in readback.stdout.splitlines() if "step Photography" in line), "")
        check("C18(b) `read PSMT-01` shows the Photography step working",
              any(line.startswith("PSMT-01 (") for line in readback.stdout.splitlines())
              and "step Photography: working" in photo_line, (readback.stdout + readback.stderr)[-600:])
        check("C18(b) … with one open working record for psm-test", "(open 1, psm-test)" in photo_line, photo_line)
        http.put(f"/photography/workers/{worker_id}/activity", json={
            "instanceId": f"psm-check-{os.getpid()}", "sequence": 2, "intent": "set", "takeOver": True,
            "sessionRef": "check", "observedAt": None, "activity": None,
        })

        print("- C18(a) the wake stub")
        status = httpx.get(f"{wake}/status", timeout=10).json()
        check("C18(a) status while up → READY", status.get("state") == "READY", status)
        slept = subprocess.run([run, "sleep"], capture_output=True, text=True, timeout=30)
        check("C18(a) `sleep` was accepted", slept.returncode == 0, slept.stderr)
        deadline = time.monotonic() + 30
        state = None
        while time.monotonic() < deadline:
            state = httpx.get(f"{wake}/status", timeout=10).json().get("state")
            if state == "SLEEPING":
                break
            time.sleep(0.5)
        check("C18(a) then SLEEPING", state == "SLEEPING", state)
        try:
            refused_call = http.get("/photography/workers")
            check("C18(a) an API call is refused while asleep", False, refused_call.status_code)
        except httpx.TransportError as error:
            check("C18(a) an API call is refused while asleep (connection error)", True, error)
        woke = httpx.post(f"{wake}/wake", timeout=10)
        first_body = woke.json()
        phases = [first_body.get("phase")] if first_body.get("state") == "STARTING" else []
        check("C18(a) POST /system/wake → 202 STARTING", woke.status_code == 202 and first_body.get("state") == "STARTING",
              (woke.status_code, first_body))
        deadline = time.monotonic() + 120
        final = None
        while time.monotonic() < deadline:
            time.sleep(1)
            body = httpx.get(f"{wake}/status", timeout=10).json()
            if body.get("state") == "STARTING":
                if body.get("phase") != (phases[-1] if phases else None):
                    phases.append(body.get("phase"))
                continue
            final = body.get("state")
            break
        check("C18(a) phases in order DATABASE, SERVER, APPLICATION, HEALTH_CHECK", phases == PHASES, phases)
        check("C18(a) then READY", final == "READY", final)
        after = http.get("/photography/workers")
        check("C18(a) and the API answers 200", after.status_code == 200, after.status_code)
        http.close()

        print("- C16(c) clean exit")
        below = descendants(up.pid)
    finally:
        if up.poll() is None:
            up.send_signal(signal.SIGINT)
            try:
                up.wait(timeout=90)
            except subprocess.TimeoutExpired:
                up.kill()
        log.close()
    time.sleep(1)
    check("C16(c) `up` exited after SIGINT", up.returncode is not None, up.returncode)
    check("C16(c) psm_local_manager no longer exists", not database_exists(dsn))
    left = [f"{pid} {command}" for pid, command in below.items() if alive(pid)]
    check("C16(c) no server or worker process left", not left, left)
    after_status = repo_status(app)
    check("C16(c) Manager's repository status empty", after_status == before == "", after_status)

    failed = [r for r in results if not r[1]]
    print()
    for row, ok, detail in results:
        if not ok:
            print(f"  FAIL  {row}: {detail}")
    print(f"{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
