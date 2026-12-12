def a():
    return 1


def straight():
    x = a()
    x = a() + 1
    print(x)


def in_try():
    x = a()
    try:
        x = a() + 2
    except ValueError:
        raise
    print(x)


def in_try_else():
    x = a()
    try:
        x = a() + 3
    except ValueError:
        raise
    else:
        print(x)


def in_if(c):
    x = a()
    if c:
        x = a() + 4
    print(x)
