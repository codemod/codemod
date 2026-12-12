def a(seq, key=None):
    if key is None:
        return list(seq)
    else:
        key = str(key)
        for item in seq:
            print(key)


def b(seq, key=None):
    if key is None:
        return list(seq)
    else:
        key = str(key)
        print(key)


def c(parts):
    part = None
    for part in parts:
        part = part.strip()
    part = "last"
    print(part)


def d(n):
    x = 0
    for i in range(n):
        x = i
    x = 2
    print(x)


def e(key):
    key = str(key)
    for item in key:
        print(key)


def f(seq, key=None):
    if key is None:
        seq = list(seq)
    else:
        key = str(key)
        print(key)


def g(key, flag):
    if flag:
        key = str(key)
        print(key)


def h(parts, create):
    part = None
    if create:
        for part in parts:
            part = part.strip()
        part = "x"
    else:
        part = "y"
    print(part)


def k(parts, create):
    part = None
    if create:
        part = "w"
        part = "x"
    else:
        part = "y"
    print(part)
