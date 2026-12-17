"""macOS Accessibility (AX) backend.

Planned implementation uses PyObjC ``ApplicationServices`` (AXUIElement).
All operations are Phase 2 work; stubs keep the protocol shape stable.
"""

from __future__ import annotations

import sys


def _check_platform() -> None:
    if sys.platform != "darwin":
        raise RuntimeError("macOS AX backend is only available on macOS")


def list_windows(_params: dict) -> list[dict]:
    _check_platform()
    raise NotImplementedError("macOS AX list_windows is scheduled for Phase 2")


def find(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("macOS AX find is scheduled for Phase 2")


def invoke(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("macOS AX invoke is scheduled for Phase 2")


def read(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("macOS AX read is scheduled for Phase 2")


def set_text(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("macOS AX set_text is scheduled for Phase 2")


def focus(_params: dict) -> dict:
    _check_platform()
    raise NotImplementedError("macOS AX focus is scheduled for Phase 2")
