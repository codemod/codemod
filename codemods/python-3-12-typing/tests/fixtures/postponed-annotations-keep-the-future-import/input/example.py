from __future__ import annotations

from typing import List, Optional


def parse(text: str) -> Optional[List[str]]:
    return text.split() or None
