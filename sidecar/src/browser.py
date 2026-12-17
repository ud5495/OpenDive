"""Browser automation backend (Playwright).

Single browser implementation for OpenDive. By default uses a dedicated
persistent Chrome profile under ``~/.opendive/browser-profile`` so logins
persist. Set ``OPENDIVE_BROWSER_ATTACH_URL`` to an explicit loopback CDP
endpoint to attach to a user-launched browser instead.
"""

from __future__ import annotations

import os
import threading
from pathlib import Path

_lock = threading.RLock()
_playwright = None
_browser = None
_context = None
_page = None


def _require(params: dict, key: str):
    value = params.get(key)
    if value is None or value == "":
        raise ValueError(f"missing required param: {key}")
    return value


def _timeout_ms(params: dict, default: int = 30_000) -> int:
    value = params.get("timeout_ms", default)
    if not isinstance(value, (int, float)) or value <= 0:
        raise ValueError("timeout_ms must be a positive number")
    return int(value)


def _get_page():
    global _playwright, _browser, _context, _page
    if _page is not None:
        return _page
    try:
        from playwright.sync_api import sync_playwright  # type: ignore[import-not-found]
    except ImportError as exc:
        raise RuntimeError(
            "playwright is not installed. Run: pip install playwright && playwright install chromium"
        ) from exc

    _playwright = sync_playwright().start()
    attach_url = os.environ.get("OPENDIVE_BROWSER_ATTACH_URL", "").strip()
    if attach_url:
        _browser = _playwright.chromium.connect_over_cdp(attach_url)
        _context = _browser.contexts[0] if _browser.contexts else _browser.new_context()
    else:
        profile = Path(
            os.environ.get("OPENDIVE_BROWSER_PROFILE", "~/.opendive/browser-profile")
        ).expanduser()
        profile.mkdir(parents=True, exist_ok=True)
        try:
            os.chmod(profile, 0o700)
        except OSError:
            pass
        _context = _playwright.chromium.launch_persistent_context(
            str(profile), headless=False
        )
    _page = _context.pages[0] if _context.pages else _context.new_page()
    return _page


def goto(params: dict) -> dict:
    url = _require(params, "url")
    with _lock:
        page = _get_page()
        page.goto(url, timeout=_timeout_ms(params))
        return {"ok": True, "url": page.url}


def click(params: dict) -> dict:
    selector = _require(params, "selector")
    with _lock:
        page = _get_page()
        page.click(selector, timeout=_timeout_ms(params))
        return {"ok": True}


def read(params: dict) -> dict:
    selector = _require(params, "selector")
    with _lock:
        page = _get_page()
        return {"text": page.inner_text(selector, timeout=_timeout_ms(params))}


def fill(params: dict) -> dict:
    selector = _require(params, "selector")
    value = params.get("value")
    if value is None:
        raise ValueError("missing required param: value")
    with _lock:
        page = _get_page()
        page.fill(selector, str(value), timeout=_timeout_ms(params))
        return {"ok": True}


def wait(params: dict) -> dict:
    selector = params.get("selector")
    url = params.get("url")
    if not selector and not url:
        raise ValueError("browser.wait requires selector or url")
    timeout = _timeout_ms(params)
    with _lock:
        page = _get_page()
        if selector:
            page.wait_for_selector(selector, timeout=timeout)
        if url:
            page.wait_for_url(url, timeout=timeout)
        return {"ok": True}


def close() -> None:
    global _playwright, _browser, _context, _page
    with _lock:
        try:
            if _context is not None:
                _context.close()
        finally:
            _context = None
            _browser = None
            _page = None
            if _playwright is not None:
                _playwright.stop()
                _playwright = None
