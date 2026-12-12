from typing import Generic, TypeVar

T = TypeVar("T")


class Box(Generic[T]):
    def __init__(self, v):
        self.__v = v
        self.plain = v

    def get(self):
        return self.__v

    def peek(self):
        return self.plain
