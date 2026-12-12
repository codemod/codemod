from pkg import EventData
from pkg.core import make


def test_make():
    assert isinstance(make(1), EventData)
