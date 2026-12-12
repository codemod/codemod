from pkg import Box


def test_a():
    a = Box(1)
    a.get()
    b = Box[int](2)
    b.get()
    c: Box[int] = Box[int](3)
    c.get()
