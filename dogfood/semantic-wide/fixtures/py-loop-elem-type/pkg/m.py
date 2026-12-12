from __future__ import annotations


class Expr:
    def tag(self) -> None:
        pass


class T:
    def make(self, s: str) -> Expr:
        return Expr()

    def many(self, xs: list[str]) -> list[Expr]:
        return [Expr() for _ in xs]

    def a_assign(self, s: str) -> None:
        e = self.make(s)
        e.tag()

    def b_genexp(self, xs: list[str]) -> None:
        for e in (self.make(s) for s in xs):
            e.tag()

    def c_listcomp(self, xs: list[str]) -> None:
        for e in [self.make(s) for s in xs]:
            e.tag()

    def d_list_return(self, xs: list[str]) -> None:
        for e in self.many(xs):
            e.tag()
