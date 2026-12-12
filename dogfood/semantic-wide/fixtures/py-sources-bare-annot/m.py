def f(flag):
    x: int
    if flag:
        x = 1
    else:
        x = 2
    return x


def g():
    y: int
    y = 3
    return y


def h(flag):
    z = 0
    if flag:
        z = 1
    else:
        z = 2
    return z
