from errs import Base, Sub


def f(x):
    if x:
        raise Sub(x)
    e = Sub(x)
    raise Base(x)


def g():
    raise Sub
