from __future__ import annotations

from typing import Dict, List

Registry = Dict[str, List[int]]


def lookup(registry: Registry, key: str) -> list[int] | None:
    return registry.get(key)
