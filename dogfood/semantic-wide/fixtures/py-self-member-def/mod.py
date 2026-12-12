class Engine:
    CACHE = {}

    def __init__(self, fast=False):
        if fast:
            self.impl = "fast"
        else:
            self.impl = "slow"
        self._args = None

    @property
    def args(self):
        return self._args

    @args.setter
    def args(self, val):
        self._args = val

    def fallback(self):
        return None

    def use(self):
        a = self.args
        c = self.CACHE
        f = getattr(self, "x", self.fallback)
        i = self.impl
        return a, c, f, i


def outside():
    e = Engine()
    return e.args, e.CACHE, e.fallback, e.impl
