from abc import ABC, abstractmethod
from typing import Generic, Protocol, TypeVar


class Repo:
    label = ""

    def find(self, key):
        return key

    @classmethod
    def create(cls):
        return cls()


class Other:
    def find(self, key):
        return key


T = TypeVar("T")


class Box(Generic[T]):
    v: T

    def __init__(self, v: T):
        self.v = v


class RepoBox(Box[Repo]):
    pass


class Store(Protocol):
    def load(self, key):
        ...


class DiskStore(Store):
    def load(self, key):
        return key


class Runner(ABC):
    @abstractmethod
    def run(self):
        ...
