import typing as t


class A:
    @classmethod
    def make(cls, x):
        return cls()

    @t.overload
    @classmethod
    def build(cls, x: int) -> "A": ...

    @t.overload
    @classmethod
    def build(cls, x: str) -> "A": ...

    @classmethod
    def build(cls, x):
        return cls()

    def plain(self):
        return 1


class B(A):
    @classmethod
    def make(cls, x):
        return super().make(x)

    @classmethod
    def build(cls, x):
        return super().build(x)

    def plain(self):
        return super().plain()


def use():
    A.make(1)
    A.build(1)
    B.make(2)
    B.build(2)
