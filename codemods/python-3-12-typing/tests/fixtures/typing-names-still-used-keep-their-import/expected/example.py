from typing import Union, get_origin


def is_union(annotation) -> bool:
    return get_origin(annotation) is Union


def names() -> list[str]:
    return []


def label(value: str | None) -> str:
    return value or ""


NAMES = list
