def run(key=None):
    if key is None:
        def key(a):
            return a
    return key(1)


def plain():
    def helper(a):
        return a
    helper = len
    return helper("x")
