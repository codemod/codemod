from __future__ import annotations
from typing import Generic, TypeVar

D = TypeVar("D")


class Plain:
    def step(self) -> Plain:
        return Plain()

    def done(self):
        return 1


class Box(Generic[D]):
    def step(self) -> Box[D]:
        return Box()

    def step_plain(self) -> Box:
        return Box()

    def done(self):
        return 1


def use():
    Plain().step().done()
    p = Plain().step()
    p.done()
    Box().step().done()
    b = Box().step()
    b.done()
    Box().step_plain().done()


class Holder(Generic[D]):
    box: Box[D]
    plain_box: Box

    def run(self):
        self.box.done()
        self.plain_box.done()
