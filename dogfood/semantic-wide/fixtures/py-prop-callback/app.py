def apply(fn, x):
    return fn(x)


class C:
    @property
    def fn(self):
        return len

    def run(self, x):
        f = self.fn
        return apply(f, x)

    def run2(self, x):
        fn = self.fn
        return apply(fn, x)
