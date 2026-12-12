def plain(table, key):
    try:
        x = table[key]
    except KeyError:
        x = 0
    return x


def nested_in_if(table, key, cond):
    x = None
    if cond:
        try:
            x = table[key]
        except KeyError:
            x = 0
    return x


def from_param(table, key, x=None):
    if x is None:
        try:
            x = table[key]
        except KeyError:
            x = 0
    return x


def param_no_if(table, key, x=None):
    try:
        x = table[key]
    except KeyError:
        x = 0
    return x


def init_first(table, key):
    x = None
    try:
        x = table[key]
    except KeyError:
        x = 0
    return x


def init_pass(table, key):
    x = None
    try:
        x = table[key]
    except KeyError:
        pass
    return x


def init_finally(table, key):
    x = None
    try:
        x = table[key]
    finally:
        print(key)
    return x


def init_with(table, key, lock):
    x = None
    with lock:
        x = table[key]
    return x


def with_in_if(table, key, lock, cond):
    x = None
    if cond:
        with lock:
            x = table[key]
    return x


def with_no_init(table, key, lock):
    with lock:
        x = table[key]
    return x


def with_then_plain(table, key, lock):
    x = None
    with lock:
        x = table[key]
    y = x
    return y
