"""Size helpers."""

__all__ = ["pick"]

from collections.abc import Iterable


def pick(sizes: Iterable[int]) -> list[int]:
    return list(sizes)
