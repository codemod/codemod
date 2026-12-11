from typing import Callable, Optional, Union


class Node:
    def next(self) -> Optional["Node"]:
        return None

    def merge(self, other: Union["Node", int]) -> "Node":
        return self

    def wrap(self) -> Union[Callable[[], "Node"], "Node"]:
        return self


Link = Optional["Node"]
