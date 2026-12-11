from typing import Annotated


def meta(n):
    return n


class Model:
    a: Annotated[int, meta(1)] = 0
    b: int = meta(2)


def f(x: Annotated[int, meta(3)]) -> None:
    return None
