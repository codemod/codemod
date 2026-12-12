from typing import Generic, TypeVar

T = TypeVar("T")


class Base(Generic[T]):
    def run(self):
        return 1

    @classmethod
    def make(cls):
        return cls()

    def only(self):
        return 2


class Sub(Base[int]):
    def run(self):
        return super().run()

    @classmethod
    def make(cls):
        return super().make()


class Plain(Base):
    def run(self):
        return super().run()


def use():
    Sub().run()
    Sub.make()
    s = Sub()
    s.make()
    s.only()
    Plain().only()
