from pkg.util import Plain, Reg


def test_plain_direct():
    p = Plain()
    p.get("x")


def test_generic_direct():
    r = Reg()
    r.get("y")
