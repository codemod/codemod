from __future__ import annotations

from functools import singledispatch
from typing import List


@singledispatch
def describe(value: object) -> str:
    return "thing"


@describe.register
def _(value: List[int]) -> str:
    return "numbers"


def labels() -> list[str]:
    return []
