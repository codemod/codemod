class Base:
    def __init__(self):
        self.x = 0


class P:
    class R(Base):
        def mark(self):
            return 1

    def run(self):
        r = self.R()
        r.mark()
        s = P.R()
        s.mark()
