class Base:
    def __new__(cls, *args, **kwds):
        return object.__new__(cls)


class Node(Base):
    def __init__(self, x):
        self.x = x


class Plain:
    def __init__(self, x):
        self.x = x


class OnlyNew(Base):
    pass


def use():
    Node(1)
    Plain(1)
    OnlyNew()
