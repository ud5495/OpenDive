"""Protocol tests for the sidecar dispatcher."""

from src.dispatch import Dispatcher
from src.rpc import (
    ERR_INVALID_PARAMS,
    ERR_INVALID_REQUEST,
    ERR_METHOD_NOT_FOUND,
    ERR_TIMEOUT,
)


def make_dispatcher() -> Dispatcher:
    d = Dispatcher(workers=2)
    return d


def test_ping():
    d = make_dispatcher()
    try:
        resp = d.handle({"jsonrpc": "2.0", "id": 1, "method": "sys.ping", "params": {}})
        assert resp is not None
        assert resp["id"] == 1
        assert resp["result"]["pong"] is True
        assert "version" in resp["result"]
    finally:
        d.shutdown()


def test_notification_returns_none():
    d = make_dispatcher()
    try:
        resp = d.handle({"jsonrpc": "2.0", "method": "sys.ping", "params": {}})
        assert resp is None
    finally:
        d.shutdown()


def test_invalid_jsonrpc_version():
    d = make_dispatcher()
    try:
        resp = d.handle({"jsonrpc": "1.0", "id": 2, "method": "sys.ping"})
        assert resp is not None
        assert resp["error"]["code"] == ERR_INVALID_REQUEST
    finally:
        d.shutdown()


def test_method_not_found():
    d = make_dispatcher()
    try:
        resp = d.handle({"jsonrpc": "2.0", "id": 3, "method": "uia.nope", "params": {}})
        assert resp is not None
        assert resp["error"]["code"] == ERR_METHOD_NOT_FOUND
    finally:
        d.shutdown()


def test_invalid_params():
    d = make_dispatcher()
    try:
        resp = d.handle({"jsonrpc": "2.0", "id": 4, "method": "ocr.read", "params": {"x": 1}})
        assert resp is not None
        assert resp["error"]["code"] == ERR_INVALID_PARAMS
    finally:
        d.shutdown()


def test_custom_timeout_handler():
    import time

    d = make_dispatcher()
    d.handlers["test.sleep"] = lambda p: (time.sleep(0.2), {"ok": True})[1]
    responses = []
    try:
        req = {
            "jsonrpc": "2.0",
            "id": 5,
            "method": "test.sleep",
            "params": {"timeout_ms": 10},
        }
        d._execute(req, responses.append)
        assert responses and responses[0]["error"]["code"] == ERR_TIMEOUT
    finally:
        d.shutdown()
