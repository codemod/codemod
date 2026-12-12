from errs2 import Plain, fn
import errs


def h(x):
    p = Plain()
    y = fn(x)
    z = errs.Sub(x)
    return p, y, z


class Local:
    pass


def k():
    return Local()
