class InstanceProperty(property):
    pass


def instanceproperty(fget):
    return InstanceProperty(fget)


def apply(fn, x):
    return fn(x)


class C:
    @instanceproperty
    def fn(self):
        return len

    def run(self, x):
        fn = self.fn
        return apply(fn, x)
