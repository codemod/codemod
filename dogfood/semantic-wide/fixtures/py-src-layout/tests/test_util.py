import pkg
from pkg.util import helper


def test_helper():
    assert helper() == 1
    assert pkg.util.helper() == 1
