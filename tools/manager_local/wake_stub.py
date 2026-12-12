"""The local Manager's wake stub (wake addendum §3.4–§3.5; MG1·U4): `GET /system/status` and
`POST /system/wake` on 127.0.0.1, in a thread of `up`. Never contacts production.

- While the server process is alive and no wake runs: `READY`; while it is not: `SLEEPING`.
- `POST /system/wake` while sleeping restarts the server and answers `STARTING` with phase
  `DATABASE`; each following status read steps the phase `SERVER` → `APPLICATION` →
  `HEALTH_CHECK`, then answers `READY` once the server answers (else `HEALTH_CHECK` again).
- `POST /system/wake` during a wake starts nothing new (idempotent) and answers the current phase.
"""

from __future__ import annotations

import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PHASES = ("DATABASE", "SERVER", "APPLICATION", "HEALTH_CHECK")


def body(state: str, phase: str | None = None, remaining: int | None = None, code: str | None = None) -> dict:
    out = {
        "version": 1,
        "state": state,
        "phase": phase,
        "retry_after_seconds": 3,
        "estimated_remaining_seconds": remaining,
    }
    if code is not None:
        out["message_code"] = code
    return out


class Waker:
    def __init__(self, server):
        self.server = server
        self.lock = threading.Lock()
        self.waking = False
        self.shown = 0  # phases already answered in this wake

    def status(self) -> dict:
        with self.lock:
            if self.waking:
                if self.shown < len(PHASES):
                    phase = PHASES[self.shown]
                    self.shown += 1
                    return body("STARTING", phase, 10)
                if self.server.answers():
                    self.waking = False
                    return body("READY", None, 0, "ready")
                return body("STARTING", PHASES[-1], 5)
            if self.server.alive():
                return body("READY", None, 0, "ready")
            return body("SLEEPING", None, None)

    def wake(self) -> dict:
        with self.lock:
            if self.waking:
                return body("STARTING", PHASES[max(self.shown - 1, 0)], 10)
            if self.server.alive():
                return body("READY", None, 0, "ready")
            self.server.start()
            self.waking = True
            self.shown = 1
            return body("STARTING", PHASES[0], 20)


def start(port: int, server) -> ThreadingHTTPServer:
    waker = Waker(server)

    class Handler(BaseHTTPRequestHandler):
        def _answer(self, status: int, payload: dict | None) -> None:
            data = json.dumps(payload if payload is not None else {"detail": "Not Found"}).encode()
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self) -> None:  # noqa: N802 — http.server's name
            if self.path.split("?")[0] == "/system/status":
                self._answer(200, waker.status())
            else:
                self._answer(404, None)

        def do_POST(self) -> None:  # noqa: N802 — http.server's name
            length = int(self.headers.get("Content-Length") or 0)
            if length:
                self.rfile.read(length)
            if self.path.split("?")[0] == "/system/wake":
                self._answer(202, waker.wake())
            else:
                self._answer(404, None)

        def log_message(self, format, *args) -> None:  # noqa: A002 — http.server's name
            return

    httpd = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    threading.Thread(target=httpd.serve_forever, name="psm-wake-stub", daemon=True).start()
    return httpd
