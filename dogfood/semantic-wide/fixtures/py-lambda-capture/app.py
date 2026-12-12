def clamp(w):
    return max(1, min(2, w))


def f1(w=1):
    w = clamp(w)
    g = len if w == 1 else (lambda c: len(c) * w)
    return g


def f2(w=1):
    w = clamp(w)
    return w == 1


def f3(w=1):
    w = clamp(w)
    h = lambda c: len(c) * w
    return w, h


def f4(w=1):
    w = clamp(w)

    def h(c):
        return len(c) * w
    return w, h


def f5(w=1):
    v = clamp(w)
    h = lambda c: len(c) * v
    return v, h


def f6(w=1):
    v = 1
    v = clamp(w)
    h = lambda c: len(c) * v
    return v, h
