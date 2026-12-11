from typing import Dict, Generic, List, TypeVar

T = TypeVar("T")


class Registry(Dict[str, int]):
    pass


class Stack(List[T], Generic[T]):
    pass


def keys(registry: Registry) -> List[str]:
    return list(registry)
