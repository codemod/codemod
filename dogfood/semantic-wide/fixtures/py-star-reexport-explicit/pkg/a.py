import sys

__all__ = ["consume", "batched"]


def consume(it):
    for _ in it:
        pass


def _batched(it, n):
    return [it[i:i + n] for i in range(0, len(it), n)]


if sys.version_info >= (3, 13):
    def batched(it, n):
        return _batched(it, n)
else:
    batched = _batched


def local_use():
    consume([1])
