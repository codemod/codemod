from e import E


def opt(obj, name):
    h: E | None = getattr(obj, name, None)
    if h is not None:
        h.helper()


def opt2(h: E | None):
    if h is not None:
        h.helper()
