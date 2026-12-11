import typing as t


class Ctx:
    @t.overload
    def invoke(self, f: int) -> int: ...

    @t.overload
    def invoke(self, f: str) -> str: ...

    def invoke(self, f):
        return f

    def plain(self):
        return 1


def run(ctx: Ctx):
    ctx.invoke(1)
    ctx.plain()
