def lookup(table, key):
    try:
        a, b = table[key]
    except KeyError:
        a, b = (0, 1)
    if b < 0:
        return a
    try:
        c = table[key]
    except KeyError:
        c = 0
    return c
