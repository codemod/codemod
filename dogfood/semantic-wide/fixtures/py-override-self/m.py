class Base:
    def run(self):
        return self.hook(1)

    def hook(self, x):
        return x


class Sub(Base):
    def hook(self, x):
        return x + 1


class SBase:
    def __init__(self):
        self.b = self._make(2)

    @staticmethod
    def _make(x):
        return x


class SSub(SBase):
    @staticmethod
    def _make(x):
        return x * 2


def use():
    Sub().run()
    SSub()
