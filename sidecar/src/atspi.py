"""Linux AT-SPI backend (planned: ``pyatspi``)."""

from __future__ import annotations

import sys


def _check_platform() -> None:
    if not sys.platform.startswith("linux"):
        raise RuntimeError("AT-SPI backend is only available on Linux")


def list_windows(_params: dict) -> list[dict]:
    _check_platform()
    try:
        import pyatspi  # type: ignore[import-not-found]  # noqa: F401
    except ImportError as exc:
        raise RuntimeError("pyatspi is not installed") from exc
    return []


def find(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("AT-SPI find is scheduled for Phase 2")


def invoke(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("AT-SPI invoke is scheduled for Phase 2")


def read(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("AT-SPI read is scheduled for Phase 2")


def set_text(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("AT-SPI set_text is scheduled for Phase 2")


def focus(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("AT-SPI focus is scheduled for Phase 2")
