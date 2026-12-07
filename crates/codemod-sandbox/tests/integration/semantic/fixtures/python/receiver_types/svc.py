import typing
from typing import Any, Optional

from repo import Box, Other, Repo, RepoBox, Store


def make_repo():
    return Repo()


async def load_repo() -> Repo:
    return Repo()


def either(flag):
    if flag:
        return Repo()
    return Other()


class Svc:
    def __init__(self, repo: Repo):
        self.repo = repo

    @property
    def current(self) -> Repo:
        return self.repo

    def chained(self):
        return self.repo.find(1)

    def through_property(self):
        return self.current.find(1)


def optional(r: Optional[Repo]):
    return r.find(1)


def casted(x):
    return typing.cast(Repo, x).find(1)


def factory():
    return make_repo().find(1)


def classmethod_factory():
    return Repo.create().find(1)


async def awaited():
    return (await load_repo()).find(1)


def generic(box: Box[Repo]):
    return box.v.find(1)


def subclass(box: RepoBox):
    return box.v.find(1)


def protocol(s: Store):
    return s.load(1)


def any_value(r: Any):
    return r.find(1)


def two_classes(flag):
    return either(flag).find(1)
