from typing import Generic, TypeVar

_T = TypeVar("_T")


class Plain:
    def get(self, name):
        return name


class Reg(Generic[_T]):
    def get(self, name):
        return name
