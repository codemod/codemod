try:
    from ._b import f
except ImportError:
    f = None


def use_try():
    return f(3)
