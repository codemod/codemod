import dataclasses
from dc import State


@dataclasses.dataclass
class Local:
    n: int

    def bump(self):
        return self.n


class Plain:
    def bump(self):
        return 1


def f(obj: object):
    s = State(n=1)
    l = Local(n=2)
    if isinstance(obj, Plain):
        obj.bump()
    return s, l


class Holder:
    @classmethod
    def g(cls, obj: object):
        if isinstance(obj, cls):
            return obj.h()
        return None

    def h(self):
        return 1
