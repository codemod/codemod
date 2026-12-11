from decimal import Decimal


class Plain:
    x = 1


class Base:
    def __init__(self, n=0):
        self.n = n


class Child(Base):
    pass


class FromExternal(Decimal):
    pass


def build():
    Plain()
    Child(2)
    FromExternal("1")
