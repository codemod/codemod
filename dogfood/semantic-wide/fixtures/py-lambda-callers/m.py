is_model = lambda o: isinstance(o, type)


def check(x):
    return is_model(x)


def other(y):
    if is_model(y):
        return 1
    return 0


def regular(z):
    return z


def use():
    return regular(1) + check(2)
