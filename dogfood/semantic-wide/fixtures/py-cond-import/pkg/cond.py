import sys

if sys.platform == "win32":
    from ._a import f
else:
    from ._b import f


def use_cond():
    return f(1)
