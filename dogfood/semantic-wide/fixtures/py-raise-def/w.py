class WithInit:
    def __init__(self, a):
        self.a = a


class Child(WithInit):
    pass


def m():
    a = WithInit(1)
    b = Child(2)
    return a, b
