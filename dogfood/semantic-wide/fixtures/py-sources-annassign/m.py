def f(a, b):
    if a:
        ids: list[int] = []
        ids.append(1)
        return ids
    elif b:
        ids = []
        ids.append(2)
        return ids
    else:
        ids = [3]
        return ids


def g():
    x: int = 1
    x = 2
    return x


def h(a):
    if a:
        y = []
        return y
    else:
        y: list = [1]
        return y


def k(a, b):
    if a:
        ids: list[int] = []

        def up():
            ids.append(1)

        up()
        return ids
    elif b:
        ids = []

        def up():
            ids.append(2)

        up()
        return ids


def m(a):
    ids = [0]
    if a:
        ids = []

        def up():
            ids.append(2)

        up()
    return ids


def n(a):
    ids = [0]
    if a:
        ids = []
        ids.append(2)
    return ids
