"""Windows UI Automation backend (planned: ``uiautomation`` package)."""

from __future__ import annotations

import sys


def _auto():
    if sys.platform != "win32":
        raise RuntimeError("Windows UIA backend is only available on Windows")
    try:
        import uiautomation as auto  # type: ignore[import-not-found]
    except ImportError as exc:  # pragma: no cover - platform specific
        raise RuntimeError("uiautomation is not installed") from exc
    return auto


def list_windows(_params: dict) -> list[dict]:
    auto = _auto()  # pragma: no cover - platform specific
    root = auto.GetRootControl()
    return [
        {"title": w.Name, "handle": w.NativeWindowHandle}
        for w in root.GetChildren()
    ]


def find(_params: dict) -> dict:
    raise NotImplementedError("uia.find is scheduled for Phase 2")


def invoke(_params: dict) -> dict:
    raise NotImplementedError("uia.invoke is scheduled for Phase 2")


def read(_params: dict) -> dict:
    raise NotImplementedError("uia.read is scheduled for Phase 2")


def set_text(_params: dict) -> dict:
    raise NotImplementedError("uia.set_text is scheduled for Phase 2")


def focus(_params: dict) -> dict:
    raise NotImplementedError("uia.focus is scheduled for Phase 2")
