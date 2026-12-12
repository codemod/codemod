from m import Box, Plain
from o import F


def use():
    b = Box().step()
    b.done()
    p = Plain().step()
    p.done()
    f = F().step()
    f.done()
    g = F().step_plain()
    g.done()
