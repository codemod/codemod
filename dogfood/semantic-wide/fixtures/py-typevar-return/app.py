import typing as t


class Env:
    def from_string(self, s):
        return s


E = t.TypeVar("E", bound="Env")


def make(cls: type[E]) -> E:
    return cls()


class Tmpl:
    environment_class: type[Env] = Env

    @classmethod
    def build(cls):
        env = make(cls.environment_class)
        return env.from_string("x")


def direct():
    return make(Env).from_string("y")


def annotated():
    env: Env = make(Env)
    return env.from_string("z")
