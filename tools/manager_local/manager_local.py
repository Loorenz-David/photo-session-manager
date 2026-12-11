"""The local Manager (MG1·U4; book 09D §14): an isolated Manager on this Mac for try-outs.

Reuses Manager's simulator machinery (`scripts/session_manager_simulator.py`) without editing
Manager's repository: its own database `psm_local_manager` on the local Postgres (refused unless
`DATABASE_URL` is localhost), migrated to head and seeded with 09D §14.1's items; its own key
(kept in `~/.psm-local-manager/key`, mode 600) and Redis prefix; the server on 127.0.0.1:8765, the
workers (the 3-minute sweeper) and a wake stub on 127.0.0.1:8766. Dropped on exit unless
`--keep-db`. Production is never contacted.

Run through `run.sh` (Manager's `.venv` Python, Manager's app folder at `sys.path[0]`):
    up [--port 8765] [--wake-port 8766] [--keep-db]   foreground; Ctrl-C stops and drops
    key                                               copies the key to the clipboard
    sleep                                             stops the running server (stub: SLEEPING)
    read [SKU…]                                       Manager's own records of the test items
"""

from __future__ import annotations

import argparse
import asyncio
import importlib.util
import json
import os
import secrets
import signal
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
DB_NAME = "psm_local_manager"
STATE_DIR = Path.home() / ".psm-local-manager"
KEY_FILE = STATE_DIR / "key"
PID_FILE = STATE_DIR / "up.json"
WORKERS = ("recurring_scheduler_runner", "task_router_process", "tasks_worker")
PHOTOGRAPHERS = ("psm-test", "psm-test-2")
SKUS = tuple(f"PSMT-0{n}" for n in range(1, 6))


