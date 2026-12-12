class W:
    def lineof(self):
        return 1


class C:
    def __getitem__(self, k: str) -> W:
        return W()

    def get(self, k: str) -> W:
        return W()


def use():
    c = C()
    c["x"].lineof()
    c.get("x").lineof()
    w = c["y"]
    w.lineof()
