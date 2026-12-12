def f(xs, obj):
    h: int | None = obj.a
    for x in xs:
        h = getattr(obj, x, None)
        if h is None:
            h = 0
        print(h)


def g(xs, obj):
    h = obj.a
    for x in xs:
        h = getattr(obj, x, None)
        if h is None:
            h = 0
        print(h)


def k(xs, obj):
    h = obj.a
    for x in xs:
        h = obj.b
        print(h)


def m(obj):
    h = obj.a
    h = obj.b
    print(h)