def local_module(name: str):
    """One of this folder's modules, loaded by path (never shadowed by Manager's packages)."""
    spec = importlib.util.spec_from_file_location(f"psm_local_{name}", HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise ImportError(f"cannot load {name}.py from {HERE}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_simulator(app: str):
    """Manager's simulator, with our database name set before its environment is configured."""
    sys.path.insert(0, app)
    # Manager's settings read `.env` relative to the working folder (as the simulator is run);
    # nothing is written there (logs go to a temporary folder, bytecode is off).
    os.chdir(app)
    import scripts.session_manager_simulator as sim

    sim.SIM_DB = DB_NAME
    return sim


def stable_key() -> str:
    """The launcher's own Session Manager key: made once, kept outside the repository (D2)."""
    STATE_DIR.mkdir(mode=0o700, exist_ok=True)
    if not KEY_FILE.exists():
        fd = os.open(KEY_FILE, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, "w") as handle:
            handle.write(f"psm-local-{secrets.token_hex(24)}")
    os.chmod(KEY_FILE, 0o600)
    return KEY_FILE.read_text().strip()


def running() -> dict | None:
    """The running `up`'s pid file, or None (a stale file is removed)."""
    try:
        info = json.loads(PID_FILE.read_text())
        os.kill(info["pid"], 0)
        return info
    except (FileNotFoundError, ProcessLookupError, ValueError, KeyError):
        PID_FILE.unlink(missing_ok=True)
        return None
    except PermissionError:
        return json.loads(PID_FILE.read_text())


class Server:
    """Manager's API server (uvicorn), started and stopped by `up` and by the wake stub."""

    def __init__(self, sim, env: dict, port: int, key: str, log_dir: Path):
        self.sim, self.env, self.port, self.key, self.log_dir = sim, env, port, key, log_dir
        self.proc: subprocess.Popen | None = None
        self.lock = threading.Lock()

    def start(self) -> None:
        with self.lock:
            if self.proc is not None and self.proc.poll() is None:
                return
            log = open(self.log_dir / "server.log", "a")
            self.proc = subprocess.Popen(
                [sys.executable, "-m", "uvicorn", "beyo_manager.asgi:app", "--host", "127.0.0.1",
                 "--port", str(self.port), "--log-level", "warning"],
                cwd=self.sim.APP_ROOT, env=self.env, stdout=log, stderr=subprocess.STDOUT,
            )

    def alive(self) -> bool:
        with self.lock:
            return self.proc is not None and self.proc.poll() is None

    def answers(self) -> bool:
        import httpx

        try:
            reply = httpx.get(
                f"http://127.0.0.1:{self.port}/api/v1/photography/workers",
                headers={"X-API-KEY": self.key}, timeout=2,
            )
            return reply.status_code == 200
        except httpx.HTTPError:
            return False

    def stop(self) -> None:
        with self.lock:
            proc, self.proc = self.proc, None
        if proc is None or proc.poll() is not None:
            return
        proc.terminate()
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)


async def _prepare(seed_module):
    from beyo_manager.models.database import init_db

    await init_db()
    return await seed_module.seed()


def up(args, sim) -> int:
    admin_dsn, _ = sim._configure_environment()  # refuses a non-localhost DATABASE_URL
    if running():
        sys.exit("A local Manager is already running (run.sh sleep / Ctrl-C in its Terminal).")
    key = stable_key()
    os.environ["MANAGER_API_KEY_TO_SESSION_MANAGER_APP"] = key
    os.environ["REDIS_KEY_PREFIX"] = f"psm_local_{os.getpid()}"
    seed_module = local_module("seed")
    wake_stub = local_module("wake_stub")

    stop = threading.Event()
    asleep = threading.Event()
    signal.signal(signal.SIGINT, lambda *_: stop.set())
    signal.signal(signal.SIGTERM, lambda *_: stop.set())
    signal.signal(signal.SIGUSR1, lambda *_: asleep.set())

    print(f"Creating {DB_NAME} and migrating it to head…", flush=True)
    asyncio.run(sim._recreate_database(admin_dsn))
    log_dir = Path(tempfile.mkdtemp(prefix="psm-local-manager-"))
    workers = sim.Processes(log_dir)
    server = None
    stub = None
    try:
        sim._migrate()
        seeded = asyncio.run(_prepare(seed_module))
        env = {**os.environ, "SESSION_MANAGER_WORKSPACE_ID": seeded["workspace_id"]}
        server = Server(sim, env, args.port, key, log_dir)
        server.start()
        deadline = time.monotonic() + 90
        while not server.answers():
            if not server.alive():
                raise RuntimeError(f"the server exited; see {log_dir / 'server.log'}")
            if time.monotonic() > deadline or stop.is_set():
                raise RuntimeError("the server did not answer within 90 s")
            time.sleep(0.5)
        for name in WORKERS:
            # `-m`, as production and the simulator run them.
            workers.start(name, [sys.executable, "-m", f"beyo_manager.workers.{name}"], env)
        stub = wake_stub.start(args.wake_port, server)
        PID_FILE.write_text(json.dumps({"pid": os.getpid(), "port": args.port, "wake_port": args.wake_port}))
        print(f"Local Manager ready (database {DB_NAME}; logs in {log_dir})")
        print(f"  Server address: http://127.0.0.1:{args.port}")
        print(f"  Wake address:   http://127.0.0.1:{args.wake_port}")
        print(f"  API key file:   {KEY_FILE}  (run.sh key copies it to the clipboard)")
        print(f"  Photographers:  {', '.join(PHOTOGRAPHERS)}   Pause reason: Product photos")
        print(f"  Test items:     {', '.join(SKUS)}")
        print("Press Ctrl-C to stop it and remove its database.", flush=True)
        while not stop.is_set():
            if asleep.is_set():
                asleep.clear()
                server.stop()
                print("Server stopped: the local Manager is asleep (the wake stub answers SLEEPING).", flush=True)
            stop.wait(0.3)
    finally:
        print("Stopping the local Manager…", flush=True)
        if stub is not None:
            stub.shutdown()
        if server is not None:
            server.stop()
        workers.stop()
        if args.keep_db:
            print(f"Kept {DB_NAME} (--keep-db).")
        else:
            asyncio.run(sim._drop_database(admin_dsn))
            print(f"Removed {DB_NAME}.")
        PID_FILE.unlink(missing_ok=True)
    return 0


def key_command() -> int:
    if not KEY_FILE.exists():
        sys.exit("No key yet: run `run.sh up` once.")
    subprocess.run(["pbcopy"], input=KEY_FILE.read_text().strip().encode(), check=True)
    print("The local Manager's API key is on the clipboard (paste it into Settings → Manager → API key).")
    return 0


def sleep_command() -> int:
    info = running()
    if not info:
        sys.exit("No local Manager is running.")
    os.kill(info["pid"], signal.SIGUSR1)
    print("Asked the local Manager to sleep: its server stops; the wake stub answers SLEEPING until a wake.")
    return 0


def read_command(skus: list[str], sim) -> int:
    sim._configure_environment()
    reader = local_module("read")
    try:
        print(asyncio.run(reader.read(sim, skus or list(SKUS), PHOTOGRAPHERS)), end="")
    except Exception as error:  # noqa: BLE001 — the database is absent or unreachable
        name = type(error).__name__
        if "InvalidCatalogName" in name or "does not exist" in str(error):
            sys.exit(f"No local Manager database ({DB_NAME}): start it with `run.sh up`.")
        raise
    return 0


def main() -> None:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n\n")[0])
    parser.add_argument("--app", required=True, help="Manager's backend/app folder")
    sub = parser.add_subparsers(dest="command", required=True)
    up_parser = sub.add_parser("up")
    up_parser.add_argument("--port", type=int, default=8765)
    up_parser.add_argument("--wake-port", type=int, default=8766)
    up_parser.add_argument("--keep-db", action="store_true")
    sub.add_parser("key")
    sub.add_parser("sleep")
    read_parser = sub.add_parser("read")
    read_parser.add_argument("skus", nargs="*")
    args = parser.parse_args()
    if args.command == "key":
        sys.exit(key_command())
    if args.command == "sleep":
        sys.exit(sleep_command())
    sim = load_simulator(args.app)
    if args.command == "read":
        sys.exit(read_command(args.skus, sim))
    sys.exit(up(args, sim))


if __name__ == "__main__":
    main()
