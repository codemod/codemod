from __future__ import annotations
from typing import Generic, TypeVar

from deco import frozen, plain

D = TypeVar("D")


@frozen
class F(Generic[D]):
    def step(self) -> F[D]:
        return F()

    def step_plain(self) -> F:
        return F()

    def done(self):
        return 1


@plain
class P:
    def step(self) -> P:
        return P()

    def done(self):
        return 1


def use():
    F().step().done()
    F().step_plain().done()
    P().step().done()
    f = F()
    f.done()
