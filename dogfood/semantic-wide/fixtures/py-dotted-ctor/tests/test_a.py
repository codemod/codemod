import pkg
from pkg import util


def test_plain_dotted():
    p = pkg.util.Plain()
    p.get("x")


def test_generic_dotted():
    r = pkg.util.Reg()
    r.get("y")


def test_generic_from():
    r = util.Reg()
    r.get("z")
