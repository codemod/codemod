def straight(a):
    value = ""
    value += a
    return value


def plain(a):
    value = ""
    value = value + a
    return value


def in_loop(xs):
    value = ""
    for x in xs:
        value += x
    return value


def in_if(a, flag):
    value = ""
    if flag:
        value = a
    return value
