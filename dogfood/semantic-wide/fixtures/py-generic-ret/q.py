from __future__ import annotations
from typing import Generic, TypeVar

from ext_lib import evolve

D = TypeVar("D")


class Box(Generic[D]):
    def step_ext(self) -> Box[D]:
        return evolve(self)

    def step_ext_plain(self) -> Box:
        return evolve(self)

    def step_self(self) -> Box[D]:
        return self

    def done(self):
        return 1


def use():
    a = Box().step_ext()
    a.done()
    b = Box().step_ext_plain()
    b.done()
    c = Box().step_self()
    c.done()
