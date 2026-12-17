#!/usr/bin/env python3
"""OpenDive automation sidecar.

JSON-RPC 2.0 over newline-delimited stdin/stdout. Logs go to stderr only.
See docs/api/sidecar.md for the protocol.
"""

from __future__ import annotations

import json
import sys
import threading

from src.dispatch import Dispatcher
from src.rpc import ERR_PARSE, make_error


def main() -> int:
    dispatcher = Dispatcher()
    write_lock = threading.Lock()

    def send(resp: dict | None) -> None:
        if resp is None:
            return
        data = json.dumps(resp, separators=(",", ":"))
        with write_lock:
            sys.stdout.write(data + "\n")
            sys.stdout.flush()

    try:
        for raw in sys.stdin:
            line = raw.strip()
            if not line:
                continue
            try:
                req = json.loads(line)
            except json.JSONDecodeError as exc:
                send(make_error(None, ERR_PARSE, f"parse error: {exc}"))
                continue
            dispatcher.submit(req, send)
    except KeyboardInterrupt:
        pass
    finally:
        dispatcher.shutdown()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
