"""Size helpers."""

__all__ = ["pick"]

from typing import Iterable, List


def pick(sizes: Iterable[int]) -> List[int]:
    return list(sizes)
