import errs


class Err(Exception):
    def reraise(self):
        raise self


def f():
    try:
        pass
    except Err as e:
        e.reraise()


def g():
    try:
        pass
    except errs.Remote as e:
        e.reraise()
