class Top:
    def __init__(self, outer):
        self.outer = outer

    def poke(self):
        return self


class Outer2:
    def via_self(self):
        return Top(self)

    def use(self):
        a = self.via_self()
        a.poke()
        c = Top(self)
        c.poke()
        self.via_self().poke()
