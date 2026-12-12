def use(v):
    return v


def f(a):
    if a:
        g = 1
        return g
    else:
        g = 2
    return use(g)


def h(a):
    g = 0
    if a:
        g = 1
        return g
    return use(g)


def k(a):
    if a:
        if a > 1:
            g = 1
            return g
        else:
            g = 2
        use(g)
    return 0


def r(a):
    if a:
        g = 1
        raise ValueError(g)
    else:
        g = 2
    return use(g)
