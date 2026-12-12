import dataclasses


@dataclasses.dataclass
class State:
    n: int

    def bump(self):
        return self.n + 1
