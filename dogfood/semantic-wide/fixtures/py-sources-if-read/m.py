def use(v):
    return v


def p(t):
    op = 0
    if t:
        op = 2
        use(op)
    return op


def q(t):
    op = 0
    if t:
        op, arg = 1, 2
        use(op)
    return op


def r(t):
    op = 0
    if t:
        if t > 1:
            pass
        op = 3
        use(op)
    return op
