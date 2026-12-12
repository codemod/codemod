from typing import Generic, TypeVar

T = TypeVar("T")


class Tree(Generic[T]):
    def walk(self):
        return [self]
