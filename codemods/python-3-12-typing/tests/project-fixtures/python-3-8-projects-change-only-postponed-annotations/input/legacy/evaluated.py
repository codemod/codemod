from typing import List, Optional


def names(rows: List[str]) -> Optional[str]:
    first: Optional[str] = rows[0] if rows else None
    return first
