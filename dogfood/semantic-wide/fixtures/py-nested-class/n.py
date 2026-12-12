class Outer:
    class Inner:
        def __init__(self, outer):
            self.outer = outer

        def poke(self):
            return self

    def via_self(self):
        return self.Inner(self)

    def via_class(self):
        return Outer.Inner(self)

    def use(self):
        a = self.via_self()
        a.poke()
        b = self.via_class()
        b.poke()
        c = self.Inner(self)
        c.poke()
        d = Outer.Inner(self)
        d.poke()
        self.via_self().poke()
