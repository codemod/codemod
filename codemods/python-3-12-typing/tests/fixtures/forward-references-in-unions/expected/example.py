from collections.abc import Callable
from typing import Optional


class Node:
    def next(self) -> "Node | None":
        return None

    def merge(self, other: "Node | int") -> "Node":
        return self

    def wrap(self) -> "Callable[[], Node] | Node":
        return self


Link = Optional["Node"]
