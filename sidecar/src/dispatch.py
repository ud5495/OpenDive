"""Request validation and threaded dispatch."""

from __future__ import annotations

import concurrent.futures
import os
import sys
import threading
from collections.abc import Callable
from typing import Any

from .rpc import (
    ERR_INVALID_PARAMS,
    ERR_INVALID_REQUEST,
    ERR_METHOD_NOT_FOUND,
    ERR_RUNTIME,
    ERR_TIMEOUT,
    VERSION,
    make_error,
    make_result,
)

Handler = Callable[[dict], Any]


def _uia_backend():
    if sys.platform == "win32":
        from . import uia as backend
    elif sys.platform == "darwin":
        from . import ax as backend
    else:
        from . import atspi as backend
    return backend


def _uia_call(method: str, params: dict) -> Any:
    backend = _uia_backend()
    fn = getattr(backend, method, None)
    if fn is None:
        raise NotImplementedError(f"uia backend {backend.__name__} lacks {method}")
    return fn(params)


def _browser_call(method: str, params: dict) -> Any:
    from . import browser

    fn = getattr(browser, method, None)
    if fn is None:
        raise NotImplementedError(f"browser backend lacks {method}")
    return fn(params)


class Dispatcher:
    """Dispatches JSON-RPC requests to registered handlers.

    ``handle`` is synchronous (used by tests). ``submit`` runs requests on a
    thread pool and invokes ``send`` with the response when ready.
    """

    def __init__(self, workers: int | None = None) -> None:
        if workers is None:
            workers = int(os.environ.get("OPENDIVE_SIDECAR_WORKERS", "4"))
        self._pool = concurrent.futures.ThreadPoolExecutor(
            max_workers=max(1, workers), thread_name_prefix="opendive-rpc"
        )
        self._inner = concurrent.futures.ThreadPoolExecutor(
            max_workers=max(1, workers), thread_name_prefix="opendive-handler"
        )
        self._cancelled: set[Any] = set()
        self._cancel_lock = threading.Lock()
        self.handlers: dict[str, Handler] = self._default_handlers()

    def _default_handlers(self) -> dict[str, Handler]:
        def ping(_params: dict) -> dict:
            return {"pong": True, "version": VERSION}

        def uia_list_windows(params: dict) -> list[dict]:
            return _uia_call("list_windows", params)

        def uia_find(params: dict) -> dict:
            return _uia_call("find", params)

        def uia_invoke(params: dict) -> dict:
            return _uia_call("invoke", params)

        def uia_read(params: dict) -> dict:
            return _uia_call("read", params)

        def uia_set_text(params: dict) -> dict:
            return _uia_call("set_text", params)

        def uia_focus(params: dict) -> dict:
            return _uia_call("focus", params)

        def browser_goto(params: dict) -> dict:
            return _browser_call("goto", params)

        def browser_click(params: dict) -> dict:
            return _browser_call("click", params)

        def browser_read(params: dict) -> dict:
            return _browser_call("read", params)

        def browser_fill(params: dict) -> dict:
            return _browser_call("fill", params)

        def browser_wait(params: dict) -> dict:
            return _browser_call("wait", params)

        def ocr_read(params: dict) -> dict:
            from . import ocr

            return ocr.read(params)

        return {
            "sys.ping": ping,
            "uia.list_windows": uia_list_windows,
            "uia.find": uia_find,
            "uia.invoke": uia_invoke,
            "uia.read": uia_read,
            "uia.set_text": uia_set_text,
            "uia.focus": uia_focus,
            "browser.goto": browser_goto,
            "browser.click": browser_click,
            "browser.read": browser_read,
            "browser.fill": browser_fill,
            "browser.wait": browser_wait,
            "ocr.read": ocr_read,
        }

    def _validate(self, req: Any) -> tuple[Any, str, dict] | dict:
        """Return (id, method, params) or an error response."""
        if not isinstance(req, dict):
            return make_error(None, ERR_INVALID_REQUEST, "request must be an object")
        if req.get("jsonrpc") != "2.0":
            return make_error(req.get("id"), ERR_INVALID_REQUEST, "jsonrpc must be '2.0'")
        method = req.get("method")
        if not isinstance(method, str) or not method:
            return make_error(req.get("id"), ERR_INVALID_REQUEST, "method must be a non-empty string")
        params = req.get("params", {})
        if params is None:
            params = {}
        if not isinstance(params, dict):
            return make_error(req.get("id"), ERR_INVALID_PARAMS, "params must be an object")
        return req.get("id"), method, params

    def _call_handler(self, method: str, params: dict) -> Any:
        handler = self.handlers.get(method)
        if handler is None:
            raise LookupError(f"method not found: {method}")
        return handler(params)

    def handle(self, req: Any) -> dict | None:
        """Handle one request synchronously. Returns None for notifications."""
        validated = self._validate(req)
        if isinstance(validated, dict):
            return validated
        req_id, method, params = validated
        is_notification = "id" not in req

        if method == "$/cancel":
            with self._cancel_lock:
                self._cancelled.add(params.get("id"))
            return None

        try:
            result = self._call_handler(method, params)
        except LookupError as exc:
            resp = make_error(req_id, ERR_METHOD_NOT_FOUND, str(exc))
        except (ValueError, TypeError) as exc:
            resp = make_error(req_id, ERR_INVALID_PARAMS, str(exc))
        except Exception as exc:  # noqa: BLE001 - protocol boundary
            resp = make_error(req_id, ERR_RUNTIME, str(exc))
        else:
            resp = make_result(req_id, result)

        if is_notification:
            return None
        return resp

    def _execute(self, req: dict, send: Callable[[dict | None], None]) -> None:
        params = req.get("params") if isinstance(req.get("params"), dict) else {}
        timeout_ms = params.get("timeout_ms")
        if not isinstance(timeout_ms, (int, float)) or timeout_ms <= 0:
            send(self.handle(req))
            return
        req_id = req.get("id")
        method = req.get("method")
        if not isinstance(method, str):
            send(self.handle(req))
            return
        if method == "$/cancel":
            self.handle(req)
            send(None)
            return
        if method not in self.handlers:
            send(make_error(req_id, ERR_METHOD_NOT_FOUND, f"method not found: {method}"))
            return
        future = self._inner.submit(self.handle, req)
        try:
            send(future.result(timeout=timeout_ms / 1000.0))
        except concurrent.futures.TimeoutError:
            with self._cancel_lock:
                self._cancelled.add(req_id)
            send(make_error(req_id, ERR_TIMEOUT, f"request timed out after {timeout_ms} ms"))

    def submit(self, req: Any, send: Callable[[dict | None], None]) -> None:
        """Schedule a request for asynchronous handling."""

        def run() -> None:
            if not isinstance(req, dict):
                send(self.handle(req))
                return
            try:
                self._execute(req, send)
            except Exception as exc:  # noqa: BLE001 - never kill the dispatcher
                send(make_error(req.get("id"), ERR_RUNTIME, f"internal error: {exc}"))

        self._pool.submit(run)

    def shutdown(self) -> None:
        self._pool.shutdown(wait=True)
        self._inner.shutdown(wait=False, cancel_futures=True)
