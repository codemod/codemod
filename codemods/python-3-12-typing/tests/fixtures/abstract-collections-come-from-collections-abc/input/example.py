from typing import Any, Callable, Iterable, Iterator, Mapping, Sequence, TypeVar

T = TypeVar("T")


def apply(fn: Callable[[T], Any], items: Iterable[T]) -> Iterator[Any]:
    return map(fn, items)


def first(rows: Sequence[Mapping[str, T]]) -> Mapping[str, T]:
    return rows[0]
