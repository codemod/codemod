from __future__ import annotations
from collections.abc import Mapping
from typing import Generic, TypeVar

from tmod import D as DI, Mapping as TMapping

D = TypeVar("D")


class GenImp(Generic[DI]):
    def step(self) -> GenImp[DI]:
        return GenImp()

    def done(self):
        return 1


class Map(Mapping[str, int]):
    def step(self) -> Map:
        return Map()

    def step_g(self) -> Map[D]:
        return Map()

    def done(self):
        return 1


class TMap(TMapping[str, int]):
    def step(self) -> TMap:
        return TMap()

    def done(self):
        return 1


def use():
    GenImp().step().done()
    Map().step().done()
    Map().step_g().done()
    TMap().step().done()
