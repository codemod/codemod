import sys
FLAG = sys.platform == "x"


def g():
    return 1


if FLAG:
    def g():
        return 2


def h():
    return g()
