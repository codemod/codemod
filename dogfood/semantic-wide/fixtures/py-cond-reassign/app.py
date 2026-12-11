def compute():
    return 3


def pick(x=None):
    if x is None:
        x = compute()
    return x
