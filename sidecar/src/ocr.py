"""OCR fallback backend (planned: rapidocr / pytesseract)."""

from __future__ import annotations


def read(params: dict) -> dict:
    for key in ("x", "y", "w", "h"):
        if not isinstance(params.get(key), (int, float)):
            raise TypeError(f"ocr.read requires numeric param: {key}")
    raise NotImplementedError("ocr.read is scheduled for Phase 2 (rapidocr/tesseract)")
