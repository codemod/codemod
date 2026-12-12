import pkg
from pkg import impl, parsestr


def test_one():
    parsestr("x")
    pkg.gettz("UTC")
    impl.gettz("UTC")
    pkg.Utc()
    p = impl._Parser()
    p("y")
