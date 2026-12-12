class S:
    def a(self):
        return 1

    def b(self):
        return 2


def run(sources: tuple[S, ...]):
    for s in sources:
        s.a()


def run2(sources: tuple[S, ...]):
    for s in sources:
        if isinstance(s, S):
            s.b()


def run3(sources: list[S]):
    for s in sources:
        s.a()


class T:
    def m(this):
        this.n()

    def n(this):
        return 3

    @classmethod
    def k(cls):
        return 4

    def o(__x__):
        __x__.__class__.k()

    def p(self):
        self.__class__.k()


def sources_try(v):
    try:
        x = v.f()
    except Exception:
        raise
    try:
        x = v.g(x)
    except ValueError:
        raise
    if x:
        x = 3
    return x


def sources_plain(v):
    x = v.f()
    x = v.g(x)
    if x:
        x = 3
    return x
