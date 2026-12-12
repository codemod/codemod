import mypkg
from mypkg import load


def test_a():
    assert mypkg.load("x")


def test_b():
    assert load("y")
