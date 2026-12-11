from typing import List, Optional, Union, get_origin


def is_union(annotation) -> bool:
    return get_origin(annotation) is Union


def names() -> List[str]:
    return []


def label(value: Optional[str]) -> str:
    return value or ""


NAMES = List
