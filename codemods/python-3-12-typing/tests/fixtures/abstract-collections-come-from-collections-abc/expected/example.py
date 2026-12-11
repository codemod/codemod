from collections.abc import Callable, Iterable, Iterator, Mapping, Sequence
from typing import Any, TypeVar

T = TypeVar("T")


def apply(fn: Callable[[T], Any], items: Iterable[T]) -> Iterator[Any]:
    return map(fn, items)


def first(rows: Sequence[Mapping[str, T]]) -> Mapping[str, T]:
    return rows[0]
