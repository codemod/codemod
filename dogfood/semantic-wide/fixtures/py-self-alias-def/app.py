class E:
    def __init__(self):
        self.v = 1

    def helper(self) -> "E":
        return self

    def run(self, exact: bool):
        a = self
        a.helper()
        b = E()
        b.helper()
        c = self.__class__()
        c.helper()
        d = b.helper()
        d.helper()
