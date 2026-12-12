import pkg as m
from pkg import consume


def test_one():
    m.consume([1, 2])
    consume([3])
    m.batched([1, 2, 3], 2)
