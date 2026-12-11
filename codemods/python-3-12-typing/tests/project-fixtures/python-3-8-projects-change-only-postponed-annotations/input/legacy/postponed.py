from __future__ import annotations

from typing import Dict, List, Optional

Registry = Dict[str, List[int]]


def lookup(registry: Registry, key: str) -> Optional[List[int]]:
    return registry.get(key)
