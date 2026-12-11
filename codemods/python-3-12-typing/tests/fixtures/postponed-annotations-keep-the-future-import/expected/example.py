from __future__ import annotations


def parse(text: str) -> list[str] | None:
    return text.split() or None
