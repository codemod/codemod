from __future__ import annotations
from typing import TypeVar

_T = TypeVar("_T")


def frozen(cls: type[_T]) -> type[_T]:
    return cls


def plain(cls):
    return cls
