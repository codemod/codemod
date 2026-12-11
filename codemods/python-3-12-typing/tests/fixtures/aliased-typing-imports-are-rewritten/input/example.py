from typing import List as L
from typing import Optional as Maybe


def names(rows: L[str]) -> Maybe[str]:
    return rows[0] if rows else None
