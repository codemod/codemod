from typing import Any, TypeVar

T = TypeVar("T")


def identity(value: T) -> T:
    return value


def anything(value: list[Any] | None) -> dict[str, Any]:
    return {}
