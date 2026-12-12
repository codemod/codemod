__all__ = ['chunked', 'quote']


def chunked(it, n):
    return [it[i:i + n] for i in range(0, len(it), n)]


def quote(s):
    return '"' + s + '"'
